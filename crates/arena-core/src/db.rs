use rusqlite::{Connection, params, OptionalExtension};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Mutex, MutexGuard};
use crate::errors::Result;
use crate::models::GameSettings;

pub struct Database {
    conn: Mutex<Connection>,
}

/// Quanto um jogo já foi jogado.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Jogado {
    pub vezes: u32,
    pub segundos: u64,
    /// Início da última partida (segundos desde 1970).
    pub ultima: i64,
}

impl Database {
    pub fn new(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;")?;
        let db = Self { conn: Mutex::new(conn) };
        db.migrar()?;
        Ok(db)
    }

    /// A trava do banco. Se uma thread caiu com ela na mão, o banco continua valendo.
    fn conn(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|presa| presa.into_inner())
    }

    fn migrar(&self) -> Result<()> {
        self.conn().execute_batch(
            "CREATE TABLE IF NOT EXISTS sessoes (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                jogo_id TEXT NOT NULL,
                console TEXT NOT NULL,
                inicio INTEGER NOT NULL,
                fim INTEGER,
                pontuacao INTEGER DEFAULT 0,
                jogadores INTEGER DEFAULT 1
            );
            CREATE INDEX IF NOT EXISTS idx_sessoes_jogo ON sessoes(jogo_id);
            CREATE INDEX IF NOT EXISTS idx_sessoes_console ON sessoes(console);

            CREATE TABLE IF NOT EXISTS favoritos (jogo_id TEXT PRIMARY KEY);
            CREATE TABLE IF NOT EXISTS escondidos (jogo_id TEXT PRIMARY KEY);
            CREATE TABLE IF NOT EXISTS perfil_jogo (jogo_id TEXT PRIMARY KEY, ajustes TEXT NOT NULL);
            "
        )?;
        Ok(())
    }

    pub fn inserir_sessao(&self, jogo_id: &str, console: &str, inicio: i64, jogadores: u8) -> Result<i64> {
        let conn = self.conn();
        conn.execute(
            "INSERT INTO sessoes (jogo_id, console, inicio, jogadores) VALUES (?1, ?2, ?3, ?4)",
            params![jogo_id, console, inicio, jogadores]
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn finalizar_sessao(&self, id: i64, fim: i64, pontuacao: i64) -> Result<()> {
        self.conn().execute(
            "UPDATE sessoes SET fim = ?1, pontuacao = ?2 WHERE id = ?3",
            params![fim, pontuacao, id]
        )?;
        Ok(())
    }

    pub fn listar_sessoes(&self, limit: usize) -> Result<Vec<serde_json::Value>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT id, jogo_id, console, inicio, fim, pontuacao, jogadores FROM sessoes ORDER BY inicio DESC LIMIT ?1"
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok(serde_json::json!({
                "id": row.get::<_, i64>(0)?,
                "jogo_id": row.get::<_, String>(1)?,
                "console": row.get::<_, String>(2)?,
                "inicio": row.get::<_, i64>(3)?,
                "fim": row.get::<_, Option<i64>>(4)?,
                "pontuacao": row.get::<_, i64>(5)?,
                "jogadores": row.get::<_, u8>(6)?,
            }))
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Quanto cada jogo já foi jogado. A partida que ficou sem fim (o programa fechou antes) conta a vez, não o tempo.
    pub fn jogados(&self) -> Result<HashMap<String, Jogado>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT jogo_id, COUNT(*), COALESCE(SUM(MAX(fim - inicio, 0)), 0), MAX(inicio) FROM sessoes GROUP BY jogo_id"
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get(0)?, Jogado { vezes: row.get(1)?, segundos: row.get::<_, i64>(2)? as u64, ultima: row.get(3)? }))
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn favoritos(&self) -> Result<HashSet<String>> {
        self.ids("SELECT jogo_id FROM favoritos")
    }

    pub fn escondidos(&self) -> Result<HashSet<String>> {
        self.ids("SELECT jogo_id FROM escondidos")
    }

    fn ids(&self, consulta: &str) -> Result<HashSet<String>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(consulta)?;
        let rows = stmt.query_map([], |row| row.get(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Põe ou tira dos favoritos. Devolve como ficou.
    pub fn alternar_favorito(&self, jogo_id: &str) -> Result<bool> {
        let conn = self.conn();
        if conn.execute("DELETE FROM favoritos WHERE jogo_id = ?1", params![jogo_id])? > 0 {
            return Ok(false);
        }
        conn.execute("INSERT INTO favoritos (jogo_id) VALUES (?1)", params![jogo_id])?;
        Ok(true)
    }

    /// Tira da biblioteca (ou devolve). O arquivo do jogo nunca é apagado.
    pub fn esconder(&self, jogo_id: &str, esconder: bool) -> Result<()> {
        let consulta = if esconder {
            "INSERT OR IGNORE INTO escondidos (jogo_id) VALUES (?1)"
        } else {
            "DELETE FROM escondidos WHERE jogo_id = ?1"
        };
        self.conn().execute(consulta, params![jogo_id])?;
        Ok(())
    }

    pub fn perfil_do_jogo(&self, jogo_id: &str) -> Result<GameSettings> {
        let texto: Option<String> = self.conn()
            .query_row("SELECT ajustes FROM perfil_jogo WHERE jogo_id = ?1", params![jogo_id], |r| r.get(0))
            .optional()?;
        Ok(texto.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default())
    }

    pub fn salvar_perfil_do_jogo(&self, jogo_id: &str, ajustes: &GameSettings) -> Result<()> {
        self.conn().execute(
            "INSERT OR REPLACE INTO perfil_jogo (jogo_id, ajustes) VALUES (?1, ?2)",
            params![jogo_id, serde_json::to_string(ajustes)?]
        )?;
        Ok(())
    }

    /// Copia o banco inteiro para um arquivo novo.
    pub fn copiar_para(&self, destino: &Path) -> Result<()> {
        self.conn().execute("VACUUM INTO ?1", params![destino.to_string_lossy()])?;
        Ok(())
    }

    /// Apaga o histórico, os favoritos, os escondidos e os perfis. Quem chama guarda uma cópia antes.
    pub fn limpar(&self) -> Result<()> {
        self.conn().execute_batch(
            "DELETE FROM sessoes; DELETE FROM favoritos; DELETE FROM escondidos; DELETE FROM perfil_jogo;"
        )?;
        Ok(())
    }

    /// Junta o -wal no arquivo principal, para não sobrar arquivo ao lado quando o programa fecha.
    pub fn fechar(&self) {
        let _ = self.conn().execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
    }
}
