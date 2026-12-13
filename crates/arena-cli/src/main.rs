//! O Atlas sem janela.
//!   arena                 o servidor da biblioteca em http://127.0.0.1:8778 (abra no navegador)
//!   arena jogos           lista os jogos (os do ARENA, se ele estiver aberto)
//!   arena jogar ID        abre um jogo
//!   arena relay [END]     o servidor de partidas pela internet (padrão 0.0.0.0:3478, UDP)
//!   arena nat             como a internet vê este computador

use arena_core::paths::ArenaPaths;
use arena_games::library::Filtro;
use arena_network::{NatTraversal, RelayServer};
use arena_web::Servicos;
use std::process::ExitCode;
use std::sync::Arc;

fn falhar(texto: impl std::fmt::Display) -> ExitCode {
    eprintln!("[ERRO] {texto}");
    ExitCode::FAILURE
}

#[tokio::main]
async fn main() -> ExitCode {
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    let paths = std::env::var_os("ATLAS_PASTA").map(|p| ArenaPaths::em(std::path::Path::new(&p))).unwrap_or_else(ArenaPaths::detect);
    match argumentos.first().map(String::as_str) {
        Some("relay") => {
            let endereco = argumentos.get(1).map_or("0.0.0.0:3478", String::as_str);
            let servidor = match RelayServer::new(endereco).await {
                Ok(s) => Arc::new(s),
                Err(e) => return falhar(format!("não abri o servidor de partidas em {endereco}: {e}")),
            };
            println!("Servidor de partidas em {endereco} (UDP). Ctrl+C fecha.");
            servidor.iniciar().await;
            ExitCode::SUCCESS
        }
        Some("nat") => {
            let config = arena_core::Config::carregar(&paths).unwrap_or_default();
            match NatTraversal::new(&config.network.stun_servers).await {
                Ok(nat) => {
                    let (tipo, publico) = nat.detectar_tipo_nat().await;
                    println!("NAT: {tipo:?}; endereço público: {}", publico.map_or("?".into(), |p| p.to_string()));
                    ExitCode::SUCCESS
                }
                Err(e) => falhar(e),
            }
        }
        comando => {
            let servicos = match Servicos::abrir(paths) {
                Ok(s) => s,
                Err(e) => return falhar(e),
            };
            match comando {
                Some("jogos") => match servicos.listar(&Filtro { page_size: Some(500), ..Default::default() }) {
                    Ok(pagina) => {
                        let origem = if servicos.pelo_arena() { "do ARENA" } else { "da pasta jogos" };
                        println!("{} jogos ({origem}):", pagina.total);
                        for jogo in pagina.games {
                            println!("  {:<10} {}  [{}]", jogo.platform, jogo.name, jogo.id);
                        }
                        ExitCode::SUCCESS
                    }
                    Err(e) => falhar(e),
                },
                Some("jogar") => match argumentos.get(1).map(|id| servicos.jogar(id, None, None)) {
                    Some(Ok(aviso)) => { println!("{aviso}"); ExitCode::SUCCESS }
                    Some(Err(e)) => falhar(e),
                    None => falhar("diga o id do jogo (arena jogos mostra)"),
                },
                None => {
                    let porta = servicos.config().web.port;
                    println!("Atlas Games em http://127.0.0.1:{porta} (Ctrl+C fecha).");
                    if servicos.pelo_arena() { println!("O ARENA está aberto: a biblioteca vem dele."); }
                    let resultado = arena_web::iniciar(Arc::clone(&servicos), porta).await;
                    servicos.fechar();
                    match resultado {
                        Ok(()) => ExitCode::SUCCESS,
                        Err(e) => falhar(format!("a porta {porta} não abriu: {e}")),
                    }
                }
                Some(outro) => falhar(format!("comando desconhecido: {outro}. Use: jogos, jogar, relay, nat")),
            }
        }
    }
}
