// /v1/models endpoint implementation

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelList {
    pub object: String,
    pub data: Vec<ModelData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelData {
    pub id: String,
    pub object: String,
    pub created: u64,
    pub owned_by: String,
}

#[tauri::command]
pub async fn list_models() -> Result<ModelList, String> {
    // In a real implementation, this would:
    // 1. Load available models from registry
    // 2. Return OpenAI-compatible model list
    
    let models = vec![
        ModelData {
            id: "32gbvramtest-local".to_string(),
            object: "model".to_string(),
            created: 1677652288,
            owned_by: "32gbvramtest".to_string(),
        },
        ModelData {
            id: "lmstudio-server".to_string(),
            object: "model".to_string(),
            created: 1677652288,
            owned_by: "lmstudio".to_string(),
        },
    ];
    
    let response = ModelList {
        object: "list".to_string(),
        data: models,
    };
    
    Ok(response)
}
