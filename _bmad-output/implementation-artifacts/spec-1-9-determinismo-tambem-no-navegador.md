---
title: "Story 1.9: Determinismo também no navegador"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-1-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Mesmo com determinismo validado entre 1 e N threads no host nativo, diferenças de arquitetura (`wasm32` 32-bit vs `x86_64`), unificação acidental da feature `parallel` ou variações nos motores WebAssembly dos navegadores podem divergir silenciosamente o `content_hash` entre desktop e web.

**Approach:** Implementar a ponte single-thread `uaifoot-web` (`wasm-bindgen = "=0.2.130"`) sobre `uaifoot-engine` sem `parallel`, definir uma sessão de referência extensível sobre `data/sample` e validar no CI igualdade exata do hash final entre Linux (1 e N threads), Windows (N threads) e Chrome/Firefox headless.

## Boundaries & Constraints

**Always:** Compilar apenas `-p uaifoot-web --target wasm32-unknown-unknown` no toolchain estável `1.100.1` sem `--workspace`, sem nightly, sem atomics e sem feature `parallel`. Fixar `wasm-bindgen = "=0.2.130"` e `wasm-bindgen-cli =0.2.130` idênticos. Garantir `content_hash` (`blake3(postcard(SimState))`) idêntico em Linux 1 thread (pool `rayon` forçado), Linux N threads, Windows N threads e WASM (Chrome e Firefox headless). Manter `unsafe_code = "forbid"`, zero `unwrap`/`expect`/`panic!`, zero float, zero `HashMap` e logs em memória (`log_buffer`).

**Never:** Executar `--workspace` para `wasm32-unknown-unknown` (evitando unificar `parallel` ou compilar `uaifoot-cli` e `app/src-tauri`). Usar `wasm-pack`, `wasm-bindgen-rayon`, `SharedArrayBuffer`, COOP/COEP, `std::fs` ou `std::thread` em `uaifoot-web`. Antecipar protocolo `GameClient`/`WorkerClient`, `IndexedDB` ou UI React (Épico 6), ou lógica de partidas e competições (Épicos 2 e 3).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Sessão de referência cruzada | `.uaipack` de `data/sample`, seed fixa, `N` dias, `DefinirOpcao`, `save`→`load`→continuar e `replay` do log | Mesmo `content_hash` hexadecimal em Linux 1 thread, Linux N threads, Windows N threads e WASM (Chrome/Firefox headless) | N/A |
| Build isolado WASM estável | `cargo build -p uaifoot-web --target wasm32-unknown-unknown` no Rust `1.100.1` | Compila sem nightly, sem atomics e sem `rayon` no grafo; `par_map_sorted` usa fallback sequencial | CI falha se `cargo tree` detectar `rayon` ou `wasm-bindgen-cli` divergir de `=0.2.130` |
| Extensão da sessão em épicos futuros | Lista ordenada `Vec<ReferenceStep>` recebendo novas etapas (partidas, `match_step`, competições) | Mecanismo executa passos adicionais sem alterar assinatura do runner nem o job de comparação de hashes no CI | Retorna `EngineError` se o hash pós-`replay` divergir da execução contínua |
| Entrada inválida ou falha na fronteira WASM | Bytes de `.uaipack` corrompidos ou pânico inesperado durante chamada exportada | Pack inválido é rejeitado na abertura; pânico é interceptado por `panic_guard` e gravado em `log_buffer` | Retorna `Err(JsValue)` estruturado a partir de `thiserror` sem abortar silenciosamente |

</frozen-after-approval>

## Code Map

- `Cargo.toml` -- fixa `wasm-bindgen = "=0.2.130"` e `wasm-bindgen-test`, mantendo `parallel` desligado por padrão.
- `crates/engine/src/{session.rs, lib.rs}` -- define `ReferenceStep`, `ReferenceSessionSpec` e `run_reference_session` reutilizando stories 1.4–1.8.
- `crates/web/Cargo.toml` -- `cdylib`/`rlib` sobre `uaifoot-engine` (`default-features = false`).
- `crates/web/src/{log_buffer.rs, panic_guard.rs, lib.rs}` -- buffer `tracing` em memória, guarda de pânico e `run_reference_session_hex` + `wasm-bindgen-test`.
- `tests/determinism.rs` -- executa a sessão em pools `rayon` de 1 e 8 threads e valida igualdade de hash.
- `.github/workflows/ci.yml` -- job `wasm` headless (Chrome/Firefox) e comparação dos quatro hashes.

## Tasks & Acceptance

