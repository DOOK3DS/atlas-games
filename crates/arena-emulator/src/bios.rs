use std::fs;
use std::path::{Path, PathBuf};
use serde::{Serialize, Deserialize};
use arena_core::consoles::{self, Bios};
use arena_core::{ArenaError, Result};
use arena_core::paths::ArenaPaths;

pub struct BiosManager;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BiosStatus {
    pub nome: String,
    pub arquivo: String,
    pub existe: bool,
    /// None quando a marca varia de um aparelho para outro (PS2) e não há o que comparar.
    pub md5_correto: Option<bool>,
}

impl BiosStatus {
    pub fn ok(&self) -> bool {
        self.existe && self.md5_correto != Some(false)
    }
}

impl BiosManager {
    /// Cada BIOS que o console aceita. Basta uma delas (a de uma região).
    pub fn verificar_bios(console: &str, paths: &ArenaPaths) -> Vec<BiosStatus> {
        let Some(console) = consoles::por_id(console) else { return Vec::new() };
        console.bios.iter().map(|bios| {
            let md5 = Self::calcular_md5(&Self::destino(bios, paths));
            BiosStatus {
                nome: bios.nome.clone(),
                arquivo: bios.arquivo.clone(),
                existe: md5.is_some(),
                md5_correto: md5.filter(|_| !bios.md5.is_empty()).map(|m| m == bios.md5),
            }
        }).collect()
    }

    /// O console não pede BIOS, ou já tem uma que serve.
    pub fn tem_bios(console: &str, paths: &ArenaPaths) -> bool {
        let status = Self::verificar_bios(console, paths);
        status.is_empty() || status.iter().any(BiosStatus::ok)
    }

    fn destino(bios: &Bios, paths: &ArenaPaths) -> PathBuf {
        paths.retroarch.join("system").join(&bios.arquivo)
    }

    fn calcular_md5(path: &Path) -> Option<String> {
        let mut file = fs::File::open(path).ok()?;
        let mut hasher = md5::Context::new();
        let mut buffer = [0u8; 8192];
        loop {
            let n = std::io::Read::read(&mut file, &mut buffer).ok()?;
            if n == 0 { break; }
            hasher.consume(&buffer[..n]);
        }
        Some(format!("{:x}", hasher.compute()))
    }

    /// Copia a BIOS que a pessoa escolheu para o lugar certo, reconhecendo pelo conteúdo: o nome do arquivo pode ser
    /// qualquer um. Confere antes de copiar, e nunca troca uma que já serve.
    pub fn instalar_bios(console: &str, origem: &Path, paths: &ArenaPaths) -> Result<String> {
        let nome = origem.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
        let md5 = Self::calcular_md5(origem)
            .ok_or_else(|| ArenaError::BiosNaoEncontrada(origem.display().to_string()))?;
        let lista = consoles::por_id(console).map(|c| c.bios.as_slice()).unwrap_or_default();
        let bios = lista.iter()
            .find(|b| b.md5 == md5 || (b.md5.is_empty() && b.arquivo.to_lowercase() == nome))
            .ok_or_else(|| ArenaError::BiosInvalida {
                nome,
                esperado: lista.iter().map(|b| b.nome.as_str()).collect::<Vec<_>>().join(", "),
                obtido: md5,
            })?;
        let destino = Self::destino(bios, paths);
        if !destino.exists() {
            fs::create_dir_all(destino.parent().unwrap_or(&paths.retroarch))?;
            fs::copy(origem, &destino)?;
        }
        Ok(bios.nome.clone())
    }
}
