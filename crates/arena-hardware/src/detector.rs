use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
use sysinfo::System;

/// O computador, nos mesmos campos da tela (HardwareInfo em ui/src/stores/useStore.ts).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct HardwareInfo {
    pub cpu_name: String,
    pub cpu_cores: u32,
    pub cpu_threads: u32,
    pub gpu_name: String,
    pub gpu_vendor: String,
    pub gpu_memory_mb: u64,
    pub total_memory_gb: f32,
    pub available_memory_gb: f32,
    /// De 1 (fraco) a 5 (forte): escolhe o perfil de vídeo.
    pub hardware_score: u8,
    pub os: String,
    pub arch: String,
}

impl HardwareInfo {
    /// Lê o computador uma vez só: a leitura leva centenas de milissegundos e o computador não muda com o programa
    /// aberto. Só a memória livre é lida de novo a cada vez.
    pub fn detectar() -> Self {
        static FIXO: OnceLock<HardwareInfo> = OnceLock::new();
        let mut info = FIXO.get_or_init(Self::ler).clone();
        let mut sys = System::new();
        sys.refresh_memory();
        info.available_memory_gb = gb(sys.available_memory());
        info
    }

    fn ler() -> Self {
        let mut sys = System::new();
        sys.refresh_cpu_all();
        sys.refresh_memory();
        let cpu_threads = sys.cpus().len() as u32;
        let cpu_cores = sys.physical_core_count().map_or(cpu_threads, |n| n as u32);
        let (gpu_name, gpu_vendor, gpu_memory_mb) = placa_de_video();
        let mut info = Self {
            cpu_name: sys.cpus().first().map(|c| c.brand().trim().to_string()).unwrap_or_default(),
            cpu_cores,
            cpu_threads,
            gpu_name,
            gpu_vendor,
            gpu_memory_mb,
            total_memory_gb: gb(sys.total_memory()),
            available_memory_gb: gb(sys.available_memory()),
            hardware_score: 1,
            os: System::long_os_version().unwrap_or_else(|| std::env::consts::OS.into()),
            arch: std::env::consts::ARCH.into(),
        };
        info.hardware_score = calcular_score(&info);
        info
    }

    pub fn perfil_grafico(&self) -> &'static str {
        match self.hardware_score {
            5 => "ultra",
            4 => "alto",
            3 => "medio",
            2 => "baixo",
            _ => "minimo",
        }
    }
}

fn gb(bytes: u64) -> f32 {
    (bytes as f64 / 1024f64.powi(3) * 10.0).round() as f32 / 10.0
}

/// A nota pela parte mais fraca: um processador bom não salva uma placa fraca, e vice-versa. A placa integrada
/// (Intel, ou sem memória própria informada) conta como nota 2 a 3, conforme o processador.
pub fn calcular_score(info: &HardwareInfo) -> u8 {
    let processador = match info.cpu_threads {
        0..=2 => 1,
        3..=4 => 2,
        5..=8 => 3,
        9..=12 => 4,
        _ => 5,
    };
    let memoria = match info.total_memory_gb {
        m if m < 3.5 => 1,
        m if m < 7.0 => 2,
        m if m < 14.0 => 4,
        _ => 5,
    };
    let integrada = info.gpu_memory_mb < 1024 || info.gpu_vendor == "Intel";
    let placa = if integrada {
        if processador >= 4 { 3 } else { 2 }
    } else {
        match info.gpu_memory_mb {
            0..=2047 => 3,
            2048..=5999 => 4,
            _ => 5,
        }
    };
    processador.min(memoria).min(placa).max(1)
}

fn fabricante(texto: &str) -> String {
    let texto = texto.to_lowercase();
    if texto.contains("nvidia") || texto.contains("0x10de") { "NVIDIA" }
    else if texto.contains("amd") || texto.contains("radeon") || texto.contains("0x1002") { "AMD" }
    else if texto.contains("intel") || texto.contains("0x8086") { "Intel" }
    else { "" }.into()
}

