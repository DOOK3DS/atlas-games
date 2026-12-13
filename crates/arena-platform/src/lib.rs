//! O que muda de um sistema para outro: atalho na área de trabalho, protocolo atlas:// e abrir junto com o sistema.
//! Nada aqui roda sozinho: só quando a pessoa pede, numa tela que explica antes.

#[cfg(windows)]
pub mod windows;
#[cfg(target_os = "linux")]
pub mod linux;

#[cfg(windows)]
pub use windows::WindowsPlatform as PlatformImpl;
#[cfg(target_os = "linux")]
pub use linux::LinuxPlatform as PlatformImpl;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Windows,
    Linux,
    Android,
    MacOs,
    Outro,
}

impl Platform {
    pub fn atual() -> Self {
        if cfg!(target_os = "android") { Platform::Android }
        else if cfg!(windows) { Platform::Windows }
        else if cfg!(target_os = "linux") { Platform::Linux }
        else if cfg!(target_os = "macos") { Platform::MacOs }
        else { Platform::Outro }
    }
}

/// Texto entre aspas simples do PowerShell: a aspa vira duas, e nada do caminho vira comando.
pub fn aspas_powershell(texto: &str) -> String {
    format!("'{}'", texto.replace('\'', "''"))
}

/// Um valor do Exec dos arquivos .desktop: entre aspas, com as barras e as aspas protegidas.
pub fn aspas_desktop(texto: &str) -> String {
    let protegido: String = texto.chars().flat_map(|c| match c {
        '"' | '`' | '$' | '\\' => vec!['\\', c],
        '%' => vec!['%', '%'],
        c => vec![c],
    }).collect();
    format!("\"{protegido}\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aspas_que_nao_viram_comando() {
        assert_eq!(aspas_powershell("C:\\Jogos do 'Zé'\\a.exe"), "'C:\\Jogos do ''Zé''\\a.exe'");
        assert_eq!(aspas_desktop("/home/a b/$x \"y\" 100%"), "\"/home/a b/\\$x \\\"y\\\" 100%%\"");
        assert_ne!(Platform::atual(), Platform::Outro);
    }
}
