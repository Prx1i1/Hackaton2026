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
}

#[derive(Default)]
struct HomeData {
    rooms: Vec<Room>,
    devices: Vec<Device>,
    next_device_id: u64,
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

        let device = Device {
            id: format!("device-{}", self.next_device_id),
            name: name.to_string(),
            device_type: device_type.to_string(),
            room_id: input.room_id,
            status: "off".into(),
        };
        self.next_device_id += 1;
        self.rooms[room_index].device_ids.push(device.id.clone());
        self.devices.push(device.clone());

        Ok(device)
    }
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
            device_ids: vec!["device-5".into(), "device-6".into()],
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
        },
        Device {
            id: "device-2".into(),
            name: "Living Room Thermostat".into(),
            device_type: "thermostat".into(),
            room_id: "living-room".into(),
            status: "21°C".into(),
        },
        Device {
            id: "device-3".into(),
            name: "Island Pendant".into(),
            device_type: "light".into(),
            room_id: "kitchen".into(),
            status: "off".into(),
        },
        Device {
            id: "device-4".into(),
            name: "Coffee Maker Plug".into(),
            device_type: "switch".into(),
            room_id: "kitchen".into(),
            status: "on".into(),
        },
        Device {
            id: "device-5".into(),
            name: "Bedside Lamp".into(),
            device_type: "light".into(),
            room_id: "bedroom".into(),
            status: "off".into(),
        },
        Device {
            id: "device-6".into(),
            name: "Bedroom Climate".into(),
            device_type: "thermostat".into(),
            room_id: "bedroom".into(),
            status: "19°C".into(),
        },
        Device {
            id: "device-7".into(),
            name: "Desk Speaker".into(),
            device_type: "speaker".into(),
            room_id: "office".into(),
            status: "on".into(),
        },
    ];

    HomeData {
        rooms,
        devices,
        next_device_id: 8,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_rooms_reference_devices_in_their_room() {
        let home = seed_home();

        assert_eq!(home.rooms.len(), 4);
        assert_eq!(home.devices.len(), 7);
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
        assert_eq!(device.id, "device-8");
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
        assert_eq!(home.devices.len(), 7);
    }

    #[test]
    fn device_serializes_with_frontend_field_names() {
        let device = &seed_home().devices[0];
        let serialized = serde_json::to_value(device).unwrap();

        assert_eq!(serialized["type"], "light");
        assert_eq!(serialized["roomId"], "living-room");
        assert!(serialized.get("deviceType").is_none());
    }
}