/// (nome, fabricante, memória de vídeo em MB). O wmic saiu do Windows 11: a leitura vai pelo PowerShell.
#[cfg(windows)]
fn placa_de_video() -> (String, String, u64) {
    use std::os::windows::process::CommandExt;
    const SEM_JANELA: u32 = 0x0800_0000;
    let comando = "Get-CimInstance Win32_VideoController | Sort-Object AdapterRAM -Descending | \
                   Select-Object -First 1 | ForEach-Object { $_.Name + '|' + $_.AdapterRAM }";
    let saida = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", comando])
        .creation_flags(SEM_JANELA)
        .output();
    let texto = saida.map(|s| String::from_utf8_lossy(&s.stdout).trim().to_string()).unwrap_or_default();
    let (nome, ram) = texto.split_once('|').unwrap_or((texto.as_str(), "0"));
    // O AdapterRAM para em 4 GB (número de 32 bits): placa maior aparece com 4 GB, o que basta para a nota.
    let mb = ram.trim().parse::<u64>().unwrap_or(0) / (1024 * 1024);
    (nome.trim().to_string(), fabricante(nome), mb)
}

/// No Linux, a placa pelo /sys: o fabricante pelo número dele e a memória pelo amdgpu (a da NVIDIA não aparece aí).
#[cfg(not(windows))]
fn placa_de_video() -> (String, String, u64) {
    let ler = |caminho: std::path::PathBuf| std::fs::read_to_string(caminho).unwrap_or_default().trim().to_string();
    let mut melhor = (String::new(), String::new(), 0u64);
    for placa in std::fs::read_dir("/sys/class/drm").into_iter().flatten().flatten() {
        let nome = placa.file_name().to_string_lossy().into_owned();
        if !nome.starts_with("card") || nome.contains('-') { continue; }
        let dispositivo = placa.path().join("device");
        let vendedor = fabricante(&ler(dispositivo.join("vendor")));
        let mb = ler(dispositivo.join("mem_info_vram_total")).parse::<u64>().unwrap_or(0) / (1024 * 1024);
        if melhor.1.is_empty() || mb > melhor.2 {
            let descricao = if vendedor.is_empty() { "Placa de vídeo".into() } else { format!("Placa {vendedor}") };
            melhor = (descricao, vendedor, mb);
        }
    }
    melhor
}

pub struct Detector;

impl Detector {
    pub fn detectar() -> u8 {
        HardwareInfo::detectar().hardware_score
    }

    pub fn info_completa() -> HardwareInfo {
        HardwareInfo::detectar()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pc(threads: u32, ram: f32, vendor: &str, vram: u64) -> HardwareInfo {
        HardwareInfo { cpu_threads: threads, total_memory_gb: ram, gpu_vendor: vendor.into(), gpu_memory_mb: vram, ..Default::default() }
    }

    #[test]
    fn a_nota_vem_da_parte_mais_fraca() {
        // O notebook da escola (Celeron N5100, 4 threads, 8 GB, Intel UHD): fraco, não "médio" pela memória.
        assert_eq!(calcular_score(&pc(4, 7.7, "Intel", 0)), 2);
        assert_eq!(calcular_score(&pc(12, 16.0, "AMD", 512)), 3);
        assert_eq!(calcular_score(&pc(12, 16.0, "NVIDIA", 8192)), 4);
        assert_eq!(calcular_score(&pc(16, 32.0, "NVIDIA", 8192)), 5);
        assert_eq!(calcular_score(&pc(2, 2.0, "", 0)), 1);
    }

    #[test]
    fn le_este_computador() {
        let info = HardwareInfo::detectar();
        assert!(info.cpu_threads >= info.cpu_cores && info.cpu_cores > 0);
        assert!(info.total_memory_gb > 0.0 && (1..=5).contains(&info.hardware_score));
    }
}
