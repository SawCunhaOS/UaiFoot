//! Registro e relatório de erro (AD-14, NFR-8). Os eventos do `tracing` (os
//! `info!`/`warn!`/`error!` do jogo e do Bevy) passam por uma camada que guarda
//! as últimas linhas em memória e, no desktop, grava `uaifoot.log` na pasta
//! de dados (reescrito a cada abertura). Um pânico vira um relatório gravado
//! antes de o jogo cair.
//!
//! [`gravar`] é a API do botão "Enviar relatório" (a UI vem depois): versão,
//! sistema e as últimas linhas do registro num `relatorio-*.txt` ao lado dos
//! saves (no navegador, no IndexedDB).

use std::collections::VecDeque;
use std::io;
use std::sync::Mutex;

use bevy::log::BoxedLayer;
use bevy::log::tracing_subscriber::{Layer, fmt};
use bevy::prelude::*;

/// Linhas do registro guardadas para o relatório.
const MAX_LINHAS: usize = 300;

static LINHAS: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());

#[cfg(not(target_arch = "wasm32"))]
static ARQUIVO: std::sync::OnceLock<Option<Mutex<std::fs::File>>> = std::sync::OnceLock::new();

/// O destino do `fmt` do `tracing`: cada evento chega numa escrita só.
struct Destino;

impl io::Write for Destino {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let linha = String::from_utf8_lossy(buf).trim_end().to_owned();
        // um pânico com o lock na mão não pode calar o registro
        let mut l = LINHAS.lock().unwrap_or_else(|e| e.into_inner());
        if l.len() == MAX_LINHAS {
            l.pop_front();
        }
        l.push_back(linha);
        drop(l);
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(Some(f)) = ARQUIVO.get() {
            // gravar o registro nunca derruba o jogo: o erro de disco fica
            // só na memória
            let _ = f.lock().unwrap_or_else(|e| e.into_inner()).write_all(buf);
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A camada do `LogPlugin::custom_layer`: o mesmo filtro do console (o do
/// Bevy), sem cores. No wasm sem hora: o relógio do `std` entra em pânico.
pub fn camada(_: &mut App) -> Option<BoxedLayer> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let dir = crate::career::data_dir();
        let f = std::fs::create_dir_all(&dir)
            .and_then(|()| std::fs::File::create(dir.join("uaifoot.log")))
            .ok()
            .map(Mutex::new);
        let _ = ARQUIVO.set(f);
    }
    let l = fmt::layer().with_ansi(false).with_writer(|| Destino);
    #[cfg(target_arch = "wasm32")]
    let l = l.without_time();
    Some(l.boxed())
}

/// O texto do relatório: versão, alvo e as últimas linhas do registro.
pub fn texto() -> String {
    let mut s = format!(
        "UaiFoot {} ({}/{})\nformato do save: {}\n\n",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        uaifoot_engine::FORMAT_VERSION,
    );
    for l in LINHAS.lock().unwrap_or_else(|e| e.into_inner()).iter() {
        s += l;
        s.push('\n');
    }
    s
}

/// Grava o relatório ao lado dos saves e devolve o nome do arquivo.
pub fn gravar() -> Result<String, String> {
    let agora = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let nome = format!("relatorio-{agora}.txt");
    crate::career::gravar_arquivo(&nome, texto().as_bytes())?;
    Ok(nome)
}

/// Pânico: registra a mensagem e grava o relatório antes do gancho anterior
/// (o do Bevy, que no navegador manda para o console). No wasm a gravação no
/// IndexedDB é assíncrona e pode não terminar.
pub fn plugin(_: &mut App) {
    let anterior = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        error!("pânico: {info}");
        let _ = gravar();
        anterior(info);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn relatorio_traz_a_versao_e_o_registro() {
        let _ = Destino.write(b"linha de teste do registro\n");
        let t = texto();
        assert!(t.starts_with("UaiFoot "), "{t}");
        assert!(t.contains("linha de teste do registro"), "{t}");
    }
}
