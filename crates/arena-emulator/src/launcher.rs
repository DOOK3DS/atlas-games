use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use arena_core::consoles;
use arena_core::models::{GameInfo, GameSettings};
use arena_core::paths::ArenaPaths;
use arena_core::{ArenaError, Config, Result};
use serde::Serialize;
use crate::bios::BiosManager;
use crate::graphics::{Filtro, GraphicsProfile, FILTROS};
use crate::standalone;

/// A extensão dos núcleos em cada sistema.
const EXTENSAO_DO_NUCLEO: &str = if cfg!(windows) { "dll" } else if cfg!(target_os = "macos") { "dylib" } else { "so" };

/// Partida em rede pelo próprio RetroArch (porta 55435).
#[derive(Debug, Clone, PartialEq)]
pub enum Netplay {
    Hospedar,
    Entrar(std::net::Ipv4Addr),
}

pub struct LaunchConfig<'a> {
    pub jogo: &'a GameInfo,
    pub config: &'a Config,
    /// O perfil deste jogo (o que foi mudado só para ele).
    pub perfil: GameSettings,
    pub hardware_score: u8,
    pub netplay: Option<Netplay>,
}

/// O programa e os argumentos, prontos para abrir.
#[derive(Debug, Clone, PartialEq)]
pub struct Comando {
    pub programa: PathBuf,
    pub argumentos: Vec<OsString>,
    /// O que a tela deve avisar (BIOS que falta).
    pub aviso: Option<String>,
}

/// Como a partida terminou.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Fim {
    pub game_id: String,
    pub seconds: u64,
    pub code: i32,
    /// Preenchido quando o emulador fechou logo ao abrir, com erro.
    pub problem: Option<String>,
}

/// Abre um jogo por vez e acompanha até ele fechar.
#[derive(Clone, Default)]
pub struct Launcher {
    atual: Arc<Mutex<Option<Child>>>,
}

