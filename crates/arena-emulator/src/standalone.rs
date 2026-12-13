//! Os emuladores de fora do RetroArch, na pasta emuladores/ (uma pasta por emulador).

use std::path::{Path, PathBuf};
use arena_core::paths::ArenaPaths;

/// Como cada um abre um jogo: começo do nome do programa, opções antes do jogo e a opção de tela cheia.
const EMULADORES: [(&str, &[&str], Option<&str>); 6] = [
    ("pcsx2", &[], Some("-fullscreen")),
    ("dolphin", &["-b", "-e"], None),
    ("rpcs3", &["--no-gui"], None),
    ("xenia", &[], None),
    ("xemu", &["-dvd_path"], Some("-full-screen")),
    ("ryujinx", &[], Some("--fullscreen")),
];

pub fn programa(nome: &str, paths: &ArenaPaths) -> Option<PathBuf> {
    let mut achados: Vec<PathBuf> = walkdir::WalkDir::new(&paths.emuladores).max_depth(3).into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file() && e_programa(e.path(), nome))
        .map(|e| e.into_path())
        .collect();
    // O nome mais curto é o programa; os compridos são ferramentas dele (dolphin-tool.exe).
    achados.sort_by_key(|p| p.as_os_str().len());
    achados.into_iter().next()
}

fn e_programa(arquivo: &Path, nome: &str) -> bool {
    let arquivo = arquivo.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    let do_sistema = if cfg!(windows) {
        arquivo.ends_with(".exe")
    } else {
        arquivo.ends_with(".appimage") || !arquivo.contains('.')
    };
    arquivo.starts_with(nome) && do_sistema
}

/// As opções antes do caminho do jogo.
pub fn opcoes(nome: &str, tela_cheia: bool) -> Vec<&'static str> {
    let Some((_, antes, cheia)) = EMULADORES.iter().find(|(n, ..)| *n == nome) else { return Vec::new() };
    cheia.filter(|_| tela_cheia).into_iter().chain(antes.iter().copied()).collect()
}
