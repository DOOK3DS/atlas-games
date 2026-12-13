//! A ponte com o ARENA (github.com/RafaParise/arena-console): o Atlas e o ARENA são duas partes de uma coisa só.
//! Com o ARENA aberto neste computador, a biblioteca, os favoritos e o "Jogar" vêm dele, que já conhece 70 consoles,
//! as BIOS e os jogos da turma; o Atlas é a janela. Sem ele, o Atlas funciona sozinho.
//!
//! Fala com o servidor do ARENA (127.0.0.1:8777) como a tela dele fala: JSON, só deste computador.

use arena_core::models::GameInfo;
use arena_core::{ArenaError, Result};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const PORTA_DO_ARENA: u16 = 8777;
/// Quanto tempo a resposta "o ARENA está aberto?" vale antes de perguntar de novo.
const VALIDADE: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct Situacao {
    pub aberto: bool,
    pub versao: String,
}

pub struct Ponte {
    porta: u16,
    situacao: Mutex<Option<(Instant, Situacao)>>,
}

impl Ponte {
    pub fn new(porta: u16) -> Self {
        Self { porta, situacao: Mutex::new(None) }
    }

    /// O ARENA está aberto? Pergunta no máximo a cada 5 s.
    pub fn situacao(&self) -> Situacao {
        let mut guardada = self.situacao.lock().unwrap_or_else(|p| p.into_inner());
        if let Some((quando, situacao)) = guardada.as_ref() {
            if quando.elapsed() < VALIDADE { return situacao.clone(); }
        }
        let situacao = match self.pedir_json("GET", "/api/estado", None) {
            Ok(estado) => Situacao { aberto: true, versao: estado["versao"].as_str().unwrap_or("").into() },
            Err(_) => Situacao { aberto: false, versao: String::new() },
        };
        *guardada = Some((Instant::now(), situacao.clone()));
        situacao
    }

