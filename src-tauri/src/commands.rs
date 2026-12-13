//! Os comandos que a tela chama (invoke). Cada um só repassa aos serviços do Atlas (crates/arena-web/src/servicos.rs),
//! os mesmos do servidor HTTP: o que funciona num funciona no outro.

use crate::state::AppState;
use arena_core::consoles::{self, Console};
use arena_core::models::{GameInfo, GameSettings};
use arena_core::Config;
use arena_games::library::{Filtro, Numeros};
use arena_games::{Pagina, Relatorio};
use arena_hardware::HardwareInfo;
use arena_web::servicos::{Detalhes, Sessao};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tauri::{command, AppHandle, Manager, State, Window};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_notification::NotificationExt;

// rename_all = "snake_case": a tela manda { game_id }, como o resto do Atlas. Sem isso o Tauri 2 espera
// { gameId } e o comando falha (na 0.1, favoritar e esconder davam "missing required key gameId").
type Resposta<T> = Result<T, String>;

/// O trabalho de disco e de banco fora da thread da janela.
async fn fora<T: Send + 'static>(state: &State<'_, AppState>,
                                 f: impl FnOnce(&Arc<arena_web::Servicos>) -> arena_core::Result<T> + Send + 'static) -> Resposta<T> {
    let servicos = Arc::clone(&state.servicos);
    tauri::async_runtime::spawn_blocking(move || f(&servicos)).await.map_err(|e| e.to_string())?.map_err(|e| e.to_string())
}

// ---- Jogos ----

#[command(rename_all = "snake_case")]
pub async fn get_games(state: State<'_, AppState>, page: Option<usize>, page_size: Option<usize>, search: Option<String>,
                       platform: Option<String>, favorite_only: Option<bool>, sort_by: Option<String>,
                       sort_order: Option<String>) -> Resposta<Pagina> {
    let filtro = Filtro { page, page_size, search, platform, favorite_only, sort_by, sort_order };
    fora(&state, move |s| s.listar(&filtro)).await
}

#[command(rename_all = "snake_case")]
pub async fn get_library_numbers(state: State<'_, AppState>) -> Resposta<Numeros> {
    fora(&state, |s| s.numeros()).await
}

#[command(rename_all = "snake_case")]
pub async fn get_recent_games(state: State<'_, AppState>, limit: Option<usize>) -> Resposta<Vec<GameInfo>> {
    fora(&state, move |s| s.recentes(limit.unwrap_or(10))).await
}

#[command(rename_all = "snake_case")]
pub async fn get_game_details(state: State<'_, AppState>, game_id: String) -> Resposta<Detalhes> {
    fora(&state, move |s| s.detalhes(&game_id)).await
}

#[command(rename_all = "snake_case")]
pub async fn set_game_settings(state: State<'_, AppState>, game_id: String, settings: GameSettings) -> Resposta<()> {
    fora(&state, move |s| s.salvar_perfil(&game_id, &settings)).await
}

#[command(rename_all = "snake_case")]
pub async fn toggle_favorite(state: State<'_, AppState>, game_id: String) -> Resposta<bool> {
    fora(&state, move |s| s.alternar_favorito(&game_id)).await
}

#[command(rename_all = "snake_case")]
pub async fn remove_game(state: State<'_, AppState>, game_id: String) -> Resposta<()> {
    fora(&state, move |s| s.esconder(&game_id)).await
}

#[command(rename_all = "snake_case")]
pub async fn add_game_path(state: State<'_, AppState>, path: String) -> Resposta<()> {
    fora(&state, move |s| s.adicionar_pasta(&path)).await
}

#[derive(Debug, Deserialize)]
pub struct ScanGamesRequest {
    #[serde(default)]
    pub paths: Vec<String>,
}

#[command(rename_all = "snake_case")]
pub async fn scan_games(state: State<'_, AppState>, request: Option<ScanGamesRequest>) -> Resposta<usize> {
    let pastas = request.map(|r| r.paths).unwrap_or_default();
    fora(&state, move |s| {
        for pasta in pastas.iter().filter(|p| !s.config().games.library_paths.contains(p)) {
            s.adicionar_pasta(pasta)?;
        }
        s.escanear()
    }).await
}

#[command(rename_all = "snake_case")]
pub async fn organize_games(state: State<'_, AppState>) -> Resposta<Relatorio> {
    fora(&state, |s| s.organizar()).await
}

#[command(rename_all = "snake_case")]
pub fn get_consoles() -> Vec<Console> {
    consoles::todos().to_vec()
}

