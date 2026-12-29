//! Where things live on each system, and the few settings the system itself
//! keeps: startup at sign-in and closing to the tray.

use std::{env, path::PathBuf};

use wd_app_core::engine::Launch;

fn variable(name: &str) -> Option<PathBuf> {
    env::var_os(name)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}

fn home() -> Result<PathBuf, String> {
    variable("HOME").ok_or_else(|| "HOME is not set".to_owned())
}

/// The folder of the engine's configuration and the client's saved values.
pub fn data_directory() -> Result<PathBuf, String> {
    if cfg!(windows) {
        Ok(variable("APPDATA")
            .ok_or("APPDATA is not set")?
            .join("WdExit"))
    } else if cfg!(target_os = "macos") {
        Ok(home()?.join("Library/Application Support/WD"))
    } else {
        match variable("XDG_CONFIG_HOME") {
            Some(config) => Ok(config.join("wd")),
            None => Ok(home()?.join(".config/wd")),
        }
    }
}

/// Where the Flutter client kept its preferences.
pub fn flutter_preferences() -> Option<PathBuf> {
    if !cfg!(windows) {
        return None;
    }
    Some(variable("APPDATA")?.join(r"WD\WdExit\shared_preferences.json"))
}

pub fn web_data_directory() -> Option<PathBuf> {
    if !cfg!(windows) {
        return None;
    }
    Some(variable("LOCALAPPDATA")?.join(r"WdExit\web"))
}

fn engine_executable() -> Result<PathBuf, String> {
    if cfg!(debug_assertions)
        && let Some(path) = variable("WD_ENGINE_PATH")
    {
        return Ok(path);
    }
    let installed = if cfg!(target_os = "macos") {
        Some("/Library/PrivilegedHelperTools/com.wd.agent/wd-engine")
    } else if cfg!(target_os = "linux") {
        Some("/usr/lib/wd/wd-engine")
    } else {
        None
    };
    if !cfg!(debug_assertions)
        && let Some(path) = installed.map(PathBuf::from)
        && path.is_file()
    {
        return Ok(path);
    }
    let app = env::current_exe().map_err(|error| error.to_string())?;
    let folder = app.parent().ok_or("the app has no folder")?;
    Ok(if cfg!(windows) {
        folder.join("wd-engine.exe")
    } else if cfg!(target_os = "macos") && folder.join("../Resources/wd-engine").is_file() {
        folder.join("../Resources/wd-engine")
    } else {
        folder.join("wd-engine")
    })
}

fn endpoint() -> Result<String, String> {
    let unique = format!(
        "{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_micros())
    );
    if cfg!(windows) {
        return Ok(format!(r"\\.\pipe\wd.wd.engine.v1-ui-{unique}"));
    }
    if cfg!(target_os = "macos") {
        return Ok(home()?
            .join(format!(
                "Library/Caches/WD/engine-{}.sock",
                std::process::id()
            ))
            .display()
            .to_string());
    }
    let runtime = variable("XDG_RUNTIME_DIR")
        .ok_or("The user session has no XDG_RUNTIME_DIR.")?
        .join("wd/engine-v1.sock")
        .display()
        .to_string();
    // The engine adds ".events", and a socket path holds 107 bytes.
    if runtime.len() + ".events".len() >= 108 {
        return Err("The user runtime directory is too long for a Unix socket.".to_owned());
    }
    Ok(runtime)
}

/// What an installed Linux engine may inherit.
const LINUX_ENVIRONMENT: &[&str] = &[
    "APPIMAGE",
    "HOME",
    "USER",
    "LOGNAME",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "XDG_CACHE_HOME",
    "XDG_STATE_HOME",
    "XDG_RUNTIME_DIR",
    "XDG_CURRENT_DESKTOP",
    "XDG_SESSION_DESKTOP",
    "XDG_SESSION_TYPE",
    "DBUS_SESSION_BUS_ADDRESS",
    "DISPLAY",
    "WAYLAND_DISPLAY",
    "XAUTHORITY",
    "LANG",
];

pub fn engine_launch() -> Result<Launch, String> {
    #[cfg(target_os = "linux")]
    // SAFETY: geteuid has no preconditions.
    if unsafe { libc::geteuid() } == 0 {
        return Err("Run WD Exit as your own user, not as root.".to_owned());
    }
    let executable = engine_executable()?;
    let environment = (executable == std::path::Path::new("/usr/lib/wd/wd-engine")).then(|| {
        let mut values = vec![(
            "PATH".to_owned(),
            "/usr/sbin:/usr/bin:/sbin:/bin".to_owned(),
        )];
        values.extend(
            LINUX_ENVIRONMENT
                .iter()
                .filter_map(|key| Some(((*key).to_owned(), env::var(key).ok()?))),
        );
        values
    });
    Ok(Launch {
        executable,
        config: data_directory()?.join("config.json"),
        endpoint: endpoint()?,
        environment,
    })
}

