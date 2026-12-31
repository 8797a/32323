//! The desktop shell: the window, the tray icon and startup handling.

use std::{
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use serde_json::Value;
use tauri::{
    AppHandle, Emitter as _, Manager, RunEvent, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    WindowEvent,
};
use tauri_plugin_window_state::StateFlags;
use tauri_runtime::ResizeDirection;
use tokio::sync::mpsc;
use wd_app_core::{
    account::{DEFAULT_RELAY, Relay},
    app::{App, Ui},
    engine::Sidecar,
    store::Store,
};

use crate::{system, tray};

/// What the commands and the tray reach.
pub(crate) struct Shell {
    pub(crate) core: Arc<App>,
    pub(crate) tray: OnceLock<tray::Tray>,
    messages: mpsc::UnboundedSender<Value>,
    pub(crate) locale: String,
}

/// The controller posts while holding its lock, so messages are only queued
/// here and delivered by another task.
struct Page(mpsc::UnboundedSender<Value>);

impl Ui for Page {
    fn post(&self, message: Value) {
        let _ = self.0.send(message);
    }

    fn open_url(&self, url: &str) {
        if let Err(error) = open::that_detached(url) {
            eprintln!("wd-exit: cannot open {url}: {error}");
        }
    }

    fn start_on_boot(&self) -> bool {
        system::start_on_boot()
    }

    fn set_start_on_boot(&self, on: bool) -> bool {
        system::set_start_on_boot(on)
    }
}

static QUITTING: AtomicBool = AtomicBool::new(false);
static FINISHED: AtomicBool = AtomicBool::new(false);
/// Disconnecting on the way out may take this long.
const QUIT_LIMIT: Duration = Duration::from_secs(100);

pub(crate) fn post(app: &AppHandle, message: Value) {
    let _ = app.state::<Shell>().messages.send(message);
}

pub(crate) fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// Disconnects, saves unreported traffic, then ends the process.
pub(crate) fn quit(app: &AppHandle) {
    if QUITTING.swap(true, Ordering::SeqCst) {
        return;
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
    let core = app.state::<Shell>().core.clone();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let _ = tokio::time::timeout(QUIT_LIMIT, core.shutdown()).await;
        FINISHED.store(true, Ordering::SeqCst);
        app.exit(0);
    });
}

/// The page's window buttons, and dragging and resizing its borderless frame.
fn window_command(window: &WebviewWindow, command: &str) {
    let maximized = window.is_maximized().unwrap_or(false);
    let direction = match command {
        "minimize" => return drop(window.minimize()),
        "maximize" if maximized => return drop(window.unmaximize()),
        "maximize" => return drop(window.maximize()),
        "close" => return drop(window.close()),
        "drag" => return drop(window.start_dragging()),
        "top" => ResizeDirection::North,
        "bottom" => ResizeDirection::South,
        "left" => ResizeDirection::West,
        "right" => ResizeDirection::East,
        "top-left" => ResizeDirection::NorthWest,
        "top-right" => ResizeDirection::NorthEast,
        "bottom-left" => ResizeDirection::SouthWest,
        "bottom-right" => ResizeDirection::SouthEast,
        _ => return,
    };
    if !maximized {
        let _ = window.as_ref().window().start_resize_dragging(direction);
    }
}

/// Everything the page sends: a window command, or an action as JSON.
#[tauri::command]
fn page(message: String, window: WebviewWindow, shell: tauri::State<'_, Shell>) {
    if let Some(command) = message.strip_prefix("window:") {
        return window_command(&window, command);
    }
    let Ok(message) = serde_json::from_str::<Value>(&message) else {
        return;
    };
    let core = shell.core.clone();
    tauri::async_runtime::spawn(async move { core.handle(message).await });
}

fn create_window(app: &AppHandle, visible: bool) -> tauri::Result<()> {
    // The default size, but leaving a quarter of a small screen free.
    let (mut width, mut height) = (1040.0_f64, 760.0_f64);
    if let Ok(Some(monitor)) = app.primary_monitor() {
        let area = monitor
            .work_area()
            .size
            .to_logical::<f64>(monitor.scale_factor());
        width = width.min(area.width * 0.75).max(520.0);
        height = height.min(area.height * 0.75).max(600.0);
    }
    let mut builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("WD Exit")
        .inner_size(width, height)
        .min_inner_size(520.0, 600.0)
        .center()
        .decorations(false)
        .visible(visible)
        .devtools(false)
        // Only the bundled page is ever shown.
        .on_navigation(|url| url.scheme() == "tauri" || url.host_str() == Some("tauri.localhost"));
    if let Some(directory) = system::web_data_directory() {
        builder = builder.data_directory(directory);
    }
    builder.build()?;
    Ok(())
}

