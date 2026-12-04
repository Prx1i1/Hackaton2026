use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use rill_ml::{
    models::{LinearRegression, LinearRegressionConfig},
    optim::{Optimizer, SgdConfig},
    pipeline::RegressionPipeline,
    preprocessing::StandardScaler,
    OnlineRegressor,
};

// ========== Definicja cech (późniejsze dodanie parametrów wystarczy rozszerzyć tutaj) ==========
// Kolejność musi być ściśle zsynchronizowana z FEATURE_COUNT i wektorem cech
const FEATURE_COUNT: usize = 2; // 0: bieżąca temperatura, 1: bieżąca wilgotność; później można dodać temperaturę zewnętrzną, porę dnia itp.

fn build_features(temp: f64, humidity: f64) -> Vec<f64> {
    vec![temp, humidity]
    // Po dodaniu parametrów zmień na: vec![temp, humidity, outdoor_temp, hour, ...]
}

// ========== Pojedynczy punkt danych ==========
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Sample {
    features: Vec<f64>,
    target: f64, // temperatura ustawiona przez użytkownika
}

// ========== Model pojedynczego pomieszczenia ==========
struct RoomModel {
    pipeline: RegressionPipeline<StandardScaler, LinearRegression>,
    samples: Vec<Sample>, // surowe dane, do późniejszego ponownego trenowania lub audytu
}

impl RoomModel {
    fn new() -> Self {
    let scaler = StandardScaler::new(FEATURE_COUNT).unwrap();

    // Poprawiono: najpierw default, potem zmiana pól
    let mut sgd = SgdConfig::default();
    sgd.learning_rate = 0.01;
    sgd.l2 = 0.0;

    let optimizer = Optimizer::sgd(FEATURE_COUNT, sgd).unwrap();

    // Poprawiono: to samo dotyczy LinearRegressionConfig
    let mut lr_config = LinearRegressionConfig::default();
    lr_config.optimizer = optimizer;

    let regression = LinearRegression::new(FEATURE_COUNT, lr_config).unwrap();
    let pipeline = RegressionPipeline::new(scaler, regression).unwrap();

    RoomModel {
        pipeline,
        samples: Vec::new(),
        }
    }

    fn learn(&mut self, features: &[f64], target: f64) -> Result<(), String> {
        self.samples.push(Sample {
            features: features.to_vec(),
            target,
        });
        self.pipeline
            .learn(features, target)
            .map_err(|e| format!("Błąd uczenia: {:?}", e))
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
}

impl ModelManager {
    pub fn new(data_dir: PathBuf) -> Self {
        let data_path = data_dir.join("room_training_data.json");
        let mut manager = ModelManager {
            rooms: HashMap::new(),
            data_path,
        };
        manager.load_from_disk();
        manager
    }

    /// Rejestracja nowej akcji użytkownika (automatyczne utworzenie pomieszczenia przy pierwszym wystąpieniu)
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
            .or_insert_with(RoomModel::new);
        room.learn(&features, user_setpoint)?;
        self.save_to_disk();
        Ok(())
    }

    /// Automatyczne przewidywanie temperatury dla określonego pomieszczenia (z niewielkim wpływem innych pomieszczeń)
    pub fn predict_setpoint(
        &self,
        room_id: &str,
        temp: f64,
        humidity: f64,
    ) -> Result<f64, String> {
        let features = build_features(temp, humidity);

        // 1. Własne przewidywanie bieżącego pomieszczenia
        let own = match self.rooms.get(room_id) {
            Some(room) if !room.samples.is_empty() => room.predict_raw(&features)?,
            _ => {
                // Brak danych w tym pomieszczeniu: użyj średniej z innych pomieszczeń jako wartości początkowej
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
                    return Ok(temp); // Całkowity brak danych: utrzymaj bieżącą temperaturę
                }
                others.iter().sum::<f64>() / others.len() as f64
            }
        };

        // 2. Przewidywania z innych pomieszczeń jako słabe wcześniejsze (waga 0.15)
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

    /// Zapis do pliku (JSON zawierający surowe dane wszystkich pomieszczeń)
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

    /// Wczytanie z pliku przy starcie i odtworzenie stanu modeli wszystkich pomieszczeń
    fn load_from_disk(&mut self) {
        let content = match fs::read_to_string(&self.data_path) {
            Ok(c) => c,
            Err(_) => return,
        };
        let all_data: HashMap<String, Vec<Sample>> = match serde_json::from_str(&content) {
            Ok(d) => d,
            Err(_) => return,
        };

        for (room_id, samples) in all_data {
            let mut room = RoomModel::new();
            for sample in &samples {
                let _ = room.pipeline.learn(&sample.features, sample.target);
            }
            room.samples = samples;
            self.rooms.insert(room_id, room);
        }
    }
}

// ========== Globalna instancja współdzielona z Tauri ==========
use std::sync::{Mutex, OnceLock};
static MANAGER: OnceLock<Mutex<ModelManager>> = OnceLock::new();

pub fn init_model(data_dir: PathBuf) {
    println!("Inicjalizacja ModelManager z katalogiem danych: {:?}", data_dir);
    MANAGER.get_or_init(|| Mutex::new(ModelManager::new(data_dir)));
}

fn get_manager() -> &'static Mutex<ModelManager> {
    println!("Pobieranie ModelManager");
    MANAGER.get().expect("ModelManager nie został zainicjalizowany")
}

// ========== Interfejs poleceń Tauri ==========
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