impl Launcher {
    fn atual(&self) -> MutexGuard<'_, Option<Child>> {
        self.atual.lock().unwrap_or_else(|presa| presa.into_inner())
    }

    /// Abre o jogo. `ao_fechar` roda (em outra thread) quando o emulador fecha.
    pub fn lancar(&self, comando: &Comando, jogo_id: &str, paths: &ArenaPaths,
                  ao_fechar: impl FnOnce(Fim) + Send + 'static) -> Result<u32> {
        let mut atual = self.atual();
        if atual.is_some() {
            return Err(ArenaError::JogoEmExecucao);
        }
        // A saída vai para um arquivo. Num cano (piped) que ninguém lê, o emulador trava quando ele enche.
        let registro = paths.logs().join("partida.log");
        let saida = fs::File::create(&registro)?;
        let child = Command::new(&comando.programa)
            .args(&comando.argumentos)
            .current_dir(comando.programa.parent().unwrap_or(Path::new(".")))
            .stdin(Stdio::null())
            .stdout(saida.try_clone()?)
            .stderr(saida)
            .spawn()
            .map_err(|_| ArenaError::EmuladorNaoEncontrado(comando.programa.display().to_string()))?;
        let pid = child.id();
        *atual = Some(child);
        drop(atual);

        let (launcher, game_id, inicio) = (self.clone(), jogo_id.to_string(), Instant::now());
        std::thread::spawn(move || {
            let code = launcher.aguardar();
            let seconds = inicio.elapsed().as_secs();
            let problem = (code != 0 && seconds < 5).then(|| ultimas_linhas(&registro));
            ao_fechar(Fim { game_id, seconds, code, problem });
        });
        Ok(pid)
    }

    /// Espera o emulador fechar sem segurar a trava, para o `matar` poder agir.
    fn aguardar(&self) -> i32 {
        loop {
            std::thread::sleep(Duration::from_millis(250));
            let mut atual = self.atual();
            let Some(child) = atual.as_mut() else { return -1 };
            match child.try_wait() {
                Ok(None) => continue,
                Ok(Some(status)) => {
                    *atual = None;
                    return status.code().unwrap_or(-1);
                }
                Err(_) => {
                    *atual = None;
                    return -1;
                }
            }
        }
    }

    pub fn em_execucao(&self) -> bool {
        self.atual().is_some()
    }

    /// Fecha o jogo à força. O `aguardar` percebe e termina a partida.
    pub fn matar(&self) -> Result<()> {
        if let Some(child) = self.atual().as_mut() {
            child.kill()?;
        }
        Ok(())
    }

    /// Escolhe o emulador, o núcleo e os ajustes, e monta a linha de comando.
    pub fn montar(pedido: &LaunchConfig, paths: &ArenaPaths) -> Result<Comando> {
        let (jogo, config) = (pedido.jogo, pedido.config);
        let console = consoles::por_id(&jogo.platform)
            .ok_or_else(|| ArenaError::ConsoleNaoSuportado(jogo.platform.clone()))?;
        let do_console = config.emulator.platforms.get(&console.id).cloned().unwrap_or_default();
        let tela_cheia = pedido.perfil.fullscreen.unwrap_or(do_console.fullscreen);
        let aviso = (!BiosManager::tem_bios(&console.id, paths)).then(|| format!(
            "Falta a BIOS de {} em retroarch/system. Alguns jogos não abrem sem ela.", console.nome));

        // O emulador de fora: quando a pessoa pede, ou quando não existe núcleo para o console.
        let escolha = if do_console.emulator == "auto" { &config.emulator.default_emulator } else { &do_console.emulator };
        if let (Some(externo), None) = (&console.externo, &pedido.netplay) {
            if escolha == "standalone" || console.nucleos.is_empty() {
                let programa = standalone::programa(externo, paths).ok_or_else(|| ArenaError::EmuladorNaoEncontrado(
                    format!("{externo}. Coloque a pasta dele em emuladores/")))?;
                let mut argumentos: Vec<OsString> =
                    standalone::opcoes(externo, tela_cheia).into_iter().map(OsString::from).collect();
                argumentos.push(jogo.path.clone().into());
                return Ok(Comando { programa, argumentos, aviso: None });
            }
        }

        // O núcleo: o do jogo, o do console ou o primeiro instalado da lista.
        let pedidos = [pedido.perfil.core.as_deref(), Some(do_console.core.as_str())];
        let pedido_de_nucleo = pedidos.into_iter().flatten().find(|n| !matches!(*n, "" | "auto" | "default"));
        let nucleo = match pedido_de_nucleo {
            Some(nome) => CoreManager::encontrar(nome, config, paths),
            None => console.nucleos.iter().find_map(|nome| CoreManager::encontrar(nome, config, paths)),
        }.ok_or_else(|| ArenaError::NucleoNaoInstalado(format!(
            "{}. Baixe pelo RetroArch: Menu Principal, Atualizador On-line, Baixar um núcleo",
            pedido_de_nucleo.unwrap_or(&console.nucleos.join(" ou ")))))?;

        let programa = Self::encontrar_retroarch(paths)
            .ok_or_else(|| ArenaError::EmuladorNaoEncontrado("RetroArch. Coloque a pasta dele em retroarch/".into()))?;

        let perfil_de_video = GraphicsProfile::para_hardware(pedido.hardware_score);
        let escolhido = pedido.perfil.shader.as_deref().unwrap_or(&config.hardware.shader);
        let filtro = if escolhido == "auto" { perfil_de_video.shader.unwrap_or("none") } else { escolhido };
        let filtro = FILTROS.iter().find(|f| f.id == filtro).copied().unwrap_or(FILTROS[0]);

        let arquivo = paths.dados.join("partida.cfg");
        fs::write(&arquivo, Self::ajustes(&perfil_de_video, &filtro, tela_cheia, config, paths))?;

        // --appendconfig, e não -c: os ajustes valem só nesta partida, por cima da configuração da pessoa.
        let mut argumentos: Vec<OsString> = vec!["-L".into(), nucleo.into(), "--appendconfig".into(), arquivo.into()];
        if let Some(caminho) = filtro.caminho(paths) {
            argumentos.extend(["--set-shader".into(), caminho.into()]);
        }
        if let Some(netplay) = &pedido.netplay {
            argumentos.extend(["--nick".into(), apelido(&config.network.player_name).into()]);
            match netplay {
                Netplay::Hospedar => argumentos.push("--host".into()),
                Netplay::Entrar(endereco) => argumentos.extend(["--connect".into(), endereco.to_string().into()]),
            }
        }
        argumentos.push(jogo.path.clone().into());
        Ok(Comando { programa, argumentos, aviso })
    }

    fn ajustes(perfil: &GraphicsProfile, filtro: &Filtro, tela_cheia: bool, config: &Config, paths: &ArenaPaths) -> String {
        let mut texto = perfil.para_retroarch_config();
        texto.push_str(&format!("video_fullscreen = \"{tela_cheia}\"\n"));
        texto.push_str(&format!("video_scale_integer = \"{}\"\n", filtro.id == "pixel-perfect"));
        texto.push_str(&format!("video_shader_enable = \"{}\"\n", filtro.caminho(paths).is_some()));
        texto.push_str(&format!("fps_show = \"{}\"\n", config.ui.show_fps));
        // Sem isto, o RetroArch gravaria os ajustes desta partida na configuração da pessoa ao fechar.
        texto.push_str("config_save_on_exit = \"false\"\n");
        // Na pasta do ARENA, os saves ficam onde o ARENA deixa: o mesmo jogo continua nos dois programas.
        if !paths.na_pasta_do_arena() {
            for (chave, pasta) in [
                ("system_directory", paths.retroarch.join("system")),
                ("savefile_directory", paths.saves.clone()),
                ("savestate_directory", paths.saves.clone()),
                ("screenshot_directory", paths.dados.join("screenshots")),
            ] {
                let _ = fs::create_dir_all(&pasta);
                texto.push_str(&format!("{chave} = \"{}\"\n", pasta.display()));
            }
        }
        texto
    }

    fn encontrar_retroarch(paths: &ArenaPaths) -> Option<PathBuf> {
        let nomes: &[&str] = if cfg!(windows) { &["retroarch.exe"] }
            else if cfg!(target_os = "macos") { &["RetroArch.app/Contents/MacOS/RetroArch"] }
            else { &["retroarch"] };
        if let Some(achado) = nomes.iter().map(|n| paths.retroarch.join(n)).find(|p| p.is_file()) {
            return Some(achado);
        }
        if cfg!(target_os = "linux") {
            let appimage = fs::read_dir(&paths.retroarch).ok()?.flatten().map(|e| e.path()).find(|p| {
                let nome = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
                nome.starts_with("retroarch") && nome.ends_with(".appimage")
            });
            // Sem ele na pasta, o RetroArch instalado no sistema.
            return appimage.or_else(|| std::env::split_paths(&std::env::var_os("PATH")?)
                .map(|p| p.join("retroarch")).find(|p| p.is_file()));
        }
        None
    }
}

