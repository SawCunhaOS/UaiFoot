//! Host web (wasm): ponte single-thread sobre o motor.

pub mod log_buffer;
pub mod panic_guard;

use serde::Serialize;
use uaifoot_engine::{ReferenceSessionSpec, run_reference_session};
use wasm_bindgen::prelude::*;

pub use panic_guard::{Falha, WebError};

/// Metadados minimos do app devolvidos na rota Sobre (paridade web/desktop).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfoDto {
    pub app_version: String,
    pub pack_id: Option<String>,
    pub platform: &'static str,
}

/// Liga o log em memoria e o hook de panico. Opcional: as funcoes exportadas
/// ja o fazem.
#[wasm_bindgen]
pub fn init_web() {
    panic_guard::install();
}

/// Devolve os metadados basicos do app serializados em JSON (`camelCase`),
/// no mesmo contrato usado pelo host desktop.
#[wasm_bindgen]
pub fn app_info_json() -> Result<String, JsValue> {
    panic_guard::guard(|| {
        let dto = AppInfoDto {
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            pack_id: None,
            platform: "web",
        };
        serde_json::to_string(&dto).map_err(|e| WebError::Serializacao(e.to_string()))
    })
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

    /// Gerado por `uaifoot pack build data/mini`.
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
