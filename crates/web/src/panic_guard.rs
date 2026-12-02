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

/// Registra a falha no log e a converte para o JS.
fn falha(erro: &WebError) -> JsValue {
    let tipo = match erro {
        WebError::Engine(_) | WebError::Estado(_) => "engine",
        WebError::Serializacao(_) => "serializacao",
        WebError::Panico(_) => "panico",
        WebError::Inutilizada => "inutilizada",
    };
    let mensagem = erro.to_string();
    // direto no buffer: vale mesmo sem subscriber ou no meio de um panico
    log_buffer::push(format!("ERROR {mensagem}"));
    JsValue::from(Falha {
        tipo: tipo.to_owned(),
        mensagem,
        logs: log_buffer::lines(),
    })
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
            HOUVE_PANICO.set(true);
            wasm_bindgen::throw_val(falha(&WebError::Panico(info.to_string())));
        }));
    });
}

/// Envolve o corpo de uma funcao exportada, apos garantir o [`install`].
pub fn guard<T>(corpo: impl FnOnce() -> Result<T, WebError>) -> Result<T, JsValue> {
    install();
    if HOUVE_PANICO.get() {
        return Err(falha(&WebError::Inutilizada));
    }
    corpo().map_err(|erro| falha(&erro))
}
