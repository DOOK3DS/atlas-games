//! Atlas Games: a janela nativa (Tauri 2). Os serviços (crates/arena-web) fazem o trabalho; aqui só a janela.

use tauri::Manager;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod commands;
mod state;

use commands::*;
use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info,tauri=warn".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            // O estado fica pronto ANTES de a janela aparecer: na 0.1 ele era montado depois, e um comando chamado
            // nesse meio tempo falhava ("state not managed").
            let estado = tauri::async_runtime::block_on(AppState::new(app.handle().clone()))
                .map_err(|e| format!("O Atlas não abriu: {e}"))?;
            app.manage(estado);
            if let Some(janela) = app.get_webview_window("main") {
                let tela_cheia = app.state::<AppState>().servicos.config().ui.start_fullscreen;
                let _ = janela.set_fullscreen(tela_cheia);
                let _ = janela.show();
                let _ = janela.set_focus();
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::Destroyed = event {
                if let Some(estado) = window.app_handle().try_state::<AppState>() {
                    estado.fechar();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_games, get_library_numbers, get_recent_games, get_game_details, set_game_settings,
            toggle_favorite, remove_game, add_game_path, scan_games, organize_games, get_consoles,
            launch_game, stop_game,
            get_available_cores, get_bios_status, download_core, install_bios,
            get_settings, update_settings, get_hardware_info, backup_data, reset_settings, clear_database,
            create_relay_session, join_relay_session, leave_relay_session, get_relay_session, test_network,
            open_external, show_notification, is_fullscreen, toggle_fullscreen, copy_to_clipboard, pick_folder,
        ])
        .run(tauri::generate_context!())
        .expect("erro ao abrir a janela do Atlas");
}

fn main() {
    run();
}
