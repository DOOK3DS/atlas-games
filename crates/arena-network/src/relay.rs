//! O ponto de encontro das partidas pela internet: quem hospeda pede um código; quem entra diz o código e recebe o
//! endereço de quem hospeda (e o contrário), para o RetroArch de um conectar no do outro. É só o encontro: o jogo
//! não passa pelo servidor.
//!
//! Mensagens em JSON, uma por pacote UDP. O servidor sorteia os códigos (ninguém escolhe o de outra pessoa) e
//! esquece quem fica 30 s sem dar sinal.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use serde::{Deserialize, Serialize};
use tokio::net::UdpSocket;
use tokio::sync::Mutex;

/// Quantas salas o servidor guarda ao mesmo tempo.
const SALAS_NO_MAXIMO: usize = 10_000;
const SEM_SINAL: Duration = Duration::from_secs(30);
/// O maior pacote aceito: sem picotar na internet.
const MAIOR_PACOTE: usize = 1200;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RelayMessage {
    pub tipo: RelayMsgType,
    #[serde(default)]
    pub codigo: String,
    /// Endereço do outro lado (no aviso de conexão) ou o motivo (no erro).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texto: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum RelayMsgType {
    /// Cliente: quero uma sala. Servidor: aqui está o código (no campo codigo).
    Registrar,
    Registrado,
    /// Cliente: quero entrar na sala `codigo`. Servidor (aos dois): o outro está em `texto`.
    Conectar,
    Conexao,
    Heartbeat,
    Desconectar,
    Erro,
}

impl RelayMessage {
    fn novo(tipo: RelayMsgType, codigo: &str, texto: Option<String>) -> Self {
        Self { tipo, codigo: codigo.to_string(), texto }
    }
}

struct Sala {
    dono: SocketAddr,
    ultimo_sinal: Instant,
}

pub struct RelayServer {
    socket: UdpSocket,
    salas: Mutex<HashMap<String, Sala>>,
}

impl RelayServer {
    pub async fn new(bind_addr: &str) -> std::io::Result<Self> {
        Ok(Self { socket: UdpSocket::bind(bind_addr).await?, salas: Mutex::new(HashMap::new()) })
    }

    pub fn endereco(&self) -> std::io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    pub async fn iniciar(self: Arc<Self>) {
        let limpeza = Arc::clone(&self);
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(10)).await;
                limpeza.salas.lock().await.retain(|_, sala| sala.ultimo_sinal.elapsed() < SEM_SINAL);
            }
        });
        let mut buf = [0u8; MAIOR_PACOTE];
        loop {
            // Pacote maior que o limite chega cortado e não vira JSON: é ignorado.
            let Ok((len, de)) = self.socket.recv_from(&mut buf).await else { continue };
            if let Ok(msg) = serde_json::from_slice::<RelayMessage>(&buf[..len]) {
                self.processar(msg, de).await;
            }
        }
    }

    async fn processar(&self, msg: RelayMessage, de: SocketAddr) {
        let mut salas = self.salas.lock().await;
        match msg.tipo {
            RelayMsgType::Registrar => {
                if salas.len() >= SALAS_NO_MAXIMO {
                    return self.responder(RelayMsgType::Erro, "", Some("Servidor cheio. Tente daqui a pouco."), de).await;
                }
                let codigo = loop {
                    let codigo = gerar_codigo();
                    if !salas.contains_key(&codigo) { break codigo; }
                };
                salas.insert(codigo.clone(), Sala { dono: de, ultimo_sinal: Instant::now() });
                drop(salas);
                self.responder(RelayMsgType::Registrado, &codigo, None, de).await;
            }
            RelayMsgType::Conectar => {
                let Some(sala) = salas.get(&msg.codigo.to_uppercase()) else {
                    drop(salas);
                    return self.responder(RelayMsgType::Erro, &msg.codigo, Some("Sala não encontrada. Confira o código."), de).await;
                };
                let dono = sala.dono;
                drop(salas);
                self.responder(RelayMsgType::Conexao, &msg.codigo, Some(&de.to_string()), dono).await;
                self.responder(RelayMsgType::Conexao, &msg.codigo, Some(&dono.to_string()), de).await;
            }
            // Só o dono da sala renova ou fecha (mesmo endereço que a criou).
            RelayMsgType::Heartbeat => {
                if let Some(sala) = salas.get_mut(&msg.codigo).filter(|s| s.dono == de) {
                    sala.ultimo_sinal = Instant::now();
                }
            }
            RelayMsgType::Desconectar => {
                if salas.get(&msg.codigo).is_some_and(|s| s.dono == de) {
                    salas.remove(&msg.codigo);
                }
            }
            _ => {}
        }
    }

    async fn responder(&self, tipo: RelayMsgType, codigo: &str, texto: Option<&str>, para: SocketAddr) {
        if let Ok(dados) = serde_json::to_vec(&RelayMessage::novo(tipo, codigo, texto.map(String::from))) {
            let _ = self.socket.send_to(&dados, para).await;
        }
    }
}

