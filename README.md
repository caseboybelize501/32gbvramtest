# 32GB VRAM Test - QwenCode Local Inference Fork

A self-contained Tauri application that extends the QwenCode AI coding assistant with built-in local model inference capabilities.

## Features

- **Dual Inference Modes**: Toggle between external LM Studio server and built-in local GGUF inference
- **System Scanner**: Automatically scans C: and D: drives for models in common AI directories
- **Model Management**: Add/remove models via UI, download from HuggingFace
- **Performance Metrics**: Real-time tokens/sec and VRAM usage display
- **Configuration Compatibility**: Maintains full compatibility with existing cline_config.json and continue_config.json

## Architecture


Tauri App
├── Backend (Rust)
│   ├── Inference Engine (llama.cpp bindings)
│   ├── Model Scanner
│   ├── API Endpoints (/v1/chat/completions, /v1/models)
│   └── Configuration Manager
├── Frontend (React/TypeScript)
│   ├── Model Selector UI
│   ├── Inference Stats Display
│   └── System Scanner Interface
└── Scripts
    ├── PowerShell scanners
    └── Model downloaders


## Installation

1. Install Rust and Tauri dependencies:
   bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   cargo install tauri-cli
   

2. Clone the repository and install npm dependencies:
   bash
   git clone <repository-url>
   cd 32gbvramtest
   npm install
   

3. Build the application:
   bash
   npm run build
   

## Usage

### Model Toggle Switch

The app provides a toggle between:
- **External LM Studio**: Uses http://localhost:1234/v1 endpoint
- **Built-in Inference**: Uses internal llama.cpp engine on localhost:1235/v1

### System Scanner

Run the system scanner to find models in common directories:
bash
npm run scan-system


### Model Downloader

Download models directly from HuggingFace:
bash
npm run download-models -- --repo-id "bartowski/Gemma-3-4B-it-heretic-GGUF"


## Supported GGUF Models

The application supports all standard GGUF model formats including:
- Qwen series (Qwen2.5-Coder, Qwen3)
- Gemma series
- Codestral
- LLaMA 3
- And many more

## GPU Acceleration Setup

### Windows
- **CUDA**: Install NVIDIA CUDA Toolkit
- **Vulkan**: Install Vulkan SDK

### macOS
- **Metal**: Built-in support (no additional installation needed)

## Performance Tuning

1. Adjust GPU layers for optimal performance
2. Set appropriate context length based on model size
3. Monitor VRAM usage during inference
4. Use thread count optimization for your CPU

## Configuration Files

The app maintains compatibility with existing configuration files:
- `cline_config.json` - Model providers and API bases
- `continue_config.json` - Autocomplete and embeddings settings
- `lmstudio_config.json` - Model directories and server settings

When toggle = External: Uses existing http://localhost:1234/v1 endpoints
When toggle = Built-in: Starts internal inference engine on localhost:1235/v1

## Testing

Verify all existing models work in both external and internal modes:
- Gemma-3-4B-it-heretic (Q4_K_M)
- Qwen3-30B-Abliterated (Q4_K_M)
- Codestral-22B-Heretic (Q4_K_M)
- Qwen2.5-Coder-32B (Q4_K_M)

Test toggle function preserves conversation context
Verify system scanner finds all models in D:\Models\LLM\*
Benchmark inference speed vs LM Studio

## Troubleshooting

### Common Issues
1. **Model not found**: Ensure the model path is correct and accessible
2. **VRAM issues**: Reduce GPU layers or use smaller models
3. **Performance problems**: Adjust thread count and batch size
4. **API errors**: Check if LM Studio server is running on port 1234

### Logging

Enable verbose logging by setting environment variable:
bash
export RUST_LOG=debug


## License

MIT License
