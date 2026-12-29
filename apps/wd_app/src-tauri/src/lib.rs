//! WD Exit: `apps/wd_web` in a Tauri window around `wd-app-core`. Desktop and
//! Android share the page and the controller; each has its own shell.

#[cfg(target_os = "android")]
mod android;
#[cfg(not(target_os = "android"))]
mod desktop;
#[cfg(not(target_os = "android"))]
mod system;
#[cfg(not(target_os = "android"))]
mod tray;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "android")]
    android::run();
    #[cfg(not(target_os = "android"))]
    desktop::run();
}
