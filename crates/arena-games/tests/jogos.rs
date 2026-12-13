use arena_core::{Config, Database};
use arena_games::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn pasta(nome: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("atlas-jogos-{nome}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

fn gravar(raiz: &Path, nome: &str, dados: impl AsRef<[u8]>) {
    let caminho = raiz.join(nome);
    fs::create_dir_all(caminho.parent().unwrap()).unwrap();
    fs::write(caminho, dados).unwrap();
}

#[test]
fn acha_os_jogos_em_qualquer_arrumacao() {
    let r = pasta("indexar");
    gravar(&r, "nes/Solto (USA) (Rev 1).nes", "x");
    gravar(&r, "nes/Na Pasta/Na Pasta.nes", "x");
    gravar(&r, "nes/Na Pasta/capa.png", "x");
    gravar(&r, "pessoais/Super Nintendo/Do Arena.sfc", "x");
    gravar(&r, "nes/Compactado.zip", "x");
    gravar(&r, "psx/Disco/Disco.cue", "FILE \"Disco (Track 1).bin\" BINARY\n  TRACK 01 MODE2/2352");
    gravar(&r, "psx/Disco/Disco (Track 1).bin", "x");
    gravar(&r, "nes/leia.txt", "x");
    gravar(&r, "sem pasta.iso", "x"); // .iso sozinha não diz o console
    let jogos = Indexer::new(&r).escanear(&[]);
    let nomes: Vec<_> = jogos.iter().map(|j| (j.nome.as_str(), j.console.as_str())).collect();
    assert_eq!(nomes, [("Compactado", "nes"), ("Disco", "psx"), ("Do Arena", "snes"), ("Na Pasta", "nes"), ("Solto", "nes")]);
    assert_eq!(jogos[4].regiao.as_deref(), Some("EUA"));
    assert_eq!(jogos[4].etiquetas, ["Rev 1"]);
    assert!(jogos[3].capa.is_some() && jogos[4].capa.is_none());
    // O mesmo id da versão 0.1, para o histórico continuar valendo.
    assert_eq!(jogos[3].id, blake3::hash(b"nes/Na Pasta/Na Pasta.nes").to_hex().to_string());
    // A mesma pasta escolhida de novo não repete.
    assert_eq!(Indexer::new(&r).escanear(&[r.join("nes").to_string_lossy().into_owned()]).len(), 5);
    fs::remove_dir_all(r).unwrap();
}

#[test]
fn identifica_pelo_conteudo() {
    let com = |tamanho: usize, marcas: &[(usize, &[u8])]| {
        let mut d = vec![0u8; tamanho];
        for (onde, marca) in marcas { d[*onde..onde + marca.len()].copy_from_slice(marca); }
        d
    };
    let disco = |resto: &[u8]| com(0x20000, &[(0x8001, b"CD001"), (0x8008, b"PLAYSTATION"), (0x10000, resto)]);
    for (esperado, dados) in [
        (Some("nes"), com(64, &[(0, b"NES\x1a")])),
        (Some("n64"), com(64, &[(0, &[0x37, 0x80, 0x40, 0x12])])),
        (Some("gameboy"), com(0x8000, &[(0x104, &[0xCE, 0xED, 0x66, 0x66, 0xCC, 0x0D])])),
        (Some("gba"), com(0x200, &[(4, &[0x24, 0xFF, 0xAE, 0x51]), (0xB2, &[0x96])])),
        (Some("genesis"), com(0x200, &[(0x100, b"SEGA MEGA DRIVE")])),
        (None, com(0x200, &[(0x100, b"SEGA 32X")])),
        (Some("snes"), com(0x8000, &[(0x7FDC, &[0x0F, 0xF0, 0xF0, 0x0F])])),
        (Some("saturn"), com(0x200, &[(0x10, b"SEGA SEGASATURN")])),
        (Some("dreamcast"), com(0x200, &[(0, b"SEGA SEGAKATANA")])),
        (Some("psx"), disco(b"BOOT = cdrom:\\SLUS")),
        (Some("ps2"), disco(b"BOOT2 = cdrom0:\\SLUS")),
        (None, vec![]),
        (None, vec![0; 0x20000]),
    ] {
        assert_eq!(Identificador::identificar(&dados), esperado);
    }
}

#[test]
fn organizar_nunca_sobrescreve() {
    let r = pasta("organizar");
    gravar(&r, "nes/Jogo/Jogo.nes", "ANTIGO");
    gravar(&r, "Jogo.nes", "novo");
    gravar(&r, "Outro.sfc", "x");
    gravar(&r, "Misterio.iso", "x");
    gravar(&r, "Disco.cue", "FILE \"Disco.bin\" BINARY");
    gravar(&r, "Disco.bin", [&[0u8; 16][..], b"SEGA SEGASATURN"].concat());
    gravar(&r, "foto.png", "x");
    let feito = Organizador::organizar(&r).unwrap();
    assert_eq!(fs::read_to_string(r.join("nes/Jogo/Jogo.nes")).unwrap(), "ANTIGO");
    assert!(r.join("Jogo.nes").exists());
    assert_eq!(feito.repetidos, ["Jogo.nes"]);
    assert_eq!(feito.sem_console, ["Misterio.iso"]);
    assert_eq!(feito.movidos, ["Disco.cue", "Outro.sfc"]);
    assert!(r.join("saturn/Disco/Disco.bin").exists() && r.join("foto.png").exists());
    fs::remove_dir_all(r).unwrap();
}

#[test]
fn a_biblioteca_filtra_ordena_e_pagina() {
    let r = pasta("biblioteca");
    for n in 0..7 { gravar(&r, &format!("jogos/nes/Jogo {n}.nes"), "x"); }
    gravar(&r, "jogos/snes/Ação.sfc", "x");
    let db = Arc::new(Database::new(&r.join("a.db")).unwrap());
    let b = Biblioteca::new(Indexer::new(&r.join("jogos")), Arc::clone(&db));
    let mut config = Config::default();
    let filtro = |f: &str| serde_json::from_str::<Filtro>(f).unwrap();

    let pagina = b.listar(&config, &filtro(r#"{"page": 2, "page_size": 5}"#)).unwrap();
    assert_eq!((pagina.total, pagina.page, pagina.games.len()), (8, 2, 3));
    assert_eq!(b.listar(&config, &filtro(r#"{"page": 99, "page_size": 5}"#)).unwrap().page, 2);
    assert_eq!(b.listar(&config, &filtro(r#"{"search": "AÇÃO", "platform": "snes"}"#)).unwrap().total, 1);

    let todos = b.todos(&config).unwrap();
    let (um, dois) = (&todos[1].id, &todos[2].id);
    db.alternar_favorito(um).unwrap();
    db.esconder(dois, true).unwrap();
    let sessao = db.inserir_sessao(um, "nes", 100, 1).unwrap();
    db.finalizar_sessao(sessao, 160, 0).unwrap();
    assert_eq!(b.listar(&config, &filtro(r#"{"favorite_only": true}"#)).unwrap().games[0].id, *um);
    assert_eq!(b.listar(&config, &filtro(r#"{"sort_by": "playtime"}"#)).unwrap().games[0].id, *um);
    assert_eq!(b.recentes(&config, 10).unwrap().len(), 1);
    let numeros = b.numeros(&config).unwrap();
    assert_eq!((numeros.games, numeros.favorites, numeros.played, numeros.platforms), (7, 1, 1, 2));
    config.games.show_hidden = true;
    assert_eq!(b.todos(&config).unwrap().len(), 8);
    drop((b, db));
    fs::remove_dir_all(r).unwrap();
}