**Execution:**
- [ ] `Cargo.toml` -- fixar `wasm-bindgen = "=0.2.130"` e manter `parallel` exclusivo dos hosts nativos -- impedir `rayon` no alvo `wasm32`.
- [ ] `crates/engine/src/session.rs` -- criar `ReferenceStep`, `ReferenceSessionSpec::epic1_default()` e `run_reference_session`, reexportando em `lib.rs` -- ponto único da sessão entre nativo e web.
- [ ] `crates/web/Cargo.toml` -- configurar `cdylib`/`rlib` sem `parallel` e com `wasm-bindgen-test` -- habilitar build e testes headless no Rust `1.100.1`.
- [ ] `crates/web/src/log_buffer.rs` -- implementar camada `tracing` em `VecDeque` `thread_local!` -- diagnóstico em memória sem I/O (AD-14).
- [ ] `crates/web/src/panic_guard.rs` -- converter pânicos ou `EngineError` em `JsValue` estruturado com `log_buffer` -- proteger fronteira WASM.
- [ ] `crates/web/src/lib.rs` -- expor `init_web` e `run_reference_session_hex` e testar com `#[wasm_bindgen_test]` sobre `sample.uaipack` -- validar nos motores JS/WASM.
- [ ] `tests/determinism.rs` -- validar `run_reference_session` em pool `rayon` forçado de 1 thread e de 8 threads -- provar invariância `1×N`.
- [ ] `.github/workflows/ci.yml` -- adicionar job `wasm` (Chrome/Firefox headless, `wasm-bindgen-cli =0.2.130`) e comparar os quatro hashes -- travar NFR-2 no CI.

**Acceptance Criteria:**
- Given o crate `uaifoot-web` configurado com `wasm-bindgen = "=0.2.130"`, when o job `wasm` do CI compila `-p uaifoot-web` para `wasm32-unknown-unknown` (nunca `--workspace`) usando o toolchain estável `1.100.1` e sem a feature `parallel`, then o build conclui com sucesso sem exigir nightly, atomics WASM ou `rayon` na árvore de dependências.
- Given a sessão de referência determinística (seed fixa, pack fictício de `data/sample`, avanço de `N` dias, alteração de opção ajustável, fluxo salvar-carregar-continuar e `replay` do log), when ela executa em Linux com 1 thread (pool `rayon` forçado), Linux com `N` threads, Windows com `N` threads e WASM em Chrome e Firefox headless via `wasm-bindgen-test`, then os quatro hashes `blake3` finais são bit a bit idênticos e o CI falha caso qualquer um divirja.
- Given a estrutura declarativa `ReferenceSessionSpec` composta por etapas `ReferenceStep`, when épicos seguintes acrescentarem partidas completas, partida ao vivo com intervenção (`match_step`) e competições, then novas etapas são anexadas à mesma sessão sem substituir o runner nem o portão de comparação entre plataformas.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Como `cargo test --workspace` no host nativo unifica a feature `parallel` em `uaifoot-core`, o caso "Linux 1 thread" deve construir explicitamente um `rayon::ThreadPool` de 1 thread e executar `pool.install(|| run_reference_session(...))`. Já no alvo `wasm32-unknown-unknown`, compilar estritamente `-p uaifoot-web` garante `parallel` desligado e execução sequencial pura sem `wasm-pack`, usando `wasm-bindgen-test-runner` (`=0.2.130`) em Worker/browser headless.

```rust
pub enum ReferenceStep {
    AdvanceDays(u16),
    SendCommand(UserCommand),
    SaveLoadContinue { extra_days: u16 },
    VerifyReplayMatchesCurrent,
}

pub fn run_reference_session(
    pack_bytes: &[u8],
    spec: &ReferenceSessionSpec,
) -> Result<[u8; 32], EngineError>;
```

## Verification

**Commands:**
- `cargo tree -p uaifoot-web --target wasm32-unknown-unknown -i rayon` -- expected: comando indica que `rayon` não faz parte do grafo de dependências WASM
- `cargo build -p uaifoot-web --target wasm32-unknown-unknown --release` -- expected: compila limpo no Rust `1.100.1` estável sem nightly nem atomics
- `cargo test --test determinism -- --nocapture` -- expected: hashes de 1 thread (pool forçado), 8 threads, `save`/`load` e `replay` coincidem exatamente
- `UAIFOOT_SAMPLE_PACK="$PWD/target/sample.uaipack" CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER=wasm-bindgen-test-runner cargo test -p uaifoot-web --target wasm32-unknown-unknown` -- expected: suíte `wasm-bindgen-test` passa em Chrome e Firefox headless com o mesmo hash canônico
