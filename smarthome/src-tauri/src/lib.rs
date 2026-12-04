use tauri::Manager;

mod home;
mod model;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(home::HomeState::default())
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .expect("Nie można uzyskać katalogu danych aplikacji");
            std::fs::create_dir_all(&data_dir).ok();
            model::init_model(data_dir);
            Ok(())
        })
        .manage(home::HomeState::default())
        .invoke_handler(tauri::generate_handler![
            home::get_home_snapshot,
            home::add_device,
            home::set_ai_automation,
            home::set_device_settings,
            model::record_action,
            model::predict_temperature,
            model::reset_room_dataset,
            model::reset_all_datasets,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