fn controller(messages: mpsc::UnboundedSender<Value>, locale: &str) -> Result<Arc<App>, String> {
    let store = Arc::new(Store::load(
        system::data_directory()?.join("app.json"),
        system::flutter_preferences().as_deref(),
    ));
    let device = system::device_name();
    // Set when building; empty means the local test relay.
    let url = option_env!("WD_RELAY_URL")
        .filter(|url| !url.is_empty())
        .unwrap_or(DEFAULT_RELAY);
    let relay = Relay::new(url, store.clone(), device.clone())?;
    let engine = Sidecar::new(system::engine_launch()?);
    Ok(App::new(
        engine,
        relay,
        store,
        Arc::new(Page(messages)),
        locale.to_owned(),
        device,
    ))
}

fn start(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let background = std::env::args().any(|a| a == "--background");
    let locale = sys_locale::get_locale().unwrap_or_else(|| "en-US".to_owned());
    let (messages, mut queue) = mpsc::unbounded_channel();
    let core = controller(messages.clone(), &locale)?;
    app.manage(Shell {
        core: core.clone(),
        tray: OnceLock::new(),
        messages,
        locale,
    });

    // Without a tray (some Linux desktops) the window must stay reachable.
    // The tray library panics when the system lacks its indicator library.
    let tray = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| tray::create(app)));
    match tray {
        Ok(Ok(tray)) => {
            let _ = app.state::<Shell>().tray.set(tray);
        }
        Ok(Err(error)) => eprintln!("wd-exit: no tray icon: {error}"),
        Err(_) => eprintln!("wd-exit: no tray icon"),
    }
    let has_tray = app.state::<Shell>().tray.get().is_some();
    create_window(app, !(background && has_tray))?;

    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        while let Some(message) = queue.recv().await {
            let shell = handle.state::<Shell>();
            if message["type"] == "state"
                && let Some(tray) = shell.tray.get()
            {
                tray.update(&message, &shell.locale);
            }
            let _ = handle.emit("wd", message);
        }
    });
    let ticking = core.clone();
    tauri::async_runtime::spawn(async move {
        let mut clock = tokio::time::interval(Duration::from_secs(1));
        clock.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        while !QUITTING.load(Ordering::SeqCst) {
            clock.tick().await;
            // A slow job, such as registering, must not stop the status reads.
            let core = ticking.clone();
            tauri::async_runtime::spawn(async move { core.tick().await });
        }
    });
    tauri::async_runtime::spawn(async move {
        let mut clock = tokio::time::interval(Duration::from_secs(2));
        clock.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        while !QUITTING.load(Ordering::SeqCst) {
            clock.tick().await;
            core.usage_tick().await;
        }
    });
    Ok(())
}

pub fn run() {
    // WebView2 reads extra switches from this variable, among them one that
    // opens a remote debugging port.
    #[cfg(windows)]
    // SAFETY: nothing else runs yet, so no thread can be reading the
    // environment.
    unsafe {
        std::env::remove_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS");
    }
    let application = tauri::Builder::default()
        // Must be first: a second start only shows the running window.
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            if !args.iter().any(|a| a == "--background") {
                show(app);
            }
        }))
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .with_state_flags(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED)
                .build(),
        )
        .invoke_handler(tauri::generate_handler![page])
        .setup(|app| start(app.handle()))
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let app = window.app_handle();
                if system::close_to_tray() && app.state::<Shell>().tray.get().is_some() {
                    let _ = window.hide();
                } else {
                    quit(app);
                }
            }
        })
        .build(tauri::generate_context!());
    let application = match application {
        Ok(application) => application,
        Err(error) => {
            eprintln!("wd-exit: cannot start: {error}");
            std::process::exit(1);
        }
    };
    application.run(|app, event| match event {
        RunEvent::ExitRequested { api, .. } if !FINISHED.load(Ordering::SeqCst) => {
            api.prevent_exit();
            quit(app);
        }
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => show(app),
        _ => {}
    });
}
