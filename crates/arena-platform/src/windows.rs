use std::path::Path;
use std::process::Command;
use winreg::enums::*;
use winreg::RegKey;
use crate::aspas_powershell;

pub struct WindowsPlatform;

type Resultado = Result<(), Box<dyn std::error::Error>>;

impl WindowsPlatform {
    /// Atalho .lnk (pelo PowerShell, com cada caminho entre aspas protegidas).
    pub fn criar_atalho(alvo: &Path, atalho: &Path, argumentos: Option<&str>, icone: Option<&Path>) -> Resultado {
        let mut script = format!(
            "$s = (New-Object -ComObject WScript.Shell).CreateShortcut({}); $s.TargetPath = {}; $s.Arguments = {};",
            aspas_powershell(&atalho.to_string_lossy()),
            aspas_powershell(&alvo.to_string_lossy()),
            aspas_powershell(argumentos.unwrap_or("")),
        );
        if let Some(icone) = icone {
            script.push_str(&format!(" $s.IconLocation = {};", aspas_powershell(&icone.to_string_lossy())));
        }
        script.push_str(" $s.Save()");
        let saida = Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &script]).output()?;
        if !saida.status.success() {
            return Err(String::from_utf8_lossy(&saida.stderr).trim().to_string().into());
        }
        Ok(())
    }

    /// Protocolo do usuário (HKCU: não pede administrador).
    pub fn registrar_protocolo(protocolo: &str, executavel: &Path, descricao: &str) -> Resultado {
        let classes = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags("Software\\Classes", KEY_WRITE)?;
        let (chave, _) = classes.create_subkey(protocolo)?;
        chave.set_value("", &format!("URL:{descricao}"))?;
        chave.set_value("URL Protocol", &"")?;
        let (comando, _) = chave.create_subkey("shell\\open\\command")?;
        comando.set_value("", &format!("\"{}\" \"%1\"", executavel.display()))?;
        Ok(())
    }

    pub fn adicionar_ao_inicio(nome: &str, executavel: &Path, argumentos: Option<&str>) -> Resultado {
        let run = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags("Software\\Microsoft\\Windows\\CurrentVersion\\Run", KEY_WRITE)?;
        run.set_value(nome, &format!("\"{}\" {}", executavel.display(), argumentos.unwrap_or("")).trim().to_string())?;
        Ok(())
    }

    pub fn remover_do_inicio(nome: &str) -> Resultado {
        let run = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags("Software\\Microsoft\\Windows\\CurrentVersion\\Run", KEY_WRITE)?;
        let _ = run.delete_value(nome);
        Ok(())
    }
}
