use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::Manager;

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Light,
    Dark,
    System,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SharedService {
    pub id: String,
    pub name: String,
    pub check_command: String,
    pub start_command: String,
    pub stop_command: String,
    pub restart_command: String,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub theme: Theme,
    pub shared_services: Vec<SharedService>,
}

fn settings_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|dir| dir.join("settings.json"))
        .map_err(|e| e.to_string())
}

/// Friendly starting points, not load-bearing — the user can edit or delete
/// any of these freely from the shared-services bar.
fn seed_settings() -> Settings {
    Settings {
        theme: Theme::System,
        shared_services: vec![
            SharedService {
                id: "nginx".into(),
                name: "nginx".into(),
                check_command: "pgrep -x nginx".into(),
                start_command: "brew services start nginx".into(),
                stop_command: "brew services stop nginx".into(),
                restart_command: "brew services restart nginx".into(),
            },
            SharedService {
                id: "vpn".into(),
                name: "vpn".into(),
                check_command: "pgrep -x openvpn".into(),
                start_command: "".into(),
                stop_command: "".into(),
                restart_command: "".into(),
            },
            SharedService {
                id: "redis".into(),
                name: "redis".into(),
                check_command: "pgrep -x redis-server".into(),
                start_command: "brew services start redis".into(),
                stop_command: "brew services stop redis".into(),
                restart_command: "brew services restart redis".into(),
            },
        ],
    }
}

fn save_settings_to(path: &Path, settings: &Settings) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())
}

/// Returns saved settings, seeding (and persisting) friendly defaults on
/// first run if the file at `path` doesn't exist yet.
fn load_settings_from(path: &Path) -> Result<Settings, String> {
    if !path.exists() {
        let settings = seed_settings();
        save_settings_to(path, &settings)?;
        return Ok(settings);
    }
    let contents = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&contents).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn load_settings(app: tauri::AppHandle) -> Result<Settings, String> {
    load_settings_from(&settings_path(&app)?)
}

#[tauri::command]
pub fn save_settings(app: tauri::AppHandle, settings: Settings) -> Result<(), String> {
    save_settings_to(&settings_path(&app)?, &settings)
}

#[cfg(test)]
mod checkpoint3_manual_verify {
    use super::*;

    // Temporary, deleted once the SharedServiceBar exercises this path for
    // real (checkpoint 8).
    #[test]
    fn seeds_defaults_on_first_load_then_round_trips_edits() {
        let path = std::env::temp_dir()
            .join(format!("launchpod-test-settings-{}.json", std::process::id()));
        std::fs::remove_file(&path).ok();

        let seeded = load_settings_from(&path).expect("seed load failed");
        assert_eq!(seeded.shared_services.len(), 3);
        assert!(seeded.shared_services.iter().any(|s| s.id == "nginx"));
        assert!(path.exists(), "seeded settings should be persisted to disk");

        let mut edited = seeded;
        edited.theme = Theme::Dark;
        save_settings_to(&path, &edited).expect("save failed");

        let reloaded = load_settings_from(&path).expect("reload failed");
        assert_eq!(reloaded.theme, Theme::Dark);
        assert_eq!(reloaded.shared_services.len(), 3);

        std::fs::remove_file(&path).ok();
    }
}
