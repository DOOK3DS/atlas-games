use std::path::PathBuf;
use std::process::Command;
use winreg::enums::*;
use winreg::RegKey;

pub struct WindowsPlatform;

impl WindowsPlatform {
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
        // Using COM via windows-rs would be better, but for now use a simple approach
        let script = format!(
            r#"$WshShell = New-Object -ComObject WScript.Shell
$Shortcut = $WshShell.CreateShortcut("{}")
$Shortcut.TargetPath = "{}"
$Shortcut.Arguments = "{}"
$Shortcut.IconLocation = "{}"
$Shortcut.Save()"#,
            atalho_path.to_string_lossy().replace('\\', "\\\\"),
            alvo.to_string_lossy().replace('\\', "\\\\"),
            argumentos.unwrap_or(""),
            icone.map(|p| p.to_string_lossy().replace('\\', "\\\\")).unwrap_or_default()
        );
        
        Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .output()?;
        
        Ok(())
    }

    pub fn registrar_protocolo(protocolo: &str, executavel: &PathBuf, descricao: &str) -> Result<(), Box<dyn std::error::Error>> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let classes = hkcu.open_subkey_with_flags("Software\\Classes", KEY_WRITE)?;
        
        let proto_key = classes.create_subkey(&format!("{}", protocolo))?.0;
        proto_key.set_value("", &format!("URL:{} Protocol", descricao))?;
        proto_key.set_value("URL Protocol", &"")?;
        
        let shell = proto_key.create_subkey("shell")?.0;
        let open = shell.create_subkey("open")?.0;
        let command = open.create_subkey("command")?.0;
        command.set_value("", &format!("\"{}\" \"%1\"", executavel.to_string_lossy()))?;
        
        Ok(())
    }

    pub fn adicionar_ao_inicio(nome: &str, executavel: &PathBuf, argumentos: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let run = hkcu.open_subkey_with_flags("Software\\Microsoft\\Windows\\CurrentVersion\\Run", KEY_WRITE)?;
        let cmd = format!("\"{}\" {}", executavel.to_string_lossy(), argumentos.unwrap_or(""));
        run.set_value(nome, &cmd)?;
        Ok(())
    }

    pub fn remover_do_inicio(nome: &str) -> Result<(), Box<dyn std::error::Error>> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let run = hkcu.open_subkey_with_flags("Software\\Microsoft\\Windows\\CurrentVersion\\Run", KEY_WRITE)?;
        run.delete_value(nome).ok();
        Ok(())
    }

    pub fn firewall_adicionar_regra(nome: &str, porta: u16, protocolo: &str) -> Result<(), Box<dyn std::error::Error>> {
        Command::new("netsh")
            .args([
                "advfirewall", "firewall", "add", "rule",
                &format!("name={}", nome),
                "dir=in",
                "action=allow",
                &format!("protocol={}", protocolo),
                &format!("localport={}", porta),
            ])
            .output()?;
        Ok(())
    }

    pub fn verificar_vc_redist() -> bool {
        let hkcu = RegKey::predef(HKEY_LOCAL_MACHINE);
        let keys = [
            r"SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64",
            r"SOFTWARE\WOW6432Node\Microsoft\VisualStudio\14.0\VC\Runtimes\x64",
        ];
        for key_path in &keys {
            if let Ok(key) = hkcu.open_subkey(key_path) {
                if let Ok(val) = key.get_value::<u32, _>("Installed") {
                    if val == 1 { return true; }
                }
            }
        }
        false
    }

    pub fn obter_drivers_gpu() -> Vec<String> {
        let mut drivers = Vec::new();
        if let Ok(output) = Command::new("wmic")
            .args(["path", "win32_VideoController", "get", "DriverVersion,Name", "/format:csv"])
            .output()
        {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines().skip(1) {
                if !line.trim().is_empty() {
                    drivers.push(line.trim().to_string());
                }
            }
        }
        drivers
    }
}

use std::collections::HashMap;