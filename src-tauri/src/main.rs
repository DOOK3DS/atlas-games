//! Arena Console - Tauri 2 Native App
//! Entry point for the Tauri application

use tauri::Manager;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod commands;
mod state;

use commands::*;
use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info,arena=debug,tauri=warn".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let handle = app.handle().clone();
            let handle_for_state = handle.clone();

            // Initialize app state asynchronously
            tauri::async_runtime::spawn(async move {
                let state = AppState::new(handle_for_state).await;
                handle.manage(state);
            });

            // Hide window until fully initialized
            if let Some(window) = app.get_webview_window("main") {
                window.hide().ok();
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            // Graceful shutdown: abort HTTP server and save config when main window closes
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                if let Some(state) = window.app_handle().try_state::<AppState>() {
                    // Clone Arc handles cheaply; avoid needing AppState: Clone
                    let http_server = state.http_server.clone();
                    tauri::async_runtime::spawn_blocking(move || {
                        // Abort the listener task so the TcpListener is dropped and port 8777 is freed.
                        if let Some(handle) = http_server.blocking_lock().take() {
                            handle.abort();
                        }
                    });
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            // Game management
            get_games,
            get_game_details,
            scan_games,
            launch_game,
            get_recent_games,
            get_consoles,
            // Emulator management
            get_available_cores,
            get_bios_status,
            // Settings
            get_settings,
            update_settings,
            get_hardware_info,
            // Netplay
            connect_relay,
            connect_relay_to,
            send_relay_data,
            get_relay_events,
            // System
            open_external,
            show_notification,
            minimize_window,
            maximize_window,
            close_window,
            is_fullscreen,
            toggle_fullscreen,
            // Clipboard
            copy_to_clipboard,
            // File operations
            pick_folder,
            pick_file,
            read_directory,
            // Database / Sessions
            get_sessions,
            get_collection,
            // Organize
            organize_games,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn main() {
    run();
}