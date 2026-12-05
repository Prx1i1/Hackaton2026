use rill_ml::{
    OnlineRegressor, WeightedOnlineRegressor,
    models::{LinearRegression, LinearRegressionConfig},
    optim::{Optimizer, SgdConfig},
    pipeline::RegressionPipeline,
    preprocessing::StandardScaler,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

const PREFERENCE_FEATURE_COUNT: usize = 3;
const CONTROLLER_FEATURE_COUNT: usize = 6;
const LIGHT_FEATURE_COUNT: usize = 2;
const DEFAULT_SAMPLE_WEIGHT: u16 = 1;
const USER_ACTION_WEIGHT: u16 = 64;
const MAX_SAMPLE_WEIGHT: u16 = 128;
const MIN_THERMOSTAT_SETPOINT: f64 = 16.0;
const MAX_THERMOSTAT_SETPOINT: f64 = 30.0;
const HEAT_SIMULATION_RATE: f64 = 0.05;
const OUTDOOR_EXCHANGE_RATE: f64 = 0.004;
type RegressionPipelineModel = RegressionPipeline<StandardScaler, LinearRegression>;
const LEGACY_BASE_DATASET: &[(f64, f64, f64)] = &[
    (18.0, 40.0, 22.0),
    (18.0, 55.0, 22.5),
    (19.0, 45.0, 22.0),
    (19.5, 60.0, 22.0),
    (20.0, 50.0, 22.0),
    (20.0, 65.0, 21.5),
    (20.5, 55.0, 21.5),
    (21.0, 45.0, 21.5),
    (21.0, 60.0, 21.0),
    (21.5, 50.0, 21.5),
    (22.0, 40.0, 22.0),
    (22.0, 55.0, 22.0),
    (22.0, 70.0, 21.0),
    (22.5, 50.0, 22.5),
    (23.0, 45.0, 22.5),
    (23.0, 60.0, 22.0),
    (23.5, 55.0, 22.5),
    (24.0, 50.0, 23.0),
    (24.0, 65.0, 22.5),
    (24.5, 55.0, 23.0),
    (25.0, 45.0, 23.5),
    (25.0, 60.0, 23.0),
    (26.0, 50.0, 24.0),
    (26.0, 70.0, 23.5),
    (27.0, 55.0, 24.5),
];

fn time_features(time_of_day: u16) -> [f64; 2] {
    let angle = f64::from(time_of_day % 1_440) * std::f64::consts::TAU / 1_440.0;
    [angle.sin(), angle.cos()]
}

fn preference_features(humidity: f64, time_of_day: u16) -> Vec<f64> {
    let [time_sin, time_cos] = time_features(time_of_day);
    vec![humidity, time_sin, time_cos]
}

fn controller_features(
    ambient_temperature: f64,
    outdoor_temperature: f64,
    desired_temperature: f64,
    humidity: f64,
    time_of_day: u16,
) -> Vec<f64> {
    let [time_sin, time_cos] = time_features(time_of_day);
    vec![
        ambient_temperature,
        outdoor_temperature,
        desired_temperature,
        humidity,
        time_sin,
        time_cos,
    ]
}

fn target_controller_setpoint(
    ambient_temperature: f64,
    outdoor_temperature: f64,
    desired_temperature: f64,
) -> f64 {
    (ambient_temperature
        + (desired_temperature
            - ambient_temperature
            - OUTDOOR_EXCHANGE_RATE * (outdoor_temperature - ambient_temperature))
            / HEAT_SIMULATION_RATE)
        .clamp(MIN_THERMOSTAT_SETPOINT, MAX_THERMOSTAT_SETPOINT)
}

fn build_pipeline(feature_count: usize) -> RegressionPipelineModel {
    let scaler = StandardScaler::new(feature_count).unwrap();
    let mut sgd = SgdConfig::default();
    sgd.learning_rate = 0.01;
    sgd.l2 = 0.0;
    let optimizer = Optimizer::sgd(feature_count, sgd).unwrap();
    let mut lr_config = LinearRegressionConfig::default();
    lr_config.optimizer = optimizer;
    let regression = LinearRegression::new(feature_count, lr_config).unwrap();
    RegressionPipeline::new(scaler, regression).unwrap()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Sample {
    features: Vec<f64>,
    target: f64,
    #[serde(default = "default_sample_weight")]
    weight: u16,
}

pub struct ClimateTrainingSample {
    pub ambient_temperature: f64,
    pub outdoor_temperature: f64,
    pub humidity: f64,
    pub time_of_day: u16,
    pub desired_temperature: f64,
}

fn default_sample_weight() -> u16 {
    DEFAULT_SAMPLE_WEIGHT
}

const BASE_DATASET: (f64, f64) = (45.0, 20.0);

fn base_samples() -> Vec<Sample> {
    let (humidity, setpoint) = BASE_DATASET;
    vec![Sample {
        features: preference_features(humidity, 720),
        target: setpoint,
        weight: DEFAULT_SAMPLE_WEIGHT,
    }]
}

fn is_legacy_base_sample(sample: &Sample) -> bool {
    if sample.weight != DEFAULT_SAMPLE_WEIGHT {
        return false;
    }
    LEGACY_BASE_DATASET
        .iter()
        .any(|(temperature, humidity, target)| {
            sample.target == *target
                && sample.features.first() == Some(temperature)
                && sample.features.get(1) == Some(humidity)
        })
}

// ========== Model pojedynczego pomieszczenia ==========
struct RoomModel {
    pipeline: RegressionPipelineModel,
    samples: Vec<Sample>,
}

impl RoomModel {
    fn new(feature_count: usize) -> Self {
        RoomModel {
            pipeline: build_pipeline(feature_count),
            samples: Vec::new(),
        }
    }

    fn from_preference_samples(samples: Vec<Sample>) -> Self {
        let mut room = RoomModel::new(PREFERENCE_FEATURE_COUNT);
        let samples: Vec<_> = samples
            .into_iter()
            .filter(|sample| !is_legacy_base_sample(sample))
            .collect();
        let mut samples = if samples.is_empty() {
            base_samples()
        } else {
            samples
        };
        for sample in &mut samples {
            match sample.features.len() {
                2 => {
                    sample.features = preference_features(sample.features[1], 720);
                }
                3 => {}
                4 => {
                    sample.features =
                        vec![sample.features[1], sample.features[2], sample.features[3]];
                }
                5 => {
                    sample.features =
                        vec![sample.features[2], sample.features[3], sample.features[4]];
                }
                _ => {}
            }
            let _ = room.pipeline.learn_weighted(
                &sample.features,
                sample.target,
                f64::from(sample.weight.clamp(1, MAX_SAMPLE_WEIGHT)),
            );
        }
        room.samples = samples;
        room
    }

    fn from_controller_samples(samples: Vec<Sample>) -> Self {
        let mut room = RoomModel::new(CONTROLLER_FEATURE_COUNT);
        for sample in &samples {
            let _ = room.pipeline.learn_weighted(
                &sample.features,
                sample.target,
                f64::from(sample.weight.clamp(1, MAX_SAMPLE_WEIGHT)),
            );
        }
        room.samples = samples;
        room
    }

    fn learn(&mut self, features: &[f64], target: f64, weight: u16) -> Result<(), String> {
        let weight = weight.clamp(1, MAX_SAMPLE_WEIGHT);
        self.pipeline
            .learn_weighted(features, target, f64::from(weight))
            .map_err(|e| format!("Błąd uczenia: {:?}", e))?;
        self.samples.push(Sample {
            features: features.to_vec(),
            target,
            weight,
        });
        Ok(())
    }

    fn predict_raw(&self, features: &[f64]) -> Result<f64, String> {
        self.pipeline
            .predict(features)
            .map_err(|e| format!("Błąd przewidywania: {:?}", e))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct LightSample {
    features: Vec<f64>,
    brightness: u8,
    color: [f64; 3],
    #[serde(default = "default_sample_weight")]
    weight: u16,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LightPrediction {
    pub brightness: u8,
    pub color: String,
}

fn parse_color(color: &str) -> Result<[f64; 3], String> {
    let value = color.strip_prefix('#').unwrap_or(color);
    if value.len() != 6 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("Light color must be a six-digit hex color.".into());
    }
    let mut channels = [0.0; 3];
    for (index, channel) in channels.iter_mut().enumerate() {
        let start = index * 2;
        *channel = u8::from_str_radix(&value[start..start + 2], 16)
            .map_err(|_| "Light color must be a six-digit hex color.".to_string())?
            as f64;
    }
    Ok(channels)
}

fn format_color(channels: [f64; 3]) -> String {
    let [red, green, blue] = channels.map(|value| value.round().clamp(0.0, 255.0) as u8);
    format!("#{red:02X}{green:02X}{blue:02X}")
}

fn base_light_samples() -> Vec<LightSample> {
    [
        (0, 12, "#FFB36B"),
        (360, 20, "#FFE0B2"),
        (540, 72, "#FFF4E5"),
        (720, 82, "#FFF8EE"),
        (1_020, 72, "#FFF0DC"),
        (1_200, 42, "#FFD09A"),
        (1_380, 15, "#FFB36B"),
    ]
    .into_iter()
    .map(|(time, brightness, color)| LightSample {
        features: time_features(time).to_vec(),
        brightness,
        color: parse_color(color).expect("Built-in light color must be valid."),
        weight: DEFAULT_SAMPLE_WEIGHT,
    })
    .collect()
}

struct LightRoomModel {
    brightness: RegressionPipelineModel,
    colors: [RegressionPipelineModel; 3],
    samples: Vec<LightSample>,
}

impl LightRoomModel {
    fn new() -> Self {
        Self {
            brightness: build_pipeline(LIGHT_FEATURE_COUNT),
            colors: std::array::from_fn(|_| build_pipeline(LIGHT_FEATURE_COUNT)),
            samples: Vec::new(),
        }
    }

    fn from_samples(samples: Vec<LightSample>) -> Self {
        let mut model = Self::new();
        let samples = if samples.is_empty() {
            base_light_samples()
        } else {
            samples
        };
        for sample in &samples {
            let _ = model.learn_sample(sample);
        }
        model.samples = samples;
        model
    }

    fn learn_sample(&mut self, sample: &LightSample) -> Result<(), String> {
        let weight = sample.weight.clamp(1, MAX_SAMPLE_WEIGHT);
        for _ in 0..weight {
            self.brightness
                .learn(&sample.features, f64::from(sample.brightness))
                .map_err(|error| format!("Could not train light level model: {error:?}"))?;
            for (pipeline, target) in self.colors.iter_mut().zip(sample.color) {
                pipeline
                    .learn(&sample.features, target)
                    .map_err(|error| format!("Could not train light color model: {error:?}"))?;
            }
        }
        Ok(())
    }

    fn learn(&mut self, time_of_day: u16, brightness: u8, color: &str) -> Result<(), String> {
        let sample = LightSample {
            features: time_features(time_of_day).to_vec(),
            brightness,
            color: parse_color(color)?,
            weight: USER_ACTION_WEIGHT,
        };
        self.learn_sample(&sample)?;
        self.samples.push(sample);
        Ok(())
    }

    fn predict(&self, time_of_day: u16) -> Result<LightPrediction, String> {
        let features = time_features(time_of_day);
        let brightness = self
            .brightness
            .predict(&features)
            .map_err(|error| format!("Could not predict light level: {error:?}"))?;
        let channels = self
            .colors
            .iter()
            .map(|pipeline| {
                pipeline
                    .predict(&features)
                    .map_err(|error| format!("Could not predict light color: {error:?}"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        if !brightness.is_finite() || channels.iter().any(|channel| !channel.is_finite()) {
            return Err("The light model returned an invalid prediction.".into());
        }
        Ok(LightPrediction {
            brightness: brightness.round().clamp(0.0, 100.0) as u8,
            color: format_color([channels[0], channels[1], channels[2]]),
        })
    }
}

// ========== Menedżer globalny ==========
pub struct ModelManager {
    rooms: HashMap<String, RoomModel>,
    controller: Option<RoomModel>,
    lights: HashMap<String, LightRoomModel>,
    data_path: PathBuf,
    controller_data_path: PathBuf,
    light_data_path: PathBuf,
    base_room_id: String,
}

impl ModelManager {
    pub fn new(data_dir: PathBuf) -> Self {
        let data_path = data_dir.join("room_training_data.json");
        let controller_data_path = data_dir.join("thermostat_controller_data.json");
        let light_data_path = data_dir.join("light_training_data.json");
        let base_room_id = "default".to_string();
        let mut manager = ModelManager {
            rooms: HashMap::new(),
            controller: None,
            lights: HashMap::new(),
            data_path,
            controller_data_path,
            light_data_path,
            base_room_id,
        };
        manager.load_from_disk();
        manager.load_controllers_from_disk();
        manager.load_light_data();
        manager
    }

    pub fn record_user_action(
        &mut self,
        room_id: &str,
        humidity: f64,
        time_of_day: u16,
        user_setpoint: f64,
    ) -> Result<(), String> {
        let features = preference_features(humidity, time_of_day);
        let room = self
            .rooms
            .entry(room_id.to_string())
            .or_insert_with(|| RoomModel::from_preference_samples(base_samples()));
        room.learn(&features, user_setpoint, USER_ACTION_WEIGHT)?;
        self.save_to_disk()?;
        Ok(())
    }

    pub fn record_environment_samples(
        &mut self,
        samples: &[ClimateTrainingSample],
    ) -> Result<(), String> {
        for sample in samples {
            let features = controller_features(
                sample.ambient_temperature,
                sample.outdoor_temperature,
                sample.desired_temperature,
                sample.humidity,
                sample.time_of_day,
            );
            let target = target_controller_setpoint(
                sample.ambient_temperature,
                sample.outdoor_temperature,
                sample.desired_temperature,
            );
            let controller = self
                .controller
                .get_or_insert_with(|| RoomModel::new(CONTROLLER_FEATURE_COUNT));
            controller.learn(&features, target, DEFAULT_SAMPLE_WEIGHT)?;
        }
        if !samples.is_empty() {
            self.save_controllers_to_disk()?;
        }
        Ok(())
    }

    pub fn predict_desired_temperature(
        &self,
        room_id: &str,
        humidity: f64,
        time_of_day: u16,
    ) -> Result<f64, String> {
        let features = preference_features(humidity, time_of_day);
        match self.rooms.get(room_id) {
            Some(room) if !room.samples.is_empty() => {
                let prediction = room.predict_raw(&features)?;
                if prediction.is_finite() {
                    Ok(prediction.clamp(MIN_THERMOSTAT_SETPOINT, MAX_THERMOSTAT_SETPOINT))
                } else {
                    Err("The preference model returned an invalid prediction.".into())
                }
            }
            _ => Ok(BASE_DATASET.1),
        }
    }

    pub fn predict_thermostat_setpoint(
        &self,
        ambient_temperature: f64,
        outdoor_temperature: f64,
        desired_temperature: f64,
        humidity: f64,
        time_of_day: u16,
    ) -> Result<f64, String> {
        let fallback = target_controller_setpoint(
            ambient_temperature,
            outdoor_temperature,
            desired_temperature,
        );
        let Some(controller) = self.controller.as_ref().filter(|model| !model.samples.is_empty())
        else {
            return Ok(fallback);
        };
        let features = controller_features(
            ambient_temperature,
            outdoor_temperature,
            desired_temperature,
            humidity,
            time_of_day,
        );
        let prediction = controller.predict_raw(&features)?;
        if !prediction.is_finite() {
            return Err("The thermostat controller returned an invalid prediction.".into());
        }
        Ok(prediction.clamp(MIN_THERMOSTAT_SETPOINT, MAX_THERMOSTAT_SETPOINT))
    }

    pub fn record_light_action(
        &mut self,
        room_id: &str,
        time_of_day: u16,
        brightness: u8,
        color: &str,
    ) -> Result<(), String> {
        let room = self
            .lights
            .entry(room_id.to_string())
            .or_insert_with(|| LightRoomModel::from_samples(Vec::new()));
        room.learn(time_of_day, brightness, color)?;
        self.save_light_data()?;
        Ok(())
    }

    pub fn predict_lighting(
        &mut self,
        room_id: &str,
        time_of_day: u16,
    ) -> Result<LightPrediction, String> {
        self.lights
            .entry(room_id.to_string())
            .or_insert_with(|| LightRoomModel::from_samples(Vec::new()))
            .predict(time_of_day)
    }

    /// Reset bieżącego zbioru danych do stanu bazowego (zachowuje tylko wbudowane próbki)
    pub fn reset_to_base(&mut self, room_id: Option<&str>) -> Result<(), String> {
        let target = room_id.unwrap_or(&self.base_room_id).to_string();
        let room = RoomModel::from_preference_samples(base_samples());
        self.rooms.insert(target.clone(), room);
        self.save_to_disk()?;
        Ok(())
    }

    /// Reset wszystkich pomieszczeń do stanu bazowego
    pub fn reset_all_to_base(&mut self) -> Result<(), String> {
        self.rooms.clear();
        self.rooms.insert(
            self.base_room_id.clone(),
            RoomModel::from_preference_samples(base_samples()),
        );
        self.save_to_disk()?;
        self.controller = None;
        self.save_controllers_to_disk()?;
        Ok(())
    }

    fn save_to_disk(&self) -> Result<(), String> {
        let mut all_data: HashMap<String, Vec<Sample>> = HashMap::new();
        for (id, room) in &self.rooms {
            if !room.samples.is_empty() {
                all_data.insert(id.clone(), room.samples.clone());
            }
        }
        let json = serde_json::to_string_pretty(&all_data)
            .map_err(|error| format!("Could not encode temperature training data: {error}"))?;
        fs::write(&self.data_path, json)
            .map_err(|error| format!("Could not save temperature training data: {error}"))
    }

    fn save_controllers_to_disk(&self) -> Result<(), String> {
        let samples = self
            .controller
            .as_ref()
            .map(|model| model.samples.as_slice())
            .unwrap_or_default();
        let json = serde_json::to_string_pretty(samples)
            .map_err(|error| format!("Could not encode thermostat controller data: {error}"))?;
        fs::write(&self.controller_data_path, json)
            .map_err(|error| format!("Could not save thermostat controller data: {error}"))
    }

    fn save_light_data(&self) -> Result<(), String> {
        let mut all_data: HashMap<String, Vec<LightSample>> = HashMap::new();
        for (id, model) in &self.lights {
            if !model.samples.is_empty() {
                all_data.insert(id.clone(), model.samples.clone());
            }
        }
        let json = serde_json::to_string_pretty(&all_data)
            .map_err(|error| format!("Could not encode lighting training data: {error}"))?;
        fs::write(&self.light_data_path, json)
            .map_err(|error| format!("Could not save lighting training data: {error}"))
    }

    fn load_light_data(&mut self) {
        let content = match fs::read_to_string(&self.light_data_path) {
            Ok(content) => content,
            Err(_) => return,
        };
        let all_data: HashMap<String, Vec<LightSample>> = match serde_json::from_str(&content) {
            Ok(data) => data,
            Err(_) => return,
        };
        for (room_id, samples) in all_data {
            self.lights
                .insert(room_id, LightRoomModel::from_samples(samples));
        }
    }

    fn load_from_disk(&mut self) {
        let content = match fs::read_to_string(&self.data_path) {
            Ok(c) => c,
            Err(_) => {
                self.rooms.insert(
                    self.base_room_id.clone(),
                    RoomModel::from_preference_samples(base_samples()),
                );
                return;
            }
        };

        let all_data: HashMap<String, Vec<Sample>> = match serde_json::from_str(&content) {
            Ok(d) => d,
            Err(_) => {
                self.rooms.insert(
                    self.base_room_id.clone(),
                    RoomModel::from_preference_samples(base_samples()),
                );
                return;
            }
        };

        for (room_id, samples) in all_data {
            let room = RoomModel::from_preference_samples(samples);
            self.rooms.insert(room_id, room);
        }

        if !self.rooms.contains_key(&self.base_room_id) {
            self.rooms.insert(
                self.base_room_id.clone(),
                RoomModel::from_preference_samples(base_samples()),
            );
        }
    }

    fn load_controllers_from_disk(&mut self) {
        let Ok(content) = fs::read_to_string(&self.controller_data_path) else {
            return;
        };
        let samples = match serde_json::from_str::<Vec<Sample>>(&content) {
            Ok(samples) => samples,
            Err(_) => {
                let Ok(mut legacy_room_samples) =
                    serde_json::from_str::<HashMap<String, Vec<Sample>>>(&content)
                else {
                    return;
                };
                let mut room_ids: Vec<_> = legacy_room_samples.keys().cloned().collect();
                room_ids.sort();
                room_ids
                    .into_iter()
                    .flat_map(|room_id| legacy_room_samples.remove(&room_id).unwrap_or_default())
                    .collect()
            }
        };
        if !samples.is_empty() {
            self.controller = Some(RoomModel::from_controller_samples(samples));
        }
    }
}

// ========== Globalna instancja ==========
use std::sync::{Mutex, OnceLock};
static MANAGER: OnceLock<Mutex<ModelManager>> = OnceLock::new();

pub fn init_model(data_dir: PathBuf) {
    println!(
        "Inicjalizacja ModelManager z katalogiem danych: {:?}",
        data_dir
    );
    MANAGER.get_or_init(|| Mutex::new(ModelManager::new(data_dir)));
}

fn get_manager() -> &'static Mutex<ModelManager> {
    MANAGER
        .get()
        .expect("ModelManager nie został zainicjalizowany")
}

// ========== Polecenia Tauri ==========
#[tauri::command]
pub fn record_action(
    room_id: String,
    humidity: f64,
    time_of_day: u16,
    user_setpoint: f64,
) -> Result<(), String> {
    get_manager()
        .lock()
        .map_err(|e| e.to_string())?
        .record_user_action(&room_id, humidity, time_of_day, user_setpoint)
}

pub fn record_environment_samples(samples: Vec<ClimateTrainingSample>) -> Result<(), String> {
    get_manager()
        .lock()
        .map_err(|error| error.to_string())?
        .record_environment_samples(&samples)
}

#[tauri::command]
pub fn predict_desired_temperature(
    room_id: String,
    humidity: f64,
    time_of_day: u16,
) -> Result<f64, String> {
    get_manager()
        .lock()
        .map_err(|e| e.to_string())?
        .predict_desired_temperature(&room_id, humidity, time_of_day)
}

#[tauri::command]
pub fn predict_thermostat_setpoint(
    ambient_temperature: f64,
    outdoor_temperature: f64,
    desired_temperature: f64,
    humidity: f64,
    time_of_day: u16,
) -> Result<f64, String> {
    get_manager()
        .lock()
        .map_err(|error| error.to_string())?
        .predict_thermostat_setpoint(
            ambient_temperature,
            outdoor_temperature,
            desired_temperature,
            humidity,
            time_of_day,
        )
}

#[tauri::command]
pub fn record_light_action(
    room_id: String,
    time_of_day: u16,
    brightness: u8,
    color: String,
) -> Result<(), String> {
    get_manager()
        .lock()
        .map_err(|error| error.to_string())?
        .record_light_action(&room_id, time_of_day, brightness, &color)
}

#[tauri::command]
pub fn predict_lighting(room_id: String, time_of_day: u16) -> Result<LightPrediction, String> {
    get_manager()
        .lock()
        .map_err(|error| error.to_string())?
        .predict_lighting(&room_id, time_of_day)
}

/// Reset danych określonego pomieszczenia do stanu bazowego
#[tauri::command]
pub fn reset_room_dataset(room_id: String) -> Result<(), String> {
    get_manager()
        .lock()
        .map_err(|e| e.to_string())?
        .reset_to_base(Some(&room_id))
}

/// Reset wszystkich pomieszczeń do stanu bazowego
#[tauri::command]
pub fn reset_all_datasets() -> Result<(), String> {
    get_manager()
        .lock()
        .map_err(|e| e.to_string())?
        .reset_all_to_base()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_training_samples_default_to_one_weight() {
        let sample: Sample =
            serde_json::from_str(r#"{"features":[20.0,45.0],"target":22.0}"#).unwrap();
        assert_eq!(sample.weight, DEFAULT_SAMPLE_WEIGHT);
        let migrated = RoomModel::from_preference_samples(vec![sample]);
        assert_eq!(migrated.samples[0].features[0], 45.0);
        assert!(migrated.samples[0].features[1].abs() < f64::EPSILON);
        assert_eq!(migrated.samples[0].features[2], -1.0);

        let previous_time_aware_sample = Sample {
            features: vec![20.0, 45.0, 0.0, 1.0],
            target: 22.0,
            weight: DEFAULT_SAMPLE_WEIGHT,
        };
        let migrated = RoomModel::from_preference_samples(vec![previous_time_aware_sample]);
        assert_eq!(migrated.samples[0].features, vec![45.0, 0.0, 1.0]);

        let current_time_aware_sample = Sample {
            features: vec![20.0, 25.0, 48.0, 0.0, 1.0],
            target: 22.0,
            weight: DEFAULT_SAMPLE_WEIGHT,
        };
        let migrated = RoomModel::from_preference_samples(vec![current_time_aware_sample]);
        assert_eq!(migrated.samples[0].features, vec![48.0, 0.0, 1.0]);

        let current_preference_sample = Sample {
            features: vec![48.0, 0.0, -1.0],
            target: 22.0,
            weight: DEFAULT_SAMPLE_WEIGHT,
        };
        let migrated = RoomModel::from_preference_samples(vec![current_preference_sample]);
        assert_eq!(migrated.samples[0].features, vec![48.0, 0.0, -1.0]);
    }

    #[test]
    fn heat_model_starts_with_one_twenty_degree_sample() {
        let samples = base_samples();

        assert_eq!(samples.len(), 1);
        assert_eq!(samples[0].features[0], BASE_DATASET.0);
        assert_eq!(samples[0].target, 20.0);
        assert_eq!(samples[0].weight, 1);
    }

    #[test]
    fn saved_legacy_baseline_is_replaced_by_single_default_sample() {
        let legacy_samples = LEGACY_BASE_DATASET
            .iter()
            .map(|(temperature, humidity, target)| Sample {
                features: vec![*temperature, *humidity],
                target: *target,
                weight: DEFAULT_SAMPLE_WEIGHT,
            })
            .collect();

        let legacy_time_aware_samples = LEGACY_BASE_DATASET
            .iter()
            .map(|(temperature, humidity, target)| {
                let [time_sin, time_cos] = time_features(720);
                Sample {
                    features: vec![*temperature, *humidity, time_sin, time_cos],
                    target: *target,
                    weight: DEFAULT_SAMPLE_WEIGHT,
                }
            })
            .collect();

        for saved_samples in [legacy_samples, legacy_time_aware_samples] {
            let migrated = RoomModel::from_preference_samples(saved_samples);

            assert_eq!(migrated.samples.len(), 1);
            assert_eq!(migrated.samples[0].features[0], BASE_DATASET.0);
            assert_eq!(migrated.samples[0].target, 20.0);
        }
    }

    #[test]
    fn manually_set_temperature_is_recorded_with_high_weight() {
        let features = preference_features(45.0, 1_080);
        let mut room = RoomModel::from_preference_samples(base_samples());
        let before = room.predict_raw(&features).unwrap();
        room.learn(&features, 29.0, USER_ACTION_WEIGHT).unwrap();
        let after = room.predict_raw(&features).unwrap();

        assert_eq!(room.samples.last().unwrap().weight, USER_ACTION_WEIGHT);
        assert_eq!(room.samples.last().unwrap().features[0], 45.0);
        assert!(after > before);
        assert!((29.0 - after) < (29.0 - before));
    }

    #[test]
    fn high_manual_preference_remains_high_when_automatic_mode_is_enabled() {
        let mut manager = ModelManager {
            rooms: HashMap::new(),
            controller: None,
            lights: HashMap::new(),
            data_path: std::env::temp_dir().join(format!(
                "smarthome-preferences-test-{}.json",
                std::process::id()
            )),
            controller_data_path: PathBuf::from("unused-controllers.json"),
            light_data_path: PathBuf::from("unused-lights.json"),
            base_room_id: "default".into(),
        };
        manager
            .record_user_action("living-room", 48.0, 720, 29.0)
            .unwrap();

        let desired = manager
            .predict_desired_temperature("living-room", 48.0, 720)
            .unwrap();

        assert!(desired >= 27.0, "expected high setpoint, got {desired}");

        let saved_room =
            RoomModel::from_preference_samples(manager.rooms["living-room"].samples.clone());
        let restored = saved_room
            .predict_raw(&preference_features(48.0, 720))
            .unwrap();
        assert!(
            restored >= 27.0,
            "expected restored model to retain high setpoint, got {restored}"
        );
        fs::remove_file(manager.data_path).unwrap();
    }

    #[test]
    fn preference_model_uses_humidity_and_time_only() {
        let features = preference_features(48.0, 720);

        assert_eq!(features.len(), PREFERENCE_FEATURE_COUNT);
        assert_eq!(features[0], 48.0);
        assert!((features[1] - 0.0).abs() < f64::EPSILON);
        assert!((features[2] + 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn thermostat_controller_is_limited_by_setpoint_range() {
        assert_eq!(target_controller_setpoint(15.0, 5.0, 30.0), 30.0);
        assert_eq!(target_controller_setpoint(30.0, 30.0, 16.0), 16.0);
    }

    #[test]
    fn thermostat_controller_learns_separately_from_user_preferences() {
        let features = controller_features(18.0, 5.0, 21.0, 45.0, 360);
        let target = target_controller_setpoint(18.0, 5.0, 21.0);
        let mut controller = RoomModel::new(CONTROLLER_FEATURE_COUNT);
        controller
            .learn(&features, target, DEFAULT_SAMPLE_WEIGHT)
            .unwrap();

        assert_eq!(controller.samples.len(), 1);
        assert_eq!(controller.samples[0].features, features);
        assert!(controller.samples[0].target > 21.0);
    }

    #[test]
    fn thermostat_controller_is_shared_and_persisted_without_room_keys() {
        let controller_data_path = std::env::temp_dir().join(format!(
            "smarthome-shared-controller-test-{}.json",
            std::process::id()
        ));
        let mut manager = ModelManager {
            rooms: HashMap::new(),
            controller: None,
            lights: HashMap::new(),
            data_path: PathBuf::from("unused-preferences.json"),
            controller_data_path: controller_data_path.clone(),
            light_data_path: PathBuf::from("unused-lights.json"),
            base_room_id: "default".into(),
        };
        let samples = [
            ClimateTrainingSample {
                ambient_temperature: 18.0,
                outdoor_temperature: 5.0,
                humidity: 45.0,
                time_of_day: 360,
                desired_temperature: 21.0,
            },
            ClimateTrainingSample {
                ambient_temperature: 20.0,
                outdoor_temperature: 10.0,
                humidity: 50.0,
                time_of_day: 720,
                desired_temperature: 22.0,
            },
        ];

        manager.record_environment_samples(&samples).unwrap();
        assert_eq!(manager.controller.as_ref().unwrap().samples.len(), 2);

        let saved_samples: Vec<Sample> =
            serde_json::from_slice(&fs::read(&controller_data_path).unwrap()).unwrap();
        assert_eq!(saved_samples.len(), 2);

        let mut restored_manager = ModelManager {
            rooms: HashMap::new(),
            controller: None,
            lights: HashMap::new(),
            data_path: PathBuf::from("unused-preferences.json"),
            controller_data_path: controller_data_path.clone(),
            light_data_path: PathBuf::from("unused-lights.json"),
            base_room_id: "default".into(),
        };
        restored_manager.load_controllers_from_disk();
        assert_eq!(restored_manager.controller.as_ref().unwrap().samples.len(), 2);
        fs::remove_file(controller_data_path).unwrap();
    }

    #[test]
    fn legacy_per_room_controller_data_is_merged_into_shared_model() {
        let controller_data_path = std::env::temp_dir().join(format!(
            "smarthome-legacy-controller-test-{}.json",
            std::process::id()
        ));
        let legacy_data = serde_json::json!({
            "room-a": [{
                "features": [18.0, 5.0, 21.0, 45.0, 1.0, 0.0],
                "target": 24.0,
                "weight": 1
            }],
            "room-b": [{
                "features": [20.0, 10.0, 22.0, 50.0, 0.0, -1.0],
                "target": 26.0,
                "weight": 1
            }]
        });
        fs::write(&controller_data_path, legacy_data.to_string()).unwrap();
        let mut manager = ModelManager {
            rooms: HashMap::new(),
            controller: None,
            lights: HashMap::new(),
            data_path: PathBuf::from("unused-preferences.json"),
            controller_data_path: controller_data_path.clone(),
            light_data_path: PathBuf::from("unused-lights.json"),
            base_room_id: "default".into(),
        };

        manager.load_controllers_from_disk();

        assert_eq!(manager.controller.as_ref().unwrap().samples.len(), 2);
        manager.save_controllers_to_disk().unwrap();
        let migrated: Vec<Sample> =
            serde_json::from_slice(&fs::read(&controller_data_path).unwrap()).unwrap();
        assert_eq!(migrated.len(), 2);
        fs::remove_file(controller_data_path).unwrap();
    }

    #[test]
    fn manual_light_choices_train_brightness_and_color_by_time() {
        let mut model = LightRoomModel::from_samples(Vec::new());
        model.learn(1_080, 12, "#123456").unwrap();

        let prediction = model.predict(1_080).unwrap();
        let color = parse_color(&prediction.color).unwrap();

        assert!(prediction.brightness <= 20);
        assert!(color[0] < 80.0 && color[1] < 100.0 && color[2] < 120.0);
        assert_eq!(model.samples.last().unwrap().weight, USER_ACTION_WEIGHT);
    }

    #[test]
    fn time_features_wrap_at_midnight() {
        assert_eq!(time_features(0), time_features(1_440));
    }
}
