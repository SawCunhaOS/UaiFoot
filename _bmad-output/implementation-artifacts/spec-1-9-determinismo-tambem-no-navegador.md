---
title: "Story 1.9: Determinismo também no navegador"
type: 'feature'
created: '2026-11-29'
status: 'done'
baseline_revision: '174be946f61c275f0fff5cdd95ec32283340abf8'
route: 'dispatch'
review_loop_iteration: 0
followup_review_recommended: true
deferred:
  - summary: >-
      O `CLAUDE.md` do projeto não documenta os jobs `wasm` e `determinism` nem como rodar os testes wasm localmente.
    evidence: |-
      Ele diz que o CI roda quatro portões; os testes wasm exigem `UAIFOOT_SAMPLE_PACK`, o runner `wasm-bindgen-test-runner` 0.2.130 e um driver de navegador, hoje descritos só em `ci.yml`.
    location: >-
      CLAUDE.md
    severity: low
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
- [x] `Cargo.toml` -- fixar `wasm-bindgen = "=0.2.130"` e manter `parallel` exclusivo dos hosts nativos -- impedir `rayon` no alvo `wasm32`.
- [x] `crates/engine/src/session.rs` -- criar `ReferenceStep`, `ReferenceSessionSpec::epic1_default()` e `run_reference_session`, reexportando em `lib.rs` -- ponto único da sessão entre nativo e web.
- [x] `crates/web/Cargo.toml` -- configurar `cdylib`/`rlib` sem `parallel` e com `wasm-bindgen-test` -- habilitar build e testes headless no Rust `1.100.1`.
- [x] `crates/web/src/log_buffer.rs` -- implementar camada `tracing` em `VecDeque` `thread_local!` -- diagnóstico em memória sem I/O (AD-14).
- [x] `crates/web/src/panic_guard.rs` -- converter pânicos ou `EngineError` em `JsValue` estruturado com `log_buffer` -- proteger fronteira WASM.
- [x] `crates/web/src/lib.rs` -- expor `init_web` e `run_reference_session_hex` e testar com `#[wasm_bindgen_test]` sobre `sample.uaipack` -- validar nos motores JS/WASM.
- [x] `tests/determinism.rs` -- validar `run_reference_session` em pool `rayon` forçado de 1 thread e de 8 threads -- provar invariância `1×N`.
- [x] `.github/workflows/ci.yml` -- adicionar job `wasm` (Chrome/Firefox headless, `wasm-bindgen-cli =0.2.130`) e comparar os quatro hashes -- travar NFR-2 no CI.

**Acceptance Criteria:**
- Given o crate `uaifoot-web` configurado com `wasm-bindgen = "=0.2.130"`, when o job `wasm` do CI compila `-p uaifoot-web` para `wasm32-unknown-unknown` (nunca `--workspace`) usando o toolchain estável `1.100.1` e sem a feature `parallel`, then o build conclui com sucesso sem exigir nightly, atomics WASM ou `rayon` na árvore de dependências.
- Given a sessão de referência determinística (seed fixa, pack fictício de `data/sample`, avanço de `N` dias, alteração de opção ajustável, fluxo salvar-carregar-continuar e `replay` do log), when ela executa em Linux com 1 thread (pool `rayon` forçado), Linux com `N` threads, Windows com `N` threads e WASM em Chrome e Firefox headless via `wasm-bindgen-test`, then os quatro hashes `blake3` finais são bit a bit idênticos e o CI falha caso qualquer um divirja.
- Given a estrutura declarativa `ReferenceSessionSpec` composta por etapas `ReferenceStep`, when épicos seguintes acrescentarem partidas completas, partida ao vivo com intervenção (`match_step`) e competições, then novas etapas são anexadas à mesma sessão sem substituir o runner nem o portão de comparação entre plataformas.

## Implementation Notes

- Panico no wasm estavel nao desenrola a pilha: o hook de `panic_guard` registra no `log_buffer` e lanca a `Falha` como excecao JS; a instancia passa a recusar chamadas (`inutilizada`) e o host deve recriar o Worker. O `guard` liga o hook e o log sozinho; `init_web` e opcional.
- O teste de panico mora em `crates/web/tests/panic.rs`, binario proprio, porque inutiliza a instancia.
- Nao ha hash dourado: o job `determinism` do CI compara os seis hashes (Linux e Windows com 1 e 8 threads, Chrome e Firefox). "N threads" e um pool de 8.
- Verificado localmente: nativo (1 e 8 threads) e Firefox headless com o hash `96d525129d4eaf4a82f83e49d53c8ae75e582d6dbddc7e782ff8dfc37f667c8f`. Chrome, Windows e o workflow no GitHub ainda nao rodaram.

## Spec Change Log

## Review Triage Log

