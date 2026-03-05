// Configuration management module

pub mod toggle;
pub mod models;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub inference_mode: InferenceMode,
    pub model_path: String,
    pub api_base_url: String,
    pub temperature: f32,
    pub max_tokens: usize,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum InferenceMode {
    External,
    Internal,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            inference_mode: InferenceMode::Internal,
            model_path: "".to_string(),
            api_base_url: "http://localhost:1235/v1".to_string(),
            temperature: 0.7,
            max_tokens: 2048,
        }
    }
}
