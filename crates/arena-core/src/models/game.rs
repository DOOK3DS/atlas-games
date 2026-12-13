use serde::{Deserialize, Serialize};

/// Um jogo do jeito que a tela lê (GameInfo em ui/src/stores/useStore.ts). O servidor HTTP e os comandos do Tauri
/// devolvem este mesmo tipo: se um campo mudar aqui, muda nos dois.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct GameInfo {
    pub id: String,
    pub path: String,
    pub name: String,
    pub platform: String,
    pub region: Option<String>,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    pub release_date: Option<String>,
    pub genre: Option<Vec<String>>,
    pub players: Option<u8>,
    pub description: Option<String>,
    /// Preenchido quando o jogo tem capa (a tela pede a imagem pelo id do jogo).
    pub cover_hash: Option<String>,
    pub screenshots: Option<Vec<String>>,
    pub rating: Option<f32>,
    pub favorite: bool,
    pub hidden: bool,
    pub play_count: u32,
    pub last_played: Option<String>,
    pub total_playtime: u64,
    pub file_size: u64,
    pub checksum: String,
    pub emulator: Option<String>,
    pub core: Option<String>,
    pub tags: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Perfil por jogo: o que foi mudado só para ele. None segue o ajuste geral.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct GameSettings {
    pub core: Option<String>,
    pub fullscreen: Option<bool>,
    pub shader: Option<String>,
}
