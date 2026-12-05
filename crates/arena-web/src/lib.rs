use arena_core::{paths::ArenaPaths, errors::Result, Database, Config, EventBus, Event};
use arena_games::Indexer;
use arena_emulator::{CoreManager, Launcher, LaunchConfig};
use arena_hardware::Detector;
use axum::{
    routing::{get, post},
    extract::{State, Json, Path, Query},
    response::{Json as ResponseJson, Html},
    Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;
use std::time::{SystemTime, UNIX_EPOCH};
use blake3;

#[derive(Clone)]
pub struct AppState {
    pub paths: Arc<ArenaPaths>,
    pub config: Arc<RwLock<Config>>,
    pub db: Arc<Database>,
    pub event_bus: Arc<EventBus>,
    pub indexer: Arc<Indexer>,
}

#[derive(Deserialize)]
struct JogarRequest {
    jogo_id: String,
    console: String,
    jogadores: Option<u8>,
    core: Option<String>,
}

#[derive(Serialize)]
struct JogarResponse {
    sessao_id: String,
    status: String,
    pid: Option<u32>,
}

#[derive(Serialize)]
struct JogoInfo {
    id: String,
    nome: String,
    console: String,
    caminho: String,
    tamanho: u64,
    capa: Option<String>,
}

#[derive(Serialize)]
struct ConsoleInfo {
    id: String,
    nome: String,
    core: String,
    extensoes: Vec<String>,
    bios_obrigatorias: Vec<String>,
}

#[axum::debug_handler]
async fn listar_jogos(State(state): State<AppState>) -> ResponseJson<Vec<JogoInfo>> {
    let jogos_indexados = state.indexer.escanear().unwrap_or_default();
    let mut jogos = Vec::new();
    
    for jogo in jogos_indexados {
        // Check for cover
        let capa = {
            let pasta = std::path::Path::new(&jogo.caminho).parent().unwrap();
            let capas = ["capa.jpg", "capa.png", "cover.jpg", "cover.png", "boxart.jpg", "boxart.png"];
            capas.iter()
                .find_map(|c| {
                    let p = pasta.join(c);
                    if p.exists() { Some(p.to_string_lossy().to_string()) } else { None }
                })
        };
        
        jogos.push(JogoInfo {
            id: jogo.id,
            nome: jogo.nome,
            console: jogo.console,
            caminho: jogo.caminho,
            tamanho: jogo.tamanho,
            capa,
        });
    }
    
    ResponseJson(jogos)
}

#[axum::debug_handler]
async fn listar_consoles(State(_state): State<AppState>) -> ResponseJson<Vec<ConsoleInfo>> {
    let consoles = vec![
        ConsoleInfo { id: "nes".to_string(), nome: "Nintendo Entertainment System".to_string(), core: "nestopia".to_string(), extensoes: vec!["nes".to_string()], bios_obrigatorias: vec![] },
        ConsoleInfo { id: "snes".to_string(), nome: "Super Nintendo".to_string(), core: "snes9x".to_string(), extensoes: vec!["sfc".to_string(), "smc".to_string()], bios_obrigatorias: vec![] },
        ConsoleInfo { id: "gb".to_string(), nome: "Game Boy".to_string(), core: "gambatte".to_string(), extensoes: vec!["gb".to_string()], bios_obrigatorias: vec![] },
        ConsoleInfo { id: "gbc".to_string(), nome: "Game Boy Color".to_string(), core: "gambatte".to_string(), extensoes: vec!["gbc".to_string()], bios_obrigatorias: vec![] },
        ConsoleInfo { id: "gba".to_string(), nome: "Game Boy Advance".to_string(), core: "mgba".to_string(), extensoes: vec!["gba".to_string()], bios_obrigatorias: vec![] },
        ConsoleInfo { id: "n64".to_string(), nome: "Nintendo 64".to_string(), core: "mupen64plus_next".to_string(), extensoes: vec!["n64".to_string(), "z64".to_string(), "v64".to_string()], bios_obrigatorias: vec![] },
        ConsoleInfo { id: "psx".to_string(), nome: "PlayStation".to_string(), core: "beetle_psx".to_string(), extensoes: vec!["iso".to_string(), "bin".to_string(), "cue".to_string(), "chd".to_string()], bios_obrigatorias: vec!["scph1001.bin".to_string()] },
        ConsoleInfo { id: "ps2".to_string(), nome: "PlayStation 2".to_string(), core: "pcsx2".to_string(), extensoes: vec!["iso".to_string(), "chd".to_string()], bios_obrigatorias: vec!["SCPH-39001.bin".to_string()] },
        ConsoleInfo { id: "saturn".to_string(), nome: "Sega Saturn".to_string(), core: "beetle_saturn".to_string(), extensoes: vec!["iso".to_string(), "chd".to_string()], bios_obrigatorias: vec!["saturn_bios.bin".to_string()] },
        ConsoleInfo { id: "dreamcast".to_string(), nome: "Dreamcast".to_string(), core: "flycast".to_string(), extensoes: vec!["gdi".to_string(), "chd".to_string()], bios_obrigatorias: vec!["dc_boot.bin".to_string(), "dc_flash.bin".to_string()] },
        ConsoleInfo { id: "3do".to_string(), nome: "3DO".to_string(), core: "opera".to_string(), extensoes: vec!["iso".to_string(), "chd".to_string()], bios_obrigatorias: vec!["fz10_rom.bin".to_string()] },
        ConsoleInfo { id: "atari2600".to_string(), nome: "Atari 2600".to_string(), core: "stella".to_string(), extensoes: vec!["a26".to_string()], bios_obrigatorias: vec![] },
        ConsoleInfo { id: "lynx".to_string(), nome: "Atari Lynx".to_string(), core: "handy".to_string(), extensoes: vec!["lnx".to_string()], bios_obrigatorias: vec![] },
        ConsoleInfo { id: "ngp".to_string(), nome: "Neo Geo Pocket".to_string(), core: "race".to_string(), extensoes: vec!["ngp".to_string(), "ngc".to_string()], bios_obrigatorias: vec![] },
        ConsoleInfo { id: "pce".to_string(), nome: "PC Engine".to_string(), core: "beetle_pce_fast".to_string(), extensoes: vec!["pce".to_string(), "sgx".to_string()], bios_obrigatorias: vec![] },
        ConsoleInfo { id: "wswan".to_string(), nome: "WonderSwan".to_string(), core: "beetle_wswan".to_string(), extensoes: vec!["ws".to_string(), "wsc".to_string()], bios_obrigatorias: vec![] },
        ConsoleInfo { id: "vectrex".to_string(), nome: "Vectrex".to_string(), core: "vecx".to_string(), extensoes: vec!["vec".to_string()], bios_obrigatorias: vec![] },
    ];
    ResponseJson(consoles)
}

#[axum::debug_handler]
async fn jogar(State(state): State<AppState>, Json(req): Json<JogarRequest>) -> ResponseJson<JogarResponse> {
    let core = req.core.unwrap_or_else(|| CoreManager::mapear_console_para_core(&req.console).unwrap_or("").to_string());
    
    if core.is_empty() {
        return ResponseJson(JogarResponse { sessao_id: "".to_string(), status: "erro: core não encontrado".to_string(), pid: None });
    }
    
    // Find game path
    let jogo_path = state.paths.jogos.join(&req.console).join(&req.jogo_id);
    if !jogo_path.exists() {
        // Search by ID in index
        let jogos = state.indexer.escanear().unwrap_or_default();
        let jogo = jogos.iter().find(|j| j.id == req.jogo_id);
        if let Some(j) = jogo {
            let config = LaunchConfig {
                core: core.clone(),
                jogo_path: std::path::PathBuf::from(&j.caminho),
                console: req.console.clone(),
                hardware_score: Detector::detectar(),
                jogadores: req.jogadores.unwrap_or(1),
                controle_config: None,
            };
            
            match Launcher::lancar(config, &state.paths) {
                Ok(handle) => {
                    let sessao_id = blake3::hash(format!("{}-{}", req.jogo_id, SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).as_bytes()).to_hex().to_string();
                    
                    // Save session to DB
                    let _ = state.db.inserir_sessao(&req.jogo_id, &req.console, SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64, req.jogadores.unwrap_or(1));
                    
                    // Emit event
                    state.event_bus.emitir(Event::JogoIniciado { jogo_id: req.jogo_id, console: req.console });
                    
                    ResponseJson(JogarResponse { sessao_id, status: "iniciado".to_string(), pid: Some(handle.id) })
                }
                Err(e) => ResponseJson(JogarResponse { sessao_id: "".to_string(), status: format!("erro: {}", e), pid: None }),
            }
        } else {
            ResponseJson(JogarResponse { sessao_id: "".to_string(), status: "erro: jogo não encontrado".to_string(), pid: None })
        }
    } else {
        ResponseJson(JogarResponse { sessao_id: "".to_string(), status: "erro: jogo não encontrado".to_string(), pid: None })
    }
}

#[axum::debug_handler]
async fn config_get(State(state): State<AppState>) -> ResponseJson<Value> {
    let config = state.config.read().await;
    ResponseJson(serde_json::to_value(&*config).unwrap_or(json!({})))
}

#[axum::debug_handler]
async fn config_set(State(state): State<AppState>, Json(body): Json<Value>) -> ResponseJson<Value> {
    let mut config = state.config.write().await;
    *config = serde_json::from_value(body).unwrap_or_default();
    let _ = config.salvar(&state.paths);
    let config_value = serde_json::to_value(&*config).unwrap_or(json!({}));
    state.event_bus.emitir(Event::ConfigAlterada { chave: "all".to_string(), valor: config_value });
    ResponseJson(json!({"status": "salvo"}))
}

#[axum::debug_handler]
async fn hardware(State(_state): State<AppState>) -> ResponseJson<Value> {
    let info = Detector::info_completa();
    ResponseJson(json!({
        "score": info.score,
        "max_score": 5,
        "perfil": info.perfil_grafico(),
        "cpu_cores": info.cpu_cores,
        "ram_mb": info.ram_mb,
        "gpu_vram_mb": info.gpu_vram_mb,
        "gpu_name": info.gpu_name,
    }))
}

#[axum::debug_handler]
async fn bios_status(Path(console): Path<String>, State(state): State<AppState>) -> ResponseJson<Value> {
    let status = arena_emulator::BiosManager::verificar_bios(&console, &state.paths);
    ResponseJson(json!(status))
}

#[axum::debug_handler]
async fn cores_disponiveis(State(state): State<AppState>) -> ResponseJson<Vec<String>> {
    let cores = CoreManager::cores_disponiveis(&state.paths);
    ResponseJson(cores)
}

#[axum::debug_handler]
async fn sessoes(State(state): State<AppState>, Query(params): Query<HashMap<String, String>>) -> ResponseJson<Value> {
    let limit = params.get("limit").and_then(|v| v.parse().ok()).unwrap_or(50);
    let sessoes = state.db.listar_sessoes(limit).unwrap_or_default();
    ResponseJson(json!(sessoes))
}

#[axum::debug_handler]
async fn escanear(State(state): State<AppState>) -> ResponseJson<Value> {
    let jogos = state.indexer.escanear().unwrap_or_default();
    let _ = state.indexer.salvar_cache(&jogos);
    ResponseJson(json!({"total": jogos.len(), "status": "ok"}))
}

#[axum::debug_handler]
async fn organizar(State(state): State<AppState>) -> ResponseJson<Value> {
    let _ = arena_games::Organizador::organizar(&state.paths.jogos);
    ResponseJson(json!({"status": "ok"}))
}

#[axum::debug_handler]
async fn index_html(State(state): State<AppState>) -> Html<String> {
    // Prefer the built React UI (ui/dist), fall back to launcher/
    let index_path = {
        let ui_index = state.paths.raiz.join("ui").join("dist").join("index.html");
        if ui_index.exists() { ui_index } else { state.paths.launcher.join("index.html") }
    };
    if index_path.exists() {
        Html(std::fs::read_to_string(&index_path).unwrap_or_default())
    } else {
        Html("<h1>Arena Console</h1><p>Launcher não encontrado. Coloque os arquivos em launcher/</p>".to_string())
    }
}

pub fn criar_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index_html))
        .route("/api/v1/jogos", get(listar_jogos))
        .route("/api/v1/consoles", get(listar_consoles))
        .route("/api/v1/jogar", post(jogar))
        .route("/api/v1/config", get(config_get).post(config_set))
        .route("/api/v1/hardware", get(hardware))
        .route("/api/v1/bios/:console", get(bios_status))
        .route("/api/v1/cores", get(cores_disponiveis))
        .route("/api/v1/sessoes", get(sessoes))
        .route("/api/v1/escanear", post(escanear))
        .route("/api/v1/organizar", post(organizar))
        // Legacy aliases
        .route("/api/jogos", get(listar_jogos))
        .route("/api/jogar", post(jogar))
        .route("/api/config", get(config_get).post(config_set))
        .route("/api/hardware", get(hardware))
        // Static files (launcher UI)
        .fallback_service(ServeDir::new(state.paths.launcher.clone()))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

pub async fn iniciar(state: AppState, porta: u16) -> Result<()> {
    let app = criar_router(state);
    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{}", porta)).await?;
    println!("[OK] Servidor HTTP em http://127.0.0.1:{}", porta);
    axum::serve(listener, app).await?;
    Ok(())
}