//! 安卓外壳：一个全屏网页，控制器和桌面端相同，引擎换成 VPN 插件。
//! 没有托盘、窗口按钮和开机启动。
//!
//! 流量由界面进程里的控制器统计；VPN 运行在独立的 `:vpn` 进程。

mod engine;

use std::{
    sync::Arc,
    time::Duration,
};

use serde_json::Value;
use tauri::{AppHandle, Emitter as _, Manager, WebviewUrl, WebviewWindowBuilder, Wry};
use tauri_plugin_wd_vpn::Vpn;
use tokio::sync::mpsc;
use wd_app_core::{
    account::{DEFAULT_RELAY, Relay},
    app::{App, Ui},
    store::Store,
};

use engine::AndroidEngine;

struct Shell {
    core: Arc<App>,
}

struct Page {
    messages: mpsc::UnboundedSender<Value>,
    app: AppHandle<Wry>,
}

impl Ui for Page {
    fn post(&self, message: Value) {
        let _ = self.messages.send(message);
    }

    fn open_url(&self, url: &str) {
        let app = self.app.clone();
        let args = serde_json::json!({ "url": url });
        tauri::async_runtime::spawn(async move {
            if let Err(error) = app.state::<Vpn<Wry>>().call("openUrl", Some(args)).await {
                eprintln!("wd-exit: cannot open the link: {}", error.code);
            }
        });
    }

    // 不做开机自启：开机后拉起的 VPN 没有界面进程检查套餐和统计流量。
    // 返回 true，让“自动连接”表示打开应用时连接。
    fn start_on_boot(&self) -> bool {
        true
    }

    fn set_start_on_boot(&self, _on: bool) -> bool {
        true
    }
}

/// 网页发来的操作。窗口命令在手机上没有意义，解析失败即忽略。
fn relay_url() -> &'static str {
    option_env!("WD_RELAY_URL")
        .filter(|url| !url.is_empty())
        .unwrap_or(DEFAULT_RELAY)
}

#[tauri::command]
fn page(message: String, app: AppHandle<Wry>, shell: tauri::State<'_, Shell>) {
    let Ok(message) = serde_json::from_str::<Value>(&message) else {
        return;
    };
    // 后台要提醒哪些公告：交给原生层，应用切走后由它发系统通知
    if message["type"] == "notice-plan" {
        let url = format!(
            "{}?a=notice&v={}",
            relay_url(),
            env!("CARGO_PKG_VERSION")
        );
        let plan = serde_json::json!({ "url": url, "items": message["items"] });
        tauri::async_runtime::spawn(async move {
            if let Err(error) = app.state::<Vpn<Wry>>().call("noticePlan", Some(plan)).await {
                eprintln!("wd-exit: cannot plan the reminders: {}", error.code);
            }
        });
        return;
    }
    let core = shell.core.clone();
    tauri::async_runtime::spawn(async move { core.handle(message).await });
}

fn device_name() -> String {
    std::process::Command::new("/system/bin/getprop")
        .arg("ro.product.model")
        .output()
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "Android".to_owned())
}

fn start(app: &AppHandle<Wry>) -> Result<(), Box<dyn std::error::Error>> {
    let locale = sys_locale::get_locale().unwrap_or_else(|| "en-US".to_owned());
    let (messages, mut queue) = mpsc::unbounded_channel();
    let store = Arc::new(Store::load(app.path().app_data_dir()?.join("app.json"), None));
    let device = device_name();
    let relay = Relay::new(relay_url(), store.clone(), device.clone())?;
    let core = App::new(
        Arc::new(AndroidEngine::new(app.clone())),
        relay,
        store,
        Arc::new(Page {
            messages,
            app: app.clone(),
        }),
        locale,
        device,
    );
    app.manage(Shell { core: core.clone() });

    WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .on_navigation(|url| url.scheme() == "tauri" || url.host_str() == Some("tauri.localhost"))
        .devtools(false)
        .build()?;

    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        while let Some(message) = queue.recv().await {
            let _ = handle.emit("wd", message);
        }
    });
    let ticking = core.clone();
    tauri::async_runtime::spawn(async move {
        let mut clock = tokio::time::interval(Duration::from_secs(1));
        clock.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            clock.tick().await;
            let core = ticking.clone();
            tauri::async_runtime::spawn(async move { core.tick().await });
        }
    });
    tauri::async_runtime::spawn(async move {
        let mut clock = tokio::time::interval(Duration::from_secs(2));
        clock.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            clock.tick().await;
            core.usage_tick().await;
        }
    });
    Ok(())
}

pub fn run() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_wd_vpn::init())
        .invoke_handler(tauri::generate_handler![page])
        .setup(|app| start(app.handle()))
        .run(tauri::generate_context!());
    if let Err(error) = result {
        eprintln!("wd-exit: cannot start: {error}");
    }
}
