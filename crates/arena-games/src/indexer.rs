use arena_core::consoles::{self, Console};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use walkdir::{DirEntry, WalkDir};

/// Pastas que nunca guardam jogo.
const FORA: [&str; 6] = ["capas", "covers", "screenshots", "saves", "$recycle.bin", "system volume information"];
const IMAGENS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];

/// Acha os jogos na pasta jogos/ e nas pastas a mais da configuração.
///
/// Vale qualquer arrumação: jogos/nes/Jogo.nes, jogos/nes/Jogo/Jogo.nes ou jogos/pessoais/NES/Jogo.nes (a do ARENA).
/// Quem diz o console é a pasta mais próxima com nome de console; sem ela, a extensão, se for de um console só.
pub struct Indexer {
    raiz_jogos: PathBuf,
}

impl Indexer {
    pub fn new(raiz: &Path) -> Self {
        Self { raiz_jogos: raiz.to_path_buf() }
    }

    pub fn escanear(&self, pastas_a_mais: &[String]) -> Vec<JogoIndexado> {
        let mut jogos = self.escanear_pasta(&self.raiz_jogos, true);
        for pasta in pastas_a_mais {
            jogos.extend(self.escanear_pasta(Path::new(pasta), false));
        }
        // A mesma pasta escolhida duas vezes (ou uma dentro da outra) não repete jogo.
        let mut vistos = HashSet::new();
        jogos.retain(|jogo| vistos.insert(jogo.caminho.clone()));
        jogos.sort_by_cached_key(|jogo| jogo.nome.to_lowercase());
        jogos
    }

    fn escanear_pasta(&self, raiz: &Path, principal: bool) -> Vec<JogoIndexado> {
        let mut achados = Vec::new();
        // Faixas e discos citados por um .cue, .gdi ou .m3u: quem aparece na lista é o arquivo que os cita.
        let mut citados: HashSet<PathBuf> = HashSet::new();
        let entradas = WalkDir::new(raiz).max_depth(8).into_iter().filter_entry(entra_na_busca);
        for entrada in entradas.filter_map(|e| e.ok()).filter(|e| e.file_type().is_file()) {
            let caminho = entrada.path();
            let Some(ext) = extensao(caminho) else { continue };
            if matches!(ext.as_str(), "cue" | "gdi" | "m3u") {
                citados.extend(citados_por(caminho, &ext));
            }
            let Some(console) = console_do_arquivo(raiz, caminho, &ext) else { continue };
            let Ok(meta) = entrada.metadata() else { continue };
            let nome_do_arquivo = caminho.file_stem().unwrap_or_default().to_string_lossy();
            let (nome, regiao, etiquetas) = separar_nome(&nome_do_arquivo);
            achados.push(JogoIndexado {
                id: id_do_jogo(raiz, caminho, principal),
                nome,
                console: console.id.clone(),
                tamanho: meta.len(),
                extensao: ext,
                regiao,
                etiquetas,
                capa: capa_do_jogo(caminho),
                modificado: meta.modified().ok()
                    .and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok())
                    .map_or(0, |d| d.as_secs() as i64),
                caminho: caminho.to_path_buf(),
            });
        }
        achados.retain(|jogo| !citados.contains(&jogo.caminho));
        achados
    }
}

fn entra_na_busca(entrada: &DirEntry) -> bool {
    let nome = entrada.file_name().to_string_lossy().to_lowercase();
    entrada.depth() == 0 || !entrada.file_type().is_dir() || !(nome.starts_with('.') || FORA.contains(&nome.as_str()))
}

fn extensao(caminho: &Path) -> Option<String> {
    Some(caminho.extension()?.to_str()?.to_lowercase())
}

/// O console pela pasta mais próxima do arquivo, até a raiz da busca (o nome da própria raiz também conta: a pessoa pode
/// escolher a pasta "SNES"). Cartucho compactado (.zip, .7z) o RetroArch abre, mas só a pasta diz de quem é.
fn console_do_arquivo(raiz: &Path, caminho: &Path, ext: &str) -> Option<&'static Console> {
    let pastas = caminho.ancestors().skip(1).take_while(|p| p.starts_with(raiz));
    for pasta in pastas {
        if let Some(console) = pasta.file_name().and_then(|n| n.to_str()).and_then(consoles::por_pasta) {
            let compactado = matches!(ext, "zip" | "7z") && console.bios.is_empty() && console.externo.is_none();
            let aceita = compactado || console.extensoes.iter().any(|e| e == ext);
            return aceita.then_some(console);
        }
    }
    if matches!(ext, "zip" | "7z") { None } else { consoles::por_extensao(ext) }
}

