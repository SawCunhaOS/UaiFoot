//! Fronteira com o JS: todo erro, inclusive panico, chega como [`Falha`].
//!
//! No wasm estavel panico nao desenrola a pilha, entao o hook lanca a [`Falha`]
//! como excecao JS. A instancia fica em estado indefinido: as chamadas
//! seguintes sao recusadas e o host deve recriar o Worker.
//!
//! [`guard`] liga sozinho o hook de panico e o log em memoria.

use std::cell::Cell;
use std::sync::Once;

use thiserror::Error;
use uaifoot_engine::EngineError;
use wasm_bindgen::JsValue;

use crate::log_buffer;

#[derive(Debug, Error)]
pub enum WebError {
    #[error(transparent)]
    Engine(#[from] EngineError),
    #[error("{0}")]
    Estado(String),
    #[error("erro de serializacao JSON: {0}")]
    Serializacao(String),
    #[error("panico: {0}")]
    Panico(String),
    #[error("instancia inutilizada por um panico anterior")]
    Inutilizada,
}

mod fronteira {
    // o codigo gerado por `wasm_bindgen` para a `Falha` usa `Rc`
    #![allow(clippy::disallowed_types)]

    use wasm_bindgen::prelude::*;

    /// O que o JS recebe no lugar de um [`WebError`](super::WebError).
    #[wasm_bindgen(getter_with_clone)]
    #[derive(Debug)]
    pub struct Falha {
        /// `engine`, `panico` ou `inutilizada`.
        pub tipo: String,
        pub mensagem: String,
        /// O conteudo do buffer de log no momento da falha.
        pub logs: Vec<String>,
    }
}

pub use fronteira::Falha;

thread_local! {
    static HOUVE_PANICO: Cell<bool> = const { Cell::new(false) };
}

/// Indica se a instancia WASM ja sofreu panico e precisa ser recriada pelo Worker.
pub fn is_panicked() -> bool {
    HOUVE_PANICO.get()
}

pub(crate) fn mark_panicked() {
    HOUVE_PANICO.set(true);
}

#[cfg(test)]
pub(crate) fn reset_panic_state() {
    HOUVE_PANICO.set(false);
}

/// Registra a falha no log em memoria e constroi [`Falha`] estruturada.
pub fn build_falha(erro: &WebError) -> Falha {
    let tipo = match erro {
        WebError::Engine(_) | WebError::Estado(_) => "engine",
        WebError::Serializacao(_) => "serializacao",
        WebError::Panico(_) => "panico",
        WebError::Inutilizada => "inutilizada",
    };
    let mensagem = erro.to_string();
    // direto no buffer: vale mesmo sem subscriber ou no meio de um panico
    log_buffer::push(format!("ERROR {mensagem}"));
    Falha {
        tipo: tipo.to_owned(),
        mensagem,
        logs: log_buffer::lines(),
    }
}

/// Registra a falha no log e a converte para o JS.
fn falha(erro: &WebError) -> JsValue {
    JsValue::from(build_falha(erro))
}

/// Liga o log em memoria e instala o hook de panico, depois do que ja houver.
/// Repetir nao tem efeito.
pub fn install() {
    static UMA_VEZ: Once = Once::new();
    UMA_VEZ.call_once(|| {
        log_buffer::init();
        let anterior = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            anterior(info);
            mark_panicked();
            wasm_bindgen::throw_val(falha(&WebError::Panico(info.to_string())));
        }));
    });
}

/// Executa o corpo respeitando o estado de panico da instancia, retornando [`Falha`] pura.
pub(crate) fn guard_result<T>(corpo: impl FnOnce() -> Result<T, WebError>) -> Result<T, Falha> {
    if is_panicked() {
        return Err(build_falha(&WebError::Inutilizada));
    }
    corpo().map_err(|erro| build_falha(&erro))
}

/// Envolve o corpo de uma funcao exportada, apos garantir o [`install`].
pub fn guard<T>(corpo: impl FnOnce() -> Result<T, WebError>) -> Result<T, JsValue> {
    install();
    guard_result(corpo).map_err(JsValue::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_falha_classifies_errors_and_records_logs() {
        log_buffer::push("INFO contexto-inicial".to_owned());

        let engine_err = build_falha(&WebError::Estado("clube invalido".to_owned()));
        assert_eq!(engine_err.tipo, "engine");
        assert_eq!(engine_err.mensagem, "clube invalido");
        assert!(
            engine_err
                .logs
                .iter()
                .any(|l| l.contains("ERROR clube invalido"))
        );

        let ser_err = build_falha(&WebError::Serializacao("json truncado".to_owned()));
        assert_eq!(ser_err.tipo, "serializacao");
        assert!(ser_err.logs.iter().any(|l| l.contains("json truncado")));

        let panic_err = build_falha(&WebError::Panico("indice fora dos limites".to_owned()));
        assert_eq!(panic_err.tipo, "panico");
        assert!(panic_err.mensagem.contains("indice fora dos limites"));
        assert!(panic_err.logs.iter().any(|l| l.contains("ERROR panico:")));
    }

    #[test]
    fn guard_result_blocks_calls_after_panic_until_reset() {
        reset_panic_state();
        assert!(!is_panicked());
        assert_eq!(guard_result(|| Ok(42)).ok(), Some(42));

        mark_panicked();
        assert!(is_panicked());
        let err = guard_result(|| Ok::<_, WebError>(42));
        assert!(err.is_err());
        if let Err(falha) = err {
            assert_eq!(falha.tipo, "inutilizada");
            assert!(
                falha
                    .logs
                    .iter()
                    .any(|l| l.contains("instancia inutilizada"))
            );
        }

        reset_panic_state();
        assert!(!is_panicked());
    }
}
