use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::Manager;

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct IconRef {
    pub set: String,
    pub name: String,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "lowercase")]
pub enum OpenWith {
    Terminal,
    Vscode,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ServiceRow {
    pub id: String,
    pub name: String,
    pub path: String,
    pub command: String,
    pub open_with: OpenWith,
    pub enabled: bool,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub name: String,
    pub color: String,
    pub icon: IconRef,
    pub services: Vec<ServiceRow>,
    pub created_at: String,
    pub updated_at: String,
}

fn projects_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|dir| dir.join("projects"))
        .map_err(|e| e.to_string())
}

/// Reads every `*.json` file in `dir`. A file that fails to parse is
/// skipped (logged to stderr) rather than failing the whole call, so one
/// corrupt project doesn't brick the dashboard.
fn list_projects_in(dir: &Path) -> Result<Vec<Project>, String> {
    if !dir.exists() {
        return Ok(Vec::new());
    }

    let entries = std::fs::read_dir(dir).map_err(|e| e.to_string())?;
    let mut projects = Vec::new();

    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                eprintln!("failed to read projects dir entry: {e}");
                continue;
            }
        };
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        match std::fs::read_to_string(&path).and_then(|contents| {
            serde_json::from_str::<Project>(&contents).map_err(std::io::Error::other)
        }) {
            Ok(project) => projects.push(project),
            Err(e) => eprintln!("failed to parse project {path:?}: {e}"),
        }
    }

    Ok(projects)
}

fn save_project_in(dir: &Path, project: &Project) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("{}.json", project.id));
    let json = serde_json::to_string_pretty(project).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())
}

fn delete_project_in(dir: &Path, id: &str) -> Result<(), String> {
    let path = dir.join(format!("{id}.json"));
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub fn list_projects(app: tauri::AppHandle) -> Result<Vec<Project>, String> {
    list_projects_in(&projects_dir(&app)?)
}

#[tauri::command]
pub fn save_project(app: tauri::AppHandle, project: Project) -> Result<(), String> {
    save_project_in(&projects_dir(&app)?, &project)
}

#[tauri::command]
pub fn delete_project(app: tauri::AppHandle, id: String) -> Result<(), String> {
    delete_project_in(&projects_dir(&app)?, &id)
}

#[cfg(test)]
mod checkpoint3_manual_verify {
    use super::*;

    // Temporary, exercises the disk round-trip logic directly (no AppHandle
    // needed, since list/save/delete _in take a plain dir). Deleted once
    // ProjectEditorModal exercises this path for real (checkpoint 5).
    #[test]
    fn round_trips_a_project() {
        let dir = std::env::temp_dir().join(format!("launchpod-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();

        let project = Project {
            id: "test-project-1".into(),
            name: "Test Project".into(),
            color: "#3FA34D".into(),
            icon: IconRef {
                set: "lucide".into(),
                name: "Rocket".into(),
            },
            services: vec![ServiceRow {
                id: "row-1".into(),
                name: "api".into(),
                path: "/tmp/api".into(),
                command: "npm run dev".into(),
                open_with: OpenWith::Terminal,
                enabled: true,
            }],
            created_at: "2026-08-16T00:00:00Z".into(),
            updated_at: "2026-08-16T00:00:00Z".into(),
        };

        save_project_in(&dir, &project).expect("save failed");
        assert!(dir.join("test-project-1.json").exists());

        let listed = list_projects_in(&dir).expect("list failed");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].name, "Test Project");
        assert_eq!(listed[0].services[0].command, "npm run dev");

        delete_project_in(&dir, "test-project-1").expect("delete failed");
        assert!(!dir.join("test-project-1.json").exists());

        std::fs::remove_dir_all(&dir).ok();
    }

    // Guards the frontend/backend wire contract: this is exactly the JSON
    // shape src/components/ProjectEditorModal.tsx's emptyProject()/emptyRow()
    // produce (camelCase fields, openWith as a lowercase string), sent as-is
    // through Tauri's invoke("save_project", { project }) IPC bridge. If
    // types.ts and this file's structs ever drift, this test catches it
    // without needing a live click-through of the GUI.
    #[test]
    fn deserializes_the_exact_json_shape_the_frontend_sends() {
        let raw = r##"{
            "id": "b7e2c1a0-1111-4a2b-9c3d-000000000001",
            "name": "My Project",
            "color": "#3FA34D",
            "icon": { "set": "lucide", "name": "Rocket" },
            "services": [
                {
                    "id": "b7e2c1a0-1111-4a2b-9c3d-000000000002",
                    "name": "api",
                    "path": "/Users/abhinand/repos/api",
                    "command": "npm run dev",
                    "openWith": "terminal",
                    "enabled": true
                },
                {
                    "id": "b7e2c1a0-1111-4a2b-9c3d-000000000003",
                    "name": "web",
                    "path": "/Users/abhinand/repos/web",
                    "command": "",
                    "openWith": "vscode",
                    "enabled": false
                }
            ],
            "createdAt": "2026-08-16T02:00:00.000Z",
            "updatedAt": "2026-08-16T02:00:00.000Z"
        }"##;

        let project: Project = serde_json::from_str(raw).expect("frontend JSON shape rejected");
        assert_eq!(project.services.len(), 2);
        assert!(matches!(project.services[0].open_with, OpenWith::Terminal));
        assert!(matches!(project.services[1].open_with, OpenWith::Vscode));

        // And the reverse direction: what Rust returns from list_projects
        // must re-serialize back to the same camelCase shape the frontend
        // expects to parse.
        let serialized = serde_json::to_string(&project).unwrap();
        assert!(serialized.contains("\"openWith\":\"terminal\""));
        assert!(serialized.contains("\"createdAt\""));
    }
}
