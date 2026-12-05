use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::State;

const HISTORY_SAMPLE_INTERVAL_SECONDS: i64 = 60;
const HISTORY_RETENTION_SECONDS: i64 = 7 * 24 * 60 * 60;
const HISTORY_GRAPH_MAX_HOURS: u16 = 24 * 7;
const SECONDS_PER_DAY: i64 = 24 * 60 * 60;
const HEAT_SIMULATION_RATE: f32 = 0.05;
const OUTDOOR_EXCHANGE_RATE: f32 = 0.004;
const HOME_STATE_VERSION: u32 = 1;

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
    pub room_id: Option<String>,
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
    pub color: Option<String>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_co2: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smoke_detected: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub water_leak_detected: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub battery_level: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_reported_at: Option<i64>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceSettingsUpdate {
    pub room_id: Option<String>,
    pub power: Option<bool>,
    pub brightness: Option<u8>,
    pub color: Option<String>,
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
    pub room_id: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HomeSnapshot {
    pub rooms: Vec<Room>,
    pub devices: Vec<Device>,
    pub automation_enabled: bool,
    pub heating_ai_room_ids: Vec<String>,
    pub lighting_ai_room_ids: Vec<String>,
    pub local_time: String,
    pub time_override: Option<String>,
    pub outdoor_temperature: f32,
    pub energy_price_per_kwh: f32,
    pub scenes: Vec<Scene>,
    pub heating_hold_until_by_room: HashMap<String, i64>,
    pub lighting_hold_until_by_room: HashMap<String, i64>,
    pub active_demo_scenario: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Scene {
    pub id: String,
    pub name: String,
    pub actions: Vec<SceneAction>,
    pub schedule: Option<SceneSchedule>,
    pub last_triggered_day: Option<i64>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneAction {
    pub device_id: String,
    pub power: Option<bool>,
    pub brightness: Option<u8>,
    pub color: Option<String>,
    pub target_temperature: Option<f32>,
    pub target_humidity: Option<u8>,
    pub position: Option<u8>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneSchedule {
    pub time: String,
    pub days: Vec<u8>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemperatureSample {
    pub room_id: String,
    pub recorded_at: i64,
    pub temperature: f32,
    pub humidity: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_temperature: Option<f32>,
    #[serde(default)]
    pub estimated_power_watts: f32,
    #[serde(default)]
    pub estimated_energy_wh: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_change_source: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct PersistedHome {
    version: u32,
    rooms: Vec<Room>,
    devices: Vec<Device>,
    next_device_id: u64,
    next_room_id: u64,
    next_scene_id: u64,
    scenes: Vec<Scene>,
    heating_hold_until_by_room: HashMap<String, i64>,
    lighting_hold_until_by_room: HashMap<String, i64>,
    heating_ai_room_ids: Vec<String>,
    lighting_ai_room_ids: Vec<String>,
    desired_temperature_by_room: HashMap<String, f32>,
    #[serde(default)]
    target_change_source_by_room: HashMap<String, String>,
    energy_price_per_kwh: f32,
}

struct HomeData {
    rooms: Vec<Room>,
    devices: Vec<Device>,
    next_device_id: u64,
    next_room_id: u64,
    next_scene_id: u64,
    scenes: Vec<Scene>,
    heating_hold_until_by_room: HashMap<String, i64>,
    lighting_hold_until_by_room: HashMap<String, i64>,
    heating_ai_room_ids: HashSet<String>,
    lighting_ai_room_ids: HashSet<String>,
    desired_temperature_by_room: HashMap<String, f32>,
    target_change_source_by_room: HashMap<String, String>,
    local_time: u16,
    time_override: Option<u16>,
    outdoor_temperature: f32,
    temperature_history: Vec<TemperatureSample>,
    history_path: Option<PathBuf>,
    home_state_path: Option<PathBuf>,
    energy_price_per_kwh: f32,
    active_demo_scenario: Option<String>,
}

struct TrainingExample {
    room_id: String,
    temperature: f64,
    outdoor_temperature: f64,
    humidity: f64,
    time_of_day: u16,
    desired_temperature: f64,
}

struct LightTrainingExample {
    room_id: String,
    time_of_day: u16,
    brightness: u8,
    color: String,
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

impl HomeState {
    pub fn initialize_storage(&self, data_dir: PathBuf) -> Result<(), String> {
        let mut data = self
            .data
            .lock()
            .map_err(|_| "Home data is temporarily unavailable.".to_string())?;
        let home_path = data_dir.join("home_state.json");
        if home_path.exists() {
            let contents = fs::read_to_string(&home_path)
                .map_err(|error| format!("Could not read saved home configuration: {error}"))?;
            let saved: PersistedHome = serde_json::from_str(&contents)
                .map_err(|error| format!("Could not parse saved home configuration: {error}"))?;
            if saved.version != HOME_STATE_VERSION {
                return Err(format!(
                    "Unsupported home configuration version: {}.",
                    saved.version
                ));
            }
            data.restore_configuration(saved)?;
        }

        let history_path = data_dir.join("temperature_history.json");
        if history_path.exists() {
            let contents = fs::read_to_string(&history_path)
                .map_err(|error| format!("Could not read temperature history: {error}"))?;
            data.temperature_history = serde_json::from_str(&contents)
                .map_err(|error| format!("Could not parse temperature history: {error}"))?;
        }
        let now = current_timestamp()?;
        data.temperature_history
            .retain(|sample| sample.recorded_at >= now - HISTORY_RETENTION_SECONDS);
        data.history_path = Some(history_path);
        data.home_state_path = Some(home_path);
        data.persist_configuration()
    }
}

fn current_timestamp() -> Result<i64, String> {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("System clock is before the Unix epoch: {error}"))?;
    i64::try_from(duration.as_secs())
        .map_err(|error| format!("System timestamp is out of range: {error}"))
}

fn parse_local_time(value: &str) -> Result<u16, String> {
    let bytes = value.as_bytes();
    if bytes.len() != 5 || bytes[2] != b':' {
        return Err("Time must use the 24-hour HH:MM format.".into());
    }
    let hours = value[..2]
        .parse::<u16>()
        .map_err(|_| "Time must use the 24-hour HH:MM format.".to_string())?;
    let minutes = value[3..]
        .parse::<u16>()
        .map_err(|_| "Time must use the 24-hour HH:MM format.".to_string())?;
    if hours > 23 || minutes > 59 {
        return Err("Time must use the 24-hour HH:MM format.".into());
    }
    Ok(hours * 60 + minutes)
}

fn format_local_time(minutes: u16) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

fn valid_schedule(schedule: &SceneSchedule) -> bool {
    parse_local_time(&schedule.time).is_ok()
        && !schedule.days.is_empty()
        && schedule.days.iter().all(|day| *day < 7)
        && schedule.days.iter().collect::<HashSet<_>>().len() == schedule.days.len()
}

fn simulated_outdoor_temperature(time_of_day: u16, day_index: i64) -> f32 {
    let mut seed = (day_index as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
    seed = (seed ^ (seed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    seed = (seed ^ (seed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    seed ^= seed >> 31;
    let daily_variation = (((seed >> 11) as f64 / (1_u64 << 53) as f64) * 2.0 - 1.0) * 2.5;
    let angle = f64::from(time_of_day % 1_440) * std::f64::consts::TAU / 1_440.0;
    let daylight = (1.0 - angle.cos()) / 2.0;
    (16.5 - 8.5 * angle.cos() + daily_variation * daylight) as f32
}

impl HomeData {
    fn restore_configuration(&mut self, saved: PersistedHome) -> Result<(), String> {
        let room_ids: HashSet<_> = saved.rooms.iter().map(|room| room.id.clone()).collect();
        let device_ids: HashSet<_> = saved
            .devices
            .iter()
            .map(|device| device.id.clone())
            .collect();
        if room_ids.len() != saved.rooms.len() || device_ids.len() != saved.devices.len() {
            return Err("Saved home configuration contains duplicate IDs.".into());
        }
        if !saved.energy_price_per_kwh.is_finite()
            || !(0.0..=1000.0).contains(&saved.energy_price_per_kwh)
        {
            return Err("Saved energy price is outside the supported range.".into());
        }

        self.rooms = saved.rooms;
        self.devices = saved.devices;
        for device in &mut self.devices {
            if device
                .room_id
                .as_deref()
                .is_some_and(|room_id| !room_ids.contains(room_id))
            {
                device.room_id = None;
            }
        }
        for room in &mut self.rooms {
            let room_id = room.id.clone();
            room.device_ids.retain(|device_id| {
                self.devices.iter().any(|device| {
                    device.id == *device_id && device.room_id.as_deref() == Some(&room_id)
                })
            });
        }
        for device in &self.devices {
            if let Some(room_id) = &device.room_id {
                if let Some(room) = self.rooms.iter_mut().find(|room| &room.id == room_id) {
                    if !room.device_ids.contains(&device.id) {
                        room.device_ids.push(device.id.clone());
                    }
                }
            }
        }

        self.next_device_id = saved.next_device_id.max(
            self.devices
                .iter()
                .filter_map(|device| device.id.strip_prefix("device-")?.parse::<u64>().ok())
                .max()
                .unwrap_or(0)
                .saturating_add(1),
        );
        self.next_room_id = saved.next_room_id.max(
            self.rooms
                .iter()
                .filter_map(|room| room.id.strip_prefix("room-")?.parse::<u64>().ok())
                .max()
                .unwrap_or(0)
                .saturating_add(1),
        );
        self.next_scene_id = saved.next_scene_id.max(
            saved
                .scenes
                .iter()
                .filter_map(|scene| scene.id.strip_prefix("scene-")?.parse::<u64>().ok())
                .max()
                .unwrap_or(0)
                .saturating_add(1),
        );
        for scene in &saved.scenes {
            if scene.name.trim().is_empty()
                || scene.name.len() > 80
                || scene.actions.is_empty()
                || scene
                    .schedule
                    .as_ref()
                    .is_some_and(|schedule| !valid_schedule(schedule))
            {
                return Err("Saved home configuration contains an invalid scene.".into());
            }
        }
        self.scenes = saved.scenes;
        self.heating_hold_until_by_room = saved
            .heating_hold_until_by_room
            .into_iter()
            .filter(|(room_id, until)| room_ids.contains(room_id) && *until > 0)
            .collect();
        self.lighting_hold_until_by_room = saved
            .lighting_hold_until_by_room
            .into_iter()
            .filter(|(room_id, until)| room_ids.contains(room_id) && *until > 0)
            .collect();
        self.heating_ai_room_ids = saved
            .heating_ai_room_ids
            .into_iter()
            .filter(|room_id| room_ids.contains(room_id))
            .collect();
        self.lighting_ai_room_ids = saved
            .lighting_ai_room_ids
            .into_iter()
            .filter(|room_id| room_ids.contains(room_id))
            .collect();
        self.desired_temperature_by_room = saved
            .desired_temperature_by_room
            .into_iter()
            .filter(|(room_id, temperature)| {
                room_ids.contains(room_id)
                    && temperature.is_finite()
                    && (16.0..=30.0).contains(temperature)
            })
            .collect();
        self.target_change_source_by_room = saved
            .target_change_source_by_room
            .into_iter()
            .filter(|(room_id, source)| {
                room_ids.contains(room_id) && matches!(source.as_str(), "manual" | "AI" | "scene")
            })
            .collect();
        self.energy_price_per_kwh = saved.energy_price_per_kwh;
        Ok(())
    }

    fn persist_configuration(&self) -> Result<(), String> {
        let Some(path) = &self.home_state_path else {
            return Ok(());
        };
        let mut heating_ai_room_ids: Vec<_> = self.heating_ai_room_ids.iter().cloned().collect();
        heating_ai_room_ids.sort();
        let mut lighting_ai_room_ids: Vec<_> = self.lighting_ai_room_ids.iter().cloned().collect();
        lighting_ai_room_ids.sort();
        let saved = PersistedHome {
            version: HOME_STATE_VERSION,
            rooms: self.rooms.clone(),
            devices: self.devices.clone(),
            next_device_id: self.next_device_id,
            next_room_id: self.next_room_id,
            next_scene_id: self.next_scene_id,
            scenes: self.scenes.clone(),
            heating_hold_until_by_room: self.heating_hold_until_by_room.clone(),
            lighting_hold_until_by_room: self.lighting_hold_until_by_room.clone(),
            heating_ai_room_ids,
            lighting_ai_room_ids,
            desired_temperature_by_room: self.desired_temperature_by_room.clone(),
            target_change_source_by_room: self.target_change_source_by_room.clone(),
            energy_price_per_kwh: self.energy_price_per_kwh,
        };
        let contents = serde_json::to_vec_pretty(&saved)
            .map_err(|error| format!("Could not encode saved home configuration: {error}"))?;
        let temporary_path = path.with_extension("json.tmp");
        fs::write(&temporary_path, contents)
            .map_err(|error| format!("Could not write saved home configuration: {error}"))?;

        if path.exists() {
            let backup_path = path.with_extension("json.bak");
            if backup_path.exists() {
                fs::remove_file(&backup_path).map_err(|error| {
                    format!("Could not clear home configuration backup: {error}")
                })?;
            }
            fs::rename(path, &backup_path)
                .map_err(|error| format!("Could not stage saved home configuration: {error}"))?;
            if let Err(error) = fs::rename(&temporary_path, path) {
                let rollback = fs::rename(&backup_path, path);
                let rollback_message = rollback
                    .err()
                    .map(|error| format!(" Rollback also failed: {error}"))
                    .unwrap_or_default();
                return Err(format!(
                    "Could not replace saved home configuration: {error}.{rollback_message}"
                ));
            }
            fs::remove_file(backup_path)
                .map_err(|error| format!("Could not remove home configuration backup: {error}"))?;
        } else {
            fs::rename(&temporary_path, path)
                .map_err(|error| format!("Could not save home configuration: {error}"))?;
        }
        Ok(())
    }

    fn add_device(&mut self, input: NewDevice) -> Result<Device, String> {
        let name = input.name.trim();
        let device_type = input.device_type.trim();
        if name.is_empty() || name.len() > 80 {
            return Err("Device name must be between 1 and 80 characters.".into());
        }
        if device_type.is_empty() {
            return Err("Device type cannot be empty.".into());
        }

        let room_index = if let Some(room_id) = &input.room_id {
            Some(
                self.rooms
                    .iter()
                    .position(|room| &room.id == room_id)
                    .ok_or_else(|| "The selected room does not exist.".to_string())?,
            )
        } else {
            None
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
        if let Some(room_index) = room_index {
            self.rooms[room_index].device_ids.push(device.id.clone());
        }
        if let (Some(room_id), Some(target_temperature)) =
            (&device.room_id, device.settings.target_temperature)
        {
            self.desired_temperature_by_room
                .entry(room_id.clone())
                .or_insert(target_temperature);
        }
        self.devices.push(device.clone());

        Ok(device)
    }

    fn add_room(&mut self, name: String) -> Result<Room, String> {
        let name = validate_room_name(&name, &self.rooms, None)?;
        let enable_heating_for_new_room =
            !self.rooms.is_empty() && self.heating_ai_room_ids.len() == self.rooms.len();
        let enable_lighting_for_new_room =
            !self.rooms.is_empty() && self.lighting_ai_room_ids.len() == self.rooms.len();
        let room = Room {
            id: format!("room-{}", self.next_room_id),
            name,
            icon: None,
            device_ids: Vec::new(),
        };
        self.next_room_id += 1;
        if enable_heating_for_new_room {
            self.heating_ai_room_ids.insert(room.id.clone());
        }
        if enable_lighting_for_new_room {
            self.lighting_ai_room_ids.insert(room.id.clone());
        }
        self.rooms.push(room.clone());
        Ok(room)
    }

    fn rename_room(&mut self, room_id: &str, name: String) -> Result<Room, String> {
        let index = self
            .rooms
            .iter()
            .position(|room| room.id == room_id)
            .ok_or_else(|| "The selected room does not exist.".to_string())?;
        let name = validate_room_name(&name, &self.rooms, Some(room_id))?;
        self.rooms[index].name = name;
        Ok(self.rooms[index].clone())
    }

    fn delete_room(&mut self, room_id: &str) -> Result<HomeSnapshot, String> {
        let index = self
            .rooms
            .iter()
            .position(|room| room.id == room_id)
            .ok_or_else(|| "The selected room does not exist.".to_string())?;
        self.rooms.remove(index);
        self.heating_ai_room_ids.remove(room_id);
        self.lighting_ai_room_ids.remove(room_id);
        self.desired_temperature_by_room.remove(room_id);
        for device in &mut self.devices {
            if device.room_id.as_deref() == Some(room_id) {
                device.room_id = None;
            }
        }
        Ok(self.snapshot())
    }

    fn reorder_rooms(&mut self, room_ids: Vec<String>) -> Result<Vec<Room>, String> {
        if room_ids.len() != self.rooms.len()
            || room_ids
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len()
                != self.rooms.len()
        {
            return Err("The room order must contain every room exactly once.".into());
        }

        let mut reordered = Vec::with_capacity(self.rooms.len());
        for room_id in room_ids {
            let room = self
                .rooms
                .iter()
                .find(|room| room.id == room_id)
                .ok_or_else(|| "The room order contains an unknown room.".to_string())?;
            reordered.push(room.clone());
        }
        self.rooms = reordered;
        Ok(self.rooms.clone())
    }

    fn delete_device(&mut self, device_id: &str) -> Result<HomeSnapshot, String> {
        let previous_count = self.devices.len();
        self.devices.retain(|device| device.id != device_id);
        if self.devices.len() == previous_count {
            return Err("The selected device does not exist.".into());
        }
        for room in &mut self.rooms {
            room.device_ids.retain(|id| id != device_id);
        }
        Ok(self.snapshot())
    }

    fn move_device(&mut self, device_id: &str, room_id: Option<String>) -> Result<Device, String> {
        if let Some(room_id) = &room_id {
            if !self.rooms.iter().any(|room| room.id == *room_id) {
                return Err("The selected room does not exist.".into());
            }
        }
        let index = self
            .devices
            .iter()
            .position(|device| device.id == device_id)
            .ok_or_else(|| "The selected device does not exist.".to_string())?;
        let mut updated = self.devices[index].clone();
        updated.room_id = room_id;
        self.commit_device_update(index, updated.clone(), None);
        Ok(updated)
    }

    fn snapshot(&self) -> HomeSnapshot {
        let mut heating_ai_room_ids: Vec<_> = self.heating_ai_room_ids.iter().cloned().collect();
        heating_ai_room_ids.sort();
        let mut lighting_ai_room_ids: Vec<_> = self.lighting_ai_room_ids.iter().cloned().collect();
        lighting_ai_room_ids.sort();
        let mut devices = self.devices.clone();
        match self.active_demo_scenario.as_deref() {
            Some("co2-spike") => {
                if let Some(device) = devices
                    .iter_mut()
                    .find(|device| device.settings.current_co2.is_some())
                {
                    device.settings.current_co2 = Some(1_800);
                }
            }
            Some("smoke-alarm") => {
                if let Some(device) = devices
                    .iter_mut()
                    .find(|device| device.settings.smoke_detected.is_some())
                {
                    device.settings.smoke_detected = Some(true);
                }
            }
            Some("water-leak") => {
                if let Some(device) = devices
                    .iter_mut()
                    .find(|device| device.settings.water_leak_detected.is_some())
                {
                    device.settings.water_leak_detected = Some(true);
                }
            }
            Some("overheat") => {
                if let Some(device) = devices
                    .iter_mut()
                    .find(|device| device.settings.current_temperature.is_some())
                {
                    device.settings.current_temperature = Some(46.0);
                }
            }
            Some("low-battery") => {
                if let Some(device) = devices
                    .iter_mut()
                    .find(|device| device.settings.battery_level.is_some())
                {
                    device.settings.battery_level = Some(8);
                }
            }
            Some("sensor-offline") => {
                if let Some(device) = devices.iter_mut().find(|device| {
                    device.settings.current_co2.is_some()
                        || device.settings.smoke_detected.is_some()
                        || device.settings.water_leak_detected.is_some()
                }) {
                    device.status = "offline".into();
                    device.settings.last_reported_at = Some(
                        device
                            .settings
                            .last_reported_at
                            .unwrap_or(0)
                            .saturating_sub(3_600),
                    );
                }
            }
            Some("heat-wave") => {
                for device in &mut devices {
                    if device.settings.current_temperature.is_some() {
                        device.settings.current_temperature = Some(38.0);
                    }
                }
            }
            _ => {}
        }
        HomeSnapshot {
            rooms: self.rooms.clone(),
            devices,
            automation_enabled: !self.rooms.is_empty()
                && self.heating_ai_room_ids.len() == self.rooms.len()
                && self.lighting_ai_room_ids.len() == self.rooms.len(),
            heating_ai_room_ids,
            lighting_ai_room_ids,
            local_time: format_local_time(self.time_override.unwrap_or(self.local_time)),
            time_override: self.time_override.map(format_local_time),
            outdoor_temperature: self.outdoor_temperature,
            energy_price_per_kwh: self.energy_price_per_kwh,
            scenes: self.scenes.clone(),
            heating_hold_until_by_room: self.heating_hold_until_by_room.clone(),
            lighting_hold_until_by_room: self.lighting_hold_until_by_room.clone(),
            active_demo_scenario: self.active_demo_scenario.clone(),
        }
    }

    fn set_system_time(&mut self, local_time: &str, day_index: i64) -> Result<(), String> {
        let parsed = parse_local_time(local_time)?;
        self.local_time = parsed;
        self.outdoor_temperature =
            simulated_outdoor_temperature(self.time_override.unwrap_or(parsed), day_index);
        Ok(())
    }

    fn set_time_override(
        &mut self,
        time: Option<String>,
        local_time: &str,
        day_index: i64,
    ) -> Result<(), String> {
        let override_time = time.map(|value| parse_local_time(&value)).transpose()?;
        let parsed_local_time = parse_local_time(local_time)?;
        self.local_time = parsed_local_time;
        self.time_override = override_time;
        self.outdoor_temperature =
            simulated_outdoor_temperature(self.time_override.unwrap_or(self.local_time), day_index);
        Ok(())
    }

    fn create_scene(
        &mut self,
        name: String,
        schedule: Option<SceneSchedule>,
    ) -> Result<Scene, String> {
        let name = name.trim();
        if name.is_empty() || name.len() > 80 {
            return Err("Scene name must be between 1 and 80 characters.".into());
        }
        if self
            .scenes
            .iter()
            .any(|scene| scene.name.eq_ignore_ascii_case(name))
        {
            return Err("A scene with this name already exists.".into());
        }
        if schedule
            .as_ref()
            .is_some_and(|schedule| !valid_schedule(schedule))
        {
            return Err("Choose a valid time and at least one weekday.".into());
        }

        let actions: Vec<_> = self
            .devices
            .iter()
            .filter_map(|device| {
                let settings = &device.settings;
                let action = SceneAction {
                    device_id: device.id.clone(),
                    power: settings
                        .brightness
                        .is_none()
                        .then_some(settings.power)
                        .flatten(),
                    brightness: settings.brightness,
                    color: settings.color.clone(),
                    target_temperature: settings.target_temperature,
                    target_humidity: settings.target_humidity,
                    position: settings.position,
                };
                (action.power.is_some()
                    || action.brightness.is_some()
                    || action.target_temperature.is_some()
                    || action.target_humidity.is_some()
                    || action.position.is_some())
                .then_some(action)
            })
            .collect();
        if actions.is_empty() {
            return Err("There are no controllable devices to save in this scene.".into());
        }

        let scene = Scene {
            id: format!("scene-{}", self.next_scene_id),
            name: name.to_string(),
            actions,
            schedule,
            last_triggered_day: None,
        };
        self.next_scene_id += 1;
        self.scenes.push(scene.clone());
        Ok(scene)
    }

    fn apply_scene(
        &mut self,
        scene_id: &str,
        now: i64,
    ) -> Result<(Vec<TrainingExample>, Vec<LightTrainingExample>), String> {
        let scene = self
            .scenes
            .iter()
            .find(|scene| scene.id == scene_id)
            .cloned()
            .ok_or_else(|| "The selected scene does not exist.".to_string())?;
        let mut updates = Vec::new();
        let mut training_examples = Vec::new();
        let mut light_training_examples = Vec::new();

        for action in &scene.actions {
            let Some(device) = self.devices.iter().find(|item| item.id == action.device_id) else {
                continue;
            };
            let updates_for_device = DeviceSettingsUpdate {
                room_id: None,
                power: action.power,
                brightness: action.brightness,
                color: action.color.clone(),
                target_temperature: action.target_temperature,
                target_humidity: action.target_humidity,
                position: action.position,
            };
            let (index, updated, training, light_training) =
                self.prepare_device_update(&device.id, updates_for_device)?;
            if let Some(training) = training {
                training_examples.push(training);
            }
            if let Some(training) = light_training {
                light_training_examples.push(training);
            }
            updates.push((index, updated));
        }

        for (index, updated) in updates {
            let room_id = updated.room_id.clone();
            if let Some(room_id) = &room_id {
                if updated.settings.target_temperature.is_some() {
                    self.heating_hold_until_by_room
                        .insert(room_id.clone(), now.saturating_add(60 * 60));
                    if let Some(target) = updated.settings.target_temperature {
                        self.desired_temperature_by_room
                            .insert(room_id.clone(), target);
                    }
                    if self.devices[index].settings.target_temperature
                        != updated.settings.target_temperature
                    {
                        self.target_change_source_by_room
                            .insert(room_id.clone(), "scene".into());
                    }
                }
                if updated.settings.brightness.is_some() || updated.settings.color.is_some() {
                    self.lighting_hold_until_by_room
                        .insert(room_id.clone(), now.saturating_add(60 * 60));
                }
            }
            self.devices[index] = updated;
        }
        Ok((training_examples, light_training_examples))
    }

    fn apply_due_scenes(&mut self, now: i64, day_index: i64) -> Result<(), String> {
        let current_time = format_local_time(self.time_override.unwrap_or(self.local_time));
        let weekday = (day_index + 4).rem_euclid(7) as u8;
        let due_scene_ids: Vec<_> = self
            .scenes
            .iter()
            .filter(|scene| {
                scene.last_triggered_day != Some(day_index)
                    && scene.schedule.as_ref().is_some_and(|schedule| {
                        schedule.time == current_time && schedule.days.contains(&weekday)
                    })
            })
            .map(|scene| scene.id.clone())
            .collect();

        for scene_id in due_scene_ids {
            self.apply_scene(&scene_id, now)?;
            if let Some(scene) = self.scenes.iter_mut().find(|scene| scene.id == scene_id) {
                scene.last_triggered_day = Some(day_index);
            }
        }
        Ok(())
    }

    fn set_room_ai_hold(
        &mut self,
        room_id: &str,
        category: &str,
        duration_minutes: u16,
        now: i64,
    ) -> Result<(), String> {
        if !self.rooms.iter().any(|room| room.id == room_id) {
            return Err("The selected room does not exist.".into());
        }
        if duration_minutes > 720 {
            return Err("AI hold duration cannot exceed 12 hours.".into());
        }
        let hold_until = if duration_minutes == 0 {
            None
        } else {
            Some(now.saturating_add(i64::from(duration_minutes) * 60))
        };
        let hold_map = match category {
            "heating" => &mut self.heating_hold_until_by_room,
            "lighting" => &mut self.lighting_hold_until_by_room,
            _ => return Err("Unknown AI category.".into()),
        };
        if let Some(until) = hold_until {
            hold_map.insert(room_id.to_string(), until);
        } else {
            hold_map.remove(room_id);
        }
        Ok(())
    }

    fn set_demo_scenario(&mut self, scenario: Option<String>) -> Result<(), String> {
        if scenario.as_deref().is_some_and(|scenario| {
            !matches!(
                scenario,
                "co2-spike"
                    | "smoke-alarm"
                    | "water-leak"
                    | "overheat"
                    | "low-battery"
                    | "sensor-offline"
                    | "heat-wave"
            )
        }) {
            return Err("Unknown simulation scenario.".into());
        }
        self.active_demo_scenario = scenario;
        Ok(())
    }

    fn record_climate_history(&mut self, recorded_at: i64) -> Result<Vec<TrainingExample>, String> {
        let mut new_samples = Vec::new();
        let mut training_examples = Vec::new();
        for room in &self.rooms {
            let Some(device) = self.devices.iter().find(|device| {
                device.room_id.as_deref() == Some(room.id.as_str())
                    && device.settings.current_temperature.is_some()
                    && device.settings.current_humidity.is_some()
            }) else {
                continue;
            };
            let last_sample_at = self
                .temperature_history
                .iter()
                .filter(|sample| sample.room_id == room.id)
                .map(|sample| sample.recorded_at)
                .max();
            if last_sample_at
                .is_some_and(|last| recorded_at - last < HISTORY_SAMPLE_INTERVAL_SECONDS)
            {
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
            let estimated_power_watts = self.estimated_room_power_watts(&room.id);
            let elapsed_seconds = last_sample_at
                .map(|last| (recorded_at - last).clamp(0, 5 * HISTORY_SAMPLE_INTERVAL_SECONDS))
                .unwrap_or(0);
            new_samples.push(TemperatureSample {
                room_id: room.id.clone(),
                recorded_at,
                temperature,
                humidity,
                target_temperature: device.settings.target_temperature,
                estimated_power_watts,
                estimated_energy_wh: estimated_power_watts * elapsed_seconds as f32 / 3_600.0,
                target_change_source: self.target_change_source_by_room.get(&room.id).cloned(),
            });
            if device.settings.power == Some(true) {
                let time_of_day = self.time_override.unwrap_or(self.local_time);
                let desired_temperature = self.desired_temperature_for_room(
                    &room.id,
                    f64::from(humidity),
                    time_of_day,
                    device.settings.target_temperature,
                )?;
                training_examples.push(TrainingExample {
                    room_id: room.id.clone(),
                    temperature: f64::from(temperature),
                    outdoor_temperature: f64::from(self.outdoor_temperature),
                    humidity: f64::from(humidity),
                    time_of_day,
                    desired_temperature,
                });
            }
        }

        if new_samples.is_empty() {
            return Ok(training_examples);
        }
        self.temperature_history
            .retain(|sample| sample.recorded_at >= recorded_at - HISTORY_RETENTION_SECONDS);
        for sample in &new_samples {
            if sample.target_change_source.is_some() {
                self.target_change_source_by_room.remove(&sample.room_id);
            }
        }
        self.temperature_history.extend(new_samples);
        if let Some(path) = &self.history_path {
            let contents = serde_json::to_vec(&self.temperature_history)
                .map_err(|error| format!("Could not encode temperature history: {error}"))?;
            fs::write(path, contents)
                .map_err(|error| format!("Could not save temperature history: {error}"))?;
        }
        Ok(training_examples)
    }

    fn estimated_room_power_watts(&self, room_id: &str) -> f32 {
        self.devices
            .iter()
            .filter(|device| device.room_id.as_deref() == Some(room_id))
            .filter(|device| device.settings.power == Some(true))
            .map(|device| {
                let device_type = device.device_type.to_ascii_lowercase();
                if device.settings.brightness.is_some() {
                    8.0 * f32::from(device.settings.brightness.unwrap_or(0)) / 100.0
                } else if device.settings.target_temperature.is_some() {
                    let current = device.settings.current_temperature.unwrap_or(20.0);
                    let target = device.settings.target_temperature.unwrap_or(current);
                    if target - current > 0.2 {
                        1_200.0
                    } else {
                        80.0
                    }
                } else if device.settings.target_humidity.is_some() {
                    250.0
                } else if device.settings.position.is_some() {
                    0.5
                } else if device_type.contains("sensor") || device_type.contains("detector") {
                    1.0
                } else {
                    80.0
                }
            })
            .sum()
    }

    fn desired_temperature_for_room(
        &self,
        room_id: &str,
        humidity: f64,
        time_of_day: u16,
        thermostat_target: Option<f32>,
    ) -> Result<f64, String> {
        if self.heating_ai_room_ids.contains(room_id) {
            crate::model::predict_desired_temperature(room_id.to_string(), humidity, time_of_day)
        } else {
            Ok(f64::from(
                self.desired_temperature_by_room
                    .get(room_id)
                    .copied()
                    .or(thermostat_target)
                    .unwrap_or(20.0),
            ))
        }
    }

    fn temperature_history(&self, room_id: &str, since: i64) -> Vec<TemperatureSample> {
        let mut samples: Vec<_> = self
            .temperature_history
            .iter()
            .filter(|sample| sample.room_id == room_id && sample.recorded_at >= since)
            .cloned()
            .collect();
        samples.sort_by_key(|sample| sample.recorded_at);
        samples
    }

    fn prepare_device_update(
        &self,
        device_id: &str,
        updates: DeviceSettingsUpdate,
    ) -> Result<
        (
            usize,
            Device,
            Option<TrainingExample>,
            Option<LightTrainingExample>,
        ),
        String,
    > {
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

        if updates.color.is_some() && current.settings.color.is_none() {
            return Err("Color control is not available for this device.".into());
        }
        if let Some(color) = updates.color {
            updated.settings.color = Some(validate_light_color(&color)?);
        }
        if current.settings.brightness.is_some()
            && (updated.settings.brightness != current.settings.brightness
                || updated.settings.color != current.settings.color)
        {
            updated.settings.power = Some(updated.settings.brightness.unwrap_or(0) > 0);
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
                training_example = Some(TrainingExample {
                    room_id: current.room_id.clone().unwrap_or_else(|| "default".into()),
                    temperature: f64::from(temperature),
                    outdoor_temperature: f64::from(self.outdoor_temperature),
                    humidity: f64::from(current.settings.current_humidity.unwrap_or(45)),
                    time_of_day: self.time_override.unwrap_or(self.local_time),
                    desired_temperature: f64::from(target_temperature),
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

        if let Some(room_id) = updates.room_id {
            if !self.rooms.iter().any(|room| room.id == room_id) {
                return Err("The selected room does not exist.".into());
            }
            updated.room_id = Some(room_id);
        }

        let light_training_example = if current.settings.brightness.is_some()
            && (updated.settings.brightness != current.settings.brightness
                || updated.settings.color != current.settings.color)
        {
            Some(LightTrainingExample {
                room_id: current.room_id.clone().unwrap_or_else(|| "default".into()),
                time_of_day: self.time_override.unwrap_or(self.local_time),
                brightness: updated.settings.brightness.unwrap_or(0),
                color: updated
                    .settings
                    .color
                    .clone()
                    .unwrap_or_else(|| "#FFFFFF".into()),
            })
        } else {
            None
        };

        updated.status = device_status(&updated.settings);
        Ok((index, updated, training_example, light_training_example))
    }

    fn commit_device_update(
        &mut self,
        index: usize,
        updated: Device,
        manual_setpoint_room_id: Option<String>,
    ) {
        let current = &self.devices[index];
        if current.settings.target_temperature != updated.settings.target_temperature {
            if let Some(room_id) = updated.room_id.as_ref().or(current.room_id.as_ref()) {
                self.target_change_source_by_room
                    .insert(room_id.clone(), "manual".into());
            }
        }
        if current.settings.target_temperature != updated.settings.target_temperature
            || (current.settings.target_temperature.is_some()
                && current.settings.power != updated.settings.power)
        {
            if let Some(room_id) = &current.room_id {
                self.heating_ai_room_ids.remove(room_id);
            }
        }
        if current.settings.brightness != updated.settings.brightness
            || current.settings.color != updated.settings.color
        {
            if let Some(room_id) = &current.room_id {
                self.lighting_ai_room_ids.remove(room_id);
            }
        }
        if current.room_id != updated.room_id {
            let device_id = current.id.clone();
            if let Some(previous_room_id) = &current.room_id {
                if let Some(room) = self
                    .rooms
                    .iter_mut()
                    .find(|room| &room.id == previous_room_id)
                {
                    room.device_ids.retain(|id| id != &device_id);
                }
            }
            if let Some(next_room_id) = &updated.room_id {
                if let Some(room) = self.rooms.iter_mut().find(|room| &room.id == next_room_id) {
                    if !room.device_ids.contains(&device_id) {
                        room.device_ids.push(device_id);
                    }
                }
                if let Some(target_temperature) = updated.settings.target_temperature {
                    self.desired_temperature_by_room
                        .entry(next_room_id.clone())
                        .or_insert(target_temperature);
                }
            }
        }
        if let Some(room_id) = manual_setpoint_room_id {
            if let Some(desired_temperature) = updated.settings.target_temperature {
                let preference_room_id = updated.room_id.as_deref().unwrap_or(&room_id);
                self.desired_temperature_by_room
                    .insert(preference_room_id.to_string(), desired_temperature);
            }
        }
        self.devices[index] = updated;
    }

    fn advance_simulation(&mut self, now: i64) {
        let outdoor_temperature = self.outdoor_temperature;
        let humidity_targets: HashMap<String, f32> = self
            .devices
            .iter()
            .filter(|device| device.settings.power == Some(true))
            .filter_map(|device| {
                device.room_id.as_ref().and_then(|room_id| {
                    device
                        .settings
                        .target_humidity
                        .map(|humidity| (room_id.clone(), f32::from(humidity)))
                })
            })
            .collect();

        for device in &mut self.devices {
            device.settings.last_reported_at = Some(now);
            if let Some(target_temperature) = device.settings.target_temperature {
                if let Some(current_temperature) = device.settings.current_temperature.as_mut() {
                    if device.settings.power == Some(true) {
                        let heated =
                            move_temperature_toward(*current_temperature, target_temperature);
                        *current_temperature = heated
                            + (outdoor_temperature - *current_temperature) * OUTDOOR_EXCHANGE_RATE;
                    } else {
                        *current_temperature +=
                            (outdoor_temperature - *current_temperature) * OUTDOOR_EXCHANGE_RATE;
                    }
                }

                let target_humidity = device
                    .room_id
                    .as_ref()
                    .and_then(|room_id| humidity_targets.get(room_id))
                    .copied()
                    .unwrap_or(45.0);
                if let Some(current_humidity) = device.settings.current_humidity.as_mut() {
                    *current_humidity =
                        move_toward(f32::from(*current_humidity), target_humidity, 1.0).round()
                            as u8;
                }
            }

            if let Some(current_co2) = device.settings.current_co2.as_mut() {
                let baseline = if device.room_id.as_deref() == Some("office") {
                    900.0
                } else {
                    650.0
                };
                *current_co2 = move_toward(f32::from(*current_co2), baseline, 2.0)
                    .round()
                    .clamp(400.0, 5_000.0) as u16;
            }
        }
    }

    fn apply_temperature_predictions(&mut self, time_of_day: u16, now: i64) -> Result<(), String> {
        let mut predictions = Vec::new();
        for device in &self.devices {
            if device.settings.target_temperature.is_none() || device.settings.power != Some(true) {
                continue;
            }
            let Some(room_id) = device.room_id.as_ref() else {
                continue;
            };
            if self
                .heating_hold_until_by_room
                .get(room_id)
                .is_some_and(|until| *until > now)
            {
                continue;
            }
            let temperature = device
                .settings
                .current_temperature
                .ok_or_else(|| "Current temperature reading is unavailable.".to_string())?;
            let humidity = f64::from(device.settings.current_humidity.unwrap_or(45));
            let desired_temperature = self.desired_temperature_for_room(
                room_id,
                humidity,
                time_of_day,
                device.settings.target_temperature,
            )?;
            let prediction = crate::model::predict_thermostat_setpoint(
                room_id.clone(),
                f64::from(temperature),
                f64::from(self.outdoor_temperature),
                desired_temperature,
                humidity,
                time_of_day,
            )?;
            if !prediction.is_finite() {
                return Err("The AI returned an invalid temperature prediction.".into());
            }
            let prediction = prediction.clamp(16.0, 30.0) as f32;
            let room_name = self
                .rooms
                .iter()
                .find(|room| room.id == *room_id)
                .map(|room| room.name.as_str())
                .unwrap_or(room_id);
            println!(
                "[thermostat-ai] room=\"{room_name}\" device=\"{}\" current={temperature:.1}C desired={desired_temperature:.1}C setpoint={prediction:.1}C time={}",
                device.name,
                format_local_time(time_of_day)
            );
            predictions.push((
                device.id.clone(),
                room_id.clone(),
                device.settings.target_temperature.unwrap_or(prediction),
                prediction,
            ));
        }

        for (device_id, room_id, previous_target, prediction) in predictions {
            if (previous_target - prediction).abs() >= 0.25 {
                self.target_change_source_by_room
                    .insert(room_id, "AI".into());
            }
            if let Some(device) = self.devices.iter_mut().find(|item| item.id == device_id) {
                device.settings.target_temperature = Some(prediction);
                device.status = device_status(&device.settings);
            }
        }
        Ok(())
    }

    fn apply_light_predictions(&mut self, time_of_day: u16, now: i64) -> Result<(), String> {
        let mut predictions = Vec::new();
        for device in &self.devices {
            let (Some(room_id), Some(_)) = (device.room_id.as_ref(), device.settings.brightness)
            else {
                continue;
            };
            if !self.lighting_ai_room_ids.contains(room_id) {
                continue;
            }
            if self
                .lighting_hold_until_by_room
                .get(room_id)
                .is_some_and(|until| *until > now)
            {
                continue;
            }
            let prediction = crate::model::predict_lighting(room_id.clone(), time_of_day)?;
            predictions.push((device.id.clone(), prediction));
        }

        for (device_id, prediction) in predictions {
            if let Some(device) = self.devices.iter_mut().find(|item| item.id == device_id) {
                device.settings.brightness = Some(prediction.brightness);
                device.settings.color = Some(prediction.color);
                device.settings.power = Some(prediction.brightness > 0);
                device.status = device_status(&device.settings);
            }
        }
        Ok(())
    }

    fn apply_ai_predictions(&mut self, now: i64) -> Result<(), String> {
        let time_of_day = self.time_override.unwrap_or(self.local_time);
        self.apply_temperature_predictions(time_of_day, now)?;
        self.apply_light_predictions(time_of_day, now)
    }
}

fn move_temperature_toward(current: f32, target: f32) -> f32 {
    current + (target - current) * HEAT_SIMULATION_RATE
}

fn move_toward(current: f32, target: f32, max_step: f32) -> f32 {
    current + (target - current).clamp(-max_step, max_step)
}

fn validate_room_name(
    name: &str,
    rooms: &[Room],
    except_id: Option<&str>,
) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() || name.len() > 80 {
        return Err("Room name must be between 1 and 80 characters.".into());
    }
    if rooms
        .iter()
        .any(|room| Some(room.id.as_str()) != except_id && room.name.eq_ignore_ascii_case(name))
    {
        return Err("A room with this name already exists.".into());
    }
    Ok(name.to_string())
}

fn validate_light_color(color: &str) -> Result<String, String> {
    let value = color.strip_prefix('#').unwrap_or(color);
    if value.len() != 6 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("Light color must be a six-digit hex color.".into());
    }
    Ok(format!("#{}", value.to_ascii_uppercase()))
}

fn default_settings(device_type: &str) -> DeviceSettings {
    match device_type.to_lowercase().as_str() {
        "light" | "lamp" => DeviceSettings {
            power: Some(false),
            brightness: Some(70),
            color: Some("#FFF4E5".into()),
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
        "co2 sensor" | "air quality sensor" => DeviceSettings {
            power: Some(true),
            current_co2: Some(650),
            battery_level: Some(100),
            ..Default::default()
        },
        "smoke detector" => DeviceSettings {
            power: Some(true),
            smoke_detected: Some(false),
            battery_level: Some(100),
            ..Default::default()
        },
        "water leak sensor" => DeviceSettings {
            power: Some(true),
            water_leak_detected: Some(false),
            battery_level: Some(100),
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

fn append_seeded_device(rooms: &mut [Room], devices: &mut Vec<Device>, device: Device) {
    let room_id = device
        .room_id
        .as_ref()
        .expect("seeded devices must be assigned to a room");
    let room = rooms
        .iter_mut()
        .find(|room| &room.id == room_id)
        .expect("seeded device room must exist");
    room.device_ids.push(device.id.clone());
    devices.push(device);
}

fn seed_home() -> HomeData {
    let mut rooms = vec![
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

    let mut devices = vec![
        Device {
            id: "device-1".into(),
            name: "Sofa Lamp".into(),
            device_type: "light".into(),
            room_id: Some("living-room".into()),
            status: "on".into(),
            settings: DeviceSettings {
                power: Some(true),
                brightness: Some(72),
                color: Some("#FFF0DC".into()),
                ..Default::default()
            },
        },
        Device {
            id: "device-2".into(),
            name: "Living Room Thermostat".into(),
            device_type: "thermostat".into(),
            room_id: Some("living-room".into()),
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
            room_id: Some("kitchen".into()),
            status: "off".into(),
            settings: DeviceSettings {
                power: Some(false),
                brightness: Some(55),
                color: Some("#FFF8EE".into()),
                ..Default::default()
            },
        },
        Device {
            id: "device-4".into(),
            name: "Coffee Maker Plug".into(),
            device_type: "switch".into(),
            room_id: Some("kitchen".into()),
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
            room_id: Some("bedroom".into()),
            status: "off".into(),
            settings: DeviceSettings {
                power: Some(false),
                brightness: Some(30),
                color: Some("#FFB36B".into()),
                ..Default::default()
            },
        },
        Device {
            id: "device-6".into(),
            name: "Bedroom Climate".into(),
            device_type: "thermostat".into(),
            room_id: Some("bedroom".into()),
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
            room_id: Some("office".into()),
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
            room_id: Some("bedroom".into()),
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
            room_id: Some("bedroom".into()),
            status: "off".into(),
            settings: DeviceSettings {
                power: Some(false),
                target_humidity: Some(45),
                ..Default::default()
            },
        },
    ];

    for (id, name, room_id, temperature, humidity) in [
        ("device-10", "Kitchen Thermostat", "kitchen", 20.0, 46),
        ("device-11", "Office Thermostat", "office", 21.2, 42),
    ] {
        append_seeded_device(
            &mut rooms,
            &mut devices,
            Device {
                id: id.into(),
                name: name.into(),
                device_type: "thermostat".into(),
                room_id: Some(room_id.into()),
                status: "on".into(),
                settings: DeviceSettings {
                    power: Some(true),
                    target_temperature: Some(21.0),
                    current_temperature: Some(temperature),
                    current_humidity: Some(humidity),
                    ..Default::default()
                },
            },
        );
    }

    for (id, name, room_id, co2) in [
        ("device-12", "Living Room CO2 Sensor", "living-room", 720),
        ("device-13", "Kitchen CO2 Sensor", "kitchen", 820),
        ("device-14", "Bedroom CO2 Sensor", "bedroom", 650),
        ("device-15", "Office CO2 Sensor", "office", 1_120),
    ] {
        append_seeded_device(
            &mut rooms,
            &mut devices,
            Device {
                id: id.into(),
                name: name.into(),
                device_type: "co2 sensor".into(),
                room_id: Some(room_id.into()),
                status: "on".into(),
                settings: DeviceSettings {
                    power: Some(true),
                    current_co2: Some(co2),
                    battery_level: Some(100),
                    ..Default::default()
                },
            },
        );
    }

    for (id, name, room_id) in [
        ("device-16", "Living Room Smoke Detector", "living-room"),
        ("device-17", "Kitchen Smoke Detector", "kitchen"),
        ("device-18", "Bedroom Smoke Detector", "bedroom"),
        ("device-19", "Office Smoke Detector", "office"),
    ] {
        append_seeded_device(
            &mut rooms,
            &mut devices,
            Device {
                id: id.into(),
                name: name.into(),
                device_type: "smoke detector".into(),
                room_id: Some(room_id.into()),
                status: "on".into(),
                settings: DeviceSettings {
                    power: Some(true),
                    smoke_detected: Some(false),
                    battery_level: Some(100),
                    ..Default::default()
                },
            },
        );
    }

    append_seeded_device(
        &mut rooms,
        &mut devices,
        Device {
            id: "device-20".into(),
            name: "Kitchen Water Leak Sensor".into(),
            device_type: "water leak sensor".into(),
            room_id: Some("kitchen".into()),
            status: "on".into(),
            settings: DeviceSettings {
                power: Some(true),
                water_leak_detected: Some(false),
                battery_level: Some(100),
                ..Default::default()
            },
        },
    );

    let desired_temperature_by_room = devices
        .iter()
        .filter_map(|device| {
            Some((
                device.room_id.as_ref()?.clone(),
                device.settings.target_temperature?,
            ))
        })
        .collect();

    HomeData {
        rooms,
        devices,
        next_device_id: 21,
        next_room_id: 1,
        next_scene_id: 1,
        scenes: Vec::new(),
        heating_hold_until_by_room: HashMap::new(),
        lighting_hold_until_by_room: HashMap::new(),
        heating_ai_room_ids: HashSet::new(),
        lighting_ai_room_ids: HashSet::new(),
        desired_temperature_by_room,
        target_change_source_by_room: HashMap::new(),
        energy_price_per_kwh: 0.25,
        active_demo_scenario: None,
        local_time: 12 * 60,
        time_override: None,
        outdoor_temperature: simulated_outdoor_temperature(12 * 60, 0),
        temperature_history: Vec::new(),
        history_path: None,
        home_state_path: None,
    }
}

#[tauri::command]
pub fn get_home_snapshot(
    local_time: String,
    state: State<'_, HomeState>,
) -> Result<HomeSnapshot, String> {
    let mut data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;
    let now = current_timestamp()?;
    let day_index = now.div_euclid(SECONDS_PER_DAY);
    data.set_system_time(&local_time, day_index)?;
    data.advance_simulation(now);
    data.apply_ai_predictions(now)?;
    data.apply_due_scenes(now, day_index)?;
    let training_examples = data.record_climate_history(now)?;
    crate::model::record_environment_samples(
        training_examples
            .into_iter()
            .map(|example| crate::model::ClimateTrainingSample {
                room_id: example.room_id,
                ambient_temperature: example.temperature,
                outdoor_temperature: example.outdoor_temperature,
                humidity: example.humidity,
                time_of_day: example.time_of_day,
                desired_temperature: example.desired_temperature,
            })
            .collect(),
    )?;

    data.persist_configuration()?;
    Ok(data.snapshot())
}

#[tauri::command]
pub fn get_temperature_history(
    room_id: String,
    hours: u16,
    state: State<'_, HomeState>,
) -> Result<Vec<TemperatureSample>, String> {
    let data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;
    if !data.rooms.iter().any(|room| room.id == room_id) {
        return Err("The selected room does not exist.".into());
    }
    if !matches!(hours, 6 | 24 | HISTORY_GRAPH_MAX_HOURS) {
        return Err("History range must be 6 hours, 24 hours, or 7 days.".into());
    }
    let since = current_timestamp()? - i64::from(hours) * 60 * 60;
    Ok(data.temperature_history(&room_id, since))
}

#[tauri::command]
pub fn add_device(input: NewDevice, state: State<'_, HomeState>) -> Result<Device, String> {
    let mut data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;
    let device = data.add_device(input)?;
    data.persist_configuration()?;
    Ok(device)
}

#[tauri::command]
pub fn add_room(name: String, state: State<'_, HomeState>) -> Result<Room, String> {
    let mut data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;
    let room = data.add_room(name)?;
    data.persist_configuration()?;
    Ok(room)
}

#[tauri::command]
pub fn rename_room(
    room_id: String,
    name: String,
    state: State<'_, HomeState>,
) -> Result<Room, String> {
    let mut data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;
    let room = data.rename_room(&room_id, name)?;
    data.persist_configuration()?;
    Ok(room)
}

#[tauri::command]
pub fn delete_room(room_id: String, state: State<'_, HomeState>) -> Result<HomeSnapshot, String> {
    let mut data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;
    let snapshot = data.delete_room(&room_id)?;
    data.persist_configuration()?;
    Ok(snapshot)
}

#[tauri::command]
pub fn reorder_rooms(
    room_ids: Vec<String>,
    state: State<'_, HomeState>,
) -> Result<Vec<Room>, String> {
    let mut data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;
    let rooms = data.reorder_rooms(room_ids)?;
    data.persist_configuration()?;
    Ok(rooms)
}

#[tauri::command]
pub fn delete_device(
    device_id: String,
    state: State<'_, HomeState>,
) -> Result<HomeSnapshot, String> {
    let mut data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;
    let snapshot = data.delete_device(&device_id)?;
    data.persist_configuration()?;
    Ok(snapshot)
}

#[tauri::command]
pub fn move_device(
    device_id: String,
    room_id: Option<String>,
    state: State<'_, HomeState>,
) -> Result<Device, String> {
    let mut data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;
    let device = data.move_device(&device_id, room_id)?;
    data.persist_configuration()?;
    Ok(device)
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
    let (index, updated, training_example, light_training_example) =
        data.prepare_device_update(&device_id, updates)?;
    let manual_setpoint_room_id = training_example
        .as_ref()
        .map(|example| example.room_id.clone());

    if let Some(example) = training_example {
        crate::model::record_action(
            example.room_id,
            example.humidity,
            example.time_of_day,
            example.desired_temperature,
        )?;
    }

    if let Some(example) = light_training_example {
        crate::model::record_light_action(
            example.room_id,
            example.time_of_day,
            example.brightness,
            example.color,
        )?;
    }

    data.commit_device_update(index, updated.clone(), manual_setpoint_room_id);
    data.persist_configuration()?;
    Ok(updated)
}

#[tauri::command]
pub fn set_ai_automation(
    enabled: bool,
    state: State<'_, HomeState>,
) -> Result<HomeSnapshot, String> {
    let now = current_timestamp()?;
    let mut data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;

    if enabled {
        let room_ids: HashSet<_> = data.rooms.iter().map(|room| room.id.clone()).collect();
        data.heating_ai_room_ids = room_ids.clone();
        data.lighting_ai_room_ids = room_ids;
    } else {
        data.heating_ai_room_ids.clear();
        data.lighting_ai_room_ids.clear();
    }
    data.apply_ai_predictions(now)?;
    data.persist_configuration()?;
    Ok(data.snapshot())
}

#[tauri::command]
pub fn set_room_ai_automation(
    room_id: String,
    category: String,
    enabled: bool,
    state: State<'_, HomeState>,
) -> Result<HomeSnapshot, String> {
    let now = current_timestamp()?;
    let mut data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;
    if !data.rooms.iter().any(|room| room.id == room_id) {
        return Err("The selected room does not exist.".into());
    }
    let category_rooms = match category.as_str() {
        "heating" => &mut data.heating_ai_room_ids,
        "lighting" => &mut data.lighting_ai_room_ids,
        _ => return Err("Unknown AI category.".into()),
    };
    if enabled {
        category_rooms.insert(room_id);
    } else {
        category_rooms.remove(&room_id);
    }
    data.apply_ai_predictions(now)?;
    data.persist_configuration()?;
    Ok(data.snapshot())
}

#[tauri::command]
pub fn enable_heating_ai_everywhere(state: State<'_, HomeState>) -> Result<HomeSnapshot, String> {
    let now = current_timestamp()?;
    let mut data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;
    data.heating_ai_room_ids = data.rooms.iter().map(|room| room.id.clone()).collect();
    data.apply_ai_predictions(now)?;
    data.persist_configuration()?;
    Ok(data.snapshot())
}

#[tauri::command]
pub fn enable_all_ai_everywhere(state: State<'_, HomeState>) -> Result<HomeSnapshot, String> {
    let now = current_timestamp()?;
    let mut data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;
    let room_ids: HashSet<_> = data.rooms.iter().map(|room| room.id.clone()).collect();
    data.heating_ai_room_ids = room_ids.clone();
    data.lighting_ai_room_ids = room_ids;
    data.apply_ai_predictions(now)?;
    data.persist_configuration()?;
    Ok(data.snapshot())
}

#[tauri::command]
pub fn set_time_override(
    time: Option<String>,
    local_time: String,
    state: State<'_, HomeState>,
) -> Result<HomeSnapshot, String> {
    let now = current_timestamp()?;
    let day_index = now.div_euclid(SECONDS_PER_DAY);
    let mut data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;
    data.set_time_override(time, &local_time, day_index)?;
    data.apply_ai_predictions(now)?;
    data.persist_configuration()?;
    Ok(data.snapshot())
}

#[tauri::command]
pub fn create_scene(
    name: String,
    schedule: Option<SceneSchedule>,
    state: State<'_, HomeState>,
) -> Result<Scene, String> {
    let mut data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;
    let scene = data.create_scene(name, schedule)?;
    data.persist_configuration()?;
    Ok(scene)
}

#[tauri::command]
pub fn activate_scene(
    scene_id: String,
    state: State<'_, HomeState>,
) -> Result<HomeSnapshot, String> {
    let now = current_timestamp()?;
    let mut data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;
    let (training_examples, light_training_examples) = data.apply_scene(&scene_id, now)?;
    for example in training_examples {
        crate::model::record_action(
            example.room_id,
            example.humidity,
            example.time_of_day,
            example.desired_temperature,
        )?;
    }
    for example in light_training_examples {
        crate::model::record_light_action(
            example.room_id,
            example.time_of_day,
            example.brightness,
            example.color,
        )?;
    }
    data.persist_configuration()?;
    Ok(data.snapshot())
}

#[tauri::command]
pub fn delete_scene(scene_id: String, state: State<'_, HomeState>) -> Result<HomeSnapshot, String> {
    let mut data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;
    let previous_count = data.scenes.len();
    data.scenes.retain(|scene| scene.id != scene_id);
    if data.scenes.len() == previous_count {
        return Err("The selected scene does not exist.".into());
    }
    data.persist_configuration()?;
    Ok(data.snapshot())
}

#[tauri::command]
pub fn set_room_ai_hold(
    room_id: String,
    category: String,
    duration_minutes: u16,
    state: State<'_, HomeState>,
) -> Result<HomeSnapshot, String> {
    let now = current_timestamp()?;
    let mut data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;
    data.set_room_ai_hold(&room_id, &category, duration_minutes, now)?;
    data.apply_ai_predictions(now)?;
    data.persist_configuration()?;
    Ok(data.snapshot())
}

#[tauri::command]
pub fn set_energy_price(
    price_per_kwh: f32,
    state: State<'_, HomeState>,
) -> Result<HomeSnapshot, String> {
    if !price_per_kwh.is_finite() || !(0.0..=1000.0).contains(&price_per_kwh) {
        return Err("Energy price must be between 0 and 1000 per kWh.".into());
    }
    let mut data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;
    data.energy_price_per_kwh = price_per_kwh;
    data.persist_configuration()?;
    Ok(data.snapshot())
}

#[tauri::command]
pub fn set_demo_scenario(
    scenario: Option<String>,
    state: State<'_, HomeState>,
) -> Result<HomeSnapshot, String> {
    let mut data = state
        .data
        .lock()
        .map_err(|_| "Home data is temporarily unavailable.".to_string())?;
    data.set_demo_scenario(scenario)?;
    Ok(data.snapshot())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_rooms_reference_devices_in_their_room() {
        let home = seed_home();

        assert_eq!(home.rooms.len(), 4);
        assert_eq!(home.devices.len(), 20);
        for room in &home.rooms {
            for device_id in &room.device_ids {
                let device = home.devices.iter().find(|device| &device.id == device_id);
                assert!(device.is_some());
                assert_eq!(device.unwrap().room_id, Some(room.id.clone()));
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
                room_id: Some("living-room".into()),
            })
            .unwrap();
        assert_eq!(device.id, "device-21");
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
            room_id: Some("missing-room".into()),
        });

        assert!(result.is_err());
        assert_eq!(home.devices.len(), 20);
    }

    #[test]
    fn moving_device_updates_both_room_membership_lists() {
        let mut home = seed_home();
        let (index, device, _, _) = home
            .prepare_device_update(
                "device-1",
                DeviceSettingsUpdate {
                    room_id: Some("bedroom".into()),
                    ..Default::default()
                },
            )
            .unwrap();

        home.commit_device_update(index, device, None);

        assert!(!home.rooms[0].device_ids.iter().any(|id| id == "device-1"));
        assert!(home.rooms[2].device_ids.iter().any(|id| id == "device-1"));
        assert_eq!(home.devices[0].room_id.as_deref(), Some("bedroom"));
    }

    #[test]
    fn moving_device_to_unknown_room_does_not_change_membership() {
        let home = seed_home();
        let result = home.prepare_device_update(
            "device-1",
            DeviceSettingsUpdate {
                room_id: Some("missing-room".into()),
                ..Default::default()
            },
        );

        assert!(result.is_err());
        assert!(home.rooms[0].device_ids.iter().any(|id| id == "device-1"));
        assert_eq!(home.devices[0].room_id.as_deref(), Some("living-room"));
    }

    #[test]
    fn moving_device_to_unassigned_removes_room_membership() {
        let mut home = seed_home();

        let moved = home.move_device("device-1", None).unwrap();

        assert_eq!(moved.room_id, None);
        assert!(home
            .rooms
            .iter()
            .all(|room| !room.device_ids.contains(&"device-1".into())));
    }

    #[test]
    fn adding_device_without_room_keeps_it_unassigned() {
        let mut home = seed_home();
        let device = home
            .add_device(NewDevice {
                name: "Unassigned Sensor".into(),
                device_type: "sensor".into(),
                room_id: None,
            })
            .unwrap();

        assert_eq!(device.room_id, None);
        assert_eq!(home.devices.len(), 21);
        assert!(home
            .rooms
            .iter()
            .all(|room| !room.device_ids.contains(&device.id)));
    }

    #[test]
    fn deleting_room_preserves_its_devices_as_unassigned() {
        let mut home = seed_home();

        let snapshot = home.delete_room("kitchen").unwrap();

        assert_eq!(snapshot.rooms.len(), 3);
        assert!(snapshot.rooms.iter().all(|room| room.id != "kitchen"));
        let coffee_maker = snapshot
            .devices
            .iter()
            .find(|device| device.id == "device-4")
            .unwrap();
        assert_eq!(coffee_maker.room_id, None);
        assert!(snapshot
            .devices
            .iter()
            .any(|device| device.id == "device-4"));
    }

    #[test]
    fn room_editor_operations_add_rename_and_reorder_rooms() {
        let mut home = seed_home();
        let created = home.add_room("  Sun Room  ".into()).unwrap();
        assert_eq!(created.name, "Sun Room");

        let renamed = home.rename_room(&created.id, "Garden Room".into()).unwrap();
        assert_eq!(renamed.name, "Garden Room");

        let room_ids = vec![
            "office".into(),
            "bedroom".into(),
            "kitchen".into(),
            "living-room".into(),
            created.id,
        ];
        let reordered = home.reorder_rooms(room_ids).unwrap();
        assert_eq!(reordered[0].id, "office");
        assert_eq!(reordered[4].name, "Garden Room");
    }

    #[test]
    fn room_name_and_order_validation_reject_invalid_updates() {
        let mut home = seed_home();
        assert!(home.add_room(" living room ".into()).is_err());
        assert!(home.reorder_rooms(vec!["living-room".into()]).is_err());
        assert_eq!(home.rooms.len(), 4);
    }

    #[test]
    fn saved_home_configuration_round_trips_rooms_ai_settings_and_scenes() {
        let test_dir = std::env::temp_dir().join(format!(
            "haven-home-test-{}-{}",
            std::process::id(),
            current_timestamp().unwrap()
        ));
        fs::create_dir_all(&test_dir).unwrap();
        let home_path = test_dir.join("home_state.json");
        let mut home = seed_home();
        home.home_state_path = Some(home_path.clone());
        let room = home.add_room("Reading Room".into()).unwrap();
        home.heating_ai_room_ids.insert(room.id.clone());
        home.target_change_source_by_room
            .insert(room.id.clone(), "scene".into());
        home.energy_price_per_kwh = 0.42;
        home.create_scene("Evening".into(), None).unwrap();
        home.persist_configuration().unwrap();
        home.rename_room(&room.id, "Library".into()).unwrap();
        home.persist_configuration().unwrap();

        let saved: PersistedHome = serde_json::from_slice(&fs::read(&home_path).unwrap()).unwrap();
        let mut restored = seed_home();
        restored.restore_configuration(saved).unwrap();

        assert!(restored.rooms.iter().any(|room| room.name == "Library"));
        assert!(restored.heating_ai_room_ids.contains(&room.id));
        assert_eq!(
            restored.target_change_source_by_room.get(&room.id),
            Some(&"scene".to_string())
        );
        assert_eq!(restored.energy_price_per_kwh, 0.42);
        assert_eq!(restored.scenes.len(), 1);
        fs::remove_file(home_path).unwrap();
        fs::remove_dir(test_dir).unwrap();
    }

    #[test]
    fn scheduled_scene_runs_once_per_day_and_holds_affected_ai() {
        let mut home = seed_home();
        let day_index: i64 = 20_000;
        let weekday = (day_index + 4).rem_euclid(7) as u8;
        let scene = home
            .create_scene(
                "Morning".into(),
                Some(SceneSchedule {
                    time: "07:30".into(),
                    days: vec![weekday],
                }),
            )
            .unwrap();
        home.local_time = 7 * 60 + 30;
        home.devices[0].settings.brightness = Some(0);
        home.devices[0].settings.power = Some(false);

        home.apply_due_scenes(1_000, day_index).unwrap();
        assert_eq!(home.devices[0].settings.brightness, Some(72));
        assert_eq!(
            home.lighting_hold_until_by_room.get("living-room"),
            Some(&4_600)
        );
        assert_eq!(
            home.scenes
                .iter()
                .find(|item| item.id == scene.id)
                .unwrap()
                .last_triggered_day,
            Some(day_index)
        );

        home.devices[0].settings.brightness = Some(0);
        home.apply_due_scenes(1_100, day_index).unwrap();
        assert_eq!(home.devices[0].settings.brightness, Some(0));
    }

    #[test]
    fn demo_scenarios_override_snapshot_without_changing_saved_sensor_data() {
        let mut home = seed_home();

        home.set_demo_scenario(Some("smoke-alarm".into())).unwrap();
        let scenario_snapshot = home.snapshot();
        let simulated_smoke = scenario_snapshot
            .devices
            .iter()
            .find(|device| device.settings.smoke_detected.is_some())
            .unwrap();
        assert_eq!(simulated_smoke.settings.smoke_detected, Some(true));
        assert_eq!(
            home.devices
                .iter()
                .find(|device| device.id == simulated_smoke.id)
                .unwrap()
                .settings
                .smoke_detected,
            Some(false)
        );

        home.set_demo_scenario(None).unwrap();
        assert_eq!(
            home.snapshot()
                .devices
                .iter()
                .find(|device| device.id == simulated_smoke.id)
                .unwrap()
                .settings
                .smoke_detected,
            Some(false)
        );
    }

    #[test]
    fn deleting_device_removes_it_from_the_home_and_room() {
        let mut home = seed_home();

        let snapshot = home.delete_device("device-1").unwrap();

        assert_eq!(snapshot.devices.len(), 19);
        assert!(!snapshot.rooms[0].device_ids.contains(&"device-1".into()));
    }

    #[test]
    fn simulation_moves_temperature_and_humidity_toward_targets() {
        let mut home = seed_home();
        let humidifier = home
            .devices
            .iter_mut()
            .find(|device| device.id == "device-9")
            .unwrap();
        humidifier.settings.power = Some(true);
        humidifier.settings.target_humidity = Some(52);

        home.advance_simulation(0);

        let living_room = home
            .devices
            .iter()
            .find(|device| device.id == "device-2")
            .unwrap();
        let outdoor = home.outdoor_temperature;
        let living_expected =
            move_temperature_toward(20.5, 21.0) + (outdoor - 20.5) * OUTDOOR_EXCHANGE_RATE;
        assert!(
            (living_room.settings.current_temperature.unwrap() - living_expected).abs() < 0.001
        );
        assert_eq!(living_room.settings.current_humidity, Some(47));

        let bedroom = home
            .devices
            .iter()
            .find(|device| device.id == "device-6")
            .unwrap();
        let bedroom_expected =
            move_temperature_toward(18.5, 19.0) + (outdoor - 18.5) * OUTDOOR_EXCHANGE_RATE;
        assert!((bedroom.settings.current_temperature.unwrap() - bedroom_expected).abs() < 0.001);
        assert_eq!(bedroom.settings.current_humidity, Some(60));
    }

    #[test]
    fn outdoor_temperature_peaks_near_twenty_five_at_noon_and_varies_by_day() {
        let first_day_noon = simulated_outdoor_temperature(720, 1_000);
        let second_day_noon = simulated_outdoor_temperature(720, 1_001);
        let night = simulated_outdoor_temperature(0, 1_000);

        assert!((22.5..=27.5).contains(&first_day_noon));
        assert!((22.5..=27.5).contains(&second_day_noon));
        assert_ne!(first_day_noon, second_day_noon);
        assert!(night < 11.0);
    }

    #[test]
    fn heat_simulation_continues_smoothly_near_setpoint() {
        assert!((move_temperature_toward(20.98, 21.0) - 20.981).abs() < 0.0001);
    }

    #[test]
    fn outdoor_temperature_changes_the_thermostat_heat_load() {
        let mut cold_home = seed_home();
        let mut warm_home = seed_home();
        cold_home.outdoor_temperature = 8.0;
        warm_home.outdoor_temperature = 25.0;

        for _ in 0..240 {
            cold_home.advance_simulation(0);
            warm_home.advance_simulation(0);
        }

        let cold_room_temperature = cold_home
            .devices
            .iter()
            .find(|device| device.id == "device-2")
            .unwrap()
            .settings
            .current_temperature
            .unwrap();
        let warm_room_temperature = warm_home
            .devices
            .iter()
            .find(|device| device.id == "device-2")
            .unwrap()
            .settings
            .current_temperature
            .unwrap();

        assert!(cold_room_temperature < 20.2);
        assert!(warm_room_temperature > 21.1);
    }

    #[test]
    fn climate_history_is_sampled_minutely_for_each_room() {
        let mut home = seed_home();

        let initial_samples = home.record_climate_history(1_000).unwrap();
        assert_eq!(initial_samples.len(), 4);
        let living_sample = home
            .temperature_history
            .iter()
            .find(|sample| sample.room_id == "living-room")
            .unwrap();
        assert_eq!(living_sample.target_temperature, Some(21.0));
        assert!(living_sample.estimated_power_watts > 1_200.0);
        assert_eq!(living_sample.estimated_energy_wh, 0.0);
        assert!(home.record_climate_history(1_059).unwrap().is_empty());
        assert_eq!(home.temperature_history.len(), 4);

        assert_eq!(home.record_climate_history(1_060).unwrap().len(), 4);
        assert_eq!(home.temperature_history.len(), 8);
        assert_eq!(home.temperature_history("kitchen", 0).len(), 2);
        assert!(
            home.temperature_history
                .iter()
                .filter(|sample| sample.room_id == "living-room")
                .last()
                .unwrap()
                .estimated_energy_wh
                > 20.0
        );

        assert_eq!(home.record_climate_history(1_120).unwrap().len(), 4);
    }

    #[test]
    fn disabled_preference_ai_uses_saved_preference_not_controller_output() {
        let mut home = seed_home();
        home.desired_temperature_by_room
            .insert("living-room".into(), 22.0);

        let desired = home
            .desired_temperature_for_room("living-room", 55.0, 1_200, Some(27.5))
            .unwrap();

        assert_eq!(desired, 22.0);
    }

    #[test]
    fn every_room_has_co2_and_smoke_sensors() {
        let home = seed_home();

        for room in &home.rooms {
            assert!(home.devices.iter().any(|device| {
                device.room_id.as_deref() == Some(room.id.as_str())
                    && device.device_type == "co2 sensor"
                    && device.settings.current_co2.is_some()
            }));
            assert!(home.devices.iter().any(|device| {
                device.room_id.as_deref() == Some(room.id.as_str())
                    && device.device_type == "smoke detector"
                    && device.settings.smoke_detected == Some(false)
            }));
        }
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
    fn manual_temperature_updates_current_reading_trains_and_disables_room_ai() {
        let mut home = seed_home();
        home.set_time_override(Some("20:15".into()), "14:00", 0)
            .unwrap();
        home.heating_ai_room_ids.insert("living-room".into());
        home.lighting_ai_room_ids.insert("living-room".into());
        let (index, updated, training_example, _) = home
            .prepare_device_update(
                "device-2",
                DeviceSettingsUpdate {
                    target_temperature: Some(22.0),
                    ..Default::default()
                },
            )
            .unwrap();

        assert_eq!(updated.settings.target_temperature, Some(22.0));
        assert_eq!(updated.settings.current_temperature, Some(20.5));
        let example = training_example.unwrap();
        assert_eq!(example.room_id, "living-room");
        assert_eq!(example.temperature, 20.5);
        assert_eq!(
            example.outdoor_temperature,
            f64::from(home.outdoor_temperature)
        );
        assert_eq!(example.humidity, 48.0);
        assert_eq!(example.time_of_day, 1_215);
        assert_eq!(example.desired_temperature, 22.0);

        home.commit_device_update(index, updated, Some("living-room".into()));
        assert!(!home.heating_ai_room_ids.contains("living-room"));
        assert_eq!(
            home.desired_temperature_by_room.get("living-room"),
            Some(&22.0)
        );
        assert!(home.lighting_ai_room_ids.contains("living-room"));
        assert_eq!(
            home.target_change_source_by_room.get("living-room"),
            Some(&"manual".to_string())
        );
        home.record_climate_history(1_000).unwrap();
        let sample = home
            .temperature_history
            .iter()
            .find(|sample| sample.room_id == "living-room")
            .unwrap();
        assert_eq!(sample.target_change_source.as_deref(), Some("manual"));
        assert!(!home
            .target_change_source_by_room
            .contains_key("living-room"));
    }

    #[test]
    fn manual_light_update_trains_percent_and_color_at_local_time() {
        let mut home = seed_home();
        home.set_time_override(Some("19:30".into()), "14:00", 0)
            .unwrap();
        home.heating_ai_room_ids.insert("living-room".into());
        home.lighting_ai_room_ids.insert("living-room".into());
        let (index, updated, _, light_example) = home
            .prepare_device_update(
                "device-1",
                DeviceSettingsUpdate {
                    brightness: Some(38),
                    color: Some("#26a1f2".into()),
                    ..Default::default()
                },
            )
            .unwrap();

        let example = light_example.unwrap();
        assert_eq!(example.time_of_day, 1_170);
        assert_eq!(example.brightness, 38);
        assert_eq!(example.color, "#26A1F2");
        assert_eq!(updated.settings.power, Some(true));
        home.commit_device_update(index, updated, None);
        assert!(home.heating_ai_room_ids.contains("living-room"));
        assert!(!home.lighting_ai_room_ids.contains("living-room"));
    }

    #[test]
    fn changing_light_color_enables_only_when_brightness_is_nonzero() {
        let mut home = seed_home();
        let (_, bright_lamp, _, _) = home
            .prepare_device_update(
                "device-5",
                DeviceSettingsUpdate {
                    color: Some("#336699".into()),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(bright_lamp.settings.power, Some(true));

        let dark_lamp = home
            .devices
            .iter_mut()
            .find(|device| device.id == "device-1")
            .unwrap();
        dark_lamp.settings.brightness = Some(0);
        dark_lamp.settings.power = Some(false);
        let (_, updated_dark_lamp, _, _) = home
            .prepare_device_update(
                "device-1",
                DeviceSettingsUpdate {
                    color: Some("#663399".into()),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(updated_dark_lamp.settings.power, Some(false));
    }

    #[test]
    fn global_ai_status_requires_every_room_and_tracks_new_rooms() {
        let mut home = seed_home();
        assert!(!home.snapshot().automation_enabled);

        for room in &home.rooms {
            home.heating_ai_room_ids.insert(room.id.clone());
            home.lighting_ai_room_ids.insert(room.id.clone());
        }
        assert!(home.snapshot().automation_enabled);

        let new_room = home.add_room("Studio".into()).unwrap();
        assert!(home.heating_ai_room_ids.contains(&new_room.id));
        assert!(home.lighting_ai_room_ids.contains(&new_room.id));
        assert!(home.snapshot().automation_enabled);
    }

    #[test]
    fn app_clock_accepts_only_valid_local_times() {
        let mut home = seed_home();
        home.set_time_override(Some("06:45".into()), "14:12", 0)
            .unwrap();

        assert_eq!(home.snapshot().local_time, "06:45");
        assert_eq!(home.snapshot().time_override.as_deref(), Some("06:45"));
        assert!(home
            .set_time_override(Some("25:10".into()), "14:13", 0)
            .is_err());
        assert_eq!(home.snapshot().local_time, "06:45");
    }

    #[test]
    fn power_humidity_and_blind_position_updates_are_applied() {
        let home = seed_home();
        let (_, lamp, _, _) = home
            .prepare_device_update(
                "device-1",
                DeviceSettingsUpdate {
                    power: Some(false),
                    brightness: Some(84),
                    ..Default::default()
                },
            )
            .unwrap();
        let (_, humidifier, _, _) = home
            .prepare_device_update(
                "device-9",
                DeviceSettingsUpdate {
                    power: Some(true),
                    target_humidity: Some(52),
                    ..Default::default()
                },
            )
            .unwrap();
        let (_, blinds, _, _) = home
            .prepare_device_update(
                "device-8",
                DeviceSettingsUpdate {
                    position: Some(80),
                    ..Default::default()
                },
            )
            .unwrap();

        assert_eq!(lamp.status, "on");
        assert_eq!(lamp.settings.power, Some(true));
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
