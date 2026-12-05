use std::net::SocketAddr;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{Mutex, mpsc};
use tokio::net::UdpSocket;
use std::time::{Duration, Instant};
use rand::Rng;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelayMessage {
    pub tipo: RelayMsgType,
    pub codigo: String,
    pub remetente: Option<String>,
    pub destinatario: Option<String>,
    pub payload: Option<Vec<u8>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RelayMsgType {
    Registrar,
    Registrado,
    Conectar,
    Conexao,
    Dados,
    Desconectar,
    Heartbeat,
    Erro,
}

#[derive(Debug, Clone)]
pub struct ClienteRelay {
    pub id: String,
    pub addr: SocketAddr,
    pub codigo: String,
    pub ultimo_heartbeat: Instant,
    pub tx: mpsc::UnboundedSender<RelayMessage>,
}

pub struct RelayServer {
    socket: Arc<UdpSocket>,
    clientes: Arc<Mutex<HashMap<String, ClienteRelay>>>,
    codigos: Arc<Mutex<HashMap<String, String>>>, // codigo -> cliente_id
}

impl RelayServer {
    pub async fn new(bind_addr: &str) -> Result<Self, std::io::Error> {
        let socket = Arc::new(UdpSocket::bind(bind_addr).await?);
        Ok(Self {
            socket,
            clientes: Arc::new(Mutex::new(HashMap::new())),
            codigos: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    pub async fn iniciar(&self) {
        let mut buf = [0u8; 65536];
        loop {
            match self.socket.recv_from(&mut buf).await {
                Ok((len, addr)) => {
                    let data = &buf[..len];
                    if let Ok(msg) = serde_json::from_slice::<RelayMessage>(data) {
                        self.processar_mensagem(msg, addr).await;
                    }
                }
                Err(e) => eprintln!("Erro recv: {}", e),
            }
        }
    }

    async fn processar_mensagem(&self, msg: RelayMessage, addr: SocketAddr) {
        match msg.tipo {
            RelayMsgType::Registrar => self.registrar_cliente(msg, addr).await,
            RelayMsgType::Conectar => self.conectar_cliente(msg, addr).await,
            RelayMsgType::Dados => self.encaminhar_dados(msg).await,
            RelayMsgType::Desconectar => self.desconectar_cliente(&msg.codigo).await,
            RelayMsgType::Heartbeat => self.heartbeat(&msg.codigo).await,
            _ => {}
        }
    }

    async fn registrar_cliente(&self, msg: RelayMessage, addr: SocketAddr) {
        let codigo = msg.codigo.clone();
        let cliente_id = if codigo.is_empty() {
            Self::gerar_codigo()
        } else {
            codigo
        };

        let (tx, mut rx) = mpsc::unbounded_channel::<RelayMessage>();
        let cliente = ClienteRelay {
            id: cliente_id.clone(),
            addr,
            codigo: cliente_id.clone(),
            ultimo_heartbeat: Instant::now(),
            tx,
        };

        self.clientes.lock().await.insert(cliente_id.clone(), cliente);
        self.codigos.lock().await.insert(cliente_id.clone(), cliente_id.clone());

        // Responder com código
        let resposta = RelayMessage {
            tipo: RelayMsgType::Registrado,
            codigo: cliente_id.clone(),
            remetente: Some("server".to_string()),
            destinatario: None,
            payload: None,
        };
        let _ = self.enviar_para_addr(&resposta, addr).await;

        // Task para enviar mensagens para este cliente
        let socket = self.socket.clone();
        tokio::spawn(async move {
            while let Some(msg) = rx.recv().await {
                let _ = Self::enviar_msg(&socket, &msg, addr).await;
            }
        });

        // Cleanup task
        let clientes = self.clientes.clone();
        let codigos = self.codigos.clone();
        let id = cliente_id.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(10)).await;
                let mut clientes_lock = clientes.lock().await;
                if let Some(c) = clientes_lock.get(&id) {
                    if c.ultimo_heartbeat.elapsed() > Duration::from_secs(30) {
                        clientes_lock.remove(&id);
                        codigos.lock().await.remove(&id);
                        break;
                    }
                } else { break; }
            }
        });
    }

    async fn conectar_cliente(&self, msg: RelayMessage, addr: SocketAddr) {
        if let Some(destinatario) = &msg.destinatario {
            let clientes = self.clientes.lock().await;
            if let Some(dest) = clientes.get(destinatario) {
                // Notify destinatário about incoming connection
                let aviso = RelayMessage {
                    tipo: RelayMsgType::Conexao,
                    codigo: msg.codigo.clone(),
                    remetente: Some(msg.codigo.clone()),
                    destinatario: Some(destinatario.clone()),
                    payload: msg.payload,
                };
                let _ = dest.tx.send(aviso);
                
                // Respond to sender with destinatario addr
                let resposta = RelayMessage {
                    tipo: RelayMsgType::Conexao,
                    codigo: msg.codigo,
                    remetente: Some("server".to_string()),
                    destinatario: Some(destinatario.clone()),
                    payload: Some(serde_json::to_vec(&dest.addr).unwrap_or_default()),
                };
                let _ = self.enviar_para_addr(&resposta, addr).await;
            } else {
                let erro = RelayMessage {
                    tipo: RelayMsgType::Erro,
                    codigo: msg.codigo,
                    remetente: Some("server".to_string()),
                    destinatario: None,
                    payload: Some(b"Destinatario nao encontrado".to_vec()),
                };
                let _ = self.enviar_para_addr(&erro, addr).await;
            }
        }
    }

    async fn encaminhar_dados(&self, msg: RelayMessage) {
        if let Some(destinatario) = &msg.destinatario {
            let clientes = self.clientes.lock().await;
            if let Some(dest) = clientes.get(destinatario) {
                let _ = dest.tx.send(msg);
            }
        }
    }

    async fn desconectar_cliente(&self, codigo: &str) {
        self.clientes.lock().await.remove(codigo);
        self.codigos.lock().await.remove(codigo);
    }

    async fn heartbeat(&self, codigo: &str) {
        let mut clientes = self.clientes.lock().await;
        if let Some(c) = clientes.get_mut(codigo) {
            c.ultimo_heartbeat = Instant::now();
        }
    }

    async fn enviar_para_addr(&self, msg: &RelayMessage, addr: SocketAddr) -> Result<(), std::io::Error> {
        let data = serde_json::to_vec(msg).unwrap();
        self.socket.send_to(&data, addr).await?;
        Ok(())
    }

    async fn enviar_msg(socket: &UdpSocket, msg: &RelayMessage, addr: SocketAddr) -> Result<(), std::io::Error> {
        let data = serde_json::to_vec(msg).unwrap();
        socket.send_to(&data, addr).await?;
        Ok(())
    }

    fn gerar_codigo() -> String {
        const CHARS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
        let mut rng = rand::thread_rng();
        (0..6).map(|_| CHARS[rng.gen_range(0..CHARS.len())] as char).collect()
    }
}

