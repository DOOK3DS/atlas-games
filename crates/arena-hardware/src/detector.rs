use sysinfo::System;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareInfo {
    pub cpu_cores: u32,
    pub cpu_threads: u32,
    pub cpu_freq_mhz: u64,
    pub cpu_brand: String,
    pub ram_mb: u64,
    pub ram_available_mb: u64,
    pub gpu_vram_mb: u64,
    pub gpu_name: String,
    pub os_name: String,
    pub os_version: String,
    pub score: u8,
}

impl HardwareInfo {
    pub fn detectar() -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();
        
        let cpu_cores = sys.cpus().len() as u32;
        let cpu_threads = cpu_cores; // sysinfo doesn't distinguish easily
        let cpu_freq_mhz = sys.cpus().first().map(|c| c.frequency()).unwrap_or(0) as u64;
        let cpu_brand = sys.cpus().first().map(|c| c.brand().to_string()).unwrap_or_default();
        let ram_mb = sys.total_memory() / (1024 * 1024);
        let ram_available_mb = sys.available_memory() / (1024 * 1024);
        
        // GPU detection (Windows-specific)
        let (gpu_vram_mb, gpu_name) = Self::detectar_gpu();
        
        let os_name = System::name().unwrap_or_else(|| "Unknown".to_string());
        let os_version = System::os_version().unwrap_or_else(|| "Unknown".to_string());
        
        let score = Self::calcular_score(cpu_cores, ram_mb, gpu_vram_mb);
        
        Self {
            cpu_cores,
            cpu_threads,
            cpu_freq_mhz,
            cpu_brand,
            ram_mb,
            ram_available_mb,
            gpu_vram_mb,
            gpu_name,
            os_name,
            os_version,
            score,
        }
    }

    #[cfg(target_os = "windows")]
    fn detectar_gpu() -> (u64, String) {
        use std::process::Command;
        // Use wmic to get GPU info
        if let Ok(output) = Command::new("wmic")
            .args(["path", "win32_VideoController", "get", "AdapterRAM,Name", "/format:csv"])
            .output()
        {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines().skip(1) {
                let parts: Vec<&str> = line.split(',').collect();
                if parts.len() >= 3 {
                    let name = parts[1].trim();
                    if let Ok(vram) = parts[2].trim().parse::<u64>() {
                        if vram > 0 {
                            return (vram / (1024 * 1024), name.to_string());
                        }
                    }
                }
            }
        }
        (0, "Desconhecida".to_string())
    }

    #[cfg(not(target_os = "windows"))]
    fn detectar_gpu() -> (u64, String) {
        (0, "N/A".to_string())
    }

    fn calcular_score(cores: u32, ram_mb: u64, vram_mb: u64) -> u8 {
        let mut score = 1u8;
        
        // CPU cores
        if cores >= 8 { score = score.max(3); }
        else if cores >= 4 { score = score.max(2); }
        
        // RAM
        let ram_gb = ram_mb / 1024;
        if ram_gb >= 16 { score = score.max(4); }
        else if ram_gb >= 8 { score = score.max(3); }
        else if ram_gb >= 4 { score = score.max(2); }
        
        // VRAM
        let vram_gb = vram_mb / 1024;
        if vram_gb >= 8 { score = score.max(5); }
        else if vram_gb >= 4 { score = score.max(4); }
        else if vram_gb >= 2 { score = score.max(3); }
        else if vram_gb >= 1 { score = score.max(2); }
        
        score.min(5)
    }

    pub fn score(&self) -> u8 {
        self.score
    }

    pub fn perfil_grafico(&self) -> &'static str {
        match self.score {
            5 => "ultra",
            4 => "alto",
            3 => "medio",
            2 => "baixo",
            _ => "minimo",
        }
    }
}

pub struct Detector;

impl Detector {
    pub fn detectar() -> u8 {
        HardwareInfo::detectar().score
    }

    pub fn info_completa() -> HardwareInfo {
        HardwareInfo::detectar()
    }
}