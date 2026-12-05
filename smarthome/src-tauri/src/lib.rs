use tauri::Manager;

mod home;
mod model;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .manage(home::HomeState::default())
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .expect("Nie można uzyskać katalogu danych aplikacji");
            std::fs::create_dir_all(&data_dir)?;
            app.state::<home::HomeState>()
                .initialize_storage(data_dir.clone())
                .map_err(|error| std::io::Error::new(std::io::ErrorKind::Other, error))?;
            model::init_model(data_dir);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            home::get_home_snapshot,
            home::get_temperature_history,
            home::add_device,
            home::add_room,
            home::rename_room,
            home::delete_room,
            home::reorder_rooms,
            home::delete_device,
            home::move_device,
            home::set_ai_automation,
            home::set_room_ai_automation,
            home::set_room_ai_hold,
            home::enable_heating_ai_everywhere,
            home::enable_all_ai_everywhere,
            home::set_time_override,
            home::create_scene,
            home::activate_scene,
            home::delete_scene,
            home::set_energy_price,
            home::set_demo_scenario,
            home::set_device_settings,
            model::record_action,
            model::predict_desired_temperature,
            model::predict_thermostat_setpoint,
            model::record_light_action,
            model::predict_lighting,
            model::reset_room_dataset,
            model::reset_all_datasets,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
