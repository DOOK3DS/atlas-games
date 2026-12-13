//! O código da sala na rede local, sem servidor nenhum: o endereço do computador que hospeda, escrito em letras.
//! "192.168.0.15" vira 7 letras (sem 0, O, 1 e I, que se confundem ao ditar).

use std::net::Ipv4Addr;

const LETRAS: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

pub fn do_endereco(ip: Ipv4Addr) -> String {
    let mut numero = u32::from(ip) as u64;
    let mut codigo = [0u8; 7];
    for letra in codigo.iter_mut().rev() {
        *letra = LETRAS[(numero % 32) as usize];
        numero /= 32;
    }
    String::from_utf8(codigo.to_vec()).unwrap_or_default()
}

pub fn para_endereco(codigo: &str) -> Option<Ipv4Addr> {
    let codigo = codigo.trim().to_uppercase();
    if codigo.len() != 7 { return None; }
    let mut numero = 0u64;
    for letra in codigo.bytes() {
        numero = numero * 32 + LETRAS.iter().position(|l| *l == letra)? as u64;
    }
    u32::try_from(numero).ok().map(Ipv4Addr::from)
}

/// O endereço deste computador na rede local (a placa que sairia para a internet). Nada é enviado.
pub fn endereco_local() -> Option<Ipv4Addr> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:9").ok()?;
    match socket.local_addr().ok()?.ip() {
        std::net::IpAddr::V4(ip) if !ip.is_loopback() && !ip.is_unspecified() => Some(ip),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vai_e_volta() {
        for ip in ["192.168.0.15", "10.0.0.1", "255.255.255.255", "0.0.0.0"] {
            let ip: Ipv4Addr = ip.parse().unwrap();
            assert_eq!(para_endereco(&do_endereco(ip).to_lowercase()), Some(ip));
        }
        assert_eq!(para_endereco("ABC"), None);
        assert_eq!(para_endereco("ABCDEF1"), None); // 1 não é letra do código
        assert_eq!(para_endereco("9999999"), None); // passa de 32 bits
    }
}