### 2026-11-30 — Review pass
- verdicts: 29 findings — high 0, medium 6, low 20, false 3, maybe-false 0
- findings:
  - `[low]` `[reject]` job `determinism` é pulado se `check` ou `wasm` falham — a falha anterior já reprova o workflow; só pesaria se `determinism` fosse o único check obrigatório, e a correção adiciona guardas.
  - `[low]` `[patch]` 1×8 threads não exercita paralelismo — limite documentado no teste, apontando o teste que cobre a fusão paralela.
  - `[low]` `[patch]` hash wasm vem de build de debug — `--release` no `cargo test` wasm do CI.
  - `[low]` `[patch]` doc de `epic1_default` promete autosave — doc corrigida.
  - `[low]` `[patch]` fila vazia em save/load — `Registrar` fica pendente no `SaveLoadContinue`.
  - `[medium]` `[patch]` `init_web` não é obrigatório — `guard` passa a instalar hook e log.
  - `[low]` `[reject]` `throw_val` deixa o hook de pânico preso — após o primeiro pânico `guard` recusa as chamadas e a doc manda recriar o Worker.
  - `[low]` `[reject]` API web não restrita a `wasm32` — não há consumidor nativo; exigiria `cfg` extra.
  - `[low]` `[patch]` teste de pânico não confere `logs` — asserção adicionada.
  - `[low]` `[defer]` execução local não documentada — a correção edita `CLAUDE.md`; registrado em `deferred`.
  - `[low]` `[reject]` versão do `wasm-bindgen` repetida no CI — o runner falha em voz alta se o CLI divergir do crate.
  - `[low]` `[patch]` `default-features = false` sem efeito — removido.
  - `[low]` `[patch]` `allow` no módulo inteiro — restrito ao submódulo de `Falha`.
  - `[medium]` `[patch]` pânico sem `init_web` escapa de `Falha` — `guard` instala o hook.
  - `[low]` `[reject]` trap fora do hook (OOM, estouro de pilha) — raro; exigiria estado extra.
  - `[low]` `[reject]` `postMessage` perde os getters de `Falha` — o host que repassa a falha é do Épico 6 e lê os campos.
  - `[low]` `[reject]` `init_web` em alvo nativo aborta no pânico — não há consumidor nativo.
  - `[low]` `[reject]` `determinism` pulado quando upstream falha — mesma razão do primeiro item.
  - `[medium]` `[patch]` nenhum teste wasm passa `tracing` pelo buffer — teste chama `init_web` e confere a linha.
  - `[medium]` `[patch]` runner pode ignorar `SendCommand` ou a seed — dois `assert_ne!`.
  - `[low]` `[reject]` execução de save/load e replay no runner não observável — os passos não alteram o hash por desenho; `load` e `replay` têm testes próprios; observar exigiria nova superfície.
  - `[low]` `[patch]` hash 1×N sem concorrência real — limite documentado.
  - `[medium]` `[patch]` interceptação de pânico depende de `init_web` — `guard` instala o hook; pânico dentro de uma função exportada não é injetável.
  - `[medium]` `[patch]` teste de pack corrompido não prova `tracing` no buffer — coberto pela nova asserção wasm.
  - `[low]` `[reject]` divergência de replay não provocada no runner — o runner só propaga o erro; o caso é testado no engine.
  - `[false]` `[reject]` nova variante exige mudar o runner — o intent pede manter a assinatura do runner e o job, o que se mantém.
  - `[low]` `[patch]` autosave fora da sessão — a matriz não o lista; doc corrigida.
  - `[false]` `[reject]` igualdade só verificada no CI, sem hash dourado — o AC pede que o CI compare os hashes.
  - `[false]` `[reject]` spec diz quatro hashes e o CI compara seis — seis é superconjunto; a correção seria editar o spec.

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

## Auto Run Result

Status: done

**Resumo:** `uaifoot-web` virou a ponte wasm single-thread sobre o engine, com log em memória e guarda de pânico. A sessão de referência (`ReferenceSessionSpec`) é única entre nativo e web, e o CI compara os hashes de Linux, Windows, Chrome e Firefox.

**Arquivos alterados:**
- `crates/engine/src/session.rs`, `lib.rs` — sessão de referência e runner.
- `crates/web/` — `Cargo.toml`, `lib.rs`, `log_buffer.rs`, `panic_guard.rs`, `tests/panic.rs`.
- `Cargo.toml`, `Cargo.lock` — `wasm-bindgen-test` fixado.
- `tests/determinism.rs` — testes da sessão de referência.
- `.github/workflows/ci.yml` — jobs `wasm` e `determinism`.

**Revisão:** 29 achados. Corrigidos (por entrada, no maior veredito): 3 medium (`guard` inicializa sozinho; `tracing` conferido no wasm; sensibilidade do runner a comandos e seed) e 7 low (doc do limite de paralelismo; teste wasm em release; doc da sessão; comando pendente no save/load; `logs` no teste de pânico; `default-features` removido; `allow` restrito). Adiado: 1 (`CLAUDE.md`). Rejeitados e motivos no Review Triage Log.

**Revisão de acompanhamento recomendada:** sim. Os patches não passaram por revisão independente, em especial a instalação do hook de pânico dentro de `guard`.

**Verificação (Linux):** `fmt`, `clippy` (workspace, `uaifoot-core` e alvo wasm), `cargo test --workspace` (121 passaram), `cargo deny check`, build wasm release e ausência de `rayon` no grafo wasm passaram. Nativo com 1 e 8 threads e Firefox headless (release) deram o hash `96d525129d4eaf4a82f83e49d53c8ae75e582d6dbddc7e782ff8dfc37f667c8f`. O clippy wasm exige `UAIFOOT_SAMPLE_PACK`.

**Não verificado:** Chrome headless (sem `chromedriver`; o download foi negado pelo classificador de permissões e não foi contornado), Windows e o workflow no GitHub. O primeiro run do CI é a verificação do critério de aceitação entre plataformas.

**Riscos residuais:** o workflow usa `CHROMEWEBDRIVER`/`GECKOWEBDRIVER` do runner e `bash` no Windows, nunca exercitados. Um pânico inutiliza a instância wasm e o host precisa recriar o Worker. A comparação 1×N não exercita concorrência com os sistemas atuais.

