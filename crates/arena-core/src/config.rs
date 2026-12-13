use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use crate::errors::{ArenaError, Result};
use crate::files::gravar_atomico;
use crate::paths::ArenaPaths;

/// A configuração, com os mesmos campos da tela (Config em ui/src/stores/useStore.ts). Campo que falta no arquivo vem
/// do padrão; campo com o tipo errado é erro, e nada é gravado por cima.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub games: Games,
    pub emulator: Emulator,
    pub network: Network,
    pub ui: Ui,
    pub hardware: Hardware,
    pub web: Web,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    /// Pastas de jogos além da pasta jogos/.
    pub library_paths: Vec<String>,
    pub auto_scan: bool,
    pub show_hidden: bool,
    /// Com o ARENA aberto neste computador, a biblioteca, os jogos e os favoritos vêm dele: o Atlas vira a janela
    /// do ARENA (as duas partes de uma coisa só).
    pub use_arena: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Emulator {
    /// "retroarch" ou "standalone".
    pub default_emulator: String,
    pub platforms: BTreeMap<String, PlatformConfig>,
    pub cores_directory: String,
    pub assets_directory: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlatformConfig {
    pub emulator: String,
    pub core: String,
    pub fullscreen: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Network {
    pub player_name: String,
    pub relay_url: String,
    pub stun_servers: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ui {
    pub theme: String,
    pub language: String,
    pub minimize_on_launch: bool,
    pub start_fullscreen: bool,
    pub grid_view: bool,
    pub show_fps: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hardware {
    pub auto_detect: bool,
    pub force_gpu_tier: Option<u8>,
    /// "auto" ou o id de um filtro (arena-emulator/src/graphics.rs).
    pub shader: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Web {
    pub enable_http_server: bool,
    pub port: u16,
}

impl Default for Games {
    fn default() -> Self {
        Self { library_paths: Vec::new(), auto_scan: true, show_hidden: false, use_arena: true }
    }
}

impl Default for Emulator {
    fn default() -> Self {
        Self {
            default_emulator: "retroarch".into(),
            platforms: BTreeMap::new(),
            cores_directory: String::new(),
            assets_directory: String::new(),
        }
    }
}

impl Default for PlatformConfig {
    fn default() -> Self {
        Self { emulator: "auto".into(), core: "auto".into(), fullscreen: true }
    }
}

impl Default for Network {
    fn default() -> Self {
        Self {
            player_name: "Player1".into(),
            relay_url: String::new(),
            stun_servers: vec!["stun.l.google.com:19302".into(), "stun1.l.google.com:19302".into()],
        }
    }
}

impl Default for Ui {
    fn default() -> Self {
        Self {
            theme: "dark".into(),
            language: "pt-BR".into(),
            minimize_on_launch: true,
            start_fullscreen: false,
            grid_view: true,
            show_fps: false,
        }
    }
}

impl Default for Hardware {
    fn default() -> Self {
        Self { auto_detect: true, force_gpu_tier: None, shader: "auto".into() }
    }
}

impl Default for Web {
    fn default() -> Self {
        // A 8777 é do ARENA. O Atlas usa a 8778 para os dois ficarem abertos ao mesmo tempo.
        Self { enable_http_server: true, port: 8778 }
    }
}

impl Config {
    /// Lê o arquivo. Estragado, ele é guardado ao lado (config.json.estragado) e o programa abre com o padrão.
    pub fn carregar(paths: &ArenaPaths) -> Result<Self> {
        let arquivo = paths.config_path();
        if !arquivo.exists() {
            return Ok(Self::default());
        }
        match Self::de_json(&std::fs::read_to_string(&arquivo)?) {
            Ok(config) => Ok(config),
            Err(_) => {
                std::fs::copy(&arquivo, arquivo.with_extension("json.estragado"))?;
                Ok(Self::default())
            }
        }
    }

    pub fn de_json(texto: &str) -> Result<Self> {
        let config: Self = serde_json::from_str(texto)?;
        config.conferir()?;
        Ok(config)
    }

    /// Recusa valor que deixaria o programa sem funcionar.
    pub fn conferir(&self) -> Result<()> {
        let invalida = |chave: &str, motivo: &str| {
            Err(ArenaError::ConfigInvalida { chave: chave.into(), motivo: motivo.into() })
        };
        if self.web.port < 1024 {
            return invalida("porta", "use um número de 1024 a 65535");
        }
        if self.web.port == 8777 {
            return invalida("porta", "a 8777 é do ARENA; use outra, como a 8778");
        }
        if matches!(self.hardware.force_gpu_tier, Some(nota) if !(1..=5).contains(&nota)) {
            return invalida("nota do computador", "use de 1 a 5");
        }
        Ok(())
    }

    pub fn salvar(&self, paths: &ArenaPaths) -> Result<()> {
        self.conferir()?;
        gravar_atomico(&paths.config_path(), serde_json::to_string_pretty(self)?.as_bytes())?;
        Ok(())
    }
}