#[derive(Debug, Deserialize)]
pub struct LaunchGameRequest {
    pub game_id: String,
    #[serde(default)]
    pub fullscreen: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct LaunchResult {
    pub message: String,
}

#[command(rename_all = "snake_case")]
pub async fn launch_game(state: State<'_, AppState>, window: Window, request: LaunchGameRequest) -> Resposta<LaunchResult> {
    let message = fora(&state, move |s| s.jogar(&request.game_id, None, request.fullscreen)).await?;
    if state.servicos.config().ui.minimize_on_launch && !state.servicos.pelo_arena() {
        let _ = window.minimize();
    }
    Ok(LaunchResult { message })
}

#[command(rename_all = "snake_case")]
pub async fn stop_game(state: State<'_, AppState>) -> Resposta<()> {
    state.servicos.fechar_jogo().map_err(|e| e.to_string())
}

// ---- Emuladores ----

#[command(rename_all = "snake_case")]
pub fn get_available_cores(state: State<'_, AppState>) -> Vec<String> {
    state.servicos.nucleos()
}

#[command(rename_all = "snake_case")]
pub fn get_bios_status(state: State<'_, AppState>, console: String) -> serde_json::Value {
    serde_json::to_value(state.servicos.bios(&console)).unwrap_or_default()
}

/// Baixa o núcleo do console do buildbot oficial do libretro (só com internet, e só quando a pessoa pede).
#[command(rename_all = "snake_case")]
pub async fn download_core(state: State<'_, AppState>, platform: String) -> Resposta<String> {
    let console = consoles::por_id(&platform).ok_or("console desconhecido")?;
    let nucleo = console.nucleos.first().ok_or("este console abre por emulador de fora, sem núcleo")?.clone();
    let (sistema, extensao) = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => ("windows/x86_64", "dll"),
        ("linux", "x86_64") => ("linux/x86_64", "so"),
        ("linux", "aarch64") => ("linux/armhf", "so"),
        _ => return Err("baixe o núcleo pelo próprio RetroArch neste sistema".into()),
    };
    let endereco = format!("https://buildbot.libretro.com/nightly/{sistema}/latest/{nucleo}_libretro.{extensao}.zip");
    let resposta = reqwest::get(&endereco).await.map_err(|e| format!("sem internet? {e}"))?;
    if !resposta.status().is_success() {
        return Err(format!("o libretro não tem {nucleo} para este sistema ({})", resposta.status()));
    }
    let bytes = resposta.bytes().await.map_err(|e| e.to_string())?;
    let pasta = state.servicos.paths.retroarch.join("cores");
    // Só o arquivo do núcleo, pelo nome, e nunca fora da pasta.
    let nome = format!("{nucleo}_libretro.{extensao}");
    tauri::async_runtime::spawn_blocking(move || -> Resposta<()> {
        std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
        let mut arquivo = zip.by_name(&nome).map_err(|_| format!("{nome} não veio no pacote"))?;
        let temporario = pasta.join(format!("{nome}.baixando"));
        let mut saida = std::fs::File::create(&temporario).map_err(|e| e.to_string())?;
        std::io::copy(&mut arquivo, &mut saida).map_err(|e| e.to_string())?;
        std::fs::rename(&temporario, pasta.join(&nome)).map_err(|e| e.to_string())
    }).await.map_err(|e| e.to_string())??;
    Ok(nucleo)
}

// ---- Configurações ----

#[derive(Debug, Serialize)]
pub struct SettingsResponse {
    pub config: Config,
    pub hardware: HardwareInfo,
    pub arena: serde_json::Value,
}

#[command(rename_all = "snake_case")]
pub async fn get_settings(state: State<'_, AppState>) -> Resposta<SettingsResponse> {
    fora(&state, |s| Ok(SettingsResponse {
        config: s.config(),
        hardware: s.hardware(),
        arena: serde_json::json!({"situacao": s.situacao_do_arena(), "em_uso": s.pelo_arena(), "na_pasta": s.paths.na_pasta_do_arena()}),
    })).await
}

#[derive(Debug, Deserialize)]
pub struct UpdateSettingsRequest {
    pub config: Config,
}

#[command(rename_all = "snake_case")]
pub async fn update_settings(state: State<'_, AppState>, request: UpdateSettingsRequest) -> Resposta<()> {
    fora(&state, move |s| s.salvar_config(request.config)).await
}

#[command(rename_all = "snake_case")]
pub async fn get_hardware_info(state: State<'_, AppState>) -> Resposta<HardwareInfo> {
    fora(&state, |s| Ok(s.hardware())).await
}

#[command(rename_all = "snake_case")]
pub async fn backup_data(state: State<'_, AppState>) -> Resposta<String> {
    fora(&state, |s| s.backup()).await
}

#[command(rename_all = "snake_case")]
pub async fn reset_settings(state: State<'_, AppState>) -> Resposta<String> {
    fora(&state, |s| s.configuracao_de_fabrica()).await
}

#[command(rename_all = "snake_case")]
pub async fn clear_database(state: State<'_, AppState>) -> Resposta<String> {
    fora(&state, |s| s.limpar_banco()).await
}

// ---- Partidas em rede ----

