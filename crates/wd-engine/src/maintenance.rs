use std::{
    fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

use crate::logging::{self, log_directory};

use thiserror::Error;
use tokio::sync::Mutex;
use wd_core::update::{UpdateChecker, UpdateError, UpdateInfo};

pub struct Maintenance {
    update_checker: UpdateChecker,
    legacy_update_state_path: PathBuf,
    log_directory: PathBuf,
    flag_cache_directory: PathBuf,
    config_backup_path: PathBuf,
    update_lock: Mutex<()>,
}

impl Maintenance {
    pub fn new(config_path: &Path) -> Self {
        let parent = config_path.parent().unwrap_or_else(|| Path::new("."));
        let legacy_update_state_path = parent.join("update-state-v1.json");
        let flag_cache_directory = parent.join("cache").join("flag-icons-7.5.0");
        #[cfg(target_os = "linux")]
        let flag_cache_directory = wd_platform::linux_paths::LinuxPaths::for_config(config_path)
            .map(|paths| paths.cache.join("flag-icons-7.5.0"))
            .unwrap_or(flag_cache_directory);
        let _ = remove_file_if_present(&legacy_update_state_path);
        Self {
            update_checker: UpdateChecker::new()
                .expect("the static GitHub update client configuration must be valid"),
            legacy_update_state_path,
            log_directory: log_directory(config_path),
            flag_cache_directory,
            config_backup_path: config_path.with_extension("json.bak"),
            update_lock: Mutex::new(()),
        }
    }

    pub async fn check_update(
        &self,
        manual: bool,
        enabled: bool,
    ) -> Result<UpdateInfo, MaintenanceError> {
        if !manual && !enabled {
            return Ok(UpdateInfo::current());
        }
        let _guard = self.update_lock.lock().await;
        // Older releases cached automatic checks for 24 hours. A launch now
        // always performs a fresh request; remove the obsolete cache without
        // allowing cleanup failure to block discovery.
        let _ = remove_file_if_present(&self.legacy_update_state_path);
        Ok(self.update_checker.check(env!("CARGO_PKG_VERSION")).await?)
    }

    pub async fn clear_local_state(&self) -> Result<(), MaintenanceError> {
        let update_state_path = self.legacy_update_state_path.clone();
        let log_directory = self.log_directory.clone();
        let flag_cache_directory = self.flag_cache_directory.clone();
        let config_backup_path = self.config_backup_path.clone();
        tokio::task::spawn_blocking(move || {
            remove_file_if_present(&update_state_path)?;
            remove_file_if_present(&config_backup_path)?;
            if let Some(parent) = flag_cache_directory.parent()
                && wd_core::storage::cache_directory_exists(parent)?
            {
                wd_core::storage::clear_cache_files(&flag_cache_directory, |name| {
                    name.strip_suffix(".svg").is_some_and(|code| {
                        code.len() == 2 && code.bytes().all(|b| b.is_ascii_lowercase())
                    })
                })?;
            }
            wd_core::storage::cache_directory_exists(&log_directory)?;
            logging::clear_logs(&log_directory, Duration::from_secs(5))
        })
        .await
        .map_err(|error| MaintenanceError::Worker(error.to_string()))??;
        Ok(())
    }
}

fn remove_file_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

#[derive(Debug, Error)]
pub enum MaintenanceError {
    #[error("update check failed: {0}")]
    Update(#[from] UpdateError),
    #[error("maintenance I/O failed: {0}")]
    Io(#[from] io::Error),
    #[error("maintenance worker failed: {0}")]
    Worker(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn clear_local_state_removes_caches_backups_and_rotated_logs() {
        let directory = tempfile::tempdir().unwrap();
        let config_path = directory.path().join("config.json");
        let maintenance = Maintenance::new(&config_path);
        fs::write(directory.path().join("update-state-v1.json"), b"cached").unwrap();
        fs::write(config_path.with_extension("json.bak"), b"backup").unwrap();
        let flag_cache = directory.path().join("cache").join("flag-icons-7.5.0");
        fs::create_dir_all(&flag_cache).unwrap();
        fs::write(flag_cache.join("us.svg"), b"<svg/>").unwrap();
        let logs = directory.path().join("logs");
        fs::create_dir_all(&logs).unwrap();
        fs::write(logs.join("engine.jsonl"), b"active").unwrap();
        fs::write(logs.join("engine-1-0.jsonl"), b"rotated").unwrap();
        fs::write(logs.join("windows-recovery-cache-v1.json"), b"historical").unwrap();

        maintenance.clear_local_state().await.unwrap();

        assert!(!directory.path().join("update-state-v1.json").exists());
        assert!(!config_path.with_extension("json.bak").exists());
        assert!(!flag_cache.exists());
        assert_eq!(fs::read(logs.join("engine.jsonl")).unwrap(), b"");
        assert!(!logs.join("engine-1-0.jsonl").exists());
        assert!(!logs.join("windows-recovery-cache-v1.json").exists());
    }
}
