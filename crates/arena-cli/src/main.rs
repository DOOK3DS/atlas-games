use arena_core::{paths::ArenaPaths, Database, Config, EventBus};
use arena_games::Indexer;
use arena_hardware::Detector;
use arena_web::{AppState, iniciar};

#[tokio::main]
async fn main() {
    let paths = ArenaPaths::detect();
    println!("============================================");
    println!("  Arena Console v0.1.0 (Rust)");
    println!("============================================");
    println!();
    println!("Raiz: {}", paths.raiz.display());
    println!("Dados: {}", paths.dados.display());
    println!("Jogos: {}", paths.jogos.display());
    println!();

    if let Err(e) = paths.garantir_pastas() {
        eprintln!("Erro ao criar pastas: {}", e);
        std::process::exit(1);
    }
    println!("[OK] Pastas verificadas.");

    let score = Detector::detectar();
    println!("[OK] Hardware score: {}/5", score);
    println!();

    // Initialize database
    let db = Database::new(&paths.db_path()).expect("Falha ao inicializar banco de dados");
    println!("[OK] Banco de dados inicializado.");

    // Load config
    let config = Config::carregar(&paths).unwrap_or_default();
    println!("[OK] Configuração carregada.");

    // Initialize indexer
    let indexer = Indexer::new(&paths.jogos, &paths);
    println!("[OK] Indexer preparado.");

    // Event bus
    let event_bus = EventBus::new();
    println!("[OK] Event bus ativo.");

    let state = AppState {
        paths: std::sync::Arc::new(paths),
        config: std::sync::Arc::new(tokio::sync::RwLock::new(config)),
        db: std::sync::Arc::new(db),
        event_bus: std::sync::Arc::new(event_bus),
        indexer: std::sync::Arc::new(indexer),
    };

    println!("[OK] Iniciando servidor HTTP na porta 8777...");
    println!("[OK] Abra http://127.0.0.1:8777 no navegador");
    println!();

    if let Err(e) = iniciar(state, 8777).await {
        eprintln!("Erro no servidor: {}", e);
        std::process::exit(1);
    }
}