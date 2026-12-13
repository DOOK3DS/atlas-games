use arena_core::{consoles, ArenaError, Result};
use serde::Serialize;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use zip::ZipArchive;
use flate2::read::GzDecoder;
use tar::Archive;
use crate::identifier::Identificador;

pub struct Organizador;

/// O que o Organizar fez, para a tela contar.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Relatorio {
    pub movidos: Vec<String>,
    /// Já havia um arquivo com o mesmo nome no lugar certo: nada foi trocado.
    pub repetidos: Vec<String>,
    /// Não dá para saber o console só pelo arquivo.
    pub sem_console: Vec<String>,
}

impl Organizador {
    /// Leva cada jogo solto na pasta jogos/ para jogos/<console>/<jogo>/. Nunca sobrescreve nem apaga.
    pub fn organizar(raiz: &Path) -> Result<Relatorio> {
        let mut relatorio = Relatorio::default();
        if !raiz.exists() { return Ok(relatorio); }

        let mut soltos: Vec<PathBuf> = fs::read_dir(raiz)?.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
        // Primeiro os .cue, .gdi e .m3u: eles levam junto as faixas, que sozinhas não dizem de quem são.
        soltos.sort_by_key(|p| (!Self::e_lista(p), p.clone()));

        for arquivo in soltos {
            if !arquivo.exists() { continue; } // já foi junto com a lista dele
            let nome = arquivo.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let juntos = Self::arquivos_da_lista(&arquivo);
            let Some(console) = Self::console_de(&arquivo, &juntos) else {
                if Self::parece_jogo(&arquivo) { relatorio.sem_console.push(nome); }
                continue;
            };
            let destino = raiz.join(console).join(arquivo.file_stem().unwrap_or_default());
            let todos: Vec<&PathBuf> = std::iter::once(&arquivo).chain(&juntos).collect();
            if todos.iter().any(|a| destino.join(a.file_name().unwrap_or_default()).exists()) {
                relatorio.repetidos.push(nome);
                continue;
            }
            fs::create_dir_all(&destino)?;
            for a in todos {
                fs::rename(a, destino.join(a.file_name().unwrap_or_default()))?;
            }
            relatorio.movidos.push(nome);
        }
        Ok(relatorio)
    }

    fn e_lista(arquivo: &Path) -> bool {
        arquivo.extension().and_then(|e| e.to_str()).is_some_and(|e| matches!(e.to_lowercase().as_str(), "cue" | "gdi"))
    }

    /// As faixas que existem ao lado do .cue ou .gdi.
    fn arquivos_da_lista(arquivo: &Path) -> Vec<PathBuf> {
        if !Self::e_lista(arquivo) { return Vec::new(); }
        let ext = arquivo.extension().unwrap_or_default().to_string_lossy().to_lowercase();
        let pasta = arquivo.parent();
        crate::indexer::citados_por(arquivo, &ext).into_iter()
            .filter(|faixa| faixa.is_file() && faixa.parent() == pasta)
            .collect()
    }

    fn console_de(arquivo: &Path, faixas: &[PathBuf]) -> Option<&'static str> {
        let ext = arquivo.extension()?.to_str()?;
        Identificador::identificar_arquivo(arquivo)
            .or_else(|| faixas.iter().find_map(|faixa| Identificador::identificar_arquivo(faixa)))
            .or_else(|| consoles::por_extensao(ext).map(|c| c.id.as_str()))
    }

    fn parece_jogo(arquivo: &Path) -> bool {
        let ext = arquivo.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        consoles::todos().iter().any(|c| c.extensoes.contains(&ext))
    }

    pub fn extrair_zip(zip_path: &Path, destino: &Path) -> Result<()> {
        ZipArchive::new(fs::File::open(zip_path)?)
            .and_then(|mut arquivo| arquivo.extract(destino))
            .map_err(|e| ArenaError::ArquivoInvalido { caminho: zip_path.display().to_string(), motivo: e.to_string() })
    }

    pub fn extrair_tar_gz(gz_path: &Path, destino: &Path) -> io::Result<()> {
        Archive::new(GzDecoder::new(fs::File::open(gz_path)?)).unpack(destino)
    }
}
