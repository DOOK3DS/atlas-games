use std::fs;
use std::path::Path;
use std::io;
use zip::ZipArchive;
use flate2::read::GzDecoder;
use tar::Archive;

pub struct Organizador;

impl Organizador {
    pub fn organizar(raiz: &Path) -> io::Result<()> {
        if !raiz.exists() { return Ok(()); }
        
        let entries: Vec<_> = fs::read_dir(raiz)?.filter_map(|e| e.ok()).collect();
        
        for entry in entries {
            let path = entry.path();
            if path.is_file() {
                if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                    if let Some(console) = Self::console_por_extensao(ext) {
                        Self::mover_para_console(&path, raiz, console)?;
                    }
                }
            }
        }
        Ok(())
    }

    fn console_por_extensao(ext: &str) -> Option<&'static str> {
        match ext.to_lowercase().as_str() {
            "nes" => Some("nes"),
            "sfc" | "smc" => Some("snes"),
            "gb" => Some("gb"),
            "gbc" => Some("gbc"),
            "gba" => Some("gba"),
            "n64" | "z64" | "v64" => Some("n64"),
            "iso" | "bin" | "cue" => Some("psx"),
            "gdi" => Some("dreamcast"),
            "chd" => Some("chd"),
            "a26" => Some("atari2600"),
            "a78" => Some("atari7800"),
            "lnx" => Some("lynx"),
            "ngp" | "ngc" => Some("ngp"),
            "pce" | "sgx" => Some("pce"),
            "ws" | "wsc" => Some("wswan"),
            "vec" => Some("vectrex"),
            _ => None,
        }
    }

    fn mover_para_console(arquivo: &Path, raiz: &Path, console: &str) -> io::Result<()> {
        let console_dir = raiz.join(console);
        fs::create_dir_all(&console_dir)?;
        
        let nome_jogo = arquivo.file_stem().unwrap().to_string_lossy().to_string();
        let jogo_dir = console_dir.join(&nome_jogo);
        fs::create_dir_all(&jogo_dir)?;
        
        let destino = jogo_dir.join(arquivo.file_name().unwrap());
        fs::rename(arquivo, destino)?;
        Ok(())
    }

    pub fn extrair_zip(zip_path: &Path, destino: &Path) -> io::Result<()> {
        let file = fs::File::open(zip_path)?;
        let mut archive = ZipArchive::new(file)?;
        archive.extract(destino)?;
        Ok(())
    }

    pub fn extrair_gz(gz_path: &Path, destino: &Path) -> io::Result<()> {
        let file = fs::File::open(gz_path)?;
        let decoder = GzDecoder::new(file);
        let mut archive = Archive::new(decoder);
        archive.unpack(destino)?;
        Ok(())
    }
}