// Inference engine module

pub mod llama;
pub mod model_loader;
pub mod gpu_backend;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceConfig {
    pub model_path: String,
    pub context_length: usize,
    pub gpu_layers: i32,
    pub threads: usize,
    pub batch_size: usize,
    pub flash_attention: bool,
    pub temperature: f32,
}

impl Default for InferenceConfig {
    fn default() -> Self {
        Self {
            model_path: String::new(),
            context_length: 4096,
            gpu_layers: 0,
            threads: 8,
            batch_size: 512,
            flash_attention: true,
            temperature: 0.7,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceResult {
    pub response: String,
    pub tokens_per_second: f32,
    pub vram_usage_mb: u64,
    pub prompt_tokens: usize,
    pub completion_tokens: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceStats {
    pub tokens_per_second: f32,
    pub vram_usage_mb: u64,
    pub avg_prompt_tokens: usize,
    pub avg_completion_tokens: usize,
}
