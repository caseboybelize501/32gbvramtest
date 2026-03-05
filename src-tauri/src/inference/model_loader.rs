// GGUF model loading and metadata extraction

use crate::inference::{InferenceConfig, InferenceResult};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelMetadata {
    pub path: String,
    pub size_mb: u64,
    pub quantization: String,
    pub parameters: String,
    pub capabilities: Vec<String>, // code, chat, vision, embedding, audio
    pub recommended_use_case: String,
    pub model_name: String,
}

impl ModelMetadata {
    pub fn new(path: &str) -> Self {
        let file = fs::metadata(path).unwrap_or_default();
        
        Self {
            path: path.to_string(),
            size_mb: file.len() / (1024 * 1024),
            quantization: "unknown".to_string(),
            parameters: "unknown".to_string(),
            capabilities: vec!["chat".to_string()], // Default to chat
            recommended_use_case: "general-purpose".to_string(),
            model_name: Path::new(path)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("unknown")
                .to_string(),
        }
    }
    
    pub fn from_file(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let mut metadata = Self::new(path);
        
        // Extract quantization type from filename
        if path.to_lowercase().contains("q4") {
            metadata.quantization = "Q4_K_M".to_string();
        } else if path.to_lowercase().contains("q5") {
            metadata.quantization = "Q5_K_M".to_string();
        } else if path.to_lowercase().contains("q8") {
            metadata.quantization = "Q8_0".to_string();
        }
        
        // Detect capabilities from filename
        let lower_path = path.to_lowercase();
        if lower_path.contains("code") || lower_path.contains("coder") || lower_path.contains("codestral") {
            metadata.capabilities.push("code".to_string());
        }
        if lower_path.contains("vision") || lower_path.contains("llava") || lower_path.contains("phi3") {
            metadata.capabilities.push("vision".to_string());
        }
        if lower_path.contains("whisper") || lower_path.contains("audio") {
            metadata.capabilities.push("audio".to_string());
        }
        
        // Set recommended use case
        if metadata.capabilities.contains(&"code".to_string()) {
            metadata.recommended_use_case = "coding assistance".to_string();
        } else if metadata.capabilities.contains(&"vision".to_string()) {
            metadata.recommended_use_case = "image analysis".to_string();
        }
        
        Ok(metadata)
    }
}

pub fn load_model_metadata(model_path: &str) -> Result<ModelMetadata, Box<dyn std::error::Error>> {
    ModelMetadata::from_file(model_path)
}

pub fn scan_models_in_directory(directory: &str) -> Vec<ModelMetadata> {
    let mut models = Vec::new();
    
    if let Ok(entries) = fs::read_dir(directory) {
        for entry in entries.flatten() {
            if let Some(extension) = entry.path().extension() {
                if extension.to_string_lossy().to_lowercase() == "gguf" {
                    if let Ok(metadata) = load_model_metadata(entry.path().to_str().unwrap()) {
                        models.push(metadata);
                    }
                }
            }
        }
    }
    
    models
}
