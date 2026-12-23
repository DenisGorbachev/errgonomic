use std::env::{temp_dir, var_os};
use std::path::PathBuf;

/// Returns `ERRGONOMIC_DIR`, or the system temporary directory when unset.
///
/// Returns `None` when `ERRGONOMIC_DIR` is empty.
pub fn errgonomic_temp_dir() -> Option<PathBuf> {
    match var_os("ERRGONOMIC_DIR") {
        None => Some(temp_dir()),
        Some(dir) if dir.is_empty() => None,
        Some(dir) => Some(PathBuf::from(dir)),
    }
}
