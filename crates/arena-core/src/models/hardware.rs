#[derive(Debug, Clone)]
pub struct HardwareInfo {
    pub cpu_cores: u32,
    pub ram_mb: u64,
    pub gpu_vram_mb: u64,
    pub score: u8,
}