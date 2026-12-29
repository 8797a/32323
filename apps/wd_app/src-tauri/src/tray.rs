//! The tray icon and its menu, drawn from the state the page receives.

use std::sync::Mutex;

use serde_json::{Value, json};
use tauri::{
    AppHandle, Manager, Wry,
    menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

use crate::desktop::{Shell, post, quit, show};

pub struct Tray {
    open: MenuItem<Wry>,
    tun: CheckMenuItem<Wry>,
    sys: CheckMenuItem<Wry>,
    settings: MenuItem<Wry>,
    quit: MenuItem<Wry>,
    state: Mutex<Value>,
}

/// Simplified Chinese, traditional Chinese or English.
fn labels(language: &str, system: &str) -> [&'static str; 5] {
    let language = match language {
        "" if system.starts_with("zh") => {
            let traditional = ["TW", "HK", "MO", "Hant"];
            if traditional.iter().any(|part| system.contains(part)) {
                "tw"
            } else {
                "zh"
            }
        }
        "" => "en",
        other => other,
    };
    match language {
        "zh" => [
            "打开 WD Exit",
            "虚拟网卡",
            "系统代理",
            "设置",
            "退出",
        ],
        "tw" => [
            "開啟 WD Exit",
            "虛擬網卡",
            "系統代理",
            "設定",
            "結束",
        ],
        _ => [
            "Open WD Exit",
            "Virtual network adapter",
            "System proxy",
            "Settings",
            "Quit",
        ],
    }
}

pub fn create(app: &AppHandle) -> tauri::Result<Tray> {
    let item = |id: &str| MenuItem::with_id(app, id, id, true, None::<&str>);
    let check = |id: &str| CheckMenuItem::with_id(app, id, id, false, false, None::<&str>);
    let tray = Tray {
        open: item("open")?,
        tun: check("tun")?,
        sys: check("sys")?,
        settings: item("settings")?,
        quit: item("quit")?,
        state: Mutex::new(Value::Null),
    };
    let menu = Menu::with_items(
        app,
        &[
            &tray.open,
            &PredefinedMenuItem::separator(app)?,
            &tray.tun,
            &tray.sys,
            &PredefinedMenuItem::separator(app)?,
            &tray.settings,
            &tray.quit,
        ],
    )?;
    let mut builder = TrayIconBuilder::with_id("main")
        .tooltip("WD Exit")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(clicked)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(tray)
}

impl Tray {
    /// Takes a state message. Call off the main thread or on it, never while
    /// holding the controller's lock: menu changes wait for the main thread.
    pub fn update(&self, message: &Value, system_locale: &str) {
        let next = json!({
            "lang": message["lang"],
            "phase": message["phase"],
            "tun": message["tun"],
            "sys": message["sys"],
            "locked": message["locked"],
        });
        {
            let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
            if *state == next {
                return;
            }
            *state = next;
        }
        self.draw(system_locale);
    }

    fn draw(&self, system_locale: &str) {
        let state = self.state.lock().unwrap_or_else(|p| p.into_inner()).clone();
        let [open, tun, sys, settings, quit] =
            labels(state["lang"].as_str().unwrap_or_default(), system_locale);
        let signed_in = state["phase"].as_str().is_some();
        let changeable = signed_in && state["locked"] != true;
        let _ = self.open.set_text(open);
        for (item, text, key) in [(&self.tun, tun, "tun"), (&self.sys, sys, "sys")] {
            let _ = item.set_text(text);
            let _ = item.set_checked(state[key] == true);
            let _ = item.set_enabled(changeable);
        }
        let _ = self.settings.set_text(settings);
        let _ = self.settings.set_enabled(signed_in);
        let _ = self.quit.set_text(quit);
    }
}

fn clicked(app: &AppHandle, event: MenuEvent) {
    let shell = app.state::<Shell>();
    let core = shell.core.clone();
    match event.id().as_ref() {
        "open" => show(app),
        key @ ("tun" | "sys") => {
            // The system flipped the tick already; show what is really saved.
            if let Some(tray) = shell.tray.get() {
                tray.draw(&shell.locale);
            }
            let key = key.to_owned();
            tauri::async_runtime::spawn(async move {
                core.toggle(&key).await;
                core.changed();
            });
        }
        "settings" => {
            show(app);
            post(app, json!({"type": "open-page", "page": "settings"}));
        }
        "quit" => quit(app),
        _ => {}
    }
}
