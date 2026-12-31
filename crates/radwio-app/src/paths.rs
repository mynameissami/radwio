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

const SETTINGS_FILE_NAME: &str = "settings.json";

fn settings_file_path() -> PathBuf {
    if let Some(dir) = user_data_dir() {
        return dir.join(SETTINGS_FILE_NAME);
    }
    PathBuf::from("radwio_settings.json")
}

pub fn load_theme_mode() -> radwio_ui::theme::ThemeMode {
    load_theme_mode_from(&settings_file_path())
}

pub fn save_theme_mode(mode: radwio_ui::theme::ThemeMode) -> Result<(), String> {
    save_theme_mode_to(&settings_file_path(), mode)
}

pub fn load_theme_mode_from(path: &std::path::Path) -> radwio_ui::theme::ThemeMode {
    let Ok(raw) = fs::read_to_string(path) else {
        return radwio_ui::theme::ThemeMode::Dark;
    };
    let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return radwio_ui::theme::ThemeMode::Dark;
    };
    let mode_str = parsed
        .get("theme_mode")
        .and_then(|v| v.as_str())
        .unwrap_or("dark");
    radwio_ui::theme::ThemeMode::from_str_lossy(mode_str)
}

pub fn save_theme_mode_to(
    path: &std::path::Path,
    mode: radwio_ui::theme::ThemeMode,
) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create settings directory: {e}"))?;
        }
    }
    let payload = serde_json::json!({
        "theme_mode": mode.as_str(),
    });
    let json = serde_json::to_string_pretty(&payload)
        .map_err(|e| format!("Failed to serialize settings: {e}"))?;
    fs::write(path, json).map_err(|e| format!("Failed to write settings file: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use radwio_ui::theme::ThemeMode;

    #[test]
    fn persists_and_restores_theme_mode() {
        let dir = std::env::temp_dir().join(format!("radwio_paths_test_{}", uuid::Uuid::new_v4()));
        let file = dir.join("settings.json");

        assert_eq!(load_theme_mode_from(&file), ThemeMode::Dark);
        save_theme_mode_to(&file, ThemeMode::Light).expect("save Light mode");
        assert_eq!(load_theme_mode_from(&file), ThemeMode::Light);

        save_theme_mode_to(&file, ThemeMode::System).expect("save System mode");
        assert_eq!(load_theme_mode_from(&file), ThemeMode::System);

        save_theme_mode_to(&file, ThemeMode::Dark).expect("save Dark mode");
        assert_eq!(load_theme_mode_from(&file), ThemeMode::Dark);

        let _ = fs::remove_dir_all(&dir);
    }
}
