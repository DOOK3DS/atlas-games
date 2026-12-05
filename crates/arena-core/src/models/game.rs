use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Jogo {
    pub id: String,
    pub nome: String,
    pub console: String,
    pub caminho: PathBuf,
    pub tamanho: u64,
    pub capa: Option<PathBuf>,
    pub hash_verificado: bool,
}