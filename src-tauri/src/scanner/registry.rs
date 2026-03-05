// Model registry management

use crate::inference::model_loader::ModelMetadata;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelRegistry {
    pub models: Vec<ModelMetadata>,
    pub last_updated: String,
}

impl ModelRegistry {
    pub fn new() -> Self {
        Self {
            models: vec![],
            last_updated: chrono::Utc::now().to_rfc3339(),
        }
    }
    
    pub fn save_to_file(&self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        let content = serde_json::to_string_pretty(self)?;
        fs::write(path, content)?;
        Ok(())
    }
    
    pub fn load_from_file(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        if !Path::new(path).exists() {
            return Ok(Self::new());
        }
        
        let content = fs::read_to_string(path)?;
        let registry: Self = serde_json::from_str(&content)?;
        Ok(registry)
    }
    
    pub fn add_model(&mut self, model: ModelMetadata) {
        // Check if model already exists
        if !self.models.iter().any(|m| m.path == model.path) {
            self.models.push(model);
        }
    }
    
    pub fn remove_model(&mut self, path: &str) {
        self.models.retain(|m| m.path != path);
    }
    
    pub fn get_models_by_category(&self, category: &str) -> Vec<&ModelMetadata> {
        self.models
            .iter()
            .filter(|model| model.capabilities.contains(&category.to_string()))
            .collect()
    }
}