pub struct RelayClient {
    socket: Arc<UdpSocket>,
    _server_addr: SocketAddr,
    meu_codigo: String,
    rx: mpsc::UnboundedReceiver<RelayMessage>,
    _tx: mpsc::UnboundedSender<RelayMessage>,
}

impl RelayClient {
    pub async fn conectar(server: &str, codigo: Option<String>) -> Result<Self, std::io::Error> {
        let server_addr: SocketAddr = server.parse().map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidInput, "Endereço inválido"))?;
        let socket = Arc::new(UdpSocket::bind("0.0.0.0:0").await?);
        socket.connect(&server_addr).await?;
        
        let (tx, rx) = mpsc::unbounded_channel();
        let tx_clone = tx.clone();
        let client = Self {
            socket: socket.clone(),
            _server_addr: server_addr,
            meu_codigo: codigo.unwrap_or_default(),
            rx,
            _tx: tx,
        };
        
        // Registrar
        let msg = RelayMessage {
            tipo: RelayMsgType::Registrar,
            codigo: client.meu_codigo.clone(),
            remetente: None,
            destinatario: None,
            payload: None,
        };
        let data = serde_json::to_vec(&msg).unwrap();
        client.socket.send(&data).await?;
        
        // Task de recebimento
        let socket_recv = socket.clone();
        let tx_recv = tx_clone;
        tokio::spawn(async move {
            let mut buf = [0u8; 65536];
            loop {
                if let Ok(len) = socket_recv.recv(&mut buf).await {
                    if let Ok(msg) = serde_json::from_slice::<RelayMessage>(&buf[..len]) {
                        let _ = tx_recv.send(msg);
                    }
                }
            }
        });
        
        // Heartbeat
        let socket_hb = socket.clone();
        let meu_codigo = client.meu_codigo.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(10)).await;
                let msg = RelayMessage {
                    tipo: RelayMsgType::Heartbeat,
                    codigo: meu_codigo.clone(),
                    remetente: None,
                    destinatario: None,
                    payload: None,
                };
                let data = serde_json::to_vec(&msg).unwrap();
                let _ = socket_hb.send(&data).await;
            }
        });
        
        Ok(client)
    }

    pub async fn proximo_evento(&mut self) -> Option<RelayMessage> {
        self.rx.recv().await
    }

    pub async fn conectar_a(&self, codigo_destino: &str) -> Result<(), std::io::Error> {
        let msg = RelayMessage {
            tipo: RelayMsgType::Conectar,
            codigo: self.meu_codigo.clone(),
            remetente: None,
            destinatario: Some(codigo_destino.to_string()),
            payload: None,
        };
        let data = serde_json::to_vec(&msg).unwrap();
        self.socket.send(&data).await?;
        Ok(())
    }

    pub async fn enviar_dados(&self, destinatario: &str, dados: Vec<u8>) -> Result<(), std::io::Error> {
        let msg = RelayMessage {
            tipo: RelayMsgType::Dados,
            codigo: self.meu_codigo.clone(),
            remetente: None,
            destinatario: Some(destinatario.to_string()),
            payload: Some(dados),
        };
        let data = serde_json::to_vec(&msg).unwrap();
        self.socket.send(&data).await?;
        Ok(())
    }

    pub fn meu_codigo(&self) -> &str {
        &self.meu_codigo
    }
}