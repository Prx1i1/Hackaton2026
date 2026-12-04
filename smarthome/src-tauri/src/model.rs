use rill_ml::{
    models::{LinearRegression, LinearRegressionConfig},
    optim::{Optimizer, SgdConfig},
    pipeline::RegressionPipeline,
    preprocessing::StandardScaler,
    OnlineRegressor,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

const FEATURE_COUNT: usize = 2;
const DEFAULT_SAMPLE_WEIGHT: u16 = 1;
const USER_ACTION_WEIGHT: u16 = 64;
const MAX_SAMPLE_WEIGHT: u16 = 128;

fn build_features(temp: f64, humidity: f64) -> Vec<f64> {
    vec![temp, humidity]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Sample {
    features: Vec<f64>,
    target: f64,
    #[serde(default = "default_sample_weight")]
    weight: u16,
}

fn default_sample_weight() -> u16 {
    DEFAULT_SAMPLE_WEIGHT
}

// ========== Bazowy zbiór danych dla jednego pomieszczenia ==========
// Format: (temperatura bieżąca, wilgotność, temperatura ustawiona przez użytkownika)
// Obejmuje typowe scenariusze: użytkownik podnosi temperaturę, gdy jest zimno; obniża, gdy jest gorąco;
// przy wysokiej wilgotności preferuje nieco niższą temperaturę itp.
const BASE_DATASET: &[(f64, f64, f64)] = &[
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

fn base_samples() -> Vec<Sample> {
    BASE_DATASET
        .iter()
        .map(|&(t, h, set)| Sample {
            features: build_features(t, h),
            target: set,
            weight: DEFAULT_SAMPLE_WEIGHT,
        })
        .collect()
}

// ========== Model pojedynczego pomieszczenia ==========
struct RoomModel {
    pipeline: RegressionPipeline<StandardScaler, LinearRegression>,
    samples: Vec<Sample>,
}

impl RoomModel {
    fn new() -> Self {
        let scaler = StandardScaler::new(FEATURE_COUNT).unwrap();
        let mut sgd = SgdConfig::default();
        sgd.learning_rate = 0.01;
        sgd.l2 = 0.0;
        let optimizer = Optimizer::sgd(FEATURE_COUNT, sgd).unwrap();
        let mut lr_config = LinearRegressionConfig::default();
        lr_config.optimizer = optimizer;
        let regression = LinearRegression::new(FEATURE_COUNT, lr_config).unwrap();
        let pipeline = RegressionPipeline::new(scaler, regression).unwrap();
        RoomModel {
            pipeline,
            samples: Vec::new(),
        }
    }

    /// Odtworzenie modelu z podanego zestawu próbek (używane przy inicjalizacji i resecie)
    fn from_samples(samples: Vec<Sample>) -> Self {
        let mut room = RoomModel::new();
        for sample in &samples {
            for _ in 0..sample.weight.clamp(1, MAX_SAMPLE_WEIGHT) {
                let _ = room.pipeline.learn(&sample.features, sample.target);
            }
        }
        room.samples = samples;
        room
    }

    fn learn(&mut self, features: &[f64], target: f64, weight: u16) -> Result<(), String> {
        let weight = weight.clamp(1, MAX_SAMPLE_WEIGHT);
        for _ in 0..weight {
            self.pipeline
                .learn(features, target)
                .map_err(|e| format!("Błąd uczenia: {:?}", e))?;
        }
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

// ========== Menedżer globalny ==========
pub struct ModelManager {
    rooms: HashMap<String, RoomModel>,
    data_path: PathBuf,
    base_room_id: String,
}

impl ModelManager {
    pub fn new(data_dir: PathBuf) -> Self {
        let data_path = data_dir.join("room_training_data.json");
        let base_room_id = "default".to_string();
        let mut manager = ModelManager {
            rooms: HashMap::new(),
            data_path,
            base_room_id,
        };
        manager.load_from_disk();
        manager
    }

    pub fn record_user_action(
        &mut self,
        room_id: &str,
        temp: f64,
        humidity: f64,
        user_setpoint: f64,
    ) -> Result<(), String> {
        let features = build_features(temp, humidity);
        let room = self
            .rooms
            .entry(room_id.to_string())
            .or_insert_with(|| RoomModel::from_samples(base_samples()));
        room.learn(&features, user_setpoint, USER_ACTION_WEIGHT)?;
        self.save_to_disk();
        Ok(())
    }

    pub fn predict_setpoint(&self, room_id: &str, temp: f64, humidity: f64) -> Result<f64, String> {
        let features = build_features(temp, humidity);

        let own = match self.rooms.get(room_id) {
            Some(room) if !room.samples.is_empty() => room.predict_raw(&features)?,
            _ => {
                let others: Vec<f64> = self
                    .rooms
                    .iter()
                    .filter(|(id, _)| id.as_str() != room_id)
                    .filter_map(|(_, room)| {
                        if room.samples.is_empty() {
                            None
                        } else {
                            room.predict_raw(&features).ok()
                        }
                    })
                    .collect();
                if others.is_empty() {
                    return Ok(temp);
                }
                others.iter().sum::<f64>() / others.len() as f64
            }
        };

        let mut prior_sum = 0.0;
        let mut prior_count = 0usize;
        for (id, room) in &self.rooms {
            if id == room_id || room.samples.is_empty() {
                continue;
            }
            if let Ok(p) = room.predict_raw(&features) {
                prior_sum += p;
                prior_count += 1;
            }
        }

        let final_pred = if prior_count > 0 {
            let prior = prior_sum / prior_count as f64;
            own * 0.85 + prior * 0.15
        } else {
            own
        };

        Ok(final_pred)
    }

    /// Reset bieżącego zbioru danych do stanu bazowego (zachowuje tylko wbudowane próbki)
    pub fn reset_to_base(&mut self, room_id: Option<&str>) -> Result<(), String> {
        let target = room_id.unwrap_or(&self.base_room_id).to_string();
        let room = RoomModel::from_samples(base_samples());
        self.rooms.insert(target, room);
        self.save_to_disk();
        Ok(())
    }

    /// Reset wszystkich pomieszczeń do stanu bazowego
    pub fn reset_all_to_base(&mut self) -> Result<(), String> {
        self.rooms.clear();
        self.rooms.insert(
            self.base_room_id.clone(),
            RoomModel::from_samples(base_samples()),
        );
        self.save_to_disk();
        Ok(())
    }

    fn save_to_disk(&self) {
        let mut all_data: HashMap<String, Vec<Sample>> = HashMap::new();
        for (id, room) in &self.rooms {
            if !room.samples.is_empty() {
                all_data.insert(id.clone(), room.samples.clone());
            }
        }
        if let Ok(json) = serde_json::to_string_pretty(&all_data) {
            let _ = fs::write(&self.data_path, json);
        }
    }

    fn load_from_disk(&mut self) {
        // Jeśli plik nie istnieje, zainicjalizuj domyślne pomieszczenie danymi bazowymi
        let content = match fs::read_to_string(&self.data_path) {
            Ok(c) => c,
            Err(_) => {
                self.rooms.insert(
                    self.base_room_id.clone(),
                    RoomModel::from_samples(base_samples()),
                );
                self.save_to_disk();
                return;
            }
        };

        let all_data: HashMap<String, Vec<Sample>> = match serde_json::from_str(&content) {
            Ok(d) => d,
            Err(_) => {
                self.rooms.insert(
                    self.base_room_id.clone(),
                    RoomModel::from_samples(base_samples()),
                );
                return;
            }
        };

        for (room_id, samples) in all_data {
            let room = RoomModel::from_samples(samples);
            self.rooms.insert(room_id, room);
        }

        // Upewnij się, że domyślne pomieszczenie istnieje
        if !self.rooms.contains_key(&self.base_room_id) {
            self.rooms.insert(
                self.base_room_id.clone(),
                RoomModel::from_samples(base_samples()),
            );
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
    temperature: f64,
    humidity: f64,
    user_setpoint: f64,
) -> Result<(), String> {
    get_manager()
        .lock()
        .map_err(|e| e.to_string())?
        .record_user_action(&room_id, temperature, humidity, user_setpoint)
}

#[tauri::command]
pub fn predict_temperature(
    room_id: String,
    temperature: f64,
    humidity: f64,
) -> Result<f64, String> {
    get_manager()
        .lock()
        .map_err(|e| e.to_string())?
        .predict_setpoint(&room_id, temperature, humidity)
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
    }

    #[test]
    fn manually_set_temperature_is_recorded_with_high_weight() {
        let features = build_features(20.0, 45.0);
        let mut room = RoomModel::from_samples(base_samples());
        let before = room.predict_raw(&features).unwrap();
        room.learn(&features, 29.0, USER_ACTION_WEIGHT).unwrap();
        let after = room.predict_raw(&features).unwrap();

        assert_eq!(room.samples.last().unwrap().weight, USER_ACTION_WEIGHT);
        assert!(after > before);
        assert!((29.0 - after) < (29.0 - before));
    }
}
