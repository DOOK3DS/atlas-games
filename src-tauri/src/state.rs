//! O estado da janela: os serviços do Atlas (os mesmos do servidor HTTP) e o servidor HTTP aberto junto.

use arena_core::paths::ArenaPaths;
use arena_core::Event;
use arena_web::Servicos;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter};
use tracing::{error, info};

pub struct AppState {
    pub servicos: Arc<Servicos>,
    pub http_server: Mutex<Option<tokio::task::JoinHandle<()>>>,
}

impl AppState {
    pub async fn new(app_handle: AppHandle) -> Result<Self, String> {
        let paths = ArenaPaths::detect();
        info!("Pasta do Atlas: {:?} (pasta do ARENA: {})", paths.raiz, paths.na_pasta_do_arena());
        let servicos = Servicos::abrir(paths).map_err(|e| e.to_string())?;

        // Os eventos dos serviços viram eventos da tela (o jogo fechou, a configuração mudou).
        let mut eventos = servicos.eventos.assinar();
        let tela = app_handle.clone();
        tauri::async_runtime::spawn(async move {
            while let Ok(evento) = eventos.recv().await {
                let nome = match &evento {
                    Event::JogoIniciado { .. } => "game_started",
                    Event::JogoFinalizado { .. } => "game_finished",
                    Event::ConfigAlterada { .. } => "config_changed",
                    _ => continue,
                };
                let _ = tela.emit(nome, &evento);
            }
        });

        let config = servicos.config();
        let mut http_server = None;
        if config.web.enable_http_server {
            let (porta, para_o_servidor) = (config.web.port, Arc::clone(&servicos));
            http_server = Some(tokio::spawn(async move {
                if let Err(e) = arena_web::iniciar(para_o_servidor, porta).await {
                    error!("O servidor HTTP não abriu na porta {porta}: {e}");
                }
            }));
        }
        Ok(Self { servicos, http_server: Mutex::new(http_server) })
    }

    /// Ao fechar a janela: solta a porta, fecha o jogo aberto e junta o banco.
    pub fn fechar(&self) {
        if let Some(servidor) = self.http_server.lock().unwrap_or_else(|p| p.into_inner()).take() {
            servidor.abort();
        }
        self.servicos.fechar();
    }
}
