use std::sync::Arc;
use tokio::sync::{broadcast, Mutex};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum Event {
    JogoIniciado { jogo_id: String, console: String },
    JogoFinalizado { jogo_id: String, segundos: u64, problema: Option<String> },
    ConfigAlterada { chave: String, valor: serde_json::Value },
    HardwareDetectado { score: u8 },
    Erro { mensagem: String },
}

pub struct EventBus {
    tx: broadcast::Sender<Event>,
}

impl EventBus {
    pub fn new() -> Self {
        let (tx, _rx) = broadcast::channel(100);
        Self { tx }
    }

    pub fn emitir(&self, event: Event) {
        let _ = self.tx.send(event);
    }

    pub fn assinar(&self) -> broadcast::Receiver<Event> {
        self.tx.subscribe()
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone)]
pub struct SharedEventBus {
    inner: Arc<Mutex<EventBus>>,
}

impl SharedEventBus {
    pub fn new() -> Self {
        Self { inner: Arc::new(Mutex::new(EventBus::new())) }
    }

    pub async fn emitir(&self, event: Event) {
        self.inner.lock().await.emitir(event);
    }

    pub async fn assinar(&self) -> broadcast::Receiver<Event> {
        self.inner.lock().await.assinar()
    }
}

impl Default for SharedEventBus {
    fn default() -> Self {
        Self::new()
    }
}