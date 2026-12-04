mod home;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(home::HomeState::default())
        .invoke_handler(tauri::generate_handler![
            home::get_home_snapshot,
            home::add_device
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