pub fn device_name() -> String {
    let name = if cfg!(windows) {
        env::var("COMPUTERNAME").ok()
    } else {
        std::fs::read_to_string("/etc/hostname").ok().or_else(|| {
            let output = std::process::Command::new("hostname").output().ok()?;
            String::from_utf8(output.stdout).ok()
        })
    };
    name.map(|n| n.trim().to_owned())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "WD Exit".to_owned())
}

// ---- Startup at sign-in ------------------------------------------------------

#[cfg(windows)]
mod startup {
    use winreg::{RegKey, enums::HKEY_CURRENT_USER};

    // The names the Flutter client and the uninstaller use.
    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const VALUE: &str = "WdExit";
    const SETTINGS: &str = r"Software\WD\WdExit";

    fn command() -> Option<String> {
        let app = std::env::current_exe().ok()?;
        Some(format!("\"{}\" --background", app.display()))
    }

    pub fn enabled() -> bool {
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(RUN)
            .and_then(|key| key.get_value::<String, _>(VALUE))
            .is_ok_and(|value| Some(value) == command())
    }

    pub fn set(on: bool) -> bool {
        let Ok((key, _)) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN) else {
            return false;
        };
        if on {
            command().is_some_and(|command| key.set_value(VALUE, &command).is_ok())
        } else {
            match key.delete_value(VALUE) {
                Ok(()) => true,
                Err(error) => error.kind() == std::io::ErrorKind::NotFound,
            }
        }
    }

    pub fn close_to_tray() -> bool {
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(SETTINGS)
            .and_then(|key| key.get_value::<u32, _>("CloseToTray"))
            .map_or(true, |value| value != 0)
    }
}

/// A login item file: a desktop entry on Linux, a launch agent on macOS.
#[cfg(not(windows))]
mod startup {
    use std::path::PathBuf;

    fn file() -> Option<PathBuf> {
        if cfg!(target_os = "macos") {
            return Some(
                super::home()
                    .ok()?
                    .join("Library/LaunchAgents/com.wd.exit.plist"),
            );
        }
        let config = match super::variable("XDG_CONFIG_HOME") {
            Some(config) => config,
            None => super::home().ok()?.join(".config"),
        };
        Some(config.join("autostart/wd-exit.desktop"))
    }

    fn contents() -> Option<String> {
        // An AppImage runs from a temporary mount; start the image itself.
        let app = super::variable("APPIMAGE").or_else(|| std::env::current_exe().ok())?;
        let app = app.to_str()?;
        Some(if cfg!(target_os = "macos") {
            let app = app
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
                 <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \
                 \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
                 <plist version=\"1.0\"><dict>\n\
                 <key>Label</key><string>com.wd.exit</string>\n\
                 <key>ProgramArguments</key>\
                 <array><string>{app}</string><string>--background</string></array>\n\
                 <key>RunAtLoad</key><true/>\n\
                 </dict></plist>\n"
            )
        } else {
            let app: String = app
                .chars()
                .flat_map(|c| {
                    let escape = matches!(c, '"' | '`' | '$' | '\\').then_some('\\');
                    escape.into_iter().chain([c])
                })
                .collect();
            let app = app.replace('\\', "\\\\").replace('%', "%%");
            format!(
                "[Desktop Entry]\nType=Application\nName=WD Exit\n\
                 Exec=\"{app}\" --background\nTerminal=false\n"
            )
        })
    }

    pub fn enabled() -> bool {
        file()
            .and_then(|file| std::fs::read_to_string(file).ok())
            .is_some_and(|text| Some(text) == contents())
    }

    pub fn set(on: bool) -> bool {
        let Some(file) = file() else { return false };
        if !on {
            return match std::fs::remove_file(file) {
                Ok(()) => true,
                Err(error) => error.kind() == std::io::ErrorKind::NotFound,
            };
        }
        let (Some(folder), Some(contents)) = (file.parent(), contents()) else {
            return false;
        };
        std::fs::create_dir_all(folder).is_ok() && std::fs::write(&file, contents).is_ok()
    }

    pub fn close_to_tray() -> bool {
        true
    }
}

pub use startup::{close_to_tray, enabled as start_on_boot, set as set_start_on_boot};
