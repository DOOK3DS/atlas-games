use std::path::PathBuf;
use std::process::Command;
use std::fs;

pub struct LinuxPlatform;

impl LinuxPlatform {
    pub fn pastas_conhecidas() -> HashMap<&'static str, PathBuf> {
        let mut map = HashMap::new();
        if let Some(home) = dirs::home_dir() {
            map.insert("downloads", home.join("Downloads"));
            map.insert("documentos", home.join("Documents"));
            map.insert("videos", home.join("Videos"));
            map.insert("musica", home.join("Music"));
            map.insert("imagens", home.join("Pictures"));
        }
        map
    }

    pub fn criar_atalho(alvo: &PathBuf, atalho_path: &PathBuf, argumentos: Option<&str>, icone: Option<&PathBuf>) -> Result<(), Box<dyn std::error::Error>> {
        let exec = if let Some(args) = argumentos {
            format!("{} {}", alvo.to_string_lossy(), args)
        } else {
            alvo.to_string_lossy().to_string()
        };
        
        let icon = icone.map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
        
        let content = format!(
            "[Desktop Entry]\nType=Application\nName={}\nExec={}\nIcon={}\nTerminal=false\n",
            atalho_path.file_stem().unwrap().to_string_lossy(),
            exec,
            icon
        );
        
        fs::write(atalho_path, content)?;
        Ok(())
    }

    pub fn registrar_protocolo(protocolo: &str, executavel: &PathBuf, descricao: &str) -> Result<(), Box<dyn std::error::Error>> {
        let desktop_dir = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("/tmp"))
            .join("applications");
        fs::create_dir_all(&desktop_dir)?;
        
        let desktop_file = desktop_dir.join(format!("{}.desktop", protocolo));
        let content = format!(
            "[Desktop Entry]\nType=Application\nName={}\nExec={} %u\nMimeType=x-scheme-handler/{};\nTerminal=false\n",
            descricao, executavel.to_string_lossy(), protocolo
        );
        
        fs::write(&desktop_file, content)?;
        
        // Update mime database
        Command::new("update-desktop-database").arg(&desktop_dir).output().ok();
        
        Ok(())
    }

    pub fn adicionar_ao_inicio(nome: &str, executavel: &PathBuf, argumentos: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
        let autostart_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("/tmp"))
            .join("autostart");
        fs::create_dir_all(&autostart_dir)?;
        
        let exec = if let Some(args) = argumentos {
            format!("{} {}", executavel.to_string_lossy(), args)
        } else {
            executavel.to_string_lossy().to_string()
        };
        
        let content = format!(
            "[Desktop Entry]\nType=Application\nName={}\nExec={}\nHidden=false\nNoDisplay=false\nX-GNOME-Autostart-enabled=true\n",
            nome, exec
        );
        
        let desktop_file = autostart_dir.join(format!("{}.desktop", nome));
        fs::write(desktop_file, content)?;
        Ok(())
    }

    pub fn remover_do_inicio(nome: &str) -> Result<(), Box<dyn std::error::Error>> {
        let autostart_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("/tmp"))
            .join("autostart");
        let desktop_file = autostart_dir.join(format!("{}.desktop", nome));
        fs::remove_file(desktop_file).ok();
        Ok(())
    }

    pub fn firewall_adicionar_regra(nome: &str, porta: u16, protocolo: &str) -> Result<(), Box<dyn std::error::Error>> {
        // Try ufw first
        if Command::new("which").arg("ufw").output().map(|o| o.status.success()).unwrap_or(false) {
            Command::new("ufw")
                .args(["allow", &porta.to_string(), &format!("/{}", protocolo), "comment", nome])
                .output()?;
        } else if Command::new("which").arg("firewall-cmd").output().map(|o| o.status.success()).unwrap_or(false) {
            Command::new("firewall-cmd")
                .args(["--permanent", "--add-port", &format!("{}/{}", porta, protocolo)])
                .output()?;
            Command::new("firewall-cmd").args(["--reload"]).output()?;
        }
        Ok(())
    }

    pub fn verificar_flatpak() -> bool {
        Command::new("which").arg("flatpak").output().map(|o| o.status.success()).unwrap_or(false)
    }

    pub fn verificar_appimage() -> bool {
        Command::new("which").arg("appimaged").output().map(|o| o.status.success()).unwrap_or(false)
    }

    pub fn instalar_flatpak(app_id: &str) -> Result<(), Box<dyn std::error::Error>> {
        Command::new("flatpak")
            .args(["install", "-y", "flathub", app_id])
            .output()?;
        Ok(())
    }

    pub fn detectar_mesa_version() -> Option<String> {
        let output = Command::new("glxinfo")
            .args(["-B"])
            .output()
            .ok()?;
        let stdout = String::from_utf8(output.stdout).ok()?;
        stdout.lines()
            .find(|l| l.contains("OpenGL version"))
            .map(|l| l.split(':').nth(1).unwrap_or("").trim().to_string())
    }

    pub fn detectar_vulkan() -> bool {
        Command::new("vulkaninfo")
            .arg("--summary")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    pub fn obter_drivers_gpu() -> Vec<String> {
        let mut drivers = Vec::new();
        if let Ok(output) = Command::new("lspci").args(["-k"]).output() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                if line.contains("Kernel driver in use:") {
                    drivers.push(line.trim().to_string());
                }
            }
        }
        drivers
    }
}

use std::collections::HashMap;