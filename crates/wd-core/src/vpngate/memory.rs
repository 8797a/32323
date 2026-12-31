//! Node lists and configurations are held in process memory only. They are
//! keyed by the paths they used to have, so every store sharing a cache
//! directory sees the same data until the process exits.
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use zeroize::Zeroizing;

static FILES: Mutex<BTreeMap<PathBuf, Zeroizing<Vec<u8>>>> = Mutex::new(BTreeMap::new());

fn files() -> MutexGuard<'static, BTreeMap<PathBuf, Zeroizing<Vec<u8>>>> {
    FILES.lock().unwrap_or_else(|e| e.into_inner())
}

pub(super) fn read(path: &Path, max: usize) -> io::Result<Vec<u8>> {
    let files = files();
    let bytes = files.get(path).ok_or(io::ErrorKind::NotFound)?;
    if bytes.len() > max {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(bytes.to_vec())
}

pub(super) fn write(path: &Path, bytes: Vec<u8>) {
    files().insert(path.to_owned(), Zeroizing::new(bytes));
}

pub(super) fn remove(path: &Path) {
    files().remove(path);
}

pub(super) fn len(path: &Path) -> Option<u64> {
    files().get(path).map(|bytes| bytes.len() as u64)
}

/// The entries directly inside `directory`.
pub(super) fn list(directory: &Path) -> Vec<PathBuf> {
    files()
        .keys()
        .filter(|path| path.parent() == Some(directory))
        .cloned()
        .collect()
}

pub(super) fn clear(directory: &Path) {
    files().retain(|path, _| !path.starts_with(directory));
}
