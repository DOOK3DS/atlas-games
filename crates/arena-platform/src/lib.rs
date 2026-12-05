pub mod windows;
pub mod linux;

#[cfg(target_os = "windows")]
pub use windows::WindowsPlatform as PlatformImpl;

#[cfg(target_os = "linux")]
pub use linux::LinuxPlatform as PlatformImpl;

pub enum Platform {
    Windows,
    Linux,
    Android,
    Chromebook,
}

impl Platform {
    pub fn atual() -> Self {
        #[cfg(target_os = "windows")] { return Platform::Windows; }
        #[cfg(target_os = "linux")] { return Platform::Linux; }
        #[cfg(target_os = "android")] { return Platform::Android; }
        #[cfg(target_os = "unknown")] { return Platform::Chromebook; }
    }
}