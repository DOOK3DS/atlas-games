use std::process::Command;
use std::collections::HashMap;

pub struct Barreiras;

impl Barreiras {
    pub fn verificar() -> HashMap<String, bool> {
        let mut resultados = HashMap::new();
        
        #[cfg(target_os = "windows")]
        {
            resultados.insert("vc_redist".to_string(), Self::verificar_vc_redist());
            resultados.insert("directx".to_string(), Self::verificar_directx());
            resultados.insert("retroarch_driver".to_string(), Self::verificar_driver_gpu());
        }
        
        #[cfg(target_os = "linux")]
        {
            resultados.insert("vulkan".to_string(), Self::verificar_vulkan());
            resultados.insert("mesa".to_string(), Self::verificar_mesa());
            resultados.insert("flatpak".to_string(), Self::verificar_flatpak());
        }
        
        resultados
    }

    #[cfg(target_os = "windows")]
    fn verificar_vc_redist() -> bool {
        // Check for Visual C++ Redistributable 2015-2022
        let keys = [
            r"HKLM\SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64",
            r"HKLM\SOFTWARE\WOW6432Node\Microsoft\VisualStudio\14.0\VC\Runtimes\x64",
        ];
        for key in &keys {
            if let Ok(output) = Command::new("reg").args(["query", key, "/v", "Installed"]).output() {
                if output.status.success() && String::from_utf8_lossy(&output.stdout).contains("0x1") {
                    return true;
                }
            }
        }
        false
    }

    #[cfg(target_os = "windows")]
    fn verificar_directx() -> bool {
        // Check DirectX June 2010 runtime
        if let Ok(output) = Command::new("reg").args([
            "query", r"HKLM\SOFTWARE\Microsoft\DirectX", "/v", "Version"
        ]).output() {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                return stdout.contains("4.09.00.0904"); // DirectX 9.0c
            }
        }
        false
    }

    #[cfg(target_os = "windows")]
    fn verificar_driver_gpu() -> bool {
        // Check if GPU drivers are reasonably recent
        if let Ok(output) = Command::new("wmic").args([
            "path", "win32_VideoController", "get", "DriverDate", "/format:csv"
        ]).output() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines().skip(1) {
                if let Some(date_str) = line.split(',').nth(1) {
                    // Format: YYYYMMDD
                    if let Ok(year) = date_str.trim()[0..4].parse::<i32>() {
                        if year >= 2020 { return true; }
                    }
                }
            }
        }
        false
    }

    #[cfg(target_os = "linux")]
    fn verificar_vulkan() -> bool {
        Command::new("vulkaninfo").arg("--summary").output().map(|o| o.status.success()).unwrap_or(false)
    }

    #[cfg(target_os = "linux")]
    fn verificar_mesa() -> bool {
        Command::new("glxinfo").args(["-B"]).output().map(|o| {
            String::from_utf8_lossy(&o.stdout).contains("Mesa")
        }).unwrap_or(false)
    }

    #[cfg(target_os = "linux")]
    fn verificar_flatpak() -> bool {
        Command::new("which").arg("flatpak").output().map(|o| o.status.success()).unwrap_or(false)
    }

    pub fn instalar_faltantes(barreiras: &HashMap<String, bool>) -> Vec<String> {
        let mut instalados = Vec::new();
        for (nome, ok) in barreiras {
            if !ok {
                if Self::instalar(nome) {
                    instalados.push(nome.clone());
                }
            }
        }
        instalados
    }

    fn instalar(nome: &str) -> bool {
        #[cfg(target_os = "windows")]
        {
            match nome {
                "vc_redist" => {
                    // Download and install VC++ redist silently
                    false // Would need actual implementation
                }
                "directx" => {
                    false
                }
                _ => false,
            }
        }
        #[cfg(target_os = "linux")]
        {
            false
        }
        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        {
            false
        }
    }
}