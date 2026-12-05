use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

pub struct Identificador;

impl Identificador {
    pub fn identificar_arquivo(path: &Path) -> Option<String> {
        let mut file = File::open(path).ok()?;
        let mut header = [0u8; 32];
        file.read_exact(&mut header).ok()?;
        
        // Magic bytes para consoles
        match &header {
            // NES - "NES\x1a"
            h if h.starts_with(b"NES\x1a") => Some("nes".to_string()),
            // SNES - primeiro byte 0x00 ou 0x80, verificar header interno
            h if h[0] == 0x00 || h[0] == 0x80 => {
                if Self::is_snes(&mut file) { Some("snes".to_string()) } else { None }
            },
            // Game Boy / GBC - "Nintendo" at 0x134
            h if h.len() >= 0x144 && &h[0x134..0x13C] == b"Nintendo" => Some("gb".to_string()),
            // GBA - "Nintendo" at 0x00
            h if h.starts_with(b"Nintendo") => Some("gba".to_string()),
            // N64 - "N64" at 0x20 ou 0x3E
            h if h[0x20..].starts_with(b"N64") || h[0x3E..].starts_with(b"N64") => Some("n64".to_string()),
            // PS1 - "PS-X" ou "PS1" no início
            h if h.starts_with(b"PS-X") || h.starts_with(b"PS1") || h[0..4] == [0x00, 0x00, 0x00, 0x01] => Some("psx".to_string()),
            // PS2 - "PS2" 
            h if h.starts_with(b"PS2") => Some("ps2".to_string()),
            // Dreamcast - "SEGA" at 0x8000
            _ => {
                file.seek(SeekFrom::Start(0x8000)).ok()?;
                let mut dc_header = [0u8; 4];
                file.read_exact(&mut dc_header).ok()?;
                if dc_header == *b"SEGA" { return Some("dreamcast".to_string()); }
                None
            }
        }
    }

    fn is_snes(file: &mut File) -> bool {
        let _ = file.seek(SeekFrom::Start(0x7FC0));
        let mut header = [0u8; 0x20];
        file.read_exact(&mut header).is_ok() && &header[0..4] == b"SNES"
    }

    pub fn identificar_por_extensao(ext: &str) -> Option<&'static str> {
        match ext.to_lowercase().as_str() {
            "nes" => Some("nes"),
            "sfc" | "smc" => Some("snes"),
            "gb" => Some("gb"),
            "gbc" => Some("gbc"),
            "gba" => Some("gba"),
            "n64" | "z64" | "v64" => Some("n64"),
            "iso" | "bin" | "cue" => Some("psx"), // pode ser psx, ps2, dreamcast, etc
            "chd" => Some("psx"), // pode ser vários consoles
            "gdi" => Some("dreamcast"),
            "a26" => Some("atari2600"),
            "a78" => Some("atari7800"),
            "5200" => Some("atari5200"),
            "lnx" => Some("lynx"),
            "ngp" | "ngc" => Some("ngp"),
            "pce" | "sgx" => Some("pce"),
            "ws" | "wsc" => Some("wswan"),
            "vec" => Some("vectrex"),
            "zip" => None, // precisa extrair
            "7z" => None,
            _ => None,
        }
    }
}