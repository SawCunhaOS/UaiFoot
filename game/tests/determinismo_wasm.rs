//! Determinismo no navegador (story 1.9, AD-15): a sessao de referencia do
//! motor roda no wasm (Web Worker, sem `parallel`) e imprime o hash que o job
//! `determinism` do CI compara com os de Linux e Windows (1 e 8 threads).
//!
//! So existe no wasm:
//! `UAIFOOT_SAMPLE_PACK=$PWD/target/sample.uaipack \
//!  CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER=wasm-bindgen-test-runner \
//!  cargo test --manifest-path game/Cargo.toml --target wasm32-unknown-unknown --test determinismo_wasm`
#![cfg(target_arch = "wasm32")]

use uaifoot_engine::{ReferenceSessionSpec, run_reference_session};
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen_test::{console_log, wasm_bindgen_test, wasm_bindgen_test_configure};

// o mesmo ambiente do jogo web: um Web Worker
wasm_bindgen_test_configure!(run_in_dedicated_worker);

/// Gerado por `uaifoot pack build data/mini`, o mesmo pack do teste nativo.
const PACK: &[u8] = include_bytes!(env!("UAIFOOT_SAMPLE_PACK"));

#[wasm_bindgen(inline_js = "export function agente() { return navigator.userAgent }")]
extern "C" {
    fn agente() -> String;
}

fn hash_hex(pack: &[u8]) -> Result<String, String> {
    let hash = run_reference_session(pack, &ReferenceSessionSpec::epic7_live())
        .map_err(|e| e.to_string())?;
    Ok(hash.iter().map(|b| format!("{b:02x}")).collect())
}

#[wasm_bindgen_test]
fn reference_session_hash() -> Result<(), String> {
    let hash = hash_hex(PACK)?;
    assert_eq!(hash.len(), 64);
    assert_eq!(hash_hex(PACK)?, hash);
    // lido pelo job `determinism` do CI
    console_log!("reference-hash wasm {hash}");
    console_log!("user-agent {}", agente());
    Ok(())
}

#[wasm_bindgen_test]
fn corrupt_pack_is_an_error() {
    assert!(hash_hex(b"lixo").is_err());
}
