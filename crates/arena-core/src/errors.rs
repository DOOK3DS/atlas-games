use thiserror::Error;

#[derive(Error, Debug)]
pub enum ArenaError {
    #[error("BIOS não encontrado: {0}")]
    BiosNaoEncontrada(String),

    #[error("BIOS inválida: {nome} (esperado: {esperado}, obtido: {obtido})")]
    BiosInvalida { nome: String, esperado: String, obtido: String },

    #[error("Núcleo não instalado: {0}")]
    NucleoNaoInstalado(String),

    #[error("Emulador não encontrado: {0}")]
    EmuladorNaoEncontrado(String),

    #[error("Já existe um jogo em execução")]
    JogoEmExecucao,

    #[error("Jogo não encontrado: {0}")]
    JogoNaoEncontrado(String),

    #[error("Console não suportado: {0}")]
    ConsoleNaoSuportado(String),

    #[error("Arquivo inválido: {caminho} - {motivo}")]
    ArquivoInvalido { caminho: String, motivo: String },

    #[error("Configuração inválida: {chave} - {motivo}")]
    ConfigInvalida { chave: String, motivo: String },

    #[error("Porta {0} já está em uso")]
    PortaEmUso(u16),

    #[error("Falha ao conectar em {destino}: {motivo}")]
    ConexaoFalhou { destino: String, motivo: String },

    #[error("Espaço insuficiente: necessário {necessario}, disponível {disponivel}")]
    EspacoInsuficiente { necessario: u64, disponivel: u64 },

    #[error("Backup inválido: {0}")]
    BackupInvalido(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Database error: {0}")]
    Db(#[from] rusqlite::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, ArenaError>;