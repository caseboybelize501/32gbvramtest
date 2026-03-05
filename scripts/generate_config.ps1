# PowerShell script to auto-generate configuration files

# Function to generate cline_config.json
function Generate-ClineConfig {
    param(
        [string]$OutputPath = "$env:APPDATA\32gbvramtest\cline_config.json"
    )
    
    $config = @{
        "model_providers" = @(
            @{
                "name" = "local_inference"
                "api_base" = "http://localhost:1235/v1"
                "api_key" = ""
                "type" = "openai"
            },
            @{
                "name" = "lmstudio_server"
                "api_base" = "http://localhost:1234/v1"
                "api_key" = ""
                "type" = "openai"
            }
        )
        "token_limits" = @{
            "max_tokens" = 2048
            "temperature" = 0.7
        }
    }
    
    $config | ConvertTo-Json -Depth 10 | Out-File -FilePath $OutputPath -Encoding UTF8
    Write-Host "Generated cline_config.json at: $OutputPath" -ForegroundColor Green
}

# Function to generate continue_config.json
function Generate-ContinueConfig {
    param(
        [string]$OutputPath = "$env:APPDATA\32gbvramtest\continue_config.json"
    )
    
    $config = @{
        "autocomplete" = @{
            "enabled" = $true
            "provider" = "local_inference"
        }
        "embeddings" = @{
            "enabled" = $false
            "provider" = "local_inference"
        }
    }
    
    $config | ConvertTo-Json -Depth 10 | Out-File -FilePath $OutputPath -Encoding UTF8
    Write-Host "Generated continue_config.json at: $OutputPath" -ForegroundColor Green
}

# Function to generate lmstudio_config.json
function Generate-LmStudioConfig {
    param(
        [string]$OutputPath = "$env:APPDATA\32gbvramtest\lmstudio_config.json"
    )
    
    $config = @{
        "model_directories" = @(
            "$env:APPDATA\32gbvramtest\models",
            "C:\Users\$env:USERNAME\.lmstudio",
            "C:\Users\$env:USERNAME\.ollama"
        )
        "server_settings" = @{
            "port" = 1234
            "host" = "localhost"
        }
    }
    
    $config | ConvertTo-Json -Depth 10 | Out-File -FilePath $OutputPath -Encoding UTF8
    Write-Host "Generated lmstudio_config.json at: $OutputPath" -ForegroundColor Green
}

# Function to generate main config
function Generate-AppConfig {
    param(
        [string]$OutputPath = "$env:APPDATA\32gbvramtest\config.json"
    )
    
    $config = @{
        "inference_mode" = "Internal"
        "model_path" = ""
        "api_base_url" = "http://localhost:1235/v1"
        "temperature" = 0.7
        "max_tokens" = 2048
    }
    
    $config | ConvertTo-Json -Depth 10 | Out-File -FilePath $OutputPath -Encoding UTF8
    Write-Host "Generated config.json at: $OutputPath" -ForegroundColor Green
}

# Main function to generate all configs
function Generate-AllConfigs {
    Write-Host "Generating configuration files..." -ForegroundColor Green
    
    # Create app directory if it doesn't exist
    $appDir = "$env:APPDATA\32gbvramtest"
    if (!(Test-Path $appDir)) {
        New-Item -ItemType Directory -Path $appDir -Force
    }
    
    Generate-ClineConfig
    Generate-ContinueConfig
    Generate-LmStudioConfig
    Generate-AppConfig
    
    Write-Host "All configuration files generated successfully!" -ForegroundColor Green
}

# Run the generation
Generate-AllConfigs
