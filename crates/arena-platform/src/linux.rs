use std::path::{Path, PathBuf};
use std::process::Command;
use std::fs;
use crate::aspas_desktop;

pub struct LinuxPlatform;

type Resultado = Result<(), Box<dyn std::error::Error>>;

fn exec(executavel: &Path, argumentos: &[&str]) -> String {
    std::iter::once(aspas_desktop(&executavel.to_string_lossy()))
        .chain(argumentos.iter().map(|a| aspas_desktop(a)))
        .collect::<Vec<_>>().join(" ")
}

fn pasta(base: Option<PathBuf>, nome: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let pasta = base.ok_or("pasta do usuário não encontrada")?.join(nome);
    fs::create_dir_all(&pasta)?;
    Ok(pasta)
}

impl LinuxPlatform {
    pub fn criar_atalho(alvo: &Path, atalho: &Path, argumentos: Option<&str>, icone: Option<&Path>) -> Resultado {
        let nome = atalho.file_stem().unwrap_or_default().to_string_lossy();
        let args: Vec<&str> = argumentos.map(|a| a.split_whitespace().collect()).unwrap_or_default();
        let icone = icone.map(|i| i.to_string_lossy().into_owned()).unwrap_or_default();
        fs::write(atalho, format!("[Desktop Entry]\nType=Application\nName={nome}\nExec={}\nIcon={icone}\nTerminal=false\n",
                                  exec(alvo, &args)))?;
        Ok(())
    }

    pub fn registrar_protocolo(protocolo: &str, executavel: &Path, descricao: &str) -> Resultado {
        let pasta = pasta(dirs::data_local_dir(), "applications")?;
        fs::write(pasta.join(format!("{protocolo}.desktop")), format!(
            "[Desktop Entry]\nType=Application\nName={descricao}\nExec={} %u\nMimeType=x-scheme-handler/{protocolo};\nNoDisplay=true\n",
            exec(executavel, &[])))?;
        let _ = Command::new("update-desktop-database").arg(&pasta).output();
        Ok(())
    }

    pub fn adicionar_ao_inicio(nome: &str, executavel: &Path, argumentos: Option<&str>) -> Resultado {
        let args: Vec<&str> = argumentos.map(|a| a.split_whitespace().collect()).unwrap_or_default();
        let pasta = pasta(dirs::config_dir(), "autostart")?;
        fs::write(pasta.join(format!("{nome}.desktop")),
                  format!("[Desktop Entry]\nType=Application\nName={nome}\nExec={}\n", exec(executavel, &args)))?;
        Ok(())
    }

    pub fn remover_do_inicio(nome: &str) -> Resultado {
        let arquivo = pasta(dirs::config_dir(), "autostart")?.join(format!("{nome}.desktop"));
        let _ = fs::remove_file(arquivo);
        Ok(())
    }
}
