//! Platform-aware locations for radwio's local data.

use std::env;
use std::fs;
use std::path::PathBuf;

/// Override the SQLite location, e.g. `RADWIO_DB=D:\data\radwio.db`.
pub const DB_ENV_VAR: &str = "RADWIO_DB";

const DB_FILE_NAME: &str = "radwio.db";
const APP_DIR: &str = "radwio";

/// Resolve a writable SQLite path.
///
/// Resolution order:
/// 1. `RADWIO_DB` environment variable.
/// 2. An existing `./radwio.db`, so older installations keep their data.
/// 3. The per-user data directory (`%LOCALAPPDATA%`, XDG, or `~/Library/Application Support`).
/// 4. `./radwio.db` as a last resort.
pub fn default_db_path() -> String {
    if let Some(value) = env::var_os(DB_ENV_VAR) {
        if !value.is_empty() {
            return value.to_string_lossy().into_owned();
        }
    }

    let local = PathBuf::from(DB_FILE_NAME);
    if local.is_file() {
        return local.to_string_lossy().into_owned();
    }

    if let Some(dir) = user_data_dir() {
        if fs::create_dir_all(&dir).is_ok() {
            return dir.join(DB_FILE_NAME).to_string_lossy().into_owned();
        }
    }

    DB_FILE_NAME.to_string()
}

fn user_data_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        if let Some(root) = non_empty_env("LOCALAPPDATA") {
            return Some(PathBuf::from(root).join(APP_DIR));
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Some(home) = non_empty_env("HOME") {
            return Some(
                PathBuf::from(home)
                    .join("Library/Application Support")
                    .join(APP_DIR),
            );
        }
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        if let Some(root) = non_empty_env("XDG_DATA_HOME") {
            return Some(PathBuf::from(root).join(APP_DIR));
        }
        if let Some(home) = non_empty_env("HOME") {
            return Some(PathBuf::from(home).join(".local/share").join(APP_DIR));
        }
    }

    None
}

fn non_empty_env(key: &str) -> Option<String> {
    env::var(key).ok().filter(|value| !value.is_empty())
}
