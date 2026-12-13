//! A biblioteca: os jogos do disco (Indexer) juntos com o que a pessoa fez com eles (Database). O servidor HTTP e a
//! janela usam esta mesma parte.

use crate::indexer::{Indexer, JogoIndexado};
use arena_core::models::GameInfo;
use arena_core::{consoles, ArenaError, Config, Database, Result};
use chrono::DateTime;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

pub struct Biblioteca {
    indexer: Indexer,
    db: Arc<Database>,
    /// A última busca no disco. Sem isto, cada clique varria todas as pastas de novo.
    guardados: Mutex<Option<Arc<Vec<JogoIndexado>>>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Filtro {
    pub page: Option<usize>,
    pub page_size: Option<usize>,
    pub search: Option<String>,
    pub platform: Option<String>,
    pub favorite_only: Option<bool>,
    /// name, platform, recent, playtime ou rating.
    pub sort_by: Option<String>,
    pub sort_order: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Pagina {
    pub games: Vec<GameInfo>,
    pub total: usize,
    pub page: usize,
    pub page_size: usize,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Numeros {
    pub games: usize,
    pub favorites: usize,
    pub played: usize,
    pub platforms: usize,
}

impl Biblioteca {
    pub fn new(indexer: Indexer, db: Arc<Database>) -> Self {
        Self { indexer, db, guardados: Mutex::new(None) }
    }

    /// Esquece a busca guardada: a próxima leitura olha o disco de novo.
    pub fn reescanear(&self) {
        *self.guardados.lock().unwrap_or_else(|p| p.into_inner()) = None;
    }

    fn indexados(&self, config: &Config) -> Arc<Vec<JogoIndexado>> {
        let mut guardados = self.guardados.lock().unwrap_or_else(|p| p.into_inner());
        Arc::clone(guardados.get_or_insert_with(|| Arc::new(self.indexer.escanear(&config.games.library_paths))))
    }

    /// Todos os jogos à vista, por nome.
    pub fn todos(&self, config: &Config) -> Result<Vec<GameInfo>> {
        let (favoritos, escondidos, jogados) = (self.db.favoritos()?, self.db.escondidos()?, self.db.jogados()?);
        Ok(self.indexados(config).iter()
            .filter(|jogo| config.games.show_hidden || !escondidos.contains(&jogo.id))
            .map(|jogo| {
                let jogado = jogados.get(&jogo.id).cloned().unwrap_or_default();
                GameInfo {
                    id: jogo.id.clone(),
                    path: jogo.caminho.to_string_lossy().into_owned(),
                    name: jogo.nome.clone(),
                    platform: jogo.console.clone(),
                    region: jogo.regiao.clone(),
                    players: consoles::por_id(&jogo.console).map(|c| c.jogadores_max),
                    cover_hash: jogo.capa.as_ref().map(|_| jogo.id.clone()),
                    favorite: favoritos.contains(&jogo.id),
                    hidden: escondidos.contains(&jogo.id),
                    play_count: jogado.vezes,
                    last_played: (jogado.vezes > 0).then(|| data(jogado.ultima)),
                    total_playtime: jogado.segundos,
                    file_size: jogo.tamanho,
                    tags: jogo.etiquetas.clone(),
                    created_at: data(jogo.modificado),
                    updated_at: data(jogo.modificado),
                    ..Default::default()
                }
            })
            .collect())
    }

    pub fn listar(&self, config: &Config, filtro: &Filtro) -> Result<Pagina> {
        Ok(filtrar(self.todos(config)?, filtro))
    }

    pub fn recentes(&self, config: &Config, limite: usize) -> Result<Vec<GameInfo>> {
        Ok(recentes(self.todos(config)?, limite))
    }

    pub fn numeros(&self, config: &Config) -> Result<Numeros> {
        Ok(numeros(&self.todos(config)?))
    }

    pub fn achar(&self, config: &Config, id: &str) -> Result<GameInfo> {
        self.todos(config)?.into_iter().find(|jogo| jogo.id == id)
            .ok_or_else(|| ArenaError::JogoNaoEncontrado("ele pode ter sido movido; toque em Escanear".into()))
    }

    /// Os bytes da capa e o tipo da imagem.
    pub fn capa(&self, config: &Config, id: &str) -> Option<(Vec<u8>, &'static str)> {
        let capa = self.indexados(config).iter().find(|jogo| jogo.id == id)?.capa.clone()?;
        let tipo = match capa.extension()?.to_str()?.to_lowercase().as_str() {
            "png" => "image/png",
            "webp" => "image/webp",
            _ => "image/jpeg",
        };
        Some((std::fs::read(capa).ok()?, tipo))
    }
}

fn data(segundos: i64) -> String {
    DateTime::from_timestamp(segundos, 0).unwrap_or_default().to_rfc3339()
}

/// Busca, filtra, ordena e separa a página. Serve também para a lista que vem do ARENA.
pub fn filtrar(mut jogos: Vec<GameInfo>, filtro: &Filtro) -> Pagina {
    let busca = filtro.search.as_deref().unwrap_or("").trim().to_lowercase();
    let console = filtro.platform.as_deref().unwrap_or("");
    jogos.retain(|jogo| {
        (busca.is_empty() || jogo.name.to_lowercase().contains(&busca))
            && (console.is_empty() || jogo.platform == console)
            && (jogo.favorite || filtro.favorite_only != Some(true))
    });
    // O nome desempata, e a ordem não pula quando dois jogos são iguais no resto.
    jogos.sort_by_cached_key(|jogo| jogo.name.to_lowercase());
    match filtro.sort_by.as_deref() {
        Some("platform") => jogos.sort_by(|a, b| a.platform.cmp(&b.platform)),
        Some("recent") => jogos.sort_by(|a, b| b.last_played.cmp(&a.last_played)),
        Some("playtime") => jogos.sort_by(|a, b| b.total_playtime.cmp(&a.total_playtime)),
        Some("rating") => jogos.sort_by(|a, b| b.rating.unwrap_or(0.0).total_cmp(&a.rating.unwrap_or(0.0))),
        _ => {}
    }
    if filtro.sort_order.as_deref() == Some("desc") {
        jogos.reverse();
    }
    let total = jogos.len();
    let page_size = filtro.page_size.unwrap_or(50).clamp(1, 500);
    let page = filtro.page.unwrap_or(1).clamp(1, total.div_ceil(page_size).max(1));
    let games = jogos.into_iter().skip((page - 1) * page_size).take(page_size).collect();
    Pagina { games, total, page, page_size }
}

pub fn recentes(mut jogos: Vec<GameInfo>, limite: usize) -> Vec<GameInfo> {
    jogos.retain(|jogo| jogo.last_played.is_some());
    jogos.sort_by(|a, b| b.last_played.cmp(&a.last_played));
    jogos.truncate(limite);
    jogos
}

pub fn numeros(jogos: &[GameInfo]) -> Numeros {
    Numeros {
        games: jogos.len(),
        favorites: jogos.iter().filter(|jogo| jogo.favorite).count(),
        played: jogos.iter().filter(|jogo| jogo.play_count > 0).count(),
        platforms: jogos.iter().map(|jogo| &jogo.platform).collect::<std::collections::HashSet<_>>().len(),
    }
}
