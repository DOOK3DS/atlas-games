use rusqlite::{Connection, params, OptionalExtension};
use std::path::Path;
use std::sync::Mutex;
use crate::errors::Result;
use chrono;

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn new(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;")?;
        let db = Self { conn: Mutex::new(conn) };
        db.migrar()?;
        Ok(db)
    }

    fn migrar(&self) -> Result<()> {
        self.conn.lock().unwrap().execute_batch(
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
            
            CREATE TABLE IF NOT EXISTS config (
                chave TEXT PRIMARY KEY,
                valor TEXT NOT NULL
            );
            
            CREATE TABLE IF NOT EXISTS acervo_manifest (
                id TEXT PRIMARY KEY,
                nome TEXT NOT NULL,
                console TEXT NOT NULL,
                caminho TEXT NOT NULL,
                tamanho INTEGER NOT NULL,
                capa TEXT,
                hash_verificado INTEGER DEFAULT 0,
                updated_at INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_acervo_console ON acervo_manifest(console);
            "
        )?;
        Ok(())
    }

    pub fn inserir_sessao(&self, jogo_id: &str, console: &str, inicio: i64, jogadores: u8) -> Result<i64> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO sessoes (jogo_id, console, inicio, jogadores) VALUES (?1, ?2, ?3, ?4)",
            params![jogo_id, console, inicio, jogadores]
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn finalizar_sessao(&self, id: i64, fim: i64, pontuacao: i64) -> Result<()> {
        self.conn.lock().unwrap().execute(
            "UPDATE sessoes SET fim = ?1, pontuacao = ?2 WHERE id = ?3",
            params![fim, pontuacao, id]
        )?;
        Ok(())
    }

    pub fn listar_sessoes(&self, limit: usize) -> Result<Vec<serde_json::Value>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, jogo_id, console, inicio, fim, pontuacao, jogadores FROM sessoes ORDER BY inicio DESC LIMIT ?1"
        )?;
        let rows = stmt.query_map(params![limit], |row| {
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
        let mut sessoes = Vec::new();
        for row in rows { sessoes.push(row?); }
        Ok(sessoes)
    }

    pub fn upsert_acervo(&self, id: &str, nome: &str, console: &str, caminho: &str, tamanho: u64, capa: Option<&str>, hash_verificado: bool) -> Result<()> {
        let now = chrono::Utc::now().timestamp();
        self.conn.lock().unwrap().execute(
            "INSERT INTO acervo_manifest (id, nome, console, caminho, tamanho, capa, hash_verificado, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(id) DO UPDATE SET
                nome=excluded.nome, console=excluded.console, caminho=excluded.caminho,
                tamanho=excluded.tamanho, capa=excluded.capa, hash_verificado=excluded.hash_verificado,
                updated_at=excluded.updated_at",
            params![id, nome, console, caminho, tamanho, capa, hash_verificado as u8, now]
        )?;
        Ok(())
    }

    pub fn listar_acervo(&self, console: Option<&str>) -> Result<Vec<serde_json::Value>> {
        let mut jogos = Vec::new();
        let conn = self.conn.lock().unwrap();
        
        if let Some(c) = console {
            let mut stmt = conn.prepare(
                "SELECT id, nome, console, caminho, tamanho, capa, hash_verificado FROM acervo_manifest WHERE console = ?1 ORDER BY nome"
            )?;
            let rows = stmt.query_map(params![c], |row| Self::row_to_json(row))?;
            for row in rows { jogos.push(row?); }
        } else {
            let mut stmt = conn.prepare(
                "SELECT id, nome, console, caminho, tamanho, capa, hash_verificado FROM acervo_manifest ORDER BY console, nome"
            )?;
            let rows = stmt.query_map([], |row| Self::row_to_json(row))?;
            for row in rows { jogos.push(row?); }
        }
        Ok(jogos)
    }

    fn row_to_json(row: &rusqlite::Row) -> rusqlite::Result<serde_json::Value> {
        Ok(serde_json::json!({
            "id": row.get::<_, String>(0)?,
            "nome": row.get::<_, String>(1)?,
            "console": row.get::<_, String>(2)?,
            "caminho": row.get::<_, String>(3)?,
            "tamanho": row.get::<_, u64>(4)?,
            "capa": row.get::<_, Option<String>>(5)?,
            "hash_verificado": row.get::<_, u8>(6)? != 0,
        }))
    }

    pub fn get_config(&self, chave: &str) -> Result<Option<String>> {
        self.conn.lock().unwrap().query_row("SELECT valor FROM config WHERE chave = ?1", params![chave], |r| r.get(0)).optional().map_err(Into::into)
    }

    pub fn set_config(&self, chave: &str, valor: &str) -> Result<()> {
        self.conn.lock().unwrap().execute("INSERT OR REPLACE INTO config (chave, valor) VALUES (?1, ?2)", params![chave, valor])?;
        Ok(())
    }
}