use std::path::{Path, PathBuf};
use std::fs;
use blake3::Hasher;
use walkdir::WalkDir;
use serde::{Deserialize, Serialize};
use arena_core::{errors::Result, paths::ArenaPaths};

pub struct Indexer {
    raiz_jogos: PathBuf,
    cache_path: PathBuf,
}

impl Indexer {
    pub fn new(raiz: &Path, paths: &ArenaPaths) -> Self {
        Self {
            raiz_jogos: raiz.to_path_buf(),
            cache_path: paths.dados.join("index_cache.json"),
        }
    }

    pub fn assinatura_pasta(&self, pasta: &Path) -> String {
        let mut hasher = Hasher::new();
        for entry in WalkDir::new(pasta).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                if let Ok(meta) = entry.metadata() {
                    let size = meta.len();
                    let modified = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
                    hasher.update(entry.path().to_string_lossy().as_bytes());
                    hasher.update(&size.to_le_bytes());
                    hasher.update(&modified.to_le_bytes());
                }
            }
        }
        hasher.finalize().to_hex().to_string()
    }

    pub fn listar_pastas_jogos(&self) -> Vec<PathBuf> {
        let mut pastas = Vec::new();
        if let Ok(entries) = fs::read_dir(&self.raiz_jogos) {
            for entry in entries.flatten() {
                if entry.path().is_dir() {
                    pastas.push(entry.path());
                }
            }
        }
        pastas
    }

    pub fn escanear(&self) -> Result<Vec<JogoIndexado>> {
        let mut jogos = Vec::new();
        let console_dirs = self.listar_pastas_jogos();
        
        for console_dir in console_dirs {
            let console = console_dir.file_name().unwrap().to_string_lossy().to_string();
            if let Ok(game_dirs) = fs::read_dir(&console_dir) {
                for game_dir in game_dirs.flatten() {
                    if !game_dir.path().is_dir() { continue; }
                    let nome = game_dir.file_name().to_string_lossy().to_string();
                    if let Ok(inner) = fs::read_dir(game_dir.path()) {
                        for file in inner.flatten() {
                            if !file.file_type().map(|t| t.is_file()).unwrap_or(false) { continue; }
                            let meta = file.metadata().ok();
                            let tamanho = meta.map(|m| m.len()).unwrap_or(0);
                            let caminho = file.path();
                            let ext = caminho.extension().and_then(|e| e.to_str()).unwrap_or("");
                            
                            let id = blake3::hash(format!("{}/{}/{}", console, nome, file.file_name().to_string_lossy()).as_bytes()).to_hex().to_string();
                            
                            jogos.push(JogoIndexado {
                                id,
                                nome,
                                console: console.clone(),
                                caminho: caminho.to_string_lossy().to_string(),
                                tamanho,
                                extensao: ext.to_lowercase(),
                                hash_verificado: false,
                            });
                            break;
                        }
                    }
                }
            }
        }
        Ok(jogos)
    }

    pub fn carregar_cache(&self) -> Option<Vec<JogoIndexado>> {
        if self.cache_path.exists() {
            let content = fs::read_to_string(&self.cache_path).ok()?;
            serde_json::from_str(&content).ok()
        } else { None }
    }

    pub fn salvar_cache(&self, jogos: &[JogoIndexado]) -> Result<()> {
        let content = serde_json::to_string_pretty(jogos)?;
        fs::write(&self.cache_path, content)?;
        Ok(())
    }

    pub fn verificar_mudancas(&self, jogos: &[JogoIndexado]) -> bool {
        for jogo in jogos {
            let pasta = Path::new(&jogo.caminho).parent().unwrap();
            let sig_atual = self.assinatura_pasta(pasta);
            if sig_atual != jogo.id { return true; }
        }
        false
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JogoIndexado {
    pub id: String,
    pub nome: String,
    pub console: String,
    pub caminho: String,
    pub tamanho: u64,
    pub extensao: String,
    pub hash_verificado: bool,
}