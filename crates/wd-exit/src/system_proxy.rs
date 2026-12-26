//! 系统代理开关。只改当前 Windows 用户的 Internet 设置，不需要管理员权限。
//!
//! 打开前先把原设置存到数据目录，断开、退出或下次启动时还原。

use std::path::{Path, PathBuf};

pub struct SystemProxy {
    backup: PathBuf,
    preference: PathBuf,
    enabled: bool,
    applied: Option<String>,
    failed: bool,
}

impl SystemProxy {
    /// `in_use` 表示本程序的端口已经有人监听（另一个实例在运行），
    /// 这时不能动它设置的系统代理。
    pub fn open(data_dir: &Path, in_use: bool) -> Self {
        let backup = data_dir.join("system-proxy.backup");
        let preference = data_dir.join("system-proxy.on");
        if !in_use {
            // 上次异常退出时系统代理可能还指向本程序。
            let _ = platform::restore(&backup);
        }
        Self {
            enabled: preference.exists(),
            backup,
            preference,
            applied: None,
            failed: false,
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn failed(&self) -> bool {
        self.failed
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        self.failed = false;
        // 记不住开关状态不影响本次使用。
        let _ = if enabled {
            std::fs::write(&self.preference, b"")
        } else {
            std::fs::remove_file(&self.preference)
        };
    }

    /// 开关打开并且已连接时指向 `address`，否则还原。每帧调用。
    pub fn sync(&mut self, connected: bool, address: &str) {
        let wanted = (self.enabled && connected).then_some(address);
        if self.failed || wanted == self.applied.as_deref() {
            return;
        }
        let result = match wanted {
            Some(address) => platform::apply(&self.backup, address),
            None => platform::restore(&self.backup),
        };
        match result {
            Ok(()) => self.applied = wanted.map(str::to_owned),
            Err(_) => self.failed = true,
        }
    }

    pub fn shutdown(&mut self) {
        if self.applied.take().is_some() {
            let _ = platform::restore(&self.backup);
        }
    }
}

#[cfg(windows)]
mod platform {
    use std::{io, path::Path};

    use windows_sys::Win32::Networking::WinInet::{
        INTERNET_OPTION_REFRESH, INTERNET_OPTION_SETTINGS_CHANGED, InternetSetOptionW,
    };
    use winreg::{
        RegKey,
        enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE},
    };

    const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Internet Settings";

    fn settings() -> io::Result<RegKey> {
        RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(KEY, KEY_READ | KEY_WRITE)
    }

    fn optional(key: &RegKey, name: &str) -> io::Result<Option<String>> {
        match key.get_value(name) {
            Ok(value) => Ok(Some(value)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn put(key: &RegKey, name: &str, value: &str) -> io::Result<()> {
        if value.is_empty() {
            match key.delete_value(name) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            }
        } else {
            key.set_value(name, &value)
        }
    }

    fn notify() {
        for option in [INTERNET_OPTION_SETTINGS_CHANGED, INTERNET_OPTION_REFRESH] {
            // SAFETY: 这两个选项不读缓冲区，空句柄和空指针、长度 0 是规定的用法。
            unsafe {
                InternetSetOptionW(std::ptr::null(), option, std::ptr::null(), 0);
            }
        }
    }

    /// 备份四行：原开关、原地址、原例外列表、本程序写入的地址。
    pub fn apply(backup: &Path, address: &str) -> io::Result<()> {
        let key = settings()?;
        let original = match std::fs::read_to_string(backup) {
            // 已有备份时保留最早的原设置。
            Ok(text) => text.lines().take(3).map(str::to_owned).collect::<Vec<_>>(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => vec![
                key.get_value::<u32, _>("ProxyEnable").unwrap_or(0).to_string(),
                optional(&key, "ProxyServer")?.unwrap_or_default(),
                optional(&key, "ProxyOverride")?.unwrap_or_default(),
            ],
            Err(error) => return Err(error),
        };
        std::fs::write(backup, format!("{}\n{address}\n", original.join("\n")))?;
        let mut bypass = String::from("localhost;127.*;10.*;192.168.*;");
        for block in 16..32 {
            bypass.push_str(&format!("172.{block}.*;"));
        }
        bypass.push_str("<local>");
        key.set_value("ProxyServer", &address)?;
        key.set_value("ProxyOverride", &bypass)?;
        key.set_value("ProxyEnable", &1_u32)?;
        notify();
        Ok(())
    }

    pub fn restore(backup: &Path) -> io::Result<()> {
        let text = match std::fs::read_to_string(backup) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };
        let lines: Vec<&str> = text.lines().collect();
        if let [enable, server, bypass, ours] = lines[..] {
            let key = settings()?;
            // 用户或别的软件已经改过代理时不覆盖。
            if optional(&key, "ProxyServer")?.as_deref() == Some(ours) {
                key.set_value("ProxyEnable", &enable.parse::<u32>().unwrap_or(0))?;
                put(&key, "ProxyServer", server)?;
                put(&key, "ProxyOverride", bypass)?;
                notify();
            }
        }
        std::fs::remove_file(backup)
    }
}

#[cfg(not(windows))]
mod platform {
    use std::{io, path::Path};

    pub fn apply(_backup: &Path, _address: &str) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }

    pub fn restore(_backup: &Path) -> io::Result<()> {
        Ok(())
    }
}
