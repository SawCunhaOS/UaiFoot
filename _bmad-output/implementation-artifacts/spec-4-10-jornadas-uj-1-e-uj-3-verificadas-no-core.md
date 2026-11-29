---
title: "Story 4.10: Jornadas UJ-1 e UJ-3 verificadas no core"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-4-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Mesmo com testes unitários isolados por submódulo, regressões na integração entre criação de ficha, caixa de entrada, propostas, avanço de dias, confiança e demissão podem impedir o fechamento das jornadas UJ-1 e UJ-3 antes da existência de interface gráfica.

**Approach:** Criar suíte de testes de integração em `tests/uj_core.rs` carregando o pack fictício `data/sample/` via `uaifoot-engine` e conduzindo as jornadas completas UJ-1 e UJ-3 exclusivamente via `UserCommand` e `advance()`, validando determinismo por hash `blake3`.

## Boundaries & Constraints

**Always:** Dirigir toda a execução apenas pela API pública de `uaifoot-engine` (`new_game`, `send`, `advance`, `view`) e `UserCommand`; usar o pack `data/sample/` versionado no Git; validar igualdade estrita de hash do `SimState` em reexecuções com mesma seed; testar bloqueio de `InboxItem` urgente antes de simular dias.

**Never:** Injetar atalhos internos no `World` para forjar estado de carreira, depender de UI/Tauri/WASM nestes testes de core, usar dados fora de `data/sample/` ou aceitar variação não determinística entre execuções.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Jornada UJ-1 | `new_game` em `data/sample/`, ficha sem passado (30 pts), recusa 1ª leva, aceita 2ª leva | Recebe 3–5 propostas de Série D/estaduais, recebe nova leva após recusas, assina contrato no dia seguinte e avança até o 1º jogo | N/A |
| Jornada UJ-3 | Técnico empregado submetido a sequência de derrotas simuladas | Confiança cai para alerta (<50) → ultimato (<30) → demissão (<15 ou falha no ultimato) → nova leva de propostas na Caixa de entrada | N/A |
| Determinismo por hash | Duas execuções idênticas de UJ-1 e UJ-3 com mesma seed e sequência de `UserCommand` | Hashes `blake3` do estado final são bit-a-bit idênticos | Falha no `assert_eq!` se divergir |
| Avanço bloqueado | `advance()` chamado com `InboxItem` urgente de proposta/ultimato pendente | Retorna bloqueio sem avançar o calendário | `AdvanceStop::PendingInbox` |

</frozen-after-approval>

## Code Map

- `tests/uj_core.rs` -- testes de integração end-to-end no core/engine para as jornadas UJ-1 e UJ-3 sobre `data/sample/`
- `data/sample/` -- pack fictício de dados (`manifest.ron`, regras, competições, clubes e calendário) usado na carga inicial
- `crates/engine/src/session.rs` -- fachada síncrona (`new_game`, `send`, `advance`, `view`) exercitada pelos roteiros
- `crates/core/src/command.rs` -- `UserCommand` usados nos roteiros (ficha, resposta de caixa de entrada, escalação/avanço)
- `crates/save/src/format.rs` -- serialização `postcard` + hash `blake3` usada para provar determinismo entre execuções

## Tasks & Acceptance

**Execution:**
- [ ] `tests/uj_core.rs` -- implementar helper de inicialização da sessão sobre `data/sample/` com seed fixa e cálculo de hash `blake3` -- padronizar execução dos roteiros
- [ ] `tests/uj_core.rs` -- implementar teste `uj1_carreira_sem_passado_ate_primeiro_jogo` com validação de 3–5 propostas Série D/estaduais, recusa integral, nova leva, aceite e chegada à primeira partida -- provar UJ-1 sem UI
- [ ] `tests/uj_core.rs` -- implementar teste `uj3_alerta_ultimato_demissao_e_novas_propostas` forçando sequência ruim após proteção inicial e checando transições <50, <30, demissão e novas propostas -- provar UJ-3 sem UI
- [ ] `tests/uj_core.rs` -- adicionar verificação dupla de replay/reexecução comparando hashes `blake3` e conferindo eventos `Feed`/`Interrompe` gerados -- garantir determinismo
- [ ] `.github/workflows/ci.yml` -- confirmar inclusão de `uj_core` na execução padrão de `cargo test --workspace` -- manter regressão contínua no CI

**Acceptance Criteria:**
- Given um roteiro de `UserCommand`s sobre o pack fictício `data/sample/`, when o teste UJ-1 executa, then cria ficha sem passado, recebe 3–5 propostas exclusivas de Série D/estaduais, recusa todas, recebe nova leva após avançar, aceita uma proposta e chega ao primeiro jogo escalável.
- Given um roteiro que força sequência ruim após o período protegido, when o teste UJ-3 executa, then verifica as transições alerta → ultimato → demissão → recebimento de nova leva de propostas, produzindo hash determinístico idêntico em execuções repetidas com a mesma seed.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Os testes em `tests/uj_core.rs` tratam `uaifoot-engine` como caixa-preta, consumindo apenas `Session::new_game`, `Session::send`, `Session::advance` e `Session::view`. Para forçar a sequência ruim em UJ-3 sem violar invariantes, o roteiro escala formação/jogadores inadequados via `UserCommand` legítimo até acumular derrotas consecutivas pós-6ª rodada.

```rust
#[test]
fn uj1_and_uj3_deterministic_core_journeys() {
    let hash_a = run_uj1_script(42);
    let hash_b = run_uj1_script(42);
    assert_eq!(hash_a, hash_b);
}
```

## Verification

**Commands:**
- `cargo test --test uj_core` -- expected: UJ-1 e UJ-3 passam integralmente sobre `data/sample/` com hashes determinísticos iguais
- `cargo test --workspace` -- expected: toda a suíte unitária e de integração do Épico 4 passa sem falhas
