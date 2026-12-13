use std::fs::File;
use std::io::Read;
use std::path::Path;

pub struct Identificador;

/// Até onde o começo do arquivo é lido: o cabeçalho de disco (ISO 9660) fica em 0x8000, e o SYSTEM.CNF do PS1 e do
/// PS2, que diz qual dos dois é, costuma estar no primeiro megabyte.
const COMECO: u64 = 1024 * 1024;

impl Identificador {
    /// Descobre o console pelo conteúdo do arquivo. None quando não dá para ter certeza.
    pub fn identificar_arquivo(path: &Path) -> Option<&'static str> {
        let mut dados = Vec::new();
        File::open(path).ok()?.take(COMECO).read_to_end(&mut dados).ok()?;
        Self::identificar(&dados)
    }

    pub fn identificar(dados: &[u8]) -> Option<&'static str> {
        // "get" em vez de índice: arquivo pequeno não derruba o programa.
        let tem = |onde: usize, marca: &[u8]| dados.get(onde..onde + marca.len()) == Some(marca);

        // NES: "NES\x1a"
        if tem(0, b"NES\x1a") { return Some("nes"); }
        // Nintendo 64, nas três ordens de bytes (.z64, .v64 e .n64)
        if [[0x80, 0x37, 0x12, 0x40], [0x37, 0x80, 0x40, 0x12], [0x40, 0x12, 0x37, 0x80]].iter().any(|m| tem(0, m)) {
            return Some("n64");
        }
        // Game Boy e Color: o logotipo da Nintendo em 0x104
        if tem(0x104, &[0xCE, 0xED, 0x66, 0x66, 0xCC, 0x0D]) { return Some("gameboy"); }
        // Game Boy Advance: o logotipo em 0x04 e o byte fixo 0x96 em 0xB2
        if tem(0x04, &[0x24, 0xFF, 0xAE, 0x51]) && tem(0xB2, &[0x96]) { return Some("gba"); }
        // Discos da Sega: a marca no começo, ou depois dos 16 bytes do setor cru (.bin)
        for inicio in [0, 0x10] {
            if tem(inicio, b"SEGA SEGAKATANA") { return Some("dreamcast"); }
            if tem(inicio, b"SEGA SEGASATURN") { return Some("saturn"); }
        }
        // Mega Drive: "SEGA" em 0x100 (o 32X tem a mesma marca e outro nome)
        if tem(0x100, b"SEGA") || tem(0x100, b" SEGA") { return (!tem(0x100, b"SEGA 32X")).then_some("genesis"); }
        // Super Nintendo: a soma e o complemento dela, com ou sem os 512 bytes do copiador
        if Self::is_snes(dados) { return Some("snes"); }
        // PlayStation 1 e 2: disco com "PLAYSTATION" no cabeçalho; só o do PS2 tem BOOT2 no SYSTEM.CNF
        for inicio in [0x8000, 0x9318] {
            if tem(inicio + 1, b"CD001") && tem(inicio + 8, b"PLAYSTATION") {
                let acha = |marca: &[u8]| dados.windows(marca.len()).any(|janela| janela == marca);
                return if acha(b"BOOT2") { Some("ps2") } else if acha(b"BOOT") { Some("psx") } else { None };
            }
        }
        None
    }

    fn is_snes(dados: &[u8]) -> bool {
        let copiador = if dados.len() % 1024 == 512 { 512 } else { 0 };
        [0x7FDC, 0xFFDC].iter().any(|cabecalho| {
            let Some(m) = dados.get(cabecalho + copiador..cabecalho + copiador + 4) else { return false };
            let (complemento, soma) = (u16::from_le_bytes([m[0], m[1]]), u16::from_le_bytes([m[2], m[3]]));
            soma != 0 && complemento != 0 && soma ^ complemento == 0xFFFF
        })
    }
}
