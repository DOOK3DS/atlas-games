use std::collections::HashMap;
use std::fs;
use std::path::Path;
use md5;
use serde::{Serialize, Deserialize};
use arena_core::{errors::Result, paths::ArenaPaths};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BiosInfo {
    pub nome: String,
    pub console: String,
    pub arquivo: String,
    pub md5: String,
    pub tamanho: u64,
    pub obrigatorio: bool,
    pub descricao: String,
}

pub struct BiosManager;

impl BiosManager {
    pub fn bios_conhecidos() -> HashMap<&'static str, Vec<BiosInfo>> {
        let mut map = HashMap::new();
        
        map.insert("psx", vec![
            BiosInfo {
                nome: "SCPH-1001".to_string(),
                console: "psx".to_string(),
                arquivo: "scph1001.bin".to_string(),
                md5: "924e392ed05558ffdb115408c263dccf".to_string(),
                tamanho: 524288,
                obrigatorio: true,
                descricao: "PlayStation US BIOS".to_string(),
            },
            BiosInfo {
                nome: "SCPH-5501".to_string(),
                console: "psx".to_string(),
                arquivo: "scph5501.bin".to_string(),
                md5: "8dd7d5296a650fac7319bce665a6a53c".to_string(),
                tamanho: 524288,
                obrigatorio: false,
                descricao: "PlayStation US BIOS v2".to_string(),
            },
            BiosInfo {
                nome: "SCPH-7001".to_string(),
                console: "psx".to_string(),
                arquivo: "scph7001.bin".to_string(),
                md5: "490f666e1afb15b7362c4c14359111f0".to_string(),
                tamanho: 524288,
                obrigatorio: false,
                descricao: "PlayStation US BIOS v3".to_string(),
            },
        ]);
        
        map.insert("ps2", vec![
            BiosInfo {
                nome: "PS2 BIOS".to_string(),
                console: "ps2".to_string(),
                arquivo: "SCPH-39001.bin".to_string(),
                md5: "".to_string(), // varies
                tamanho: 4194304,
                obrigatorio: true,
                descricao: "PlayStation 2 BIOS".to_string(),
            },
        ]);
        
        map.insert("saturn", vec![
            BiosInfo {
                nome: "Saturn BIOS".to_string(),
                console: "saturn".to_string(),
                arquivo: "saturn_bios.bin".to_string(),
                md5: "32f2d3a9b85c8b8e8b8e8b8e8b8e8b8e".to_string(),
                tamanho: 524288,
                obrigatorio: true,
                descricao: "Sega Saturn BIOS".to_string(),
            },
        ]);
        
        map.insert("dreamcast", vec![
            BiosInfo {
                nome: "DC BIOS".to_string(),
                console: "dreamcast".to_string(),
                arquivo: "dc_boot.bin".to_string(),
                md5: "e104e50985f36d3d1e8a8e8b8e8b8e8b".to_string(),
                tamanho: 2097152,
                obrigatorio: true,
                descricao: "Dreamcast BIOS".to_string(),
            },
            BiosInfo {
                nome: "DC Flash".to_string(),
                console: "dreamcast".to_string(),
                arquivo: "dc_flash.bin".to_string(),
                md5: "02a2d5f3b8e8b8e8b8e8b8e8b8e8b8e8".to_string(),
                tamanho: 131072,
                obrigatorio: false,
                descricao: "Dreamcast Flash Memory".to_string(),
            },
        ]);
        
        map.insert("3do", vec![
            BiosInfo {
                nome: "3DO BIOS".to_string(),
                console: "3do".to_string(),
                arquivo: "fz10_rom.bin".to_string(),
                md5: "".to_string(),
                tamanho: 1048576,
                obrigatorio: true,
                descricao: "3DO BIOS".to_string(),
            },
        ]);
        
        map
    }

    pub fn verificar_bios(console: &str, paths: &ArenaPaths) -> HashMap<String, BiosStatus> {
        let mut status = HashMap::new();
        let system_dir = paths.retroarch.join("system");
        
        if let Some(bios_list) = Self::bios_conhecidos().get(console) {
            for bios in bios_list {
                let bios_path = system_dir.join(&bios.arquivo);
                let existe = bios_path.exists();
                let md5_ok = if existe {
                    Self::calcular_md5(&bios_path).map(|md5| md5 == bios.md5).unwrap_or(false)
                } else { false };
                
                status.insert(bios.arquivo.clone(), BiosStatus {
                    arquivo: bios.arquivo.clone(),
                    obrigatorio: bios.obrigatorio,
                    existe,
                    md5_correto: md5_ok,
                    tamanho_esperado: bios.tamanho,
                    descricao: bios.descricao.clone(),
                });
            }
        }
        
        status
    }

    pub fn tem_bios_obrigatorias(console: &str, paths: &ArenaPaths) -> bool {
        let status = Self::verificar_bios(console, paths);
        status.values().all(|s| !s.obrigatorio || (s.existe && s.md5_correto))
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

    pub fn instalar_bios(console: &str, arquivo_origem: &Path, paths: &ArenaPaths) -> Result<()> {
        let system_dir = paths.retroarch.join("system");
        fs::create_dir_all(&system_dir)?;
        
        if let Some(bios_list) = Self::bios_conhecidos().get(console) {
            for bios in bios_list {
                if arquivo_origem.file_name().unwrap().to_string_lossy() == bios.arquivo {
                    let destino = system_dir.join(&bios.arquivo);
                    fs::copy(arquivo_origem, &destino)?;
                    
                    // Verify MD5
                    if !bios.md5.is_empty() {
                        let md5 = Self::calcular_md5(&destino).unwrap_or_default();
                        if md5 != bios.md5 {
                            return Err(arena_core::errors::ArenaError::Io(
                                std::io::Error::new(std::io::ErrorKind::InvalidData, "MD5 mismatch")
                            ));
                        }
                    }
                    return Ok(());
                }
            }
        }
        Err(arena_core::errors::ArenaError::Io(
            std::io::Error::new(std::io::ErrorKind::NotFound, "BIOS não reconhecida")
        ))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BiosStatus {
    pub arquivo: String,
    pub obrigatorio: bool,
    pub existe: bool,
    pub md5_correto: bool,
    pub tamanho_esperado: u64,
    pub descricao: String,
}

impl BiosStatus {
    pub fn ok(&self) -> bool {
        !self.obrigatorio || (self.existe && self.md5_correto)
    }
}