/// O fim do registro do emulador: é onde ele diz por que não abriu.
fn ultimas_linhas(registro: &Path) -> String {
    let texto = fs::read(registro).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    let linhas: Vec<&str> = texto.lines().filter(|l| !l.trim().is_empty()).collect();
    let fim = linhas[linhas.len().saturating_sub(3)..].join("\n");
    if fim.is_empty() { "O emulador fechou logo ao abrir, sem dizer o motivo.".into() } else { fim }
}

/// O apelido da partida: só letras, números, espaço, traço e sublinhado.
fn apelido(nome: &str) -> String {
    let limpo: String = nome.chars().filter(|c| c.is_alphanumeric() || " _-".contains(*c)).take(20).collect();
    let limpo = limpo.trim().trim_start_matches('-');
    if limpo.is_empty() { "Player1".into() } else { limpo.into() }
}

pub struct CoreManager;

impl CoreManager {
    fn pastas(config: &Config, paths: &ArenaPaths) -> Vec<PathBuf> {
        let mut pastas = vec![paths.retroarch.join("cores")];
        if !config.emulator.cores_directory.is_empty() {
            pastas.insert(0, PathBuf::from(&config.emulator.cores_directory));
        }
        pastas
    }

    /// O arquivo do núcleo ("snes9x" -> snes9x_libretro.dll no Windows, .so no Linux).
    pub fn encontrar(nome: &str, config: &Config, paths: &ArenaPaths) -> Option<PathBuf> {
        let simples = nome.chars().all(|c| c.is_ascii_alphanumeric() || "_-".contains(c));
        let arquivo = format!("{nome}_libretro.{EXTENSAO_DO_NUCLEO}");
        Self::pastas(config, paths).into_iter().map(|p| p.join(&arquivo)).find(|p| simples && p.is_file())
    }

    /// Os núcleos instalados, pelo nome curto.
    pub fn cores_disponiveis(config: &Config, paths: &ArenaPaths) -> Vec<String> {
        let fim = format!("_libretro.{EXTENSAO_DO_NUCLEO}");
        let mut cores: Vec<String> = Self::pastas(config, paths).iter()
            .filter_map(|pasta| fs::read_dir(pasta).ok())
            .flat_map(|itens| itens.flatten())
            .filter_map(|item| item.file_name().to_str()?.strip_suffix(&fim).map(String::from))
            .collect();
        cores.sort();
        cores.dedup();
        cores
    }
}
