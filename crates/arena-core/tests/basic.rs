use arena_core::models::GameSettings;
use arena_core::paths::ArenaPaths;
use arena_core::{Config, Database};
use std::path::PathBuf;

fn pasta(nome: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("atlas-core-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn test_paths_detect() {
    assert!(!ArenaPaths::detect().raiz.as_os_str().is_empty());
}

#[test]
fn test_garantir_pastas() {
    let raiz = pasta("pastas");
    ArenaPaths::em(&raiz).garantir_pastas().unwrap();
    assert!(raiz.join("dados/atlas/saves").is_dir());
    std::fs::remove_dir_all(raiz).unwrap();
}

#[test]
fn na_pasta_do_arena_nada_dele_e_tocado() {
    let raiz = pasta("arena");
    std::fs::create_dir_all(raiz.join("servidor")).unwrap();
    std::fs::create_dir_all(raiz.join("dados/saves")).unwrap();
    std::fs::write(raiz.join("servidor/consoles.json"), "{}").unwrap();
    for nome in ["dados/arena.db", "dados/config.json", "dados/saves/a.srm"] {
        std::fs::write(raiz.join(nome), "do ARENA").unwrap();
    }
    let paths = ArenaPaths::em(&raiz);
    paths.garantir_pastas().unwrap();
    Database::new(&paths.db_path()).unwrap();
    Config::default().salvar(&paths).unwrap();
    for nome in ["dados/arena.db", "dados/config.json", "dados/saves/a.srm"] {
        assert_eq!(std::fs::read_to_string(raiz.join(nome)).unwrap(), "do ARENA");
    }
    assert!(!paths.saves.join("a.srm").exists());
    std::fs::remove_dir_all(raiz).unwrap();
}

#[test]
fn os_saves_da_versao_0_1_vem_junto() {
    let raiz = pasta("antiga");
    std::fs::create_dir_all(raiz.join("dados/saves")).unwrap();
    std::fs::write(raiz.join("dados/saves/a.srm"), "save").unwrap();
    let paths = ArenaPaths::em(&raiz);
    paths.garantir_pastas().unwrap();
    assert_eq!(std::fs::read_to_string(paths.saves.join("a.srm")).unwrap(), "save");
    assert!(raiz.join("dados/saves/a.srm").exists());
    std::fs::remove_dir_all(raiz).unwrap();
}

#[test]
fn configuracao_errada_nao_apaga_a_boa() {
    let raiz = pasta("config");
    let paths = ArenaPaths::em(&raiz);
    paths.garantir_pastas().unwrap();
    let mut config = Config::default();
    config.games.library_paths.push("D:/jogos".into());
    config.salvar(&paths).unwrap();
    assert_eq!(Config::carregar(&paths).unwrap(), config);
    // Campo que falta vem do padrão; tipo errado é erro.
    assert_eq!(Config::de_json("{\"ui\":{\"theme\":\"light\"}}").unwrap().web.port, 8778);
    assert!(Config::de_json("{\"games\": 1}").is_err());
    assert!(Config::de_json("{\"web\":{\"port\":8777}}").is_err());
    // Arquivo cortado no meio: abre com o padrão e guarda o estragado.
    std::fs::write(paths.config_path(), "{\"games\": ").unwrap();
    assert_eq!(Config::carregar(&paths).unwrap(), Config::default());
    assert!(paths.dados.join("config.json.estragado").exists());
    std::fs::remove_dir_all(raiz).unwrap();
}

#[test]
fn favoritos_sessoes_e_perfis() {
    let raiz = pasta("banco");
    let db = Database::new(&raiz.join("a.db")).unwrap();
    assert!(db.alternar_favorito("j").unwrap());
    assert!(db.favoritos().unwrap().contains("j"));
    assert!(!db.alternar_favorito("j").unwrap());
    let a = db.inserir_sessao("j", "nes", 1000, 1).unwrap();
    db.finalizar_sessao(a, 1090, 0).unwrap();
    db.inserir_sessao("j", "nes", 5000, 2).unwrap(); // ficou sem fim
    let jogado = &db.jogados().unwrap()["j"];
    assert_eq!((jogado.vezes, jogado.segundos, jogado.ultima), (2, 90, 5000));
    let perfil = GameSettings { core: Some("nestopia".into()), ..Default::default() };
    db.salvar_perfil_do_jogo("j", &perfil).unwrap();
    assert_eq!(db.perfil_do_jogo("j").unwrap(), perfil);
    db.copiar_para(&raiz.join("copia.db")).unwrap();
    db.limpar().unwrap();
    assert!(db.jogados().unwrap().is_empty());
    assert_eq!(Database::new(&raiz.join("copia.db")).unwrap().jogados().unwrap().len(), 1);
    drop(db);
    std::fs::remove_dir_all(raiz).unwrap();
}
