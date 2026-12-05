use std::path::PathBuf;

pub struct ArenaPaths {
    pub raiz: PathBuf,
    pub dados: PathBuf,
    pub jogos: PathBuf,
    pub retroarch: PathBuf,
    pub emuladores: PathBuf,
    pub launcher: PathBuf,
}

impl ArenaPaths {
    pub fn detect() -> Self {
        let raiz = std::env::current_exe()
            .map(|p| p.parent().unwrap_or(&p).to_path_buf())
            .unwrap_or_else(|_| PathBuf::from("."));

        Self {
            dados: raiz.join("dados"),
            jogos: raiz.join("jogos"),
            retroarch: raiz.join("retroarch"),
            emuladores: raiz.join("emuladores"),
            launcher: raiz.join("launcher"),
            raiz,
        }
    }

    pub fn garantir_pastas(&self) -> std::io::Result<()> {
        for p in [&self.dados, &self.jogos, &self.retroarch, &self.emuladores] {
            std::fs::create_dir_all(p)?;
        }
        std::fs::create_dir_all(self.dados.join("logs"))?;
        std::fs::create_dir_all(self.dados.join("saves"))?;
        std::fs::create_dir_all(self.retroarch.join("cores"))?;
        std::fs::create_dir_all(self.retroarch.join("system"))?;
        std::fs::create_dir_all(self.retroarch.join("states"))?;
        std::fs::create_dir_all(&self.launcher)?;
        Ok(())
    }

    pub fn db_path(&self) -> PathBuf {
        self.dados.join("arena.db")
    }
}