//! Num binario proprio: o panico inutiliza a instancia wasm.
#![cfg(target_arch = "wasm32")]
// o teste provoca o panico de proposito
#![allow(clippy::panic)]

use uaifoot_web::{log_buffer, panic_guard, run_reference_session_hex};
use wasm_bindgen::prelude::*;
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

wasm_bindgen_test_configure!(run_in_dedicated_worker);

#[wasm_bindgen(inline_js = "
    export function capturar(f) { try { f(); return undefined } catch (e) { return e } }
    export function campo(o, nome) { return String(o[nome]) }
")]
extern "C" {
    fn capturar(f: &mut dyn FnMut()) -> JsValue;
    fn campo(o: &JsValue, nome: &str) -> String;
}

#[wasm_bindgen_test]
fn panic_becomes_a_structured_error_and_poisons_the_instance() {
    // sem `init_web`: o `guard` liga o hook sozinho
    let erro = capturar(&mut || {
        let _ = panic_guard::guard::<()>(|| panic!("estouro de teste"));
    });
    assert_eq!(campo(&erro, "tipo"), "panico");
    assert!(campo(&erro, "mensagem").contains("estouro de teste"));
    assert!(campo(&erro, "logs").contains("estouro de teste"));
    assert!(
        log_buffer::lines()
            .iter()
            .any(|l| l.contains("estouro de teste"))
    );

    let depois = run_reference_session_hex(b"").err();
    let tipo = depois.map(|e| campo(&e, "tipo"));
    assert_eq!(tipo.as_deref(), Some("inutilizada"));
}