fn gerar_codigo() -> String {
    use rand::Rng;
    const CHARS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut rng = rand::thread_rng();
    (0..6).map(|_| CHARS[rng.gen_range(0..CHARS.len())] as char).collect()
}

/// O lado de quem joga. A mesma porta UDP fala com o servidor do começo ao fim.
pub struct RelayClient {
    socket: Arc<UdpSocket>,
    meu_codigo: String,
    sinal: Option<tokio::task::JoinHandle<()>>,
}

impl RelayClient {
    /// Conecta ao servidor ("relay.exemplo.com:3478").
    pub async fn conectar(servidor: &str) -> std::io::Result<Self> {
        let endereco = tokio::net::lookup_host(servidor).await?.next()
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "servidor de partidas não encontrado"))?;
        let socket = UdpSocket::bind("0.0.0.0:0").await?;
        socket.connect(endereco).await?;
        Ok(Self { socket: Arc::new(socket), meu_codigo: String::new(), sinal: None })
    }

    async fn enviar(&self, tipo: RelayMsgType, codigo: &str) -> std::io::Result<()> {
        self.socket.send(&serde_json::to_vec(&RelayMessage::novo(tipo, codigo, None))?).await.map(|_| ())
    }

    /// Espera a próxima mensagem do servidor.
    pub async fn proximo_evento(&self, limite: Duration) -> std::io::Result<RelayMessage> {
        let mut buf = [0u8; MAIOR_PACOTE];
        let len = tokio::time::timeout(limite, self.socket.recv(&mut buf)).await
            .map_err(|_| std::io::Error::new(std::io::ErrorKind::TimedOut, "o servidor de partidas não respondeu"))??;
        serde_json::from_slice(&buf[..len]).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    /// Cria a sala e guarda o código que o servidor sorteou. Mantém a sala viva até o cliente ser solto.
    pub async fn criar_sala(&mut self) -> std::io::Result<String> {
        self.enviar(RelayMsgType::Registrar, "").await?;
        let resposta = self.proximo_evento(Duration::from_secs(5)).await?;
        if resposta.tipo != RelayMsgType::Registrado {
            return Err(std::io::Error::other(resposta.texto.unwrap_or_else(|| "o servidor recusou a sala".into())));
        }
        self.meu_codigo = resposta.codigo.clone();
        let (socket, codigo) = (Arc::clone(&self.socket), resposta.codigo.clone());
        self.sinal = Some(tokio::spawn(async move {
            let sinal = serde_json::to_vec(&RelayMessage::novo(RelayMsgType::Heartbeat, &codigo, None)).unwrap_or_default();
            loop {
                tokio::time::sleep(Duration::from_secs(10)).await;
                let _ = socket.send(&sinal).await;
            }
        }));
        Ok(resposta.codigo)
    }

    /// Entra na sala e devolve o endereço de quem hospeda.
    pub async fn entrar(&self, codigo: &str) -> std::io::Result<SocketAddr> {
        self.enviar(RelayMsgType::Conectar, &codigo.trim().to_uppercase()).await?;
        let resposta = self.proximo_evento(Duration::from_secs(5)).await?;
        match (resposta.tipo, resposta.texto) {
            (RelayMsgType::Conexao, Some(texto)) => texto.parse()
                .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidData, "endereço estranho do servidor")),
            (_, texto) => Err(std::io::Error::other(texto.unwrap_or_else(|| "não deu para entrar".into()))),
        }
    }

    pub fn meu_codigo(&self) -> &str {
        &self.meu_codigo
    }
}

impl Drop for RelayClient {
    fn drop(&mut self) {
        if let Some(sinal) = self.sinal.take() {
            sinal.abort();
        }
        if !self.meu_codigo.is_empty() {
            let saida = serde_json::to_vec(&RelayMessage::novo(RelayMsgType::Desconectar, &self.meu_codigo, None));
            if let Ok(saida) = saida {
                let _ = self.socket.try_send(&saida);
            }
        }
    }
}
