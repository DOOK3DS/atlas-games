//! O que o Atlas sabe fazer, num lugar só: o servidor HTTP e os comandos da janela (Tauri) chamam estas funções.
//! Antes cada um tinha a sua cópia, e as duas diziam coisas diferentes.

use crate::ponte::Ponte;
use arena_core::models::{GameInfo, GameSettings};
use arena_core::paths::ArenaPaths;
use arena_core::{ArenaError, Config, Database, Event, EventBus, Result};
use arena_emulator::{BiosManager, BiosStatus, CoreManager, Filtro, LaunchConfig, Launcher, Netplay};
use arena_games::library::{self, Filtro as FiltroDaLista, Numeros};
use arena_games::{Biblioteca, Indexer, Organizador, Pagina, Relatorio};
use arena_hardware::{Detector, HardwareInfo};
use arena_network::{codigo, RelayClient};
use serde::Serialize;
use std::sync::{Arc, Mutex, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct Servicos {
    pub paths: ArenaPaths,
    config: RwLock<Config>,
    db: Arc<Database>,
    biblioteca: Biblioteca,
    launcher: Launcher,
    pub eventos: Arc<EventBus>,
    ponte: Ponte,
    /// A sala aberta no servidor de partidas (mantém a sala viva enquanto existir).
    sala: tokio::sync::Mutex<Option<RelayClient>>,
    sessao: Mutex<Option<Sessao>>,
}

/// A partida em rede, no formato da tela (RelaySession em ui/src/types/index.ts).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Sessao {
    pub id: String,
    pub code: String,
    pub game_id: String,
    pub host_id: String,
    pub players: Vec<Jogador>,
    pub max_players: u8,
    pub status: &'static str,
    pub created_at: String,
    pub relay_url: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Jogador {
    pub id: String,
    pub name: String,
    pub is_host: bool,
    pub connected: bool,
    pub latency_ms: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct Detalhes {
    pub game: GameInfo,
    pub available_cores: Vec<String>,
    pub settings: GameSettings,
    pub shaders: Vec<Filtro>,
    pub bios: Vec<BiosStatus>,
}

fn agora() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

impl Servicos {
    pub fn abrir(paths: ArenaPaths) -> Result<Arc<Self>> {
        paths.garantir_pastas()?;
        let db = Arc::new(Database::new(&paths.db_path())?);
        let config = Config::carregar(&paths)?;
        Ok(Arc::new(Self {
            biblioteca: Biblioteca::new(Indexer::new(&paths.jogos), Arc::clone(&db)),
            config: RwLock::new(config),
            db,
            launcher: Launcher::default(),
            eventos: Arc::new(EventBus::new()),
            // ARENA_PORTA: o mesmo nome que o ARENA usa para mudar a porta dele (os testes abrem uma cópia em outra).
            ponte: Ponte::new(std::env::var("ARENA_PORTA").ok().and_then(|p| p.parse().ok())
                .unwrap_or(crate::ponte::PORTA_DO_ARENA)),
            sala: tokio::sync::Mutex::new(None),
            sessao: Mutex::new(None),
            paths,
        }))
    }

    pub fn config(&self) -> Config {
        self.config.read().unwrap_or_else(|p| p.into_inner()).clone()
    }

    pub fn salvar_config(&self, nova: Config) -> Result<()> {
        nova.salvar(&self.paths)?;
        *self.config.write().unwrap_or_else(|p| p.into_inner()) = nova;
        self.biblioteca.reescanear();
        self.eventos.emitir(Event::ConfigAlterada { chave: "tudo".into(), valor: serde_json::Value::Null });
        Ok(())
    }

    /// Com o ARENA aberto (e a opção ligada), a lista vem dele.
    pub fn pelo_arena(&self) -> bool {
        self.config().games.use_arena && self.ponte.situacao().aberto
    }

    pub fn situacao_do_arena(&self) -> crate::ponte::Situacao {
        self.ponte.situacao()
    }

    fn todos(&self) -> Result<Vec<GameInfo>> {
        if self.pelo_arena() {
            return self.ponte.jogos();
        }
        self.biblioteca.todos(&self.config())
    }

    pub fn listar(&self, filtro: &FiltroDaLista) -> Result<Pagina> {
        Ok(library::filtrar(self.todos()?, filtro))
    }

    pub fn recentes(&self, limite: usize) -> Result<Vec<GameInfo>> {
        if self.pelo_arena() {
            let mut jogos = self.ponte.jogos()?;
            let ordem = self.ponte.recentes()?;
            jogos.retain(|j| ordem.contains(&j.id));
            jogos.sort_by_key(|j| ordem.iter().position(|id| *id == j.id));
            jogos.truncate(limite);
            return Ok(jogos);
        }
        self.biblioteca.recentes(&self.config(), limite)
    }

    pub fn numeros(&self) -> Result<Numeros> {
        Ok(library::numeros(&self.todos()?))
    }

    pub fn achar(&self, id: &str) -> Result<GameInfo> {
        self.todos()?.into_iter().find(|j| j.id == id)
            .ok_or_else(|| ArenaError::JogoNaoEncontrado("ele pode ter sido movido; toque em Escanear".into()))
    }

    pub fn detalhes(&self, id: &str) -> Result<Detalhes> {
        let game = self.achar(id)?;
        let config = self.config();
        Ok(Detalhes {
            available_cores: CoreManager::cores_disponiveis(&config, &self.paths),
            settings: self.db.perfil_do_jogo(id)?,
            shaders: Filtro::disponiveis(&self.paths),
            bios: BiosManager::verificar_bios(&game.platform, &self.paths),
            game,
        })
    }

    pub fn salvar_perfil(&self, id: &str, perfil: &GameSettings) -> Result<()> {
        self.db.salvar_perfil_do_jogo(id, perfil)
    }

    pub fn capa(&self, id: &str) -> Option<(Vec<u8>, String)> {
        if self.pelo_arena() {
            return self.ponte.capa(id);
        }
        self.biblioteca.capa(&self.config(), id).map(|(b, t)| (b, t.to_string()))
    }

    pub fn alternar_favorito(&self, id: &str) -> Result<bool> {
        if self.pelo_arena() {
            let antes = self.achar(id)?.favorite;
            self.ponte.alternar_favorito(id)?;
            return Ok(!antes);
        }
        self.db.alternar_favorito(id)
    }

    /// Tira da lista (o arquivo do jogo nunca é apagado).
    pub fn esconder(&self, id: &str) -> Result<()> {
        if self.pelo_arena() {
            return Err(ArenaError::Aviso("Com o ARENA aberto, organize os jogos pelo ARENA.".into()));
        }
        self.db.esconder(id, true)?;
        self.biblioteca.reescanear();
        Ok(())
    }

    pub fn adicionar_pasta(&self, pasta: &str) -> Result<()> {
        if !std::path::Path::new(pasta).is_dir() {
            return Err(ArenaError::ArquivoInvalido { caminho: pasta.into(), motivo: "a pasta não existe".into() });
        }
        let mut config = self.config();
        if !config.games.library_paths.iter().any(|p| p == pasta) {
            config.games.library_paths.push(pasta.into());
        }
        self.salvar_config(config)
    }

    pub fn escanear(&self) -> Result<usize> {
        self.biblioteca.reescanear();
        Ok(self.todos()?.len())
    }

    pub fn organizar(&self) -> Result<Relatorio> {
        let feito = Organizador::organizar(&self.paths.jogos)?;
        self.biblioteca.reescanear();
        Ok(feito)
    }

    pub fn hardware(&self) -> HardwareInfo {
        let mut info = Detector::info_completa();
        if let Some(nota) = self.config().hardware.force_gpu_tier {
            info.hardware_score = nota;
        }
        info
    }

    pub fn sessoes(&self, limite: usize) -> Result<Vec<serde_json::Value>> {
        self.db.listar_sessoes(limite)
    }

    pub fn bios(&self, console: &str) -> Vec<BiosStatus> {
        BiosManager::verificar_bios(console, &self.paths)
    }

    pub fn nucleos(&self) -> Vec<String> {
        CoreManager::cores_disponiveis(&self.config(), &self.paths)
    }

    pub fn jogo_aberto(&self) -> bool {
        self.launcher.em_execucao()
    }

    pub fn fechar_jogo(&self) -> Result<()> {
        self.launcher.matar()
    }

    /// Abre o jogo. Devolve o aviso para a tela (BIOS que falta, "aberto pelo ARENA").
    /// tela_cheia: o botão "Tela cheia" da página do jogo vale só para esta vez (o perfil do jogo não muda).
    pub fn jogar(self: &Arc<Self>, id: &str, netplay: Option<Netplay>, tela_cheia: Option<bool>) -> Result<String> {
        let config = self.config();
        let mut jogo = self.achar(id)?;
        if self.pelo_arena() {
            if netplay.is_none() {
                // Pelo ARENA, a tela cheia é a escolha dos Ajustes de lá.
                let _ = tela_cheia;
                return self.ponte.jogar(id, &config.network.player_name);
            }
            // A partida em rede do Atlas abre o RetroArch daqui: precisa do arquivo do jogo nesta pasta.
            let arquivo = self.paths.raiz.join(&jogo.path);
            if !arquivo.is_file() {
                return Err(ArenaError::Aviso("Para jogar em rede pelo Atlas, ponha o Atlas na pasta do ARENA, ou use o Jogar Junto do ARENA.".into()));
            }
            jogo.path = arquivo.to_string_lossy().into_owned();
            jogo.platform = jogo.platform.clone();
        }
        let pedido = LaunchConfig {
            jogo: &jogo,
            config: &config,
            perfil: {
                let mut perfil = self.db.perfil_do_jogo(id).unwrap_or_default();
                perfil.fullscreen = tela_cheia.or(perfil.fullscreen);
                perfil
            },
            hardware_score: self.hardware().hardware_score,
            netplay,
        };
        let comando = Launcher::montar(&pedido, &self.paths)?;
        let sessao = self.db.inserir_sessao(&jogo.id, &jogo.platform, agora(), 1)?;
        let eu = Arc::clone(self);
        self.launcher.lancar(&comando, &jogo.id, &self.paths, move |fim| {
            let _ = eu.db.finalizar_sessao(sessao, agora(), 0);
            eu.biblioteca.reescanear();
            eu.eventos.emitir(Event::JogoFinalizado { jogo_id: fim.game_id, segundos: fim.seconds, problema: fim.problem });
        }).inspect_err(|_| { let _ = self.db.finalizar_sessao(sessao, agora(), 0); })?;
        self.eventos.emitir(Event::JogoIniciado { jogo_id: jogo.id.clone(), console: jogo.platform.clone() });
        Ok(comando.aviso.unwrap_or_else(|| format!("{} aberto.", jogo.name)))
    }

    /// Hospeda: o código da sala (pelo servidor de partidas, ou o da rede local) e o jogo aberto esperando.
    pub async fn criar_sala(self: &Arc<Self>, id: &str, max_players: u8) -> Result<Sessao> {
        let config = self.config();
        let codigo = if config.network.relay_url.trim().is_empty() {
            let ip = codigo::endereco_local()
                .ok_or_else(|| ArenaError::Aviso("Sem rede local: ligue o Wi-Fi ou o cabo.".into()))?;
            codigo::do_endereco(ip)
        } else {
            let mut sala = RelayClient::conectar(config.network.relay_url.trim()).await
                .map_err(|e| ArenaError::ConexaoFalhou { destino: config.network.relay_url.clone(), motivo: e.to_string() })?;
            let codigo = sala.criar_sala().await
                .map_err(|e| ArenaError::ConexaoFalhou { destino: config.network.relay_url.clone(), motivo: e.to_string() })?;
            *self.sala.lock().await = Some(sala);
            codigo
        };
        let eu = Arc::clone(self);
        let jogo = id.to_string();
        tokio::task::spawn_blocking(move || eu.jogar(&jogo, Some(Netplay::Hospedar), None)).await
            .map_err(|_| ArenaError::Aviso("o jogo não abriu".into()))??;
        let sessao = Sessao {
            id: codigo.clone(),
            code: codigo,
            game_id: id.into(),
            host_id: config.network.player_name.clone(),
            players: vec![Jogador { id: "1".into(), name: config.network.player_name.clone(), is_host: true, connected: true, latency_ms: 0 }],
            max_players: max_players.clamp(2, 8),
            status: "waiting",
            created_at: chrono_agora(),
            relay_url: config.network.relay_url,
        };
        *self.sessao.lock().unwrap_or_else(|p| p.into_inner()) = Some(sessao.clone());
        Ok(sessao)
    }

    /// Entra: descobre onde está quem hospeda e abre o jogo conectado nele.
    pub async fn entrar_na_sala(self: &Arc<Self>, codigo_da_sala: &str, id: &str) -> Result<Sessao> {
        let config = self.config();
        let endereco = match codigo::para_endereco(codigo_da_sala) {
            Some(ip) => ip,
            None if config.network.relay_url.trim().is_empty() => return Err(ArenaError::Aviso(
                "Código de rede local tem 7 letras. Para código de 6, configure o servidor de partidas em Configurações, Netplay.".into())),
            None => {
                let cliente = RelayClient::conectar(config.network.relay_url.trim()).await
                    .map_err(|e| ArenaError::ConexaoFalhou { destino: config.network.relay_url.clone(), motivo: e.to_string() })?;
                match cliente.entrar(codigo_da_sala).await.map_err(|e| ArenaError::Aviso(e.to_string()))?.ip() {
                    std::net::IpAddr::V4(ip) => ip,
                    std::net::IpAddr::V6(_) => return Err(ArenaError::Aviso("Quem hospeda só tem IPv6.".into())),
                }
            }
        };
        let eu = Arc::clone(self);
        let jogo = id.to_string();
        tokio::task::spawn_blocking(move || eu.jogar(&jogo, Some(Netplay::Entrar(endereco)), None)).await
            .map_err(|_| ArenaError::Aviso("o jogo não abriu".into()))??;
        let sessao = Sessao {
            id: codigo_da_sala.to_uppercase(),
            code: codigo_da_sala.to_uppercase(),
            game_id: id.into(),
            host_id: String::new(),
            players: vec![Jogador { id: "2".into(), name: config.network.player_name.clone(), is_host: false, connected: true, latency_ms: 0 }],
            max_players: 2,
            status: "active",
            created_at: chrono_agora(),
            relay_url: config.network.relay_url,
        };
        *self.sessao.lock().unwrap_or_else(|p| p.into_inner()) = Some(sessao.clone());
        Ok(sessao)
    }

    pub async fn sair_da_sala(&self) {
        *self.sala.lock().await = None;
        *self.sessao.lock().unwrap_or_else(|p| p.into_inner()) = None;
    }

    pub fn sessao(&self) -> Option<Sessao> {
        self.sessao.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }

    /// Cópia da configuração e do banco numa pasta com a data.
    pub fn backup(&self) -> Result<String> {
        let pasta = self.paths.dados.join("backups").join(chrono_agora().replace(':', "-"));
        std::fs::create_dir_all(&pasta)?;
        self.config().salvar(&ArenaPaths { dados: pasta.clone(), ..self.paths.clone() })?;
        self.db.copiar_para(&pasta.join("atlas.db"))?;
        Ok(pasta.to_string_lossy().into_owned())
    }

    /// Apaga o histórico e os favoritos, guardando uma cópia antes.
    pub fn limpar_banco(&self) -> Result<String> {
        let copia = self.backup()?;
        self.db.limpar()?;
        Ok(copia)
    }

    pub fn configuracao_de_fabrica(&self) -> Result<String> {
        let copia = self.backup()?;
        self.salvar_config(Config::default())?;
        Ok(copia)
    }

    pub fn fechar(&self) {
        let _ = self.launcher.matar();
        self.db.fechar();
    }
}

fn chrono_agora() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}