    /// Os jogos do ARENA, no formato da tela do Atlas.
    pub fn jogos(&self) -> Result<Vec<GameInfo>> {
        let catalogo = self.pedir_json("GET", "/api/catalogo", None)?;
        let estado = self.pedir_json("GET", "/api/estado", None)?;
        let favoritos: Vec<&str> = estado["config"]["favoritos"].as_array().map(|l| l.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let lista = catalogo["jogos"].as_array().ok_or_else(|| aviso("o ARENA mandou uma lista estranha"))?;
        Ok(lista.iter().map(|jogo| {
            let id = jogo["id"].as_str().unwrap_or("").to_string();
            let tem_capa = jogo["capas"].as_array().is_some_and(|c| !c.is_empty());
            GameInfo {
                path: jogo["arquivo"].as_str().unwrap_or("").into(),
                name: jogo["titulo"].as_str().unwrap_or("").into(),
                platform: console_no_atlas(jogo["plataforma"].as_str().unwrap_or("")).into(),
                players: jogo["jogadores_max"].as_u64().map(|n| n.min(255) as u8),
                description: jogo["sinopse"].as_str().map(String::from),
                cover_hash: tem_capa.then(|| id.clone()),
                favorite: favoritos.contains(&id.as_str()),
                file_size: (jogo["tamanho_mb"].as_f64().unwrap_or(0.0) * 1024.0 * 1024.0) as u64,
                emulator: Some("ARENA".into()),
                tags: jogo["origem_rotulo"].as_str().map(|o| vec![o.to_string()]).unwrap_or_default(),
                id,
                ..Default::default()
            }
        }).collect())
    }

    /// Os ids dos últimos jogos abertos no ARENA, do mais novo ao mais antigo (ele guarda a ordem, não a data).
    pub fn recentes(&self) -> Result<Vec<String>> {
        let estado = self.pedir_json("GET", "/api/estado", None)?;
        Ok(estado["config"]["recentes"].as_array().map(|l| l.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default())
    }

    /// A capa de um jogo do ARENA (bytes e tipo).
    pub fn capa(&self, jogo_id: &str) -> Option<(Vec<u8>, String)> {
        let catalogo = self.pedir_json("GET", "/api/catalogo", None).ok()?;
        let jogo = catalogo["jogos"].as_array()?.iter().find(|j| j["id"] == jogo_id)?;
        let capa = jogo["capas"].as_array()?.first()?.as_str()?;
        let rota = format!("/api/capa?arquivo={}", codificar(capa));
        let (codigo, tipo, corpo) = self.pedir("GET", &rota, None).ok()?;
        (codigo == 200).then_some((corpo, tipo))
    }

    /// Abre o jogo pelo ARENA (com as BIOS, os emuladores de fora e os ajustes dele).
    pub fn jogar(&self, jogo_id: &str, apelido: &str) -> Result<String> {
        let resposta = self.pedir_json("POST", "/api/jogar", Some(json!({"jogo_id": jogo_id, "apelido": apelido})))?;
        if resposta.get("escolher_jeito").is_some() || resposta.get("baixar_recomp").is_some() {
            return Err(aviso("Este jogo abre de mais de um jeito: escolha uma vez pelo ARENA e depois ele abre por aqui."));
        }
        Ok(resposta["aviso"].as_str().unwrap_or("Jogo aberto pelo ARENA.").into())
    }

    /// Põe ou tira dos favoritos do ARENA.
    pub fn alternar_favorito(&self, jogo_id: &str) -> Result<()> {
        self.pedir_json("POST", "/api/config", Some(json!({"favorito": jogo_id}))).map(|_| ())
    }

    fn pedir_json(&self, metodo: &str, rota: &str, corpo: Option<Value>) -> Result<Value> {
        let corpo = corpo.map(|c| c.to_string().into_bytes());
        let (codigo, _, resposta) = self.pedir(metodo, rota, corpo.as_deref())?;
        let valor: Value = serde_json::from_slice(&resposta).map_err(|_| aviso("o ARENA respondeu algo que não é JSON"))?;
        if codigo != 200 {
            return Err(aviso(valor["erro"].as_str().unwrap_or("o ARENA recusou o pedido")));
        }
        Ok(valor)
    }

    /// Um pedido HTTP/1.1 simples ao ARENA: (código, tipo, corpo).
    fn pedir(&self, metodo: &str, rota: &str, corpo: Option<&[u8]>) -> Result<(u16, String, Vec<u8>)> {
        let endereco = SocketAddr::from(([127, 0, 0, 1], self.porta));
        let mut conexao = TcpStream::connect_timeout(&endereco, Duration::from_millis(400))
            .map_err(|_| aviso("o ARENA não está aberto neste computador"))?;
        conexao.set_read_timeout(Some(Duration::from_secs(30)))?;
        let corpo = corpo.unwrap_or_default();
        let mut pedido = format!("{metodo} {rota} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n", self.porta);
        if metodo == "POST" {
            pedido.push_str(&format!("Content-Type: application/json\r\nContent-Length: {}\r\n", corpo.len()));
        }
        pedido.push_str("\r\n");
        conexao.write_all(pedido.as_bytes())?;
        conexao.write_all(corpo)?;
        let mut tudo = Vec::new();
        conexao.read_to_end(&mut tudo)?;
        separar_resposta(&tudo).ok_or_else(|| aviso("resposta cortada do ARENA"))
    }
}

fn aviso(texto: &str) -> ArenaError {
    ArenaError::Aviso(format!("ARENA: {texto}"))
}

/// Separa a resposta em código, tipo e corpo (com ou sem "chunked").
pub fn separar_resposta(tudo: &[u8]) -> Option<(u16, String, Vec<u8>)> {
    let fim = tudo.windows(4).position(|j| j == b"\r\n\r\n")?;
    let cabeca = String::from_utf8_lossy(&tudo[..fim]).to_lowercase();
    let codigo = cabeca.split_whitespace().nth(1)?.parse().ok()?;
    let cabecalho = |nome: &str| cabeca.lines().find_map(|l| l.strip_prefix(nome)).map(|v| v.trim().to_string());
    let tipo = cabecalho("content-type:").unwrap_or_default();
    let mut corpo = tudo[fim + 4..].to_vec();
    if cabecalho("transfer-encoding:").is_some_and(|v| v.contains("chunked")) {
        let mut juntos = Vec::new();
        let mut resto = corpo.as_slice();
        loop {
            let linha = resto.windows(2).position(|j| j == b"\r\n")?;
            let tamanho = usize::from_str_radix(String::from_utf8_lossy(&resto[..linha]).split(';').next()?.trim(), 16).ok()?;
            if tamanho == 0 { break; }
            juntos.extend_from_slice(resto.get(linha + 2..linha + 2 + tamanho)?);
            resto = resto.get(linha + 4 + tamanho..)?;
        }
        corpo = juntos;
    }
    Some((codigo, tipo, corpo))
}

fn codificar(texto: &str) -> String {
    texto.bytes().map(|b| match b {
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'/' => (b as char).to_string(),
        _ => format!("%{b:02X}"),
    }).collect()
}

/// O id do console no ARENA para o id da tela do Atlas (os dois usam quase os mesmos).
pub fn console_no_atlas(arena: &str) -> &str {
    match arena {
        "ps1" => "psx",
        "megadrive" => "genesis",
        "nds" => "ds",
        "threedo" => "3do",
        "pcengine" => "pce",
        "wonderswan" => "wswan",
        "neogeo" => "arcade",
        "dos" => "pc",
        outro => outro,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_respostas_com_e_sem_pedacos() {
        let simples = b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{}";
        assert_eq!(separar_resposta(simples), Some((200, "application/json".into(), b"{}".to_vec())));
        let pedacos = b"HTTP/1.1 404 X\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n2\r\nde\r\n0\r\n\r\n";
        assert_eq!(separar_resposta(pedacos).unwrap().2, b"abcde");
        assert_eq!(separar_resposta(b"HTTP/1.1 200"), None);
        assert_eq!(codificar("jogos/Ação 1.png"), "jogos/A%C3%A7%C3%A3o%201.png");
        assert_eq!(console_no_atlas("ps1"), "psx");
    }

    #[test]
    fn sem_o_arena_nao_trava() {
        let ponte = Ponte::new(1);
        assert!(!ponte.situacao().aberto);
        assert!(ponte.jogos().is_err());
    }
}