/// O id não muda se a pasta do programa mudar de lugar (pen drive): vem do caminho a partir da pasta jogos/. É a mesma
/// conta da 0.1, para o histórico continuar valendo.
fn id_do_jogo(raiz: &Path, caminho: &Path, principal: bool) -> String {
    let base = if principal { caminho.strip_prefix(raiz).unwrap_or(caminho) } else { caminho };
    blake3::hash(base.to_string_lossy().replace('\\', "/").as_bytes()).to_hex().to_string()
}

/// Os arquivos que uma lista (.cue, .gdi, .m3u) cita.
pub(crate) fn citados_por(lista: &Path, ext: &str) -> Vec<PathBuf> {
    let Ok(bytes) = std::fs::read(lista) else { return Vec::new() };
    let texto = String::from_utf8_lossy(&bytes);
    let pasta = lista.parent().unwrap_or(Path::new(""));
    texto.lines().map(str::trim).filter_map(|linha| match ext {
        "m3u" => (!linha.is_empty() && !linha.starts_with('#')).then_some(linha),
        "cue" if !linha.to_uppercase().starts_with("FILE") => None,
        _ => match linha.split('"').nth(1) {
            Some(entre_aspas) => Some(entre_aspas),
            None => linha.split_whitespace().nth(if ext == "cue" { 1 } else { 4 }),
        },
    }).map(|nome| pasta.join(nome)).collect()
}

/// "Jogo (USA) (Rev 1) [!]" vira o nome, a região e as etiquetas.
fn separar_nome(arquivo: &str) -> (String, Option<String>, Vec<String>) {
    let nome = arquivo.split(['(', '[']).next().unwrap_or("").replace('_', " ").trim().to_string();
    let mut regiao = None;
    let mut etiquetas = Vec::new();
    for parte in arquivo.split(['(', '[']).skip(1) {
        let parte = parte.split([')', ']']).next().unwrap_or("").trim();
        let conhecida = match parte.split(',').next().unwrap_or("") {
            "USA" | "U" | "US" => Some("EUA"),
            "Europe" | "E" | "EU" => Some("Europa"),
            "Japan" | "J" | "JP" => Some("Japão"),
            "Brazil" | "Brasil" | "B" | "BR" => Some("Brasil"),
            "World" | "W" => Some("Mundo"),
            _ => None,
        };
        match conhecida {
            Some(r) if regiao.is_none() => regiao = Some(r.to_string()),
            _ if !parte.is_empty() && parte != "!" => etiquetas.push(parte.to_string()),
            _ => {}
        }
    }
    (if nome.is_empty() { arquivo.to_string() } else { nome }, regiao, etiquetas)
}

/// A capa: imagem com o nome do jogo, ao lado dele ou em capas/; ou capa, cover ou boxart na pasta só dele.
fn capa_do_jogo(jogo: &Path) -> Option<PathBuf> {
    let pasta = jogo.parent()?;
    let nome = jogo.file_stem()?.to_str()?;
    let pasta_so_dele = pasta.file_name().and_then(|n| n.to_str()).is_some_and(|n| consoles::por_pasta(n).is_none());
    let mut bases = vec![pasta.join(nome), pasta.join("capas").join(nome), pasta.join("covers").join(nome)];
    if pasta_so_dele {
        bases.extend(["capa", "cover", "boxart"].map(|n| pasta.join(n)));
    }
    bases.iter().flat_map(|base| IMAGENS.iter().map(move |ext| {
        let mut caminho = base.as_os_str().to_owned();
        caminho.push(format!(".{ext}"));
        PathBuf::from(caminho)
    })).find(|imagem| imagem.is_file())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JogoIndexado {
    pub id: String,
    pub nome: String,
    pub console: String,
    pub caminho: PathBuf,
    pub tamanho: u64,
    pub extensao: String,
    pub regiao: Option<String>,
    pub etiquetas: Vec<String>,
    pub capa: Option<PathBuf>,
    /// Data do arquivo (segundos desde 1970).
    pub modificado: i64,
}
