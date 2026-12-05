use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use arena_core::{errors::Result, paths::ArenaPaths};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphicsProfile {
    pub nome: String,
    pub shader: Option<String>,
    pub scale_factor: f32,
    pub bilinear: bool,
    pub fps_limit: Option<u32>,
    pub vsync: bool,
    pub thread_video: bool,
    pub video_driver: String,
    pub audio_driver: String,
    pub input_driver: String,
}

impl GraphicsProfile {
    pub fn perfis_padrao() -> HashMap<u8, Self> {
        let mut perfis = HashMap::new();
        
        perfis.insert(1, Self {
            nome: "Mínimo".to_string(),
            shader: None,
            scale_factor: 1.0,
            bilinear: false,
            fps_limit: Some(30),
            vsync: false,
            thread_video: false,
            video_driver: "gl".to_string(),
            audio_driver: "alsa".to_string(),
            input_driver: "udev".to_string(),
        });
        
        perfis.insert(2, Self {
            nome: "Baixo".to_string(),
            shader: Some("shaders/blargg/ntsc-shader.glslp".to_string()),
            scale_factor: 1.0,
            bilinear: true,
            fps_limit: Some(60),
            vsync: true,
            thread_video: true,
            video_driver: "gl".to_string(),
            audio_driver: "alsa".to_string(),
            input_driver: "udev".to_string(),
        });
        
        perfis.insert(3, Self {
            nome: "Médio".to_string(),
            shader: Some("shaders/scalers/FSRCNNX_x2.glslp".to_string()),
            scale_factor: 2.0,
            bilinear: true,
            fps_limit: Some(60),
            vsync: true,
            thread_video: true,
            video_driver: "glcore".to_string(),
            audio_driver: "alsa".to_string(),
            input_driver: "udev".to_string(),
        });
        
        perfis.insert(4, Self {
            nome: "Alto".to_string(),
            shader: Some("shaders/scalers/FSRCNNX_x3.glslp".to_string()),
            scale_factor: 3.0,
            bilinear: true,
            fps_limit: None,
            vsync: true,
            thread_video: true,
            video_driver: "vulkan".to_string(),
            audio_driver: "alsa".to_string(),
            input_driver: "udev".to_string(),
        });
        
        perfis.insert(5, Self {
            nome: "Ultra".to_string(),
            shader: Some("shaders/scalers/anime4k.glslp".to_string()),
            scale_factor: 4.0,
            bilinear: true,
            fps_limit: None,
            vsync: true,
            thread_video: true,
            video_driver: "vulkan".to_string(),
            audio_driver: "alsa".to_string(),
            input_driver: "udev".to_string(),
        });
        
        perfis
    }

    pub fn para_hardware(score: u8) -> Self {
        Self::perfis_padrao().get(&score).cloned().unwrap_or_else(|| Self::perfis_padrao()[&3].clone())
    }

    pub fn para_retroarch_config(&self, _core: &str, _jogo_path: &str) -> String {
        let mut config = String::new();
        config.push_str(&format!("video_driver = \"{}\"\n", self.video_driver));
        config.push_str(&format!("audio_driver = \"{}\"\n", self.audio_driver));
        config.push_str(&format!("input_driver = \"{}\"\n", self.input_driver));
        config.push_str(&format!("video_threaded = {}\n", if self.thread_video { "true" } else { "false" }));
        config.push_str(&format!("video_vsync = {}\n", if self.vsync { "true" } else { "false" }));
        config.push_str(&format!("video_bilinear = {}\n", if self.bilinear { "true" } else { "false" }));
        config.push_str(&format!("video_scale_integer = false\n"));
        
        if let Some(shader) = &self.shader {
            config.push_str(&format!("video_shader = \"{}\"\n", shader));
            config.push_str("video_shader_enable = true\n");
        } else {
            config.push_str("video_shader_enable = false\n");
        }
        
        if let Some(fps) = self.fps_limit {
            config.push_str(&format!("fps_limit = {}\n", fps));
        }
        
        config
    }
}

pub struct GraphicsEngine;

impl GraphicsEngine {
    pub fn gerar_config(core: &str, jogo_path: &str, score: u8, paths: &ArenaPaths) -> Result<String> {
        let perfil = GraphicsProfile::para_hardware(score);
        let mut config = perfil.para_retroarch_config(core, jogo_path);
        
        // Core-specific overrides
        config.push_str(&Self::config_por_core(core));
        
        // Paths
        config.push_str(&format!("system_directory = \"{}\"\n", paths.retroarch.join("system").display()));
        config.push_str(&format!("savefile_directory = \"{}\"\n", paths.dados.join("saves").display()));
        config.push_str(&format!("savestate_directory = \"{}\"\n", paths.dados.join("saves").display()));
        config.push_str(&format!("screenshot_directory = \"{}\"\n", paths.dados.join("screenshots").display()));
        
        Ok(config)
    }

    fn config_por_core(core: &str) -> String {
        match core {
            "pcsx_rearmed" => "pcsx_rearmed_cd_image_cache = \"true\"\npcsx_rearmed_memcard_0 = \"\"\n".to_string(),
            "beetle_psx" => "beetle_psx_cd_image_cache = \"true\"\n".to_string(),
            "mupen64plus_next" => "mupen64plus_next_gfx_plugin = \"paraLLEl\"\n".to_string(),
            "flycast" => "flycast_flycast_region = \"1\"\n".to_string(),
            _ => String::new(),
        }
    }
}