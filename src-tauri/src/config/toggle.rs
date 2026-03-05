// External/Internal inference mode toggle

use crate::config::{AppConfig, InferenceMode};
use serde::{Deserialize, Serialize};
use std::fs;
use tauri::Manager;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToggleState {
    pub mode: InferenceMode,
    pub last_model_path: String,
}

impl Default for ToggleState {
    fn default() -> Self {
        Self {
            mode: InferenceMode::Internal,
            last_model_path: "".to_string(),
        }
    }
}

#[tauri::command]
pub async fn set_inference_mode(mode: InferenceMode, app_handle: tauri::AppHandle) -> Result<(), String> {
    // Update the configuration file
    let config_path = app_handle.path().app_dir().unwrap().join("config.json");
    
    let mut config = AppConfig::default();
    if config_path.exists() {
        let content = fs::read_to_string(&config_path).map_err(|e| e.to_string())?;
        config = serde_json::from_str(&content).map_err(|e| e.to_string())?;
    }
    
    config.inference_mode = mode;
    
    let content = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
    fs::write(config_path, content).map_err(|e| e.to_string())?;
    
    Ok(())
}

#[tauri::command]
pub async fn get_inference_mode(app_handle: tauri::AppHandle) -> Result<InferenceMode, String> {
    let config_path = app_handle.path().app_dir().unwrap().join("config.json");
    
    if !config_path.exists() {
        return Ok(InferenceMode::Internal);
    }
    
    let content = fs::read_to_string(&config_path).map_err(|e| e.to_string())?;
    let config: AppConfig = serde_json::from_str(&content).map_err(|e| e.to_string())?;
    
    Ok(config.inference_mode)
}
