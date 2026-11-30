//! Host web (wasm): ponte single-thread sobre o motor.

pub mod log_buffer;
pub mod panic_guard;

use uaifoot_engine::{ReferenceSessionSpec, run_reference_session};
use wasm_bindgen::prelude::*;

pub use panic_guard::{Falha, WebError};

/// Liga o log em memoria e o hook de panico. Opcional: as funcoes exportadas
/// ja o fazem.
#[wasm_bindgen]
pub fn init_web() {
    panic_guard::install();
}

/// Executa a sessao de referencia sobre um `.uaipack` e devolve o
/// `content_hash` final em hexadecimal. A excecao lancada e uma [`Falha`].
#[wasm_bindgen]
pub fn run_reference_session_hex(pack_bytes: &[u8]) -> Result<String, JsValue> {
    panic_guard::guard(|| {
        tracing::info!(bytes = pack_bytes.len(), "sessao de referencia");
        let hash = run_reference_session(pack_bytes, &ReferenceSessionSpec::epic2_default())?;
        Ok(hash.iter().map(|b| format!("{b:02x}")).collect())
    })
}

#[cfg(all(test, target_arch = "wasm32"))]
mod tests {
    use wasm_bindgen_test::{console_log, wasm_bindgen_test, wasm_bindgen_test_configure};

    use super::*;

    // o mesmo ambiente de producao: um Web Worker
    wasm_bindgen_test_configure!(run_in_dedicated_worker);

    /// Gerado por `uaifoot pack build data/sample`.
    const PACK: &[u8] = include_bytes!(env!("UAIFOOT_SAMPLE_PACK"));

    #[wasm_bindgen(inline_js = "
        export function campo(o, nome) { return String(o[nome]) }
        export function agente() { return navigator.userAgent }
    ")]
    extern "C" {
        fn campo(o: &JsValue, nome: &str) -> String;
        fn agente() -> String;
    }

    #[wasm_bindgen_test]
    fn reference_session_hash() -> Result<(), JsValue> {
        init_web();
        let hash = run_reference_session_hex(PACK)?;
        assert!(
            log_buffer::lines()
                .iter()
                .any(|l| l.contains("sessao de referencia"))
        );
        assert_eq!(hash.len(), 64);
        assert_eq!(run_reference_session_hex(PACK)?, hash);
        // lido pelo job de comparacao do CI
        console_log!("reference-hash wasm {hash}");
        console_log!("user-agent {}", agente());
        Ok(())
    }

    #[wasm_bindgen_test]
    fn corrupt_pack_is_a_structured_error() -> Result<(), JsValue> {
        let erro = run_reference_session_hex(b"lixo")
            .err()
            .ok_or("aceitou um pack corrompido")?;
        assert_eq!(campo(&erro, "tipo"), "engine");
        assert!(!campo(&erro, "mensagem").is_empty());
        assert!(campo(&erro, "logs").contains("ERROR"));
        Ok(())
    }
}
