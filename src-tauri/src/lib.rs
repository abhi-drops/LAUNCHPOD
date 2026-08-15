mod launcher;
mod project_store;
mod settings_store;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            launcher::open_in_iterm,
            launcher::open_in_vscode,
            project_store::list_projects,
            project_store::save_project,
            project_store::delete_project,
            settings_store::load_settings,
            settings_store::save_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
