use crate::entropy::{EntropyCollector, EntropyData};
use crate::generator::{
    GenerationError, MemorableOptions, MemorablePasswordGenerator, PasswordGenerator,
    PasswordOptions,
};
use crate::strength::{StrengthCalculator, StrengthResult};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::State;

// Application state
pub struct AppState {
    pub password_generator: Mutex<PasswordGenerator>,
    pub memorable_generator: Mutex<MemorablePasswordGenerator>,
    pub entropy_collector: Mutex<EntropyCollector>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            password_generator: Mutex::new(PasswordGenerator::new()),
            memorable_generator: Mutex::new(MemorablePasswordGenerator::new()),
            entropy_collector: Mutex::new(EntropyCollector::new()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationResult {
    pub password: String,
    pub strength: StrengthResult,
    pub generation_time_ms: u128,
}

/// Generate a random password
#[tauri::command]
pub fn generate_password(
    options: PasswordOptions,
    state: State<AppState>,
) -> Result<GenerationResult, String> {
    let start = std::time::Instant::now();

    let mut generator = state
        .password_generator
        .lock()
        .map_err(|e| format!("Failed to lock generator: {}", e))?;

    let password = generator
        .generate(&options)
        .map_err(|e| format!("Generation failed: {}", e))?;

    let strength = StrengthCalculator::calculate_strength(&password);
    let generation_time_ms = start.elapsed().as_millis();

    Ok(GenerationResult {
        password,
        strength,
        generation_time_ms,
    })
}

/// Generate a memorable password
#[tauri::command]
pub fn generate_memorable_password(
    options: MemorableOptions,
    state: State<AppState>,
) -> Result<GenerationResult, String> {
    let start = std::time::Instant::now();

    let mut generator = state
        .memorable_generator
        .lock()
        .map_err(|e| format!("Failed to lock generator: {}", e))?;

    let password = generator
        .generate(&options)
        .map_err(|e| format!("Generation failed: {}", e))?;

    let strength = StrengthCalculator::calculate_strength(&password);
    let generation_time_ms = start.elapsed().as_millis();

    Ok(GenerationResult {
        password,
        strength,
        generation_time_ms,
    })
}

/// Calculate password strength
#[tauri::command]
pub fn calculate_strength(password: String) -> StrengthResult {
    StrengthCalculator::calculate_strength(&password)
}

/// Collect entropy for visualization
#[tauri::command]
pub fn collect_entropy_visualization(state: State<AppState>) -> Result<EntropyData, String> {
    let mut collector = state
        .entropy_collector
        .lock()
        .map_err(|e| format!("Failed to lock collector: {}", e))?;

    Ok(collector.collect_entropy())
}
