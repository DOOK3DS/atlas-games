use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use arena_core::paths::ArenaPaths;

/// O perfil de vídeo para a nota do computador (1 a 5). Só o que o RetroArch entende; som e controle ficam com ele,
/// que escolhe certo em cada sistema.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphicsProfile {
    pub nome: &'static str,
    /// O filtro do "Automático" (id da lista FILTROS).
    pub shader: Option<&'static str>,
    pub bilinear: bool,
    pub vsync: bool,
    pub thread_video: bool,
}

impl GraphicsProfile {
    pub fn para_hardware(score: u8) -> Self {
        let (nome, shader) = match score {
            0 | 1 => ("Mínimo", None),
            2 => ("Baixo", None),
            3 => ("Médio", Some("catmull-rom")),
            4 => ("Alto", Some("fsr")),
            _ => ("Ultra", Some("fsr")),
        };
        // O vídeo em outra thread ajuda a máquina fraca; na forte, só atrasa a imagem.
        Self { nome, shader, bilinear: score > 1, vsync: true, thread_video: score <= 2 }
    }

    pub fn para_retroarch_config(&self) -> String {
        format!(
            "video_threaded = \"{}\"\nvideo_vsync = \"{}\"\nvideo_smooth = \"{}\"\n",
            self.thread_video, self.vsync, self.bilinear
        )
    }
}

/// Os filtros que a tela oferece. Os de arquivo só aparecem se o RetroArch desta pasta tiver o arquivo.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Filtro {
    pub id: &'static str,
    pub nome: &'static str,
    /// Caminho dentro de retroarch/shaders/shaders_slang (vazio: não usa arquivo).
    #[serde(skip)]
    pub arquivo: &'static str,
}

pub const FILTROS: [Filtro; 7] = [
    Filtro { id: "none", nome: "Nenhum", arquivo: "" },
    Filtro { id: "pixel-perfect", nome: "Pixel Perfect (escala inteira)", arquivo: "" },
    Filtro { id: "fsr", nome: "FSR", arquivo: "edge-smoothing/fsr/fsr.slangp" },
    Filtro { id: "catmull-rom", nome: "Catmull-Rom", arquivo: "interpolation/catmull-rom.slangp" },
    Filtro { id: "crt-leve", nome: "CRT leve", arquivo: "crt/zfast-crt.slangp" },
    Filtro { id: "crt-geom", nome: "CRT Geom", arquivo: "crt/crt-geom.slangp" },
    Filtro { id: "crt-royale", nome: "CRT Royale (pesado)", arquivo: "crt/crt-royale.slangp" },
];

impl Filtro {
    pub fn caminho(&self, paths: &ArenaPaths) -> Option<PathBuf> {
        if self.arquivo.is_empty() { return None; }
        let arquivo = paths.retroarch.join("shaders").join("shaders_slang").join(self.arquivo);
        arquivo.is_file().then_some(arquivo)
    }

    pub fn disponiveis(paths: &ArenaPaths) -> Vec<Filtro> {
        FILTROS.iter().filter(|f| f.arquivo.is_empty() || f.caminho(paths).is_some()).copied().collect()
    }
}
