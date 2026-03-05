# PowerShell script for system model scanning

# Function to scan a directory for GGUF files
function Scan-DirectoryForModels {
    param(
        [string]$Path,
        [ref]$ModelList
    )
    
    if (!(Test-Path $Path)) {
        Write-Host "Directory does not exist: $Path" -ForegroundColor Yellow
        return
    }
    
    try {
        # Get all GGUF files in this directory
        $ggufFiles = Get-ChildItem -Path $Path -Filter "*.gguf" -Recurse -File -ErrorAction Stop
        
        foreach ($file in $ggufFiles) {
            $modelInfo = @{
                Path = $file.FullName
                SizeMB = [math]::Round($file.Length / 1MB)
                Name = $file.Name
                Extension = $file.Extension
                LastWriteTime = $file.LastWriteTime
            }
            
            # Add to model list
            $ModelList.Value += $modelInfo
        }
    } catch {
        Write-Host "Error scanning directory $Path: $_" -ForegroundColor Red
    }
}

# Main scan function
function Scan-SystemForModels {
    Write-Host "Starting system model scan..." -ForegroundColor Green
    
    # Initialize model list
    $models = @()
    
    # Scan C: and D: drives
    $drives = @("C:", "D:")
    
    foreach ($drive in $drives) {
        if (Test-Path $drive) {
            Write-Host "Scanning drive: $drive" -ForegroundColor Cyan
            
            # Scan common AI model directories
            $aiDirs = @(
                "$drive\Models\LLM",
                "$drive\.lmstudio",
                "$drive\.ollama",
                "$drive\.cache",
                "$drive\.huggingface",
                "$drive\.modelscope"
            )
            
            foreach ($dir in $aiDirs) {
                if (Test-Path $dir) {
                    Write-Host "Scanning directory: $dir" -ForegroundColor Blue
                    Scan-DirectoryForModels -Path $dir -ModelList ([ref]$models)
                }
            }
            
            # Scan for GGUF files directly on the drive
            Write-Host "Scanning for GGUF files in root of $drive" -ForegroundColor Yellow
            Scan-DirectoryForModels -Path $drive -ModelList ([ref]$models)
        }
    }
    
    # Output results
    Write-Host "Found $($models.Count) models" -ForegroundColor Green
    
    # Save to JSON file
    $outputPath = "$env:APPDATA\32gbvramtest\models.json"
    if (!(Test-Path (Split-Path $outputPath))) {
        New-Item -ItemType Directory -Path (Split-Path $outputPath) -Force
    }
    
    $models | ConvertTo-Json | Out-File -FilePath $outputPath -Encoding UTF8
    
    Write-Host "Model registry saved to: $outputPath" -ForegroundColor Green
    
    return $models
}

# Run the scan
Scan-SystemForModels
