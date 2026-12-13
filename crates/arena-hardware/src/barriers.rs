//! O que falta no computador para os emuladores abrirem. Só confere e explica: instalar fica com a pessoa, que
//! decide e tem a senha de administrador.

use serde::Serialize;
use std::process::Command;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Barreira {
    pub id: &'static str,
    pub nome: &'static str,
    pub ok: bool,
    /// O que fazer quando falta.
    pub como_resolver: &'static str,
}

pub struct Barreiras;

impl Barreiras {
    pub fn verificar() -> Vec<Barreira> {
        let mut lista = Vec::new();
        #[cfg(windows)]
        lista.push(Barreira {
            id: "vc_redist",
            nome: "Visual C++ 2015-2022",
            ok: Self::verificar_vc_redist(),
            como_resolver: "Baixe o \"Visual C++ Redistributable\" (x64) no site da Microsoft e instale.",
        });
        #[cfg(target_os = "linux")]
        lista.push(Barreira {
            id: "vulkan",
            nome: "Vulkan",
            ok: Self::tem_vulkan(),
            como_resolver: "Instale o pacote do Vulkan da sua placa (mesa-vulkan-drivers, por exemplo).",
        });
        lista
    }

    /// Só lê o registro (não grava nada).
    #[cfg(windows)]
    fn verificar_vc_redist() -> bool {
        ["HKLM\\SOFTWARE\\Microsoft\\VisualStudio\\14.0\\VC\\Runtimes\\x64",
         "HKLM\\SOFTWARE\\WOW6432Node\\Microsoft\\VisualStudio\\14.0\\VC\\Runtimes\\x64"]
            .iter()
            .any(|chave| {
                Command::new("reg").args(["query", chave, "/v", "Installed"]).output()
                    .is_ok_and(|s| s.status.success() && String::from_utf8_lossy(&s.stdout).contains("0x1"))
            })
    }

    /// O carregador do Vulkan está no sistema? (Sem precisar do vulkaninfo, que quase ninguém tem.)
    #[cfg(target_os = "linux")]
    fn tem_vulkan() -> bool {
        let pastas = ["/usr/lib64", "/usr/lib", "/usr/lib/x86_64-linux-gnu", "/usr/lib/aarch64-linux-gnu"];
        pastas.iter().any(|p| std::path::Path::new(p).join("libvulkan.so.1").exists())
            || Command::new("vulkaninfo").arg("--summary").output().is_ok_and(|s| s.status.success())
    }
}
