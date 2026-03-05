//! Main Tauri application entry point

// Import necessary modules
mod inference;
mod scanner;
mod api;
mod config;

use tauri::Manager;
use log::{info, error};

fn main() {
    env_logger::init();
    info!("Starting 32gbvramtest Tauri application");

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            // Inference API endpoints
            api::chat::chat_completions,
            api::models::list_models,
            
            // Scanner functions
            scanner::scan_system_drive,
            scanner::get_model_registry,
            
            // Config functions
            config::toggle::set_inference_mode,
            config::toggle::get_inference_mode,
            config::models::load_model_config,
            config::models::save_model_config,
        ])
        .setup(|app| {
            // Initialize the system scanner on startup
            let app_handle = app.handle();
            
            // Spawn background task to scan for models
            tauri::async_runtime::spawn(async move {
                if let Err(e) = scanner::scan_system_drive(app_handle).await {
                    error!("Failed to scan system drive: {}", e);
                }
            });
            
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}