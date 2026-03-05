// Drive scanning functionality for model discovery

use crate::inference::model_loader::{ModelMetadata, scan_models_in_directory};
use std::fs;
use std::path::{Path, PathBuf};

pub fn scan_drive(drive: &str) -> Vec<ModelMetadata> {
    let mut models = Vec::new();
    
    // Check if drive exists
    if !Path::new(drive).exists() {
        return models;
    }
    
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
            let mut dir_models = scan_models_in_directory(ai_dir);
            models.append(&mut dir_models);
        }
    }
    
    // Scan for GGUF files directly on the drive
    scan_drive_for_gguf_files(drive, &mut models);
    
    models
}

fn scan_drive_for_gguf_files(root: &str, models: &mut Vec<ModelMetadata>) {
    let root_path = Path::new(root);
    
    if !root_path.exists() {
        return;
    }
    
    // Walk through all directories recursively
    for entry in fs::read_dir(root_path).unwrap_or_default() {
        if let Ok(entry) = entry {
            let path = entry.path();
            
            if path.is_dir() {
                scan_drive_for_gguf_files(&path.to_string_lossy(), models);
            } else if let Some(ext) = path.extension() {
                if ext.to_string_lossy().to_lowercase() == "gguf" {
                    if let Ok(metadata) = ModelMetadata::from_file(&path.to_string_lossy()) {
                        models.push(metadata);
                    }
                }
            }
        }
    }
}
