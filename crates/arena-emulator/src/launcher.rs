use std::process::{Command, Stdio};
use std::path::PathBuf;
use std::fs;
use std::sync::Arc;
use tokio::sync::Mutex;
use arena_core::{errors::Result, paths::ArenaPaths};
use crate::graphics::GraphicsEngine;
use crate::bios::BiosManager;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaunchConfig {
    pub core: String,
    pub jogo_path: PathBuf,
    pub console: String,
    pub hardware_score: u8,
    pub jogadores: u8,
    pub controle_config: Option<serde_json::Value>,
}

#[derive(Debug, Clone)]
pub struct ProcessHandle {
    pub id: u32,
    pub child: Arc<Mutex<Option<std::process::Child>>>,
}

pub struct Launcher;

impl Launcher {
    pub fn lancar(config: LaunchConfig, paths: &ArenaPaths) -> Result<ProcessHandle> {
        // Verificar BIOS
        if !BiosManager::tem_bios_obrigatorias(&config.console, paths) {
            eprintln!("Aviso: BIOS obrigatórias não encontradas para {}", config.console);
        }
        
        // Gerar config do RetroArch
        let retroarch_config = GraphicsEngine::gerar_config(
            &config.core,
            config.jogo_path.to_str().unwrap_or(""),
            config.hardware_score,
            paths
        )?;
        
        // Salvar config temporário
        let config_path = paths.dados.join("retroarch_temp.cfg");
        fs::write(&config_path, retroarch_config)?;
        
        // Encontrar core
        let core_path = Self::encontrar_core(&config.core, paths)?;
        
        // Encontrar retroarch
        let retroarch_exe = Self::encontrar_retroarch(paths)?;
        
        // Montar comando
        let mut cmd = Command::new(&retroarch_exe);
        cmd.arg("-L").arg(&core_path);
        cmd.arg("-c").arg(&config_path);
        cmd.arg(config.jogo_path);
        
        // Environment
        cmd.env("SDL_GAMECONTROLLERCONFIG", Self::gerar_sdl_gamecontrollerdb());
        
        // Spawn
        let child = cmd
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        
        let pid = child.id();
        
        Ok(ProcessHandle {
            id: pid,
            child: Arc::new(Mutex::new(Some(child))),
        })
    }

    fn encontrar_core(core_name: &str, paths: &ArenaPaths) -> Result<PathBuf> {
        let cores_dir = paths.retroarch.join("cores");
        let possible_names = [
            format!("{}.dll", core_name),
            format!("{}_libretro.dll", core_name),
            format!("libretro_{}.dll", core_name),
        ];
        
        for name in &possible_names {
            let path = cores_dir.join(name);
            if path.exists() { return Ok(path); }
        }
        
        // Search recursively
        for entry in walkdir::WalkDir::new(&cores_dir).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                let name = entry.file_name().to_string_lossy().to_lowercase();
                if name.contains(core_name) && name.ends_with(".dll") {
                    return Ok(entry.path().to_path_buf());
                }
            }
        }
        
        Err(arena_core::errors::ArenaError::Io(
            std::io::Error::new(std::io::ErrorKind::NotFound, format!("Core não encontrado: {}", core_name))
        ))
    }

    fn encontrar_retroarch(paths: &ArenaPaths) -> Result<PathBuf> {
        let retroarch_dir = &paths.retroarch;
        let possible = [
            retroarch_dir.join("retroarch.exe"),
            retroarch_dir.join("RetroArch.exe"),
        ];
        
        for p in &possible {
            if p.exists() { return Ok(p.clone()); }
        }
        
        // Search recursively
        for entry in walkdir::WalkDir::new(retroarch_dir).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                let name = entry.file_name().to_string_lossy().to_lowercase();
                if name == "retroarch.exe" {
                    return Ok(entry.path().to_path_buf());
                }
            }
        }
        
        Err(arena_core::errors::ArenaError::Io(
            std::io::Error::new(std::io::ErrorKind::NotFound, "RetroArch não encontrado")
        ))
    }

    fn gerar_sdl_gamecontrollerdb() -> String {
        // Minimal gamecontrollerdb - in production would load from file
        "030000004c0500006802000000010000,Xbox 360 Controller,a:b0,b:b1,back:b6,dpdown:h0.4,dpleft:h0.8,dpright:h0.2,dpup:h0.1,guide:b8,leftshoulder:b4,leftstick:b9,lefttrigger:a2,leftx:a0,lefty:a1,rightshoulder:b5,rightstick:b10,righttrigger:a5,rightx:a3,righty:a4,start:b7,x:b2,y:b3,platform:Windows,\n".to_string()
    }
}

impl ProcessHandle {
    pub async fn aguardar(&self) -> Result<i32> {
        let mut child_opt = self.child.lock().await;
        if let Some(mut child) = child_opt.take() {
            let status = child.wait()?;
            Ok(status.code().unwrap_or(-1))
        } else {
            Err(arena_core::errors::ArenaError::Io(
                std::io::Error::new(std::io::ErrorKind::Other, "Processo já finalizado")
            ))
        }
    }

    pub async fn matar(&self) -> Result<()> {
        let mut child_opt = self.child.lock().await;
        if let Some(child) = child_opt.take() {
            #[cfg(target_os = "windows")]
            {
                use std::process::Command;
                let _ = child;
                Command::new("taskkill").args(["/F", "/PID", &self.id.to_string()]).output().ok();
            }
            #[cfg(not(target_os = "windows"))]
            {
                use std::os::unix::process::ExitStatusExt;
                child.kill().ok();
            }
        }
        Ok(())
    }
}

pub struct CoreManager;

impl CoreManager {
    pub fn cores_disponiveis(paths: &ArenaPaths) -> Vec<String> {
        let mut cores = Vec::new();
        let cores_dir = paths.retroarch.join("cores");
        if cores_dir.exists() {
            for entry in walkdir::WalkDir::new(&cores_dir).into_iter().filter_map(|e| e.ok()) {
                if entry.file_type().is_file() {
                    let name = entry.file_name().to_string_lossy();
                    if name.ends_with(".dll") || name.ends_with(".so") || name.ends_with(".dylib") {
                        let core_name = name.trim_end_matches(".dll").trim_end_matches(".so").trim_end_matches(".dylib");
                        cores.push(core_name.to_string());
                    }
                }
            }
        }
        cores.sort();
        cores.dedup();
        cores
    }

    pub fn mapear_console_para_core(console: &str) -> Option<&'static str> {
        match console {
            "nes" => Some("nestopia"),
            "snes" => Some("snes9x"),
            "gb" | "gbc" => Some("gambatte"),
            "gba" => Some("mgba"),
            "n64" => Some("mupen64plus_next"),
            "psx" => Some("beetle_psx"),
            "ps2" => Some("pcsx2"),
            "saturn" => Some("beetle_saturn"),
            "dreamcast" => Some("flycast"),
            "3do" => Some("opera"),
            "atari2600" => Some("stella"),
            "atari7800" => Some("prosystem"),
            "lynx" => Some("handy"),
            "ngp" | "ngc" => Some("race"),
            "pce" | "sgx" => Some("beetle_pce_fast"),
            "wswan" | "wsc" => Some("beetle_wswan"),
            "vectrex" => Some("vecx"),
            _ => None,
        }
    }
}