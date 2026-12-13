use arena_core::paths::ArenaPaths;
use arena_web::{criar_router, Servicos};
use std::io::{Read, Write};
use std::net::TcpStream;

fn pedir(porta: u16, texto: &str) -> String {
    let mut c = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    c.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
    c.write_all(texto.as_bytes()).unwrap();
    let mut r = Vec::new();
    let _ = c.read_to_end(&mut r);
    let r = String::from_utf8_lossy(&r).into_owned();
    r
}

#[tokio::test(flavor = "multi_thread")]
async fn a_biblioteca_pelo_navegador_e_so_deste_computador() {
    std::env::set_var("ARENA_PORTA", "1"); // nenhum ARENA aberto nesta porta
    let raiz = std::env::temp_dir().join(format!("atlas-web-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&raiz);
    std::fs::create_dir_all(raiz.join("jogos/nes")).unwrap();
    std::fs::write(raiz.join("jogos/nes/Jogo.nes"), "x").unwrap();
    std::fs::write(raiz.join("jogos/nes/Jogo.png"), "png").unwrap();
    let servicos = Servicos::abrir(ArenaPaths::em(&raiz)).unwrap();
    let ouvinte = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(ouvinte, criar_router(servicos)).await });

    let porta2 = porta;
    let (lista, capa, outro_site, cors, ruim, jogar) = tokio::task::spawn_blocking(move || {
        let local = |rota: &str| pedir(porta2, &format!("GET {rota} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"));
        let lista = local("/api/v1/jogos?page_size=5");
        let id = lista.split("\"id\":\"").nth(1).unwrap().split('"').next().unwrap().to_string();
        (lista, local(&format!("/api/v1/capa/{id}")),
         pedir(porta2, "GET /api/v1/jogos HTTP/1.1\r\nHost: site.com\r\nConnection: close\r\n\r\n"),
         pedir(porta2, "OPTIONS /api/v1/config HTTP/1.1\r\nHost: 127.0.0.1\r\nOrigin: https://site.com\r\nAccess-Control-Request-Method: POST\r\nConnection: close\r\n\r\n"),
         pedir(porta2, "POST /api/v1/config HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: 12\r\nConnection: close\r\n\r\n{\"games\": 1}"),
         {
             let corpo = format!("{{\"game_id\":\"{id}\"}}");
             pedir(porta2, &format!("POST /api/v1/jogar HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}", corpo.len()))
         })
    }).await.unwrap();
    assert!(lista.contains("\"name\":\"Jogo\"") && lista.contains("\"platform\":\"nes\"") && lista.contains("\"total\":1"), "{lista}");
    assert!(capa.starts_with("HTTP/1.1 200") && capa.ends_with("png"));
    assert!(outro_site.starts_with("HTTP/1.1 403"));
    assert!(!cors.to_lowercase().contains("access-control-allow-origin"));
    assert!(ruim.starts_with("HTTP/1.1 400"));
    // Sem RetroArch na pasta: o erro diz o que fazer.
    assert!(jogar.contains("Coloque a pasta dele em retroarch/") || jogar.contains("Baixe pelo RetroArch"), "{jogar}");
    let _ = std::fs::remove_dir_all(&raiz);
}
