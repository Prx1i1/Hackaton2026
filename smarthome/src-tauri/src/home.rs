use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::State;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Room {
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
    pub device_ids: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub device_type: String,
    pub room_id: String,
    pub status: String,
    pub settings: DeviceSettings,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brightness: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_humidity: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_humidity: Option<u8>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceSettingsUpdate {
    pub power: Option<bool>,
    pub brightness: Option<u8>,
    pub target_temperature: Option<f32>,
    pub target_humidity: Option<u8>,
    pub position: Option<u8>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewDevice {
    pub name: String,
    #[serde(rename = "type")]
    pub device_type: String,
    pub room_id: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HomeSnapshot {
    pub rooms: Vec<Room>,
    pub devices: Vec<Device>,
    pub automation_enabled: bool,
}

struct HomeData {
    rooms: Vec<Room>,
    devices: Vec<Device>,
    next_device_id: u64,
    automation_enabled: bool,
}

struct TrainingExample {
    room_id: String,
    temperature: f64,
    humidity: f64,
    target_temperature: f64,
}

pub struct HomeState {
    data: Mutex<HomeData>,
}

impl Default for HomeState {
    fn default() -> Self {
        Self {
            data: Mutex::new(seed_home()),
        }
    }
}

impl HomeData {
    fn add_device(&mut self, input: NewDevice) -> Result<Device, String> {
        let name = input.name.trim();
        let device_type = input.device_type.trim();
        if name.is_empty() || name.len() > 80 {
            return Err("Device name must be between 1 and 80 characters.".into());
        }
        if device_type.is_empty() {
            return Err("Device type cannot be empty.".into());
        }

        let Some(room_index) = self.rooms.iter().position(|room| room.id == input.room_id) else {
            return Err("The selected room does not exist.".into());
        };

        let settings = default_settings(device_type);
        let device = Device {
            id: format!("device-{}", self.next_device_id),
            name: name.to_string(),
            device_type: device_type.to_string(),
            room_id: input.room_id,
            status: device_status(&settings),
            settings,
        };
        self.next_device_id += 1;
        self.rooms[room_index].device_ids.push(device.id.clone());
        self.devices.push(device.clone());

        Ok(device)
    }

    fn prepare_device_update(
        &self,
        device_id: &str,
        updates: DeviceSettingsUpdate,
    ) -> Result<(usize, Device, Option<TrainingExample>), String> {
        let (index, current) = self
            .devices
            .iter()
            .enumerate()
            .find(|(_, device)| device.id == device_id)
            .ok_or_else(|| "The selected device does not exist.".to_string())?;
        let mut updated = current.clone();
        let mut training_example = None;

        if updates.power.is_some() && current.settings.power.is_none() {
            return Err("Power control is not available for this device.".into());
        }
        if let Some(power) = updates.power {
            updated.settings.power = Some(power);
        }

        if updates.brightness.is_some() && current.settings.brightness.is_none() {
            return Err("Light level control is not available for this device.".into());
        }
        if let Some(brightness) = updates.brightness {
            if brightness > 100 {
                return Err("Light level must be between 0% and 100%.".into());
            }
            updated.settings.brightness = Some(brightness);
        }

        if updates.target_temperature.is_some() && current.settings.target_temperature.is_none() {
            return Err("Temperature control is not available for this device.".into());
        }
        if let Some(target_temperature) = updates.target_temperature {
            if !(16.0..=30.0).contains(&target_temperature) {
                return Err("Temperature must be between 16°C and 30°C.".into());
            }
            if current.settings.target_temperature != Some(target_temperature) {
                let temperature = current
                    .settings
                    .current_temperature
                    .ok_or_else(|| "Current temperature reading is unavailable.".to_string())?;
                let humidity = current
                    .settings
                    .current_humidity
                    .ok_or_else(|| "Current humidity reading is unavailable.".to_string())?;
                training_example = Some(TrainingExample {
                    room_id: current.room_id.clone(),
                    temperature: f64::from(temperature),
                    humidity: f64::from(humidity),
                    target_temperature: f64::from(target_temperature),
                });
            }
            updated.settings.target_temperature = Some(target_temperature);
        }

        if updates.target_humidity.is_some() && current.settings.target_humidity.is_none() {
            return Err("Humidity control is not available for this device.".into());
        }
        if let Some(target_humidity) = updates.target_humidity {
            if !(30..=70).contains(&target_humidity) {
                return Err("Target humidity must be between 30% and 70%.".into());
            }
            updated.settings.target_humidity = Some(target_humidity);
        }

        if updates.position.is_some() && current.settings.position.is_none() {
            return Err("Position control is not available for this device.".into());
        }
        if let Some(position) = updates.position {
            if position > 100 {
                return Err("Position must be between 0% and 100%.".into());
            }
            updated.settings.position = Some(position);
        }

        updated.status = device_status(&updated.settings);
        Ok((index, updated, training_example))
    }
}

fn default_settings(device_type: &str) -> DeviceSettings {
    match device_type.to_lowercase().as_str() {
        "light" | "lamp" => DeviceSettings {
            power: Some(false),
            brightness: Some(70),
            ..Default::default()
        },
        "thermostat" | "climate" => DeviceSettings {
            power: Some(true),
            target_temperature: Some(21.0),
            current_temperature: Some(20.0),
            current_humidity: Some(45),
            ..Default::default()
        },
        "humidifier" | "dehumidifier" => DeviceSettings {
            power: Some(false),
            target_humidity: Some(45),
            ..Default::default()
        },
        "blind" | "blinds" | "curtain" => DeviceSettings {
            power: Some(true),
            position: Some(35),
            ..Default::default()
        },
        _ => DeviceSettings {
            power: Some(false),
            ..Default::default()
        },
    }
}

fn device_status(settings: &DeviceSettings) -> String {
    if let Some(power) = settings.power {
        return if power { "on" } else { "off" }.into();
    }
    if let Some(temperature) = settings.target_temperature {
        return format!("{temperature:.1}°C");
    }
    if let Some(humidity) = settings.target_humidity {
        return format!("{humidity}%");
    }
    if let Some(position) = settings.position {
        return format!("{position}%");
    }
    "unavailable".into()
}

fn seed_home() -> HomeData {
    let rooms = vec![
        Room {
            id: "living-room".into(),
            name: "Living Room".into(),
            icon: Some("🛋️".into()),
            device_ids: vec!["device-1".into(), "device-2".into()],
        },
        Room {
            id: "kitchen".into(),
            name: "Kitchen".into(),
            icon: Some("🍳".into()),
            device_ids: vec!["device-3".into(), "device-4".into()],
        },
        Room {
            id: "bedroom".into(),
            name: "Bedroom".into(),
            icon: Some("🛏️".into()),
            device_ids: vec![
                "device-5".into(),
                "device-6".into(),
                "device-8".into(),
                "device-9".into(),
            ],
        },
        Room {
            id: "office".into(),
            name: "Home Office".into(),
            icon: Some("💻".into()),
            device_ids: vec!["device-7".into()],
        },
    ];

    let devices = vec![
        Device {
            id: "device-1".into(),
            name: "Sofa Lamp".into(),
            device_type: "light".into(),
            room_id: "living-room".into(),
            status: "on".into(),
            settings: DeviceSettings {
                power: Some(true),
                brightness: Some(72),
                ..Default::default()
            },
        },
        Device {
            id: "device-2".into(),
            name: "Living Room Thermostat".into(),
            device_type: "thermostat".into(),
            room_id: "living-room".into(),
            status: "on".into(),
            settings: DeviceSettings {
                power: Some(true),
                target_temperature: Some(21.0),
                current_temperature: Some(20.5),
                current_humidity: Some(48),
                ..Default::default()
            },
        },
        Device {
            id: "device-3".into(),
            name: "Island Pendant".into(),
            device_type: "light".into(),
            room_id: "kitchen".into(),
            status: "off".into(),
            settings: DeviceSettings {
                power: Some(false),
                brightness: Some(55),
                ..Default::default()
            },
        },
        Device {
            id: "device-4".into(),
            name: "Coffee Maker Plug".into(),
            device_type: "switch".into(),
            room_id: "kitchen".into(),
            status: "on".into(),
            settings: DeviceSettings {
                power: Some(true),
                ..Default::default()
            },
        },
        Device {
            id: "device-5".into(),
            name: "Bedside Lamp".into(),
            device_type: "light".into(),
            room_id: "bedroom".into(),
            status: "off".into(),
            settings: DeviceSettings {
                power: Some(false),
                brightness: Some(30),
                ..Default::default()
            },
        },
        Device {
            id: "device-6".into(),
            name: "Bedroom Climate".into(),
            device_type: "thermostat".into(),
            room_id: "bedroom".into(),
            status: "on".into(),
            settings: DeviceSettings {
                power: Some(true),
                target_temperature: Some(19.0),
                current_temperature: Some(18.5),
                current_humidity: Some(61),
                ..Default::default()
            },
        },
        Device {
            id: "device-7".into(),
            name: "Desk Speaker".into(),
            device_type: "speaker".into(),
            room_id: "office".into(),
            status: "on".into(),
            settings: DeviceSettings {
                power: Some(true),
                ..Default::default()
            },
        },
        Device {
            id: "device-8".into(),
            name: "Bedroom Blinds".into(),
            device_type: "blinds".into(),
            room_id: "bedroom".into(),
            status: "on".into(),
            settings: DeviceSettings {
                power: Some(true),
                position: Some(35),
                ..Default::default()
            },
        },
        Device {
            id: "device-9".into(),
            name: "Bedroom Humidifier".into(),
            device_type: "humidifier".into(),
            room_id: "bedroom".into(),
            status: "off".into(),
            settings: DeviceSettings {
                power: Some(false),
                target_humidity: Some(45),
                ..Default::default()
            },
        },
    ];

    HomeData {
        rooms,
        devices,
        next_device_id: 10,
        automation_enabled: false,
    }
}

#[tauri::command]
pub fn get_home_snapshot(state: State<'_, HomeState>) -> Result<HomeSnapshot, String> {
    let data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;

    Ok(HomeSnapshot {
        rooms: data.rooms.clone(),
        devices: data.devices.clone(),
        automation_enabled: data.automation_enabled,
    })
}

#[tauri::command]
pub fn add_device(input: NewDevice, state: State<'_, HomeState>) -> Result<Device, String> {
    state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?
        .add_device(input)
}

#[tauri::command]
pub fn set_device_settings(
    device_id: String,
    updates: DeviceSettingsUpdate,
    state: State<'_, HomeState>,
) -> Result<Device, String> {
    let mut data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;
    let (index, updated, training_example) = data.prepare_device_update(&device_id, updates)?;

    if let Some(example) = training_example {
        crate::model::record_action(
            example.room_id,
            example.temperature,
            example.humidity,
            example.target_temperature,
        )?;
    }

    data.devices[index] = updated.clone();
    Ok(updated)
}

#[tauri::command]
pub fn set_ai_automation(
    enabled: bool,
    state: State<'_, HomeState>,
) -> Result<HomeSnapshot, String> {
    let mut data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;

    if enabled {
        let mut predictions = Vec::new();
        for device in &data.devices {
            if device.settings.target_temperature.is_none() {
                continue;
            }
            let temperature = device
                .settings
                .current_temperature
                .ok_or_else(|| "Current temperature reading is unavailable.".to_string())?;
            let humidity = device
                .settings
                .current_humidity
                .ok_or_else(|| "Current humidity reading is unavailable.".to_string())?;
            let prediction = crate::model::predict_temperature(
                device.room_id.clone(),
                f64::from(temperature),
                f64::from(humidity),
            )?;
            println!(
                "Predicted temperature for device {}: {:.1}°C",
                device.id, prediction
            );
            if !prediction.is_finite() {
                return Err("The AI returned an invalid temperature prediction.".into());
            }
            let safe_prediction = (prediction.clamp(16.0, 30.0) * 2.0).round() / 2.0;
            predictions.push((device.id.clone(), safe_prediction as f32));
        }

        for (device_id, prediction) in predictions {
            if let Some(device) = data.devices.iter_mut().find(|item| item.id == device_id) {
                device.settings.target_temperature = Some(prediction);
                device.status = device_status(&device.settings);
            }
        }
    }

    data.automation_enabled = enabled;
    Ok(HomeSnapshot {
        rooms: data.rooms.clone(),
        devices: data.devices.clone(),
        automation_enabled: data.automation_enabled,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_rooms_reference_devices_in_their_room() {
        let home = seed_home();

        assert_eq!(home.rooms.len(), 4);
        assert_eq!(home.devices.len(), 9);
        for room in &home.rooms {
            for device_id in &room.device_ids {
                let device = home.devices.iter().find(|device| &device.id == device_id);
                assert!(device.is_some());
                assert_eq!(device.unwrap().room_id, room.id);
            }
        }
    }

    #[test]
    fn adding_device_updates_snapshot_and_room_membership() {
        let mut home = seed_home();
        let device = home
            .add_device(NewDevice {
                name: "Hall Light".into(),
                device_type: "light".into(),
                room_id: "living-room".into(),
            })
            .unwrap();
        assert_eq!(device.id, "device-10");
        assert_eq!(device.status, "off");
        assert!(home.rooms[0].device_ids.contains(&device.id));
        assert!(home.devices.iter().any(|item| item.id == device.id));
    }

    #[test]
    fn adding_device_rejects_unknown_room() {
        let mut home = seed_home();
        let result = home.add_device(NewDevice {
            name: "Unknown Room Light".into(),
            device_type: "light".into(),
            room_id: "missing-room".into(),
        });

        assert!(result.is_err());
        assert_eq!(home.devices.len(), 9);
    }

    #[test]
    fn device_serializes_with_frontend_field_names() {
        let device = &seed_home().devices[0];
        let serialized = serde_json::to_value(device).unwrap();

        assert_eq!(serialized["type"], "light");
        assert_eq!(serialized["roomId"], "living-room");
        assert!(serialized.get("deviceType").is_none());
    }

    #[test]
    fn manual_temperature_updates_return_a_learning_example() {
        let home = seed_home();
        let (_, updated, training_example) = home
            .prepare_device_update(
                "device-2",
                DeviceSettingsUpdate {
                    target_temperature: Some(22.0),
                    ..Default::default()
                },
            )
            .unwrap();

        assert_eq!(updated.settings.target_temperature, Some(22.0));
        let example = training_example.unwrap();
        assert_eq!(example.room_id, "living-room");
        assert_eq!(example.temperature, 20.5);
        assert_eq!(example.humidity, 48.0);
        assert_eq!(example.target_temperature, 22.0);
        assert!(!home.automation_enabled);
    }

    #[test]
    fn power_humidity_and_blind_position_updates_are_applied() {
        let home = seed_home();
        let (_, lamp, _) = home
            .prepare_device_update(
                "device-1",
                DeviceSettingsUpdate {
                    power: Some(false),
                    brightness: Some(84),
                    ..Default::default()
                },
            )
            .unwrap();
        let (_, humidifier, _) = home
            .prepare_device_update(
                "device-9",
                DeviceSettingsUpdate {
                    power: Some(true),
                    target_humidity: Some(52),
                    ..Default::default()
                },
            )
            .unwrap();
        let (_, blinds, _) = home
            .prepare_device_update(
                "device-8",
                DeviceSettingsUpdate {
                    position: Some(80),
                    ..Default::default()
                },
            )
            .unwrap();

        assert_eq!(lamp.status, "off");
        assert_eq!(lamp.settings.brightness, Some(84));
        assert_eq!(humidifier.status, "on");
        assert_eq!(humidifier.settings.target_humidity, Some(52));
        assert_eq!(blinds.settings.position, Some(80));
    }

    #[test]
    fn device_settings_reject_values_outside_supported_ranges() {
        let home = seed_home();
        let result = home.prepare_device_update(
            "device-1",
            DeviceSettingsUpdate {
                brightness: Some(101),
                ..Default::default()
            },
        );

        assert!(result.is_err());
    }
}
