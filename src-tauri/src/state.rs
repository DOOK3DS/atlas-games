//! Shared application state for Tauri

use arena_core::{config::Config, db::Database, paths::ArenaPaths, EventBus};
use arena_games::indexer::Indexer;
use arena_hardware::detector::Detector;
use arena_network::relay::RelayClient;
use arena_web::AppState as WebAppState;
use arena_web::criar_router;
use std::net::{SocketAddr, Ipv4Addr};
use std::sync::Arc;
use tauri::{AppHandle, Manager, WebviewWindow};
use tokio::sync::{RwLock, Mutex};
use tracing::{info, error};

pub struct AppState {
    pub app_handle: AppHandle,
    pub config: Arc<RwLock<Config>>,
    pub database: Arc<Database>,
    pub game_indexer: Arc<Indexer>,
    pub hardware_detector: Arc<Detector>,
    pub relay_client: Arc<Mutex<Option<RelayClient>>>,
    pub http_server: Arc<Mutex<Option<tokio::task::JoinHandle<()>>>>,
    pub http_server_addr: Arc<RwLock<Option<SocketAddr>>>,
}

impl AppState {
    pub async fn new(app_handle: AppHandle) -> Self {
        info!("Initializing Arena Console application state...");

        // Initialize paths
        let paths = ArenaPaths::detect();
        info!("App paths: {:?}", paths.raiz);

        // Ensure directories exist
        let _ = paths.garantir_pastas();

        // Load or create config
        let config = Config::carregar(&paths).unwrap_or_else(|_| {
            info!("Creating default configuration");
            Config::default()
        });

        // Wrap config in Arc<RwLock> early so we can share it
        let config = Arc::new(RwLock::new(config));

        // Initialize database
        let database = Arc::new(Database::new(&paths.db_path())
            .expect("Failed to initialize database"));
        info!("Database initialized at: {:?}", paths.db_path());

        // Initialize hardware detector
        let hardware_detector = Arc::new(Detector);
        let hw_info = Detector::info_completa();
        info!("Hardware detected: {} (score: {})", hw_info.gpu_name, hw_info.score);

        // Initialize game indexer (not wrapped in Mutex since Indexer methods are synchronous)
        let game_indexer = Arc::new(Indexer::new(&paths.jogos, &paths));

        // Initialize relay client (will be connected on demand)
        let relay_client = Arc::new(Mutex::new(None));

        // Start HTTP server in background (for backward compatibility / remote access)
        let http_server = Arc::new(Mutex::new(None));
        let http_server_addr = Arc::new(RwLock::new(None));
        Self::start_http_server(
            app_handle.clone(),
            config.clone(),
            database.clone(),
            game_indexer.clone(),
            relay_client.clone(),
            http_server.clone(),
            http_server_addr.clone(),
        ).await;

        info!("Application state initialized successfully");

        // Show main window after initialization
        if let Some(window) = app_handle.get_webview_window("main") {
            let _ = window.show();
            let _ = window.set_focus();
        }

        Self {
            app_handle,
            config,
            database,
            game_indexer,
            hardware_detector,
            relay_client,
            http_server,
            http_server_addr,
        }
    }

    async fn start_http_server(
        _app_handle: AppHandle,
        config: Arc<RwLock<Config>>,
        database: Arc<Database>,
        game_indexer: Arc<Indexer>,
        _relay_client: Arc<Mutex<Option<RelayClient>>>,
        http_server: Arc<Mutex<Option<tokio::task::JoinHandle<()>>>>,
        http_server_addr: Arc<RwLock<Option<SocketAddr>>>,
    ) {
        // Check if HTTP server is enabled in config
        let (enable_http, bind_address, port) = {
            let cfg = config.read().await;
            let graficos = &cfg.graficos;
            let enable_http = graficos.get("enable_http_server").and_then(|v| v.as_bool()).unwrap_or(true);
            let bind_address = graficos.get("bind_address").and_then(|v| v.as_str()).unwrap_or("127.0.0.1").to_string();
            let port = graficos.get("port").and_then(|v| v.as_u64()).unwrap_or(8777) as u16;
            (enable_http, bind_address, port)
        };

        if !enable_http {
            info!("HTTP server disabled in config");
            return;
        }

        let addr: SocketAddr = SocketAddr::new(
            bind_address.parse::<Ipv4Addr>().unwrap_or(Ipv4Addr::new(127, 0, 0, 1)).into(),
            port,
        );

        let paths = ArenaPaths::detect();
        let router = criar_router(WebAppState {
            paths: Arc::new(paths),
            config: config.clone(),
            db: database.clone(),
            event_bus: Arc::new(EventBus::new()),
            indexer: game_indexer.clone(),
        });

        let handle = tokio::spawn(async move {
            let listener = match tokio::net::TcpListener::bind(addr).await {
                Ok(l) => l,
                Err(e) => {
                    error!("Failed to bind HTTP server to {}: {}", addr, e);
                    return;
                }
            };
            let actual_addr = listener.local_addr().unwrap();
            *http_server_addr.write().await = Some(actual_addr);
            info!("HTTP server listening on http://{}", actual_addr);

            if let Err(e) = axum::serve(listener, router).await {
                error!("HTTP server error: {}", e);
            }
        });

        *http_server.lock().await = Some(handle);
    }

    pub async fn shutdown(&self) {
        info!("Shutting down application state...");
        
        // Stop HTTP server
        if let Some(handle) = self.http_server.lock().await.take() {
            handle.abort();
        }

        // Save config
        if let Err(e) = self.config.read().await.salvar(&ArenaPaths::detect()) {
            error!("Failed to save config on shutdown: {}", e);
        }

        info!("Application state shutdown complete");
    }

    pub fn get_main_window(&self) -> Option<WebviewWindow> {
        self.app_handle.get_webview_window("main")
    }

    pub async fn show_main_window(&self) {
        if let Some(window) = self.get_main_window() {
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
}