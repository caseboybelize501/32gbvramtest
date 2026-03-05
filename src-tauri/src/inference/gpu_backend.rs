// GPU backend selection for inference engine

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum GpuBackend {
    Cuda,
    Vulkan,
    Metal,
    Cpu,
}

impl Default for GpuBackend {
    fn default() -> Self {
        GpuBackend::Cpu
    }
}

impl std::fmt::Display for GpuBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            GpuBackend::Cuda => write!(f, "cuda"),
            GpuBackend::Vulkan => write!(f, "vulkan"),
            GpuBackend::Metal => write!(f, "metal"),
            GpuBackend::Cpu => write!(f, "cpu"),
        }
    }
}

pub struct GpuBackendManager {
    available_backends: Vec<GpuBackend>,
    current_backend: GpuBackend,
}

impl GpuBackendManager {
    pub fn new() -> Self {
        let mut manager = Self {
            available_backends: vec![],
            current_backend: GpuBackend::Cpu,
        };
        
        // Detect available backends (this is a simplified version)
        manager.detect_available_backends();
        manager
    }
    
    fn detect_available_backends(&mut self) {
        // In a real implementation, this would:
        // 1. Check for CUDA libraries
        // 2. Check for Vulkan drivers
        // 3. Check for Metal support on macOS
        
        // For now, we'll just add some common backends
        self.available_backends.push(GpuBackend::Cpu);
        
        #[cfg(target_os = "windows")]
        {
            self.available_backends.push(GpuBackend::Cuda);
            self.available_backends.push(GpuBackend::Vulkan);
        }
        
        #[cfg(target_os = "macos")]
        {
            self.available_backends.push(GpuBackend::Metal);
        }
        
        // Set default backend
        if !self.available_backends.is_empty() {
            self.current_backend = self.available_backends[0];
        }
    }
    
    pub fn get_available_backends(&self) -> &Vec<GpuBackend> {
        &self.available_backends
    }
    
    pub fn set_backend(&mut self, backend: GpuBackend) -> bool {
        if self.available_backends.contains(&backend) {
            self.current_backend = backend;
            true
        } else {
            false
        }
    }
    
    pub fn get_current_backend(&self) -> GpuBackend {
        self.current_backend
    }
}
