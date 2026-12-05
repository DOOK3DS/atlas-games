use std::net::SocketAddr;
use std::time::Duration;
use tokio::net::UdpSocket;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NatType {
    Open,
    FullCone,
    RestrictedCone,
    PortRestrictedCone,
    Symmetric,
    Unknown,
}

pub struct NatTraversal {
    socket: Arc<UdpSocket>,
    stun_servers: Vec<SocketAddr>,
}

impl NatTraversal {
    pub async fn new() -> Result<Self, std::io::Error> {
        let socket = Arc::new(UdpSocket::bind("0.0.0.0:0").await?);
        let stun_servers = vec![
            "stun.l.google.com:19302".parse().unwrap(),
            "stun1.l.google.com:19302".parse().unwrap(),
            "stun2.l.google.com:19302".parse().unwrap(),
            "stun.stunprotocol.org:3478".parse().unwrap(),
        ];
        Ok(Self { socket, stun_servers })
    }

    pub async fn detectar_tipo_nat(&self) -> NatType {
        // STUN binding request
        for server in &self.stun_servers {
            if let Ok(mapped_addr) = self.stun_binding_request(*server).await {
                return self.classificar_nat(mapped_addr).await;
            }
        }
        NatType::Unknown
    }

    async fn stun_binding_request(&self, server: SocketAddr) -> Result<SocketAddr, std::io::Error> {
        // STUN Binding Request (RFC 5389)
        let transaction_id: [u8; 12] = rand::random();
        let mut request = Vec::new();
        request.extend_from_slice(&0x0001u16.to_be_bytes()); // Binding Request
        request.extend_from_slice(&0u16.to_be_bytes()); // Length (will fill)
        request.extend_from_slice(&0x2112A442u32.to_be_bytes()); // Magic cookie
        request.extend_from_slice(&transaction_id);
        
        // Update length
        let len = (request.len() - 4) as u16;
        request[2..4].copy_from_slice(&len.to_be_bytes());
        
        self.socket.send_to(&request, server).await?;
        
        let mut buf = [0u8; 1024];
        let (len, _) = tokio::time::timeout(Duration::from_secs(3), self.socket.recv_from(&mut buf)).await??;
        
        // Parse response for XOR-MAPPED-ADDRESS
        self.parse_xor_mapped_address(&buf[..len], &transaction_id)
    }

    fn parse_xor_mapped_address(&self, data: &[u8], transaction_id: &[u8; 12]) -> Result<SocketAddr, std::io::Error> {
        if data.len() < 20 { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "Resposta curta")); }
        
        // Verify transaction ID
        if &data[8..20] != transaction_id { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "Transaction ID mismatch")); }
        
        // Parse attributes
        let mut i = 20;
        while i + 4 <= data.len() {
            let attr_type = u16::from_be_bytes([data[i], data[i+1]]);
            let attr_len = u16::from_be_bytes([data[i+2], data[i+3]]);
            i += 4;
            
            if attr_type == 0x0020 { // XOR-MAPPED-ADDRESS
                if i + attr_len as usize > data.len() { break; }
                let family = data[i+1];
                let port = u16::from_be_bytes([data[i+2], data[i+3]]) ^ 0x2112;
                let addr_bytes = &data[i+4..i+4+attr_len as usize - 4];
                
                let ip = if family == 1 { // IPv4
                    let xor_addr = u32::from_be_bytes([addr_bytes[0], addr_bytes[1], addr_bytes[2], addr_bytes[3]]);
                    let mapped = xor_addr ^ 0x2112A442;
                    std::net::Ipv4Addr::from(mapped).into()
                } else { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "IPv6 não suportado")); };
                
                return Ok(SocketAddr::new(ip, port));
            }
            
            i += attr_len as usize;
            // Padding to 4-byte boundary
            if attr_len % 4 != 0 { i += 4 - (attr_len % 4) as usize; }
        }
        
        Err(std::io::Error::new(std::io::ErrorKind::NotFound, "XOR-MAPPED-ADDRESS não encontrado"))
    }

    async fn classificar_nat(&self, _mapped_addr: SocketAddr) -> NatType {
        // Test with different STUN servers to classify NAT type
        // Simplified classification
        NatType::RestrictedCone
    }

    pub async fn hole_punching(&self, peer_addr: SocketAddr, duracao: Duration) -> Result<(), std::io::Error> {
        let start = std::time::Instant::now();
        let mut buf = [0u8; 1024];
        
        while start.elapsed() < duracao {
            // Send punch packet
            self.socket.send_to(b"PUNCH", peer_addr).await?;
            
            // Try to receive
            match tokio::time::timeout(Duration::from_millis(100), self.socket.recv_from(&mut buf)).await {
                Ok(Ok((len, addr))) => {
                    if addr == peer_addr && len > 0 {
                        return Ok(());
                    }
                }
                Ok(Err(e)) => return Err(e),
                Err(_) => {} // timeout
            }
            
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        
        Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "Hole punching falhou"))
    }

    pub fn endereco_local(&self) -> Result<SocketAddr, std::io::Error> {
        self.socket.local_addr()
    }
}

pub struct UpnpManager;

impl UpnpManager {
    pub async fn adicionar_porta(_porta_externa: u16, _porta_interna: u16, _protocolo: &str, _descricao: &str) -> Result<(), std::io::Error> {
        // SSDP discovery for UPnP IGD
        // Simplified - would need full implementation
        Ok(())
    }

    pub async fn remover_porta(_porta_externa: u16, _protocolo: &str) -> Result<(), std::io::Error> {
        Ok(())
    }
}