//! Logs em memoria (AD-14): o navegador nao tem arquivo de log.

use std::cell::Cell;
use std::collections::VecDeque;
use std::io;

/// Linhas guardadas; as mais antigas saem primeiro.
const CAPACIDADE: usize = 500;

thread_local! {
    static LINHAS: Cell<VecDeque<String>> = const { Cell::new(VecDeque::new()) };
}

pub fn push(linha: String) {
    LINHAS.with(|celula| {
        let mut linhas = celula.take();
        if linhas.len() == CAPACIDADE {
            linhas.pop_front();
        }
        linhas.push_back(linha);
        celula.set(linhas);
    });
}

/// Copia das linhas, da mais antiga para a mais nova.
pub fn lines() -> Vec<String> {
    LINHAS.with(|celula| {
        let linhas = celula.take();
        let copia = linhas.iter().cloned().collect();
        celula.set(linhas);
        copia
    })
}

/// O `fmt` formata cada evento inteiro e escreve uma vez so.
struct Linha;

impl io::Write for Linha {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        push(String::from_utf8_lossy(bytes).trim_end().to_owned());
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Manda os eventos de `tracing` para o buffer. Repetir nao tem efeito.
pub fn init() {
    // sem relogio: `SystemTime` entra em panico no wasm. `Err` aqui so quer
    // dizer que ja ha um subscriber.
    let _ = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(|| Linha)
        .try_init();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_newest_lines() {
        for n in 0..CAPACIDADE + 2 {
            push(n.to_string());
        }
        let linhas = lines();
        assert_eq!(linhas.len(), CAPACIDADE);
        assert_eq!(linhas.first().map(String::as_str), Some("2"));
        assert_eq!(lines(), linhas);
    }

    #[test]
    fn captures_tracing_events() {
        init();
        init();
        tracing::info!(dias = 3, "ola");
        let ultima = lines().pop().unwrap_or_default();
        assert!(ultima.contains("ola dias=3"), "{ultima:?}");
    }
}
