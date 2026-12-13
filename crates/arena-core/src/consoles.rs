//! O catálogo de consoles, num lugar só: consoles.json. Antes a mesma lista estava repetida no servidor HTTP, nos
//! comandos do Tauri, no lançador e no identificador, e cada cópia dizia uma coisa.

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Console {
    /// O mesmo id da tela (ui/src/types/index.ts).
    pub id: String,
    pub nome: String,
    /// Nomes de pasta que apontam para este console, em minúsculas.
    pub pastas: Vec<String>,
    /// Extensões sem o ponto, da preferida para a menos comum.
    pub extensoes: Vec<String>,
    /// Núcleos do libretro em ordem de preferência: o arquivo é "<nucleo>_libretro.dll" (ou .so, .dylib).
    pub nucleos: Vec<String>,
    /// Emulador de fora do RetroArch (pasta emuladores/).
    #[serde(default)]
    pub externo: Option<String>,
    pub jogadores_max: u8,
    #[serde(default)]
    pub bios: Vec<Bios>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Bios {
    pub nome: String,
    /// Caminho dentro de retroarch/system.
    pub arquivo: String,
    /// Vazio quando varia de um aparelho para outro.
    pub md5: String,
}

pub fn todos() -> &'static [Console] {
    static CONSOLES: OnceLock<Vec<Console>> = OnceLock::new();
    CONSOLES.get_or_init(|| {
        serde_json::from_str(include_str!("../consoles.json")).expect("consoles.json faz parte do programa")
    })
}

pub fn por_id(id: &str) -> Option<&'static Console> {
    todos().iter().find(|c| c.id == id)
}

/// O console pelo nome da pasta ("SNES", "Game Boy"...).
pub fn por_pasta(nome: &str) -> Option<&'static Console> {
    let nome = nome.to_lowercase();
    todos().iter().find(|c| c.id == nome || c.pastas.contains(&nome))
}

/// O console pela extensão, só quando ela é de um console só (.iso e .bin não dizem nada sozinhas).
pub fn por_extensao(ext: &str) -> Option<&'static Console> {
    let ext = ext.to_lowercase();
    let mut achados = todos().iter().filter(|c| c.extensoes.contains(&ext));
    match (achados.next(), achados.next()) {
        (Some(console), None) => Some(console),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn catalogo_sem_repetidos() {
        let mut ids = HashSet::new();
        let mut pastas = HashSet::new();
        for c in todos() {
            assert!(ids.insert(&c.id), "id repetido: {}", c.id);
            assert!(!c.nucleos.is_empty() || c.externo.is_some(), "{} nao abre com nada", c.id);
            for p in &c.pastas {
                assert!(pastas.insert(p), "pasta repetida: {p}");
            }
            for b in &c.bios {
                assert!(b.md5.is_empty() || b.md5.len() == 32, "marca errada em {}", b.arquivo);
            }
        }
    }

    #[test]
    fn extensao_ambigua_nao_escolhe() {
        assert_eq!(por_extensao("SFC").unwrap().id, "snes");
        assert!(por_extensao("iso").is_none());
        assert!(por_extensao("bin").is_none());
        assert_eq!(por_pasta("Game Boy").unwrap().id, "gameboy");
    }
}
