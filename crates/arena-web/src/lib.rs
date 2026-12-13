//! O servidor HTTP do Atlas (127.0.0.1:8778): a mesma biblioteca da janela, para abrir pelo navegador do próprio
//! computador. Só este computador fala com ele, e nenhum outro site aberto no navegador lê as respostas.

pub mod ponte;
pub mod servicos;

pub use servicos::Servicos;

use arena_core::{consoles, ArenaError};
use arena_games::library::Filtro;
use axum::extract::{Path, Query, Request, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::middleware::{from_fn, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;
use tower_http::services::{ServeDir, ServeFile};

type Estado = State<Arc<Servicos>>;

/// O erro do Atlas como resposta: {"ok": false, "erro": "..."} com o código certo.
struct Falha(ArenaError);

impl From<ArenaError> for Falha {
    fn from(erro: ArenaError) -> Self {
        Self(erro)
    }
}

impl IntoResponse for Falha {
    fn into_response(self) -> Response {
        let codigo = match self.0 {
            ArenaError::JogoNaoEncontrado(_) => StatusCode::NOT_FOUND,
            ArenaError::JogoEmExecucao => StatusCode::CONFLICT,
            ArenaError::Io(_) | ArenaError::Db(_) => StatusCode::INTERNAL_SERVER_ERROR,
            _ => StatusCode::BAD_REQUEST,
        };
        (codigo, Json(json!({"ok": false, "erro": self.0.to_string()}))).into_response()
    }
}

type Resposta = Result<Json<Value>, Falha>;

fn em_json(valor: impl serde::Serialize) -> Resposta {
    Ok(Json(serde_json::to_value(valor).map_err(ArenaError::from)?))
}

/// O trabalho de disco e de banco fora das threads da rede.
async fn bloqueante<T: Send + 'static>(s: Arc<Servicos>, f: impl FnOnce(&Arc<Servicos>) -> arena_core::Result<T> + Send + 'static)
    -> Result<T, Falha> {
    tokio::task::spawn_blocking(move || f(&s)).await.map_err(|_| Falha(ArenaError::Aviso("falha interna".into())))?
        .map_err(Falha)
}

async fn listar_jogos(State(s): Estado, Query(filtro): Query<Filtro>) -> Resposta {
    em_json(bloqueante(s, move |s| s.listar(&filtro)).await?)
}

async fn numeros(State(s): Estado) -> Resposta {
    em_json(bloqueante(s, |s| s.numeros()).await?)
}

async fn recentes(State(s): Estado) -> Resposta {
    em_json(bloqueante(s, |s| s.recentes(10)).await?)
}

async fn jogo(State(s): Estado, Path(id): Path<String>) -> Resposta {
    em_json(bloqueante(s, move |s| s.detalhes(&id)).await?)
}

async fn capa(State(s): Estado, Path(id): Path<String>) -> Response {
    match tokio::task::spawn_blocking(move || s.capa(&id)).await.ok().flatten() {
        Some((corpo, tipo)) => ([(header::CONTENT_TYPE, tipo), (header::CACHE_CONTROL, "max-age=3600".into())], corpo).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

#[derive(Deserialize)]
struct Jogar {
    game_id: String,
    #[serde(default)]
    fullscreen: Option<bool>,
}

async fn jogar(State(s): Estado, Json(pedido): Json<Jogar>) -> Resposta {
    let aviso = bloqueante(s, move |s| s.jogar(&pedido.game_id, None, pedido.fullscreen)).await?;
    em_json(json!({"ok": true, "aviso": aviso}))
}

async fn favorito(State(s): Estado, Path(id): Path<String>) -> Resposta {
    let favorito = bloqueante(s, move |s| s.alternar_favorito(&id)).await?;
    em_json(json!({"ok": true, "favorite": favorito}))
}

async fn config_get(State(s): Estado) -> Resposta {
    em_json(s.config())
}

async fn config_set(State(s): Estado, Json(corpo): Json<Value>) -> Resposta {
    // Formato errado é recusado: a configuração de antes continua inteira.
    let nova = arena_core::Config::de_json(&corpo.to_string())?;
    bloqueante(s, move |s| s.salvar_config(nova)).await?;
    em_json(json!({"ok": true}))
}

async fn hardware(State(s): Estado) -> Resposta {
    em_json(tokio::task::spawn_blocking(move || s.hardware()).await.unwrap_or_default())
}

async fn bios(State(s): Estado, Path(console): Path<String>) -> Resposta {
    em_json(s.bios(&console))
}

async fn nucleos(State(s): Estado) -> Resposta {
    em_json(s.nucleos())
}

async fn sessoes(State(s): Estado) -> Resposta {
    em_json(bloqueante(s, |s| s.sessoes(50)).await?)
}

async fn escanear(State(s): Estado) -> Resposta {
    let total = bloqueante(s, |s| s.escanear()).await?;
    em_json(json!({"ok": true, "total": total}))
}

async fn organizar(State(s): Estado) -> Resposta {
    em_json(bloqueante(s, |s| s.organizar()).await?)
}

async fn arena(State(s): Estado) -> Resposta {
    em_json(tokio::task::spawn_blocking(move || json!({"situacao": s.situacao_do_arena(), "em_uso": s.pelo_arena()}))
        .await.unwrap_or_default())
}

/// Só pedidos com o nome deste computador no Host. Sem isso, um site qualquer poderia apontar um nome dele para
/// 127.0.0.1 e ler a biblioteca (DNS rebinding).
async fn so_deste_computador(pedido: Request, seguir: Next) -> Response {
    if !host_local(pedido.headers()) {
        return (StatusCode::FORBIDDEN, Json(json!({"ok": false, "erro": "Só este computador acessa o Atlas."}))).into_response();
    }
    seguir.run(pedido).await
}

fn host_local(cabecalhos: &HeaderMap) -> bool {
    let Some(host) = cabecalhos.get(header::HOST).and_then(|h| h.to_str().ok()) else { return true };
    let host = host.trim().to_ascii_lowercase();
    let nome = match host.strip_prefix('[') {
        Some(resto) => resto.split(']').next().unwrap_or(""),
        None => host.rsplit_once(':').map_or(host.as_str(), |(n, _)| n),
    };
    matches!(nome, "127.0.0.1" | "localhost" | "::1" | "tauri.localhost")
}

pub fn criar_router(servicos: Arc<Servicos>) -> Router {
    let tela = servicos.paths.raiz.join("ui").join("dist");
    let api = Router::new()
        .route("/api/v1/jogos", get(listar_jogos))
        .route("/api/v1/jogos/numeros", get(numeros))
        .route("/api/v1/jogos/recentes", get(recentes))
        .route("/api/v1/jogos/:id", get(jogo))
        .route("/api/v1/jogos/:id/favorito", post(favorito))
        .route("/api/v1/capa/:id", get(capa))
        .route("/api/v1/consoles", get(|| async { Json(consoles::todos()) }))
        .route("/api/v1/jogar", post(jogar))
        .route("/api/v1/config", get(config_get).post(config_set))
        .route("/api/v1/hardware", get(hardware))
        .route("/api/v1/bios/:console", get(bios))
        .route("/api/v1/cores", get(nucleos))
        .route("/api/v1/sessoes", get(sessoes))
        .route("/api/v1/escanear", post(escanear))
        .route("/api/v1/organizar", post(organizar))
        .route("/api/v1/arena", get(arena))
        .with_state(servicos);
    api.fallback_service(ServeDir::new(&tela).fallback(ServeFile::new(tela.join("index.html"))))
        .layer(from_fn(so_deste_computador))
}

/// Abre o servidor só neste computador.
pub async fn iniciar(servicos: Arc<Servicos>, porta: u16) -> std::io::Result<()> {
    let ouvinte = tokio::net::TcpListener::bind(("127.0.0.1", porta)).await?;
    axum::serve(ouvinte, criar_router(servicos)).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_nomes_deste_computador() {
        let com = |host: &str| {
            let mut c = HeaderMap::new();
            c.insert(header::HOST, host.parse().unwrap());
            host_local(&c)
        };
        assert!(com("127.0.0.1:8778") && com("localhost") && com("[::1]:8778"));
        assert!(!com("site.com") && !com("127.0.0.1.site.com:8778"));
    }
}
