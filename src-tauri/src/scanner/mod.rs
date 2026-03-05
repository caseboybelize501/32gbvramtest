// System scanner module for model discovery

use crate::inference::model_loader::{ModelMetadata, scan_models_in_directory};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use tauri::Manager;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanProgress {
    pub scanned_drives: Vec<String>,
    pub total_files_found: usize,
    pub total_size_mb: u64,
    pub completed: bool,
}

pub async fn scan_system_drive(app_handle: tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let mut progress = ScanProgress {
        scanned_drives: vec![],
        total_files_found: 0,
        total_size_mb: 0,
        completed: false,
    };
    
    // Scan C: and D: drives
    let drives = vec!["C:".to_string(), "D:".to_string()];
    
    for drive in &drives {
        if Path::new(drive).exists() {
            progress.scanned_drives.push(drive.clone());
            
            // Scan common AI model directories
            let ai_dirs = vec![
                format!("{}\Models\LLM", drive),
                format!("{}\.lmstudio", drive),
                format!("{}\.ollama", drive),
                format!("{}\.cache", drive),
                format!("{}\.huggingface", drive),
                format!("{}\.modelscope", drive),
            ];
            
            for ai_dir in &ai_dirs {
                if Path::new(ai_dir).exists() {
                    let models = scan_models_in_directory(ai_dir);
                    progress.total_files_found += models.len();
                    
                    // Calculate total size
                    for model in &models {
                        progress.total_size_mb += model.size_mb;
                    }
                }
            }
        }
    }
    
    // Save registry to file
    let registry_path = app_handle.path().app_dir().unwrap().join("models.json");
    let registry_content = serde_json::to_string_pretty(&progress)?;
    fs::write(registry_path, registry_content)?;
    
    progress.completed = true;
    
    Ok(())
}

pub fn get_model_registry() -> Result<Vec<ModelMetadata>, Box<dyn std::error::Error>> {
    // This would read from the models.json file and return parsed metadata
    // For now, returning empty vec as placeholder
    Ok(vec![])
}
