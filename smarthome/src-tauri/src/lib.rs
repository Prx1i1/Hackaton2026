mod model;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // Użyj katalogu danych aplikacji do przechowywania danych treningowych
            let data_dir = app
                .path()
                .app_data_dir()
                .expect("Nie można uzyskać katalogu danych aplikacji");
            std::fs::create_dir_all(&data_dir).ok();
            model::init_model(data_dir);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            model::record_action,
            model::predict_temperature,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}