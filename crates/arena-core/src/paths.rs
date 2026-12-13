use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ArenaPaths {
    pub raiz: PathBuf,
    /// Onde o Atlas grava o que é dele: dados/atlas. Nunca direto em dados/, porque o ARENA do professor usa
    /// dados/arena.db e dados/config.json, e os dois programas podem morar na mesma pasta.
    pub dados: PathBuf,
    pub saves: PathBuf,
    pub jogos: PathBuf,
    pub retroarch: PathBuf,
    pub emuladores: PathBuf,
}

impl ArenaPaths {
    pub fn detect() -> Self {
        let raiz = std::env::current_exe()
            .map(|p| p.parent().unwrap_or(&p).to_path_buf())
            .unwrap_or_else(|_| PathBuf::from("."));
        Self::em(&raiz)
    }

    /// Os caminhos a partir de uma pasta (os testes usam uma temporária).
    pub fn em(raiz: &Path) -> Self {
        let dados = raiz.join("dados").join("atlas");
        Self {
            saves: dados.join("saves"),
            dados,
            jogos: raiz.join("jogos"),
            retroarch: raiz.join("retroarch"),
            emuladores: raiz.join("emuladores"),
            raiz: raiz.to_path_buf(),
        }
    }

    /// Esta é a pasta do ARENA do professor?
    pub fn na_pasta_do_arena(&self) -> bool {
        self.raiz.join("servidor").join("consoles.json").is_file()
    }

    pub fn garantir_pastas(&self) -> std::io::Result<()> {
        for p in [&self.dados, &self.jogos, &self.retroarch, &self.emuladores] {
            std::fs::create_dir_all(p)?;
        }
        std::fs::create_dir_all(self.logs())?;
        std::fs::create_dir_all(&self.saves)?;
        std::fs::create_dir_all(self.retroarch.join("cores"))?;
        std::fs::create_dir_all(self.retroarch.join("system"))?;
        self.trazer_da_versao_0_1();
        Ok(())
    }

    /// A 0.1 gravava em dados/arena.db e dados/saves. Copia para o lugar novo, uma vez, sem apagar o antigo. Na pasta
    /// do ARENA não copia nada: lá esses arquivos são dele.
    fn trazer_da_versao_0_1(&self) {
        let marca = self.dados.join("trazido-da-0.1");
        if marca.exists() || self.na_pasta_do_arena() {
            return;
        }
        let antiga = self.raiz.join("dados");
        let mut tudo_certo = true;
        if let Ok(itens) = std::fs::read_dir(antiga.join("saves")) {
            for item in itens.flatten().filter(|i| i.path().is_file()) {
                let destino = self.saves.join(item.file_name());
                if !destino.exists() {
                    tudo_certo &= std::fs::copy(item.path(), destino).is_ok();
                }
            }
        }
        for nome in ["arena.db", "arena.db-wal"] {
            let (de, para) = (antiga.join(nome), self.dados.join(nome.replace("arena", "atlas")));
            if de.is_file() && !para.exists() {
                tudo_certo &= std::fs::copy(de, para).is_ok();
            }
        }
        if tudo_certo {
            let _ = std::fs::write(marca, "");
        }
    }

    pub fn logs(&self) -> PathBuf {
        self.dados.join("logs")
    }

    pub fn db_path(&self) -> PathBuf {
        self.dados.join("atlas.db")
    }

    pub fn config_path(&self) -> PathBuf {
        self.dados.join("config.json")
    }
}
