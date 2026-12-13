use arena_core::models::{GameInfo, GameSettings};
use arena_core::paths::ArenaPaths;
use arena_core::{ArenaError, Config};
use arena_emulator::launcher::Comando;
use arena_emulator::*;
use std::fs;
use std::path::PathBuf;

const EXT: &str = if cfg!(windows) { "dll" } else if cfg!(target_os = "macos") { "dylib" } else { "so" };

fn montar_pasta(nome: &str, nucleos: &[&str]) -> ArenaPaths {
    let raiz: PathBuf = std::env::temp_dir().join(format!("atlas-abrir-{nome}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&raiz);
    let paths = ArenaPaths::em(&raiz);
    paths.garantir_pastas().unwrap();
    for n in nucleos {
        fs::write(paths.retroarch.join("cores").join(format!("{n}_libretro.{EXT}")), "").unwrap();
    }
    let programa = if cfg!(windows) { "retroarch.exe" } else { "retroarch" };
    fs::write(paths.retroarch.join(programa), "").unwrap();
    paths
}

fn jogo(console: &str) -> GameInfo {
    GameInfo { id: "j".into(), name: "Jogo".into(), platform: console.into(), path: "/jogos/Jogo.x".into(), ..Default::default() }
}

fn montar(jogo: &GameInfo, config: &Config, perfil: GameSettings, netplay: Option<Netplay>, paths: &ArenaPaths)
    -> arena_core::Result<(Vec<String>, Option<String>)> {
    Launcher::montar(&LaunchConfig { jogo, config, perfil, hardware_score: 1, netplay }, paths)
        .map(|c| (c.argumentos.iter().map(|a| a.to_string_lossy().into_owned()).collect(), c.aviso))
}

#[test]
fn escolhe_o_nucleo_instalado_e_respeita_os_perfis() {
    let paths = montar_pasta("nucleo", &["nestopia", "fceumm", "mednafen_saturn"]);
    let mut config = Config::default();
    let nucleo = |config: &Config, perfil: GameSettings| montar(&jogo("nes"), config, perfil, None, &paths).unwrap().0[1].clone();
    assert!(nucleo(&config, Default::default()).contains("nestopia"));
    config.emulator.platforms.entry("nes".into()).or_default().core = "fceumm".into();
    assert!(nucleo(&config, Default::default()).contains("fceumm"));
    assert!(nucleo(&config, GameSettings { core: Some("nestopia".into()), ..Default::default() }).contains("nestopia"));
    // Núcleo que não existe: erro que diz o que fazer. Nome com caminho nunca sai da pasta dos núcleos.
    assert!(matches!(montar(&jogo("snes"), &config, Default::default(), None, &paths), Err(ArenaError::NucleoNaoInstalado(_))));
    assert!(CoreManager::encontrar("../cores/nestopia", &config, &paths).is_none());
    assert_eq!(CoreManager::cores_disponiveis(&config, &paths), ["fceumm", "mednafen_saturn", "nestopia"]);
    // O Saturn abre (o nome antigo, beetle_saturn, não existe) e avisa da BIOS.
    assert!(montar(&jogo("saturn"), &config, Default::default(), None, &paths).unwrap().1.unwrap().contains("BIOS"));
    fs::remove_dir_all(&paths.raiz).unwrap();
}

#[test]
fn os_ajustes_valem_so_na_partida() {
    let paths = montar_pasta("ajustes", &["nestopia"]);
    let filtro = paths.retroarch.join("shaders/shaders_slang/crt/crt-geom.slangp");
    fs::create_dir_all(filtro.parent().unwrap()).unwrap();
    fs::write(&filtro, "").unwrap();
    let perfil = GameSettings { shader: Some("crt-geom".into()), fullscreen: Some(false), ..Default::default() };
    let (args, _) = montar(&jogo("nes"), &Config::default(), perfil, None, &paths).unwrap();
    assert!(args.contains(&"--appendconfig".to_string()) && !args.contains(&"-c".to_string()));
    assert!(args.iter().any(|a| a.ends_with("crt-geom.slangp")));
    assert_eq!(args.last().unwrap(), "/jogos/Jogo.x");
    let texto = fs::read_to_string(paths.dados.join("partida.cfg")).unwrap();
    assert!(texto.contains("video_fullscreen = \"false\"") && texto.contains("config_save_on_exit = \"false\""));
    assert!(texto.contains("savefile_directory"));
    assert_eq!(Filtro::disponiveis(&paths).len(), 3); // nenhum, escala inteira e o que tem arquivo
    // Na pasta do ARENA, os saves continuam onde ele deixa.
    fs::create_dir_all(paths.raiz.join("servidor")).unwrap();
    fs::write(paths.raiz.join("servidor/consoles.json"), "{}").unwrap();
    montar(&jogo("nes"), &Config::default(), Default::default(), None, &paths).unwrap();
    assert!(!fs::read_to_string(paths.dados.join("partida.cfg")).unwrap().contains("savefile_directory"));
    fs::remove_dir_all(&paths.raiz).unwrap();
}

#[test]
fn partida_em_rede_e_emulador_de_fora() {
    let paths = montar_pasta("rede", &["nestopia"]);
    let mut config = Config::default();
    config.network.player_name = "--exec \"Ana\"".into();
    let entrar = Some(Netplay::Entrar("192.168.0.7".parse().unwrap()));
    let (args, _) = montar(&jogo("nes"), &config, Default::default(), entrar, &paths).unwrap();
    let texto = args.join(" ");
    assert!(texto.contains("--nick exec Ana --connect 192.168.0.7"), "{texto}");
    let (args, _) = montar(&jogo("nes"), &config, Default::default(), Some(Netplay::Hospedar), &paths).unwrap();
    assert!(args.contains(&"--host".to_string()));

    assert!(matches!(montar(&jogo("ps3"), &config, Default::default(), None, &paths), Err(ArenaError::EmuladorNaoEncontrado(_))));
    let programa = paths.emuladores.join("RPCS3").join(if cfg!(windows) { "rpcs3.exe" } else { "rpcs3" });
    fs::create_dir_all(programa.parent().unwrap()).unwrap();
    fs::write(&programa, "").unwrap();
    assert_eq!(montar(&jogo("ps3"), &config, Default::default(), None, &paths).unwrap().0, ["--no-gui", "/jogos/Jogo.x"]);
    fs::remove_dir_all(&paths.raiz).unwrap();
}

#[cfg(unix)]
#[test]
fn acompanha_o_jogo_ate_fechar() {
    let paths = montar_pasta("processo", &[]);
    let comando = |texto: &str| Comando { programa: "/bin/sh".into(), argumentos: vec!["-c".into(), texto.into()], aviso: None };
    let launcher = Launcher::default();
    let (enviar, receber) = std::sync::mpsc::channel();
    let abrir = |texto: &str| {
        let enviar = enviar.clone();
        launcher.lancar(&comando(texto), "j", &paths, move |fim| enviar.send(fim).unwrap())
    };
    let espera = std::time::Duration::from_secs(10);
    // Muito texto na saída: com o cano da 0.1, o emulador parava aqui para sempre.
    abrir("head -c 300000 /dev/zero | tr '\\0' 'a'").unwrap();
    assert!(matches!(abrir("true"), Err(ArenaError::JogoEmExecucao)));
    assert_eq!(receber.recv_timeout(espera).unwrap().code, 0);
    abrir("echo faltou o video; exit 3").unwrap();
    let fim = receber.recv_timeout(espera).unwrap();
    assert_eq!((fim.code, fim.problem.as_deref()), (3, Some("faltou o video")));
    abrir("sleep 60").unwrap();
    launcher.matar().unwrap();
    assert!(receber.recv_timeout(espera).is_ok() && !launcher.em_execucao());
    fs::remove_dir_all(&paths.raiz).unwrap();
}

#[test]
fn bios_reconhecida_pelo_conteudo() {
    let paths = montar_pasta("bios", &[]);
    assert!(BiosManager::tem_bios("nes", &paths) && !BiosManager::tem_bios("psx", &paths));
    let falsa = paths.raiz.join("scph5501.bin");
    fs::write(&falsa, "nao sou uma BIOS").unwrap();
    assert!(matches!(BiosManager::instalar_bios("psx", &falsa, &paths), Err(ArenaError::BiosInvalida { .. })));
    assert!(!paths.retroarch.join("system/scph5501.bin").exists());
    // A do PS2 varia: vale o nome.
    let ps2 = paths.raiz.join("SCPH-39001.bin");
    fs::write(&ps2, "x").unwrap();
    BiosManager::instalar_bios("ps2", &ps2, &paths).unwrap();
    assert!(BiosManager::tem_bios("ps2", &paths));
    fs::remove_dir_all(&paths.raiz).unwrap();
}
