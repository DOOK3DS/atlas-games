//! Tauri commands - Bridge between frontend and backend

use crate::state::AppState;
use arena_core::{paths::ArenaPaths};
use arena_emulator::launcher::{Launcher, LaunchConfig, CoreManager};
use arena_games::indexer::JogoIndexado;
use arena_hardware::detector::Detector;
use arena_network::relay::{RelayClient, RelayMessage};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;
use tauri::{command, State, Window, AppHandle, Emitter, Manager};
use tauri_plugin_dialog::DialogExt;

use tauri_plugin_notification::NotificationExt;
use tracing::info;

// ============================================================================
// Request/Response Types
// ============================================================================

#[derive(Debug, Serialize, Deserialize)]
pub struct GameListResponse {
    pub games: Vec<JogoIndexado>,
    pub total: usize,
    pub page: usize,
    pub page_size: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GameDetailsResponse {
    pub game: JogoIndexado,
    pub available_cores: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ScanGamesRequest {
    pub paths: Vec<String>,
    pub recursive: bool,
    pub force_refresh: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LaunchGameRequest {
    pub game_id: String,
    pub core_override: Option<String>,
    pub fullscreen: bool,
    pub players: Option<u8>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SettingsResponse {
    pub config: Value,
    pub hardware: Value,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateSettingsRequest {
    pub config: Value,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RelayConnectRequest {
    pub server: String,
    pub code: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RelayConnectToRequest {
    pub target_code: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RelaySendRequest {
    pub target_code: String,
    pub data: Vec<u8>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PickFolderRequest {
    pub title: String,
    pub default_path: Option<String>,
    pub multiple: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PickFileRequest {
    pub title: String,
    pub default_path: Option<String>,
    pub filters: Vec<FileFilter>,
    pub multiple: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FileFilter {
    pub name: String,
    pub extensions: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ReadDirectoryRequest {
    pub path: String,
    pub recursive: bool,
    pub filter_extensions: Option<Vec<String>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ConsoleInfoResponse {
    pub id: String,
    pub nome: String,
    pub core: String,
    pub extensoes: Vec<String>,
    pub bios_obrigatorias: Vec<String>,
    pub jogadores_max: u8,
}

// ============================================================================
// Game Management Commands
// ============================================================================

#[command]
pub async fn get_games(
    state: State<'_, AppState>,
    page: Option<usize>,
    page_size: Option<usize>,
    search: Option<String>,
    platform: Option<String>,
) -> Result<GameListResponse, String> {
    let page = page.unwrap_or(1);
    let page_size = page_size.unwrap_or(50);
    
    let all_games = state.game_indexer.escanear()
        .map_err(|e| format!("Failed to scan games: {}", e))?;
    
    // Apply filters
    let mut filtered: Vec<JogoIndexado> = all_games
        .into_iter()
        .filter(|g| {
            if let Some(ref p) = platform {
                if g.console != *p { return false; }
            }
            if let Some(ref s) = search {
                if !g.nome.to_lowercase().contains(&s.to_lowercase()) { return false; }
            }
            true
        })
        .collect();
    
    let total = filtered.len();
    
    // Paginate
    let start = (page - 1) * page_size;
    let end = std::cmp::min(start + page_size, total);
    let games = if start < total {
        filtered.drain(start..end).collect()
    } else {
        Vec::new()
    };
    
    Ok(GameListResponse { games, total, page, page_size })
}

#[command]
pub async fn get_game_details(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<GameDetailsResponse, String> {
    let all_games = state.game_indexer.escanear()
        .map_err(|e| format!("Failed to scan games: {}", e))?;
    
    let game = all_games
        .into_iter()
        .find(|g| g.id == game_id)
        .ok_or("Game not found")?;
    
    // Get available cores for this platform
    let paths = ArenaPaths::detect();
    let available_cores = CoreManager::cores_disponiveis(&paths);
    
    Ok(GameDetailsResponse {
        game,
        available_cores,
    })
}

#[command]
pub async fn scan_games(
    state: State<'_, AppState>,
    request: ScanGamesRequest,
) -> Result<GameListResponse, String> {
    info!("Scanning games at paths: {:?}", request.paths);
    
    let scanned = state.game_indexer.escanear()
        .map_err(|e| format!("Scan failed: {}", e))?;
    
    // Save cache
    let _ = state.game_indexer.salvar_cache(&scanned);
    
    let total = scanned.len();
    
    Ok(GameListResponse {
        games: scanned,
        total,
        page: 1,
        page_size: total,
    })
}

#[command]
pub async fn launch_game(
    state: State<'_, AppState>,
    window: Window,
    request: LaunchGameRequest,
) -> Result<String, String> {
    info!("Launching game: {}", request.game_id);
    
    let all_games = state.game_indexer.escanear()
        .map_err(|e| format!("Failed to scan games: {}", e))?;
    
    let game = all_games
        .into_iter()
        .find(|g| g.id == request.game_id)
        .ok_or("Game not found")?;
    
    // Determine core to use
    let core = request.core_override.unwrap_or_else(|| {
        CoreManager::mapear_console_para_core(&game.console).unwrap_or("").to_string()
    });
    
    if core.is_empty() {
        return Err("No core available for this console".into());
    }
    
    let paths = ArenaPaths::detect();
    let hardware_score = Detector::detectar();
    
    let config = LaunchConfig {
        core,
        jogo_path: PathBuf::from(&game.caminho),
        console: game.console.clone(),
        hardware_score,
        jogadores: request.players.unwrap_or(1),
        controle_config: None,
    };
    
    let handle = Launcher::lancar(config, &paths)
        .map_err(|e| format!("Failed to launch game: {}", e))?;
    
    // Minimize window during gameplay if configured
    let config_guard = state.config.read().await;
    let minimize_on_launch = config_guard.graficos
        .get("minimize_on_launch")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    drop(config_guard);
    
    if minimize_on_launch {
        let _ = window.minimize();
    }
    
    // Save session to database
    let _ = state.database.inserir_sessao(
        &game.id,
        &game.console,
        chrono::Utc::now().timestamp(),
        request.players.unwrap_or(1)
    );
    
    // Emit event
    state.app_handle.emit("game_started", serde_json::json!({
        "game_id": game.id,
        "console": game.console,
        "pid": handle.id
    })).ok();
    
    Ok(format!("Game launched with PID: {}", handle.id))
}

#[command]
pub async fn get_recent_games(
    state: State<'_, AppState>,
    limit: Option<usize>,
) -> Result<Vec<JogoIndexado>, String> {
    let all_games = state.game_indexer.escanear()
        .map_err(|e| format!("Failed to scan games: {}", e))?;
    
    let limit = limit.unwrap_or(10);
    let recent = all_games.into_iter().take(limit).collect();
    
    Ok(recent)
}

#[command]
pub async fn get_consoles(_state: State<'_, AppState>) -> Result<Vec<ConsoleInfoResponse>, String> {
    let consoles = vec![
        ConsoleInfoResponse { id: "nes".to_string(), nome: "Nintendo Entertainment System".to_string(), core: "nestopia".to_string(), extensoes: vec!["nes".to_string()], bios_obrigatorias: vec![], jogadores_max: 2 },
        ConsoleInfoResponse { id: "snes".to_string(), nome: "Super Nintendo".to_string(), core: "snes9x".to_string(), extensoes: vec!["sfc".to_string(), "smc".to_string()], bios_obrigatorias: vec![], jogadores_max: 2 },
        ConsoleInfoResponse { id: "gb".to_string(), nome: "Game Boy".to_string(), core: "gambatte".to_string(), extensoes: vec!["gb".to_string()], bios_obrigatorias: vec![], jogadores_max: 1 },
        ConsoleInfoResponse { id: "gbc".to_string(), nome: "Game Boy Color".to_string(), core: "gambatte".to_string(), extensoes: vec!["gbc".to_string()], bios_obrigatorias: vec![], jogadores_max: 1 },
        ConsoleInfoResponse { id: "gba".to_string(), nome: "Game Boy Advance".to_string(), core: "mgba".to_string(), extensoes: vec!["gba".to_string()], bios_obrigatorias: vec![], jogadores_max: 4 },
        ConsoleInfoResponse { id: "n64".to_string(), nome: "Nintendo 64".to_string(), core: "mupen64plus_next".to_string(), extensoes: vec!["n64".to_string(), "z64".to_string(), "v64".to_string()], bios_obrigatorias: vec![], jogadores_max: 4 },
        ConsoleInfoResponse { id: "psx".to_string(), nome: "PlayStation".to_string(), core: "beetle_psx".to_string(), extensoes: vec!["iso".to_string(), "bin".to_string(), "cue".to_string(), "chd".to_string()], bios_obrigatorias: vec!["scph1001.bin".to_string()], jogadores_max: 2 },
        ConsoleInfoResponse { id: "ps2".to_string(), nome: "PlayStation 2".to_string(), core: "pcsx2".to_string(), extensoes: vec!["iso".to_string(), "chd".to_string()], bios_obrigatorias: vec!["SCPH-39001.bin".to_string()], jogadores_max: 2 },
        ConsoleInfoResponse { id: "saturn".to_string(), nome: "Sega Saturn".to_string(), core: "beetle_saturn".to_string(), extensoes: vec!["iso".to_string(), "chd".to_string()], bios_obrigatorias: vec!["saturn_bios.bin".to_string()], jogadores_max: 2 },
        ConsoleInfoResponse { id: "dreamcast".to_string(), nome: "Dreamcast".to_string(), core: "flycast".to_string(), extensoes: vec!["gdi".to_string(), "chd".to_string()], bios_obrigatorias: vec!["dc_boot.bin".to_string(), "dc_flash.bin".to_string()], jogadores_max: 4 },
        ConsoleInfoResponse { id: "3do".to_string(), nome: "3DO".to_string(), core: "opera".to_string(), extensoes: vec!["iso".to_string(), "chd".to_string()], bios_obrigatorias: vec!["fz10_rom.bin".to_string()], jogadores_max: 2 },
        ConsoleInfoResponse { id: "atari2600".to_string(), nome: "Atari 2600".to_string(), core: "stella".to_string(), extensoes: vec!["a26".to_string()], bios_obrigatorias: vec![], jogadores_max: 2 },
        ConsoleInfoResponse { id: "lynx".to_string(), nome: "Atari Lynx".to_string(), core: "handy".to_string(), extensoes: vec!["lnx".to_string()], bios_obrigatorias: vec![], jogadores_max: 2 },
        ConsoleInfoResponse { id: "ngp".to_string(), nome: "Neo Geo Pocket".to_string(), core: "race".to_string(), extensoes: vec!["ngp".to_string(), "ngc".to_string()], bios_obrigatorias: vec![], jogadores_max: 2 },
        ConsoleInfoResponse { id: "pce".to_string(), nome: "PC Engine".to_string(), core: "beetle_pce_fast".to_string(), extensoes: vec!["pce".to_string(), "sgx".to_string()], bios_obrigatorias: vec![], jogadores_max: 2 },
        ConsoleInfoResponse { id: "wswan".to_string(), nome: "WonderSwan".to_string(), core: "beetle_wswan".to_string(), extensoes: vec!["ws".to_string(), "wsc".to_string()], bios_obrigatorias: vec![], jogadores_max: 1 },
        ConsoleInfoResponse { id: "vectrex".to_string(), nome: "Vectrex".to_string(), core: "vecx".to_string(), extensoes: vec!["vec".to_string()], bios_obrigatorias: vec![], jogadores_max: 1 },
    ];
    Ok(consoles)
}

// ============================================================================
// Emulator Management Commands
// ============================================================================

#[command]
pub async fn get_available_cores(_state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let paths = ArenaPaths::detect();
    let cores = CoreManager::cores_disponiveis(&paths);
    Ok(cores)
}

#[command]
pub async fn get_bios_status(_state: State<'_, AppState>, console: String) -> Result<Value, String> {
    let paths = ArenaPaths::detect();
    let status = arena_emulator::BiosManager::verificar_bios(&console, &paths);
    Ok(serde_json::to_value(status).unwrap_or(Value::Null))
}

// ============================================================================
// Settings Commands
// ============================================================================

#[command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<SettingsResponse, String> {
    let config = state.config.read().await;
    let config_value = serde_json::to_value(&*config).unwrap_or(Value::Null);
    drop(config);
    
    let hardware = Detector::info_completa();
    let hardware_value = serde_json::json!({
        "score": hardware.score,
        "max_score": 5,
        "perfil": hardware.perfil_grafico(),
        "cpu_cores": hardware.cpu_cores,
        "ram_mb": hardware.ram_mb,
        "gpu_vram_mb": hardware.gpu_vram_mb,
        "gpu_name": hardware.gpu_name,
    });
    
    Ok(SettingsResponse { config: config_value, hardware: hardware_value })
}

#[command]
pub async fn update_settings(
    state: State<'_, AppState>,
    request: UpdateSettingsRequest,
) -> Result<(), String> {
    let mut config = state.config.write().await;
    *config = serde_json::from_value(request.config).unwrap_or_default();
    let paths = ArenaPaths::detect();
    config.salvar(&paths).map_err(|e| format!("Failed to save config: {}", e))?;
    
    // Emit event
    state.app_handle.emit("config_changed", serde_json::json!({"status": "saved"})).ok();
    
    Ok(())
}

#[command]
pub async fn get_hardware_info(_state: State<'_, AppState>) -> Result<Value, String> {
    let info = Detector::info_completa();
    Ok(serde_json::json!({
        "score": info.score,
        "max_score": 5,
        "perfil": info.perfil_grafico(),
        "cpu_cores": info.cpu_cores,
        "cpu_threads": info.cpu_threads,
        "cpu_freq_mhz": info.cpu_freq_mhz,
        "cpu_brand": info.cpu_brand,
        "ram_mb": info.ram_mb,
        "ram_available_mb": info.ram_available_mb,
        "gpu_vram_mb": info.gpu_vram_mb,
        "gpu_name": info.gpu_name,
        "os_name": info.os_name,
        "os_version": info.os_version,
    }))
}

// ============================================================================
// Netplay Commands
// ============================================================================

#[command]
pub async fn connect_relay(
    state: State<'_, AppState>,
    request: RelayConnectRequest,
) -> Result<String, String> {
    let mut relay_guard = state.relay_client.lock().await;
    
    let client = RelayClient::conectar(&request.server, request.code)
        .await
        .map_err(|e| format!("Failed to connect to relay: {}", e))?;
    
    let my_code = client.meu_codigo().to_string();
    *relay_guard = Some(client);
    
    Ok(my_code)
}

#[command]
pub async fn connect_relay_to(
    state: State<'_, AppState>,
    request: RelayConnectToRequest,
) -> Result<(), String> {
    let relay_guard = state.relay_client.lock().await;
    if let Some(client) = relay_guard.as_ref() {
        client.conectar_a(&request.target_code)
            .await
            .map_err(|e| format!("Failed to connect to peer: {}", e))?;
        Ok(())
    } else {
        Err("Not connected to relay server".into())
    }
}

#[command]
pub async fn send_relay_data(
    state: State<'_, AppState>,
    request: RelaySendRequest,
) -> Result<(), String> {
    let relay_guard = state.relay_client.lock().await;
    if let Some(client) = relay_guard.as_ref() {
        client.enviar_dados(&request.target_code, request.data)
            .await
            .map_err(|e| format!("Failed to send data: {}", e))?;
        Ok(())
    } else {
        Err("Not connected to relay server".into())
    }
}

#[command]
pub async fn get_relay_events(state: State<'_, AppState>) -> Result<Vec<RelayMessage>, String> {
    let mut relay_guard = state.relay_client.lock().await;
    if let Some(client) = relay_guard.as_mut() {
        let mut events = Vec::new();
        // Try to get up to 10 events without blocking
        for _ in 0..10 {
            if let Ok(event) = tokio::time::timeout(
                std::time::Duration::from_millis(10),
                client.proximo_evento()
            ).await {
                if let Some(e) = event {
                    events.push(e);
                } else {
                    break;
                }
            } else {
                break;
            }
        }
        Ok(events)
    } else {
        Err("Not connected to relay server".into())
    }
}

// ============================================================================
// System Commands
// ============================================================================

#[command]
pub async fn open_external(url: String) -> Result<(), String> {
    tauri_plugin_opener::open_url(&url, None::<&str>)
        .map_err(|e| format!("Failed to open URL: {}", e))?;
    Ok(())
}

#[command]
pub async fn show_notification(
    app_handle: AppHandle,
    title: String,
    body: String,
) -> Result<(), String> {
    app_handle
        .notification()
        .builder()
        .title(title)
        .body(body)
        .show()
        .map_err(|e| format!("Failed to show notification: {}", e))?;
    Ok(())
}

#[command]
pub async fn minimize_window(window: Window) -> Result<(), String> {
    window.minimize().map_err(|e| format!("Failed to minimize: {}", e))?;
    Ok(())
}

#[command]
pub async fn maximize_window(window: Window) -> Result<(), String> {
    if window.is_maximized().unwrap_or(false) {
        window.unmaximize().map_err(|e| format!("Failed to unmaximize: {}", e))?;
    } else {
        window.maximize().map_err(|e| format!("Failed to maximize: {}", e))?;
    }
    Ok(())
}

#[command]
pub async fn close_window(window: Window) -> Result<(), String> {
    window.close().map_err(|e| format!("Failed to close: {}", e))?;
    Ok(())
}

#[command]
pub async fn is_fullscreen(window: Window) -> Result<bool, String> {
    Ok(window.is_fullscreen().unwrap_or(false))
}

#[command]
pub async fn toggle_fullscreen(window: Window) -> Result<(), String> {
    if window.is_fullscreen().unwrap_or(false) {
        window.set_fullscreen(false).map_err(|e| format!("Failed to exit fullscreen: {}", e))?;
    } else {
        window.set_fullscreen(true).map_err(|e| format!("Failed to enter fullscreen: {}", e))?;
    }
    Ok(())
}

#[command]
pub async fn copy_to_clipboard(app_handle: AppHandle, text: String) -> Result<(), String> {
    let clipboard: tauri::State<'_, tauri_plugin_clipboard::Clipboard> = app_handle.state();
    clipboard.write_text(text)
        .map_err(|e| format!("Failed to copy to clipboard: {}", e))?;
    Ok(())
}

// ============================================================================
// File Operations Commands (using callback-based dialog API)
// ============================================================================

#[command]
pub async fn pick_folder(
    app_handle: AppHandle,
    request: PickFolderRequest,
) -> Result<Vec<String>, String> {
    use std::sync::mpsc;
    
    let (tx, rx) = mpsc::channel();
    let title = request.title.clone();
    
    app_handle.dialog().file().set_title(title).pick_folders(move |result| {
        let paths = match result {
            Some(paths) => paths.into_iter().map(|p| p.to_string()).collect(),
            None => Vec::new(),
        };
        let _ = tx.send(paths);
    });
    
    rx.recv().map_err(|e| format!("Dialog failed: {}", e))
}

#[command]
pub async fn pick_file(
    app_handle: AppHandle,
    request: PickFileRequest,
) -> Result<Vec<String>, String> {
    use std::sync::mpsc;
    
    let (tx, rx) = mpsc::channel();
    let title = request.title.clone();
    let multiple = request.multiple;
    
    let mut dialog = app_handle.dialog().file().set_title(title);
    for filter in request.filters {
        let extensions: Vec<&str> = filter.extensions.iter().map(|s| s.as_str()).collect();
        dialog = dialog.add_filter(filter.name, &extensions);
    }
    
    if multiple {
        dialog.pick_files(move |result| {
            let paths = match result {
                Some(paths) => paths.into_iter().map(|p| p.to_string()).collect(),
                None => Vec::new(),
            };
            let _ = tx.send(paths);
        });
    } else {
        dialog.pick_file(move |result| {
            let paths = match result {
                Some(path) => vec![path.to_string()],
                None => Vec::new(),
            };
            let _ = tx.send(paths);
        });
    }
    
    rx.recv().map_err(|e| format!("Dialog failed: {}", e))
}

#[command]
pub async fn read_directory(
    _state: State<'_, AppState>,
    request: ReadDirectoryRequest,
) -> Result<Vec<String>, String> {
    use walkdir::WalkDir;
    
    let path = PathBuf::from(&request.path);
    if !path.exists() {
        return Err("Path does not exist".into());
    }
    
    let mut entries = Vec::new();
    let walker = if request.recursive {
        WalkDir::new(&path).into_iter()
    } else {
        WalkDir::new(&path).max_depth(1).into_iter()
    };
    
    for entry in walker.filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            let path_str = entry.path().to_string_lossy().to_string();
            
            if let Some(ref filters) = request.filter_extensions {
                let ext = entry.path().extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("");
                if !filters.iter().any(|f| f.eq_ignore_ascii_case(ext)) {
                    continue;
                }
            }
            
            entries.push(path_str);
        }
    }
    
    Ok(entries)
}

// ============================================================================
// Database / Session Commands
// ============================================================================

#[command]
pub async fn get_sessions(
    state: State<'_, AppState>,
    limit: Option<usize>,
) -> Result<Vec<Value>, String> {
    let limit = limit.unwrap_or(50);
    let sessions = state.database.listar_sessoes(limit)
        .map_err(|e| format!("Failed to get sessions: {}", e))?;
    Ok(sessions)
}

#[command]
pub async fn get_collection(
    state: State<'_, AppState>,
    console: Option<String>,
) -> Result<Vec<Value>, String> {
    let jogos = state.database.listar_acervo(console.as_deref())
        .map_err(|e| format!("Failed to get collection: {}", e))?;
    Ok(jogos)
}

// ============================================================================
// Organize Commands
// ============================================================================

#[command]
pub async fn organize_games(_state: State<'_, AppState>) -> Result<(), String> {
    let paths = ArenaPaths::detect();
    arena_games::Organizador::organizar(&paths.jogos)
        .map_err(|e| format!("Failed to organize games: {}", e))?;
    Ok(())
}