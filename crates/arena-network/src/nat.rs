use std::net::{SocketAddr, IpAddr, Ipv4Addr};
use std::time::Duration;
use tokio::net::UdpSocket;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum NatType {
    /// O computador tem endereço público: os amigos chegam direto.
    Open,
    /// O roteador usa a mesma porta para todo destino: o "furo" costuma funcionar.
    Cone,
    /// Uma porta para cada destino: só com repasse (servidor no meio).
    Symmetric,
    /// Os servidores STUN não responderam (sem internet, ou UDP bloqueado na rede).
    Unknown,
}

/// Descobre como a internet vê este computador, pelo STUN (RFC 5389). Os servidores vêm da configuração.
pub struct NatTraversal {
    socket: UdpSocket,
    stun_servers: Vec<String>,
}

impl NatTraversal {
    pub async fn new(stun_servers: &[String]) -> std::io::Result<Self> {
        Ok(Self { socket: UdpSocket::bind("0.0.0.0:0").await?, stun_servers: stun_servers.to_vec() })
    }

    /// O tipo de NAT e o endereço público visto pelo primeiro servidor que respondeu.
    pub async fn detectar_tipo_nat(&self) -> (NatType, Option<SocketAddr>) {
        let mut vistos = Vec::new();
        for servidor in &self.stun_servers {
            // Nome como "stun.l.google.com:19302" precisa ser procurado; a 0.1 lia como número e quebrava.
            let Ok(Ok(enderecos)) = tokio::time::timeout(Duration::from_secs(3), tokio::net::lookup_host(servidor)).await
                else { continue };
            let Some(endereco) = enderecos.into_iter().find(SocketAddr::is_ipv4) else { continue };
            if let Ok(mapeado) = self.stun_binding_request(endereco).await {
                vistos.push(mapeado);
                if vistos.len() == 2 { break; }
            }
        }
        let local_porta = self.socket.local_addr().map(|a| a.port()).unwrap_or(0);
        let tipo = match vistos.as_slice() {
            [] => NatType::Unknown,
            [a, ..] if Some(a.ip()) == crate::codigo::endereco_local().map(IpAddr::V4) && a.port() == local_porta => NatType::Open,
            [a, b] if a != b => NatType::Symmetric,
            _ => NatType::Cone,
        };
        (tipo, vistos.first().copied())
    }

    async fn stun_binding_request(&self, server: SocketAddr) -> std::io::Result<SocketAddr> {
        let transaction_id: [u8; 12] = rand::random();
        let mut request = Vec::with_capacity(20);
        request.extend_from_slice(&0x0001u16.to_be_bytes()); // Binding Request
        request.extend_from_slice(&0u16.to_be_bytes()); // sem atributos
        request.extend_from_slice(&0x2112A442u32.to_be_bytes()); // magic cookie
        request.extend_from_slice(&transaction_id);
        for _ in 0..2 {
            self.socket.send_to(&request, server).await?;
            let mut buf = [0u8; 1024];
            match tokio::time::timeout(Duration::from_secs(2), self.socket.recv_from(&mut buf)).await {
                Ok(Ok((len, de))) if de == server => {
                    if let Some(endereco) = parse_xor_mapped_address(&buf[..len], &transaction_id) {
                        return Ok(endereco);
                    }
                }
                _ => continue,
            }
        }
        Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "o servidor STUN não respondeu"))
    }

    pub fn endereco_local(&self) -> std::io::Result<SocketAddr> {
        self.socket.local_addr()
    }
}

/// O XOR-MAPPED-ADDRESS da resposta. None se a resposta for de outro pedido ou estiver cortada.
pub fn parse_xor_mapped_address(data: &[u8], transaction_id: &[u8; 12]) -> Option<SocketAddr> {
    if data.len() < 20 || data[0..2] != [0x01, 0x01] || &data[8..20] != transaction_id {
        return None;
    }
    let mut i = 20;
    while i + 4 <= data.len() {
        let tipo = u16::from_be_bytes([data[i], data[i + 1]]);
        let tamanho = u16::from_be_bytes([data[i + 2], data[i + 3]]) as usize;
        let valor = data.get(i + 4..i + 4 + tamanho)?;
        if tipo == 0x0020 && tamanho >= 8 && valor[1] == 0x01 {
            let porta = u16::from_be_bytes([valor[2], valor[3]]) ^ 0x2112;
            let ip = u32::from_be_bytes([valor[4], valor[5], valor[6], valor[7]]) ^ 0x2112A442;
            return Some(SocketAddr::new(IpAddr::V4(Ipv4Addr::from(ip)), porta));
        }
        i += 4 + tamanho.div_ceil(4) * 4;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_a_resposta_do_stun() {
        let id = [7u8; 12];
        let mut resposta = vec![0x01, 0x01, 0, 12, 0x21, 0x12, 0xA4, 0x42];
        resposta.extend_from_slice(&id);
        // 203.0.113.5:40000, misturado com o magic cookie
        let porta = 40000u16 ^ 0x2112;
        let ip = u32::from(Ipv4Addr::new(203, 0, 113, 5)) ^ 0x2112A442;
        resposta.extend_from_slice(&[0x00, 0x20, 0, 8, 0, 0x01]);
        resposta.extend_from_slice(&porta.to_be_bytes());
        resposta.extend_from_slice(&ip.to_be_bytes());
        assert_eq!(parse_xor_mapped_address(&resposta, &id), Some("203.0.113.5:40000".parse().unwrap()));
        // Cortada no meio, ou de outro pedido: nada (a 0.1 quebrava com a cortada).
        assert_eq!(parse_xor_mapped_address(&resposta[..30], &id), None);
        assert_eq!(parse_xor_mapped_address(&resposta, &[0; 12]), None);
    }

    #[tokio::test]
    async fn sem_servidor_nao_quebra() {
        let nat = NatTraversal::new(&["nao-existe.invalid:3478".into()]).await.unwrap();
        assert_eq!(nat.detectar_tipo_nat().await, (NatType::Unknown, None));
    }
}
