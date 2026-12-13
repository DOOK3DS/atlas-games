//! Gravação atômica: ou o arquivo antigo continua inteiro, ou o novo aparece inteiro. Protege a configuração se a
//! energia cair ou o pen drive sair no meio.

use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

pub fn gravar_atomico(destino: &Path, conteudo: &[u8]) -> std::io::Result<()> {
    static CONTADOR: AtomicU64 = AtomicU64::new(0);
    let vez = CONTADOR.fetch_add(1, Ordering::Relaxed);
    let mut nome = destino.as_os_str().to_owned();
    nome.push(format!(".{}.{}.tmp", std::process::id(), vez));
    let temporario = std::path::PathBuf::from(nome);
    let feito = std::fs::File::create(&temporario)
        .and_then(|mut arquivo| {
            arquivo.write_all(conteudo)?;
            arquivo.sync_all()
        })
        .and_then(|()| std::fs::rename(&temporario, destino));
    if feito.is_err() {
        let _ = std::fs::remove_file(&temporario);
    }
    feito
}
