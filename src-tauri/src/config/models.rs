// Model configuration management

use crate::inference::model_loader::ModelMetadata;
use serde::{Deserialize, Serialize};
use std::fs;
use tauri::Manager;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelConfig {
    pub current_model: String,
    pub models: Vec<ModelMetadata>,
}

impl Default for ModelConfig {
    fn default() -> Self {
        Self {
            current_model: "".to_string(),
            models: vec![],
        }
    }
}

#[tauri::command]
pub async fn load_model_config(app_handle: tauri::AppHandle) -> Result<ModelConfig, String> {
    let config_path = app_handle.path().app_dir().unwrap().join("model_config.json");
    
    if !config_path.exists() {
        return Ok(ModelConfig::default());
    }
    
    let content = fs::read_to_string(&config_path).map_err(|e| e.to_string())?;
    let config: ModelConfig = serde_json::from_str(&content).map_err(|e| e.to_string())?;
    
    Ok(config)
}

#[tauri::command]
pub async fn save_model_config(config: ModelConfig, app_handle: tauri::AppHandle) -> Result<(), String> {
    let config_path = app_handle.path().app_dir().unwrap().join("model_config.json");
    
    let content = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
    fs::write(config_path, content).map_err(|e| e.to_string())?;
    
    Ok(())
}
