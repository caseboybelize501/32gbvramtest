# PowerShell script for downloading models from HuggingFace

# Function to download a model from HuggingFace
function Download-ModelFromHuggingFace {
    param(
        [string]$RepoId,
        [string]$OutputDir = "$env:APPDATA\32gbvramtest\models",
        [string]$FileName = ""
    )
    
    Write-Host "Downloading model $RepoId..." -ForegroundColor Green
    
    # Create output directory if it doesn't exist
    if (!(Test-Path $OutputDir)) {
        New-Item -ItemType Directory -Path $OutputDir -Force
    }
    
    try {
        # Use huggingface-cli to download the model
        $downloadArgs = @(
            "download",
            $RepoId,
            "--local-dir", $OutputDir
        )
        
        if ($FileName) {
            $downloadArgs += "--filename", $FileName
        }
        
        Write-Host "Running: huggingface-cli ${downloadArgs -join ' '}" -ForegroundColor Cyan
        
        # Execute the download command
        $result = Start-Process -FilePath "huggingface-cli" -ArgumentList $downloadArgs -Wait -PassThru
        
        if ($result.ExitCode -eq 0) {
            Write-Host "Successfully downloaded model $RepoId" -ForegroundColor Green
        } else {
            Write-Host "Failed to download model $RepoId" -ForegroundColor Red
            return $false
        }
    } catch {
        Write-Host "Error downloading model $RepoId: $_" -ForegroundColor Red
        return $false
    }
    
    return $true
}

# Function to categorize and organize downloaded models
function Organize-DownloadedModel {
    param(
        [string]$ModelPath,
        [string]$Category = "general"
    )
    
    Write-Host "Organizing model: $ModelPath" -ForegroundColor Yellow
    
    # Determine category based on filename or metadata
    $categoryDir = "$env:APPDATA\32gbvramtest\models\$Category"
    if (!(Test-Path $categoryDir)) {
        New-Item -ItemType Directory -Path $categoryDir -Force
    }
    
    # Move the model to the correct category directory
    $fileName = [System.IO.Path]::GetFileName($ModelPath)
    $destination = "$categoryDir\$fileName"
    
    try {
        Move-Item -Path $ModelPath -Destination $destination -Force
        Write-Host "Moved model to: $destination" -ForegroundColor Green
    } catch {
        Write-Host "Error moving model: $_" -ForegroundColor Red
    }
}

# Main download function
function Download-Models {
    param(
        [string[]]$RepoIds,
        [string]$Category = "general"
    )
    
    Write-Host "Starting model downloads..." -ForegroundColor Green
    
    foreach ($repoId in $RepoIds) {
        # Download the model
        if (Download-ModelFromHuggingFace -RepoId $repoId -Category $Category) {
            # Optionally organize the downloaded model
            Write-Host "Model $repoId downloaded successfully" -ForegroundColor Green
        } else {
            Write-Host "Failed to download model $repoId" -ForegroundColor Red
        }
    }
    
    Write-Host "Model downloads completed." -ForegroundColor Green
}

# Example usage:
# Download-Models -RepoIds @("bartowski/Gemma-3-4B-it-heretic-GGUF", "Qwen/Qwen3-30B-Abliterated") -Category "heretic"
