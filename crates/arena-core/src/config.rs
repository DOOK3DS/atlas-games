use serde::{Deserialize, Serialize};
use crate::errors::Result;
use crate::paths::ArenaPaths;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    pub graficos: serde_json::Value,
    pub controles: serde_json::Value,
    pub rede: serde_json::Value,
    pub caminhos: serde_json::Value,
    pub acessorios: serde_json::Value,
}

impl Config {
    pub fn carregar(paths: &ArenaPaths) -> Result<Self> {
        let config_path = paths.dados.join("config.json");
        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            Ok(serde_json::from_str(&content)?)
        } else {
            Ok(Self::default())
        }
    }

    pub fn salvar(&self, paths: &ArenaPaths) -> Result<()> {
        let config_path = paths.dados.join("config.json");
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(&config_path, content)?;
        Ok(())
    }
}