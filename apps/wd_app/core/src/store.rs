//! The client's few saved values, in one JSON file that is replaced
//! atomically.

use std::{
    io::Write as _,
    path::{Path, PathBuf},
    sync::Mutex,
};

use serde_json::{Map, Value};

pub struct Store {
    path: PathBuf,
    values: Mutex<Map<String, Value>>,
}

impl Store {
    /// Reads `path`. On the first start the Flutter client's preferences are
    /// taken over from `flutter`, so the sign-in, the device id (the website
    /// binds one device per platform) and unreported traffic survive.
    pub fn load(path: PathBuf, flutter: Option<&Path>) -> Self {
        let read = |path: &Path| -> Option<Map<String, Value>> {
            let text = std::fs::read_to_string(path).ok()?;
            serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()
        };
        let existing = path.exists();
        let mut values = read(&path).unwrap_or_default();
        if !existing && let Some(old) = flutter.and_then(read) {
            for (key, value) in old {
                if let Some(key) = key.strip_prefix("flutter.") {
                    values.insert(key.to_owned(), value);
                }
            }
        }
        let store = Self {
            path,
            values: Mutex::new(values),
        };
        if !existing {
            store.write(&store.lock());
        }
        store
    }

    /// The folder of the saved values; the vault keeps its key next to them.
    pub fn dir(&self) -> &Path {
        self.path.parent().unwrap_or(Path::new("."))
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Map<String, Value>> {
        self.values
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn get(&self, key: &str) -> Option<Value> {
        self.lock().get(key).cloned()
    }

    pub fn string(&self, key: &str) -> Option<String> {
        self.get(key)?.as_str().map(str::to_owned)
    }

    pub fn bool(&self, key: &str) -> bool {
        self.get(key).and_then(|v| v.as_bool()).unwrap_or(false)
    }

    pub fn set(&self, key: &str, value: impl Into<Value>) {
        let mut values = self.lock();
        let value = value.into();
        if values.get(key) != Some(&value) {
            values.insert(key.to_owned(), value);
            self.write(&values);
        }
    }

    pub fn remove(&self, key: &str) {
        let mut values = self.lock();
        if values.remove(key).is_some() {
            self.write(&values);
        }
    }

    // A failed write keeps the value for this run; the next change retries.
    fn write(&self, values: &Map<String, Value>) {
        let result = (|| -> std::io::Result<()> {
            if let Some(parent) = self.path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let temporary = self.path.with_extension("tmp");
            let mut options = std::fs::OpenOptions::new();
            options.write(true).create(true).truncate(true);
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
            let mut file = options.open(&temporary)?;
            file.write_all(serde_json::to_string(values)?.as_bytes())?;
            file.sync_all()?;
            drop(file);
            std::fs::rename(&temporary, &self.path)
        })();
        if let Err(error) = result {
            eprintln!("wd-exit: cannot save settings: {error}");
        }
    }
}
