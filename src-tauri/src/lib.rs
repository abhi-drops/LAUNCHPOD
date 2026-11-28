mod launcher;
mod platform;
mod process_cleanup;
mod project_store;
mod quick_actions;
mod settings_store;
mod shared_services;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            launcher::open_in_terminal,
            launcher::open_in_vscode,
            platform::get_platform_info,
            project_store::list_projects,
            project_store::save_project,
            project_store::delete_project,
            settings_store::load_settings,
            settings_store::save_settings,
            shared_services::check_service_status,
            shared_services::run_service_action,
            process_cleanup::clear_node_processes,
            quick_actions::clear_terminal,
            quick_actions::clear_vscode,
            quick_actions::flush_redis_cache,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
