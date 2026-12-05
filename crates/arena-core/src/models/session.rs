use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sessao {
    pub id: i64,
    pub jogo_id: String,
    pub console: String,
    pub inicio: i64,
    pub fim: Option<i64>,
    pub pontuacao: i64,
    pub jogadores: u8,
}