#[derive(Debug, Deserialize)]
pub struct CreateSessionRequest {
    pub game_id: String,
    pub max_players: u8,
}

#[command(rename_all = "snake_case")]
pub async fn create_relay_session(state: State<'_, AppState>, request: CreateSessionRequest) -> Resposta<Sessao> {
    state.servicos.criar_sala(&request.game_id, request.max_players).await.map_err(|e| e.to_string())
}

#[derive(Debug, Deserialize)]
pub struct JoinSessionRequest {
    pub session_code: String,
    pub game_id: String,
}

#[command(rename_all = "snake_case")]
pub async fn join_relay_session(state: State<'_, AppState>, request: JoinSessionRequest) -> Resposta<Sessao> {
    state.servicos.entrar_na_sala(&request.session_code, &request.game_id).await.map_err(|e| e.to_string())
}

#[command(rename_all = "snake_case")]
pub async fn leave_relay_session(state: State<'_, AppState>) -> Resposta<()> {
    state.servicos.sair_da_sala().await;
    Ok(())
}

#[command(rename_all = "snake_case")]
pub fn get_relay_session(state: State<'_, AppState>) -> Option<Sessao> {
    state.servicos.sessao()
}

#[command(rename_all = "snake_case")]
pub async fn test_network(state: State<'_, AppState>) -> Resposta<serde_json::Value> {
    let config = state.servicos.config();
    let nat = arena_network::NatTraversal::new(&config.network.stun_servers).await.map_err(|e| e.to_string())?;
    let (tipo, publico) = nat.detectar_tipo_nat().await;
    Ok(serde_json::json!({
        "nat": tipo,
        "public_address": publico.map(|p| p.ip().to_string()),
        "lan_code": arena_network::codigo::endereco_local().map(arena_network::codigo::do_endereco),
    }))
}

// ---- Sistema ----

#[command(rename_all = "snake_case")]
pub async fn open_external(app: AppHandle, url: String) -> Resposta<()> {
    // Só páginas da internet: nada de arquivo ou programa por este caminho.
    if !url.starts_with("https://") {
        return Err("só endereços https".into());
    }
    tauri_plugin_opener::OpenerExt::opener(&app).open_url(url, None::<&str>).map_err(|e| e.to_string())
}

#[command(rename_all = "snake_case")]
pub async fn show_notification(app_handle: AppHandle, title: String, body: String) -> Resposta<()> {
    app_handle.notification().builder().title(title).body(body).show().map_err(|e| e.to_string())
}

#[command(rename_all = "snake_case")]
pub async fn is_fullscreen(window: Window) -> Resposta<bool> {
    window.is_fullscreen().map_err(|e| e.to_string())
}

#[command(rename_all = "snake_case")]
pub async fn toggle_fullscreen(window: Window) -> Resposta<()> {
    let agora = window.is_fullscreen().unwrap_or(false);
    window.set_fullscreen(!agora).map_err(|e| e.to_string())
}

#[command(rename_all = "snake_case")]
pub async fn copy_to_clipboard(app_handle: AppHandle, text: String) -> Resposta<()> {
    let clipboard = app_handle.state::<tauri_plugin_clipboard::Clipboard>();
    clipboard.write_text(text).map_err(|e| e.to_string())
}

#[derive(Debug, Deserialize)]
pub struct PickFolderRequest {
    pub title: String,
    #[serde(default)]
    pub multiple: bool,
}

#[command(rename_all = "snake_case")]
pub async fn pick_folder(app_handle: AppHandle, request: PickFolderRequest) -> Resposta<Vec<String>> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    let dialogo = app_handle.dialog().file().set_title(request.title);
    if request.multiple {
        dialogo.pick_folders(move |r| { let _ = tx.send(r.unwrap_or_default().into_iter().map(|p| p.to_string()).collect()); });
    } else {
        dialogo.pick_folder(move |r| { let _ = tx.send(r.into_iter().map(|p| p.to_string()).collect()); });
    }
    // Esperar sem segurar uma thread (o recv da 0.1 travava a janela enquanto a caixa estava aberta).
    rx.await.map_err(|e| e.to_string())
}

#[derive(Debug, Deserialize)]
pub struct PickFileRequest {
    pub title: String,
}

#[command(rename_all = "snake_case")]
pub async fn install_bios(state: State<'_, AppState>, app_handle: AppHandle, console: String, request: PickFileRequest)
    -> Resposta<Option<String>> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app_handle.dialog().file().set_title(request.title).pick_file(move |r| { let _ = tx.send(r); });
    let Some(arquivo) = rx.await.map_err(|e| e.to_string())? else { return Ok(None) };
    let caminho = arquivo.into_path().map_err(|e| e.to_string())?;
    fora(&state, move |s| arena_emulator::BiosManager::instalar_bios(&console, &caminho, &s.paths)).await.map(Some)
}
