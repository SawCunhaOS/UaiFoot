---
title: "Story 18.4: Desempenho multi-país e migração automática 1.0.0 → 1.1.0"
type: 'feature'
created: '2026-12-01'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-18-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Adicionar campos multi-país e múltiplas ligas simultâneas no `SimState` pode quebrar saves da `1.0.0` ou degradar o desempenho abaixo das metas do projeto.

**Approach:** Implementar a migração pura `v1_0_0_to_v1_1_0` em `crates/save/src/migration.rs` testada sobre o save dourado `1.0.0`, e adicionar benchmarks/testes multi-país (4 e 8 países) validando tempo de simulação, memória e tamanho do save após 30 temporadas.

## Boundaries & Constraints

**Always:** Fazer backup do arquivo original antes de migrar; garantir que a migração preencha `active_nations` com o país principal do save `1.0.0`, `auctions = []` e `tryouts = []`; validar metas: ≤ 150 ms/dia (8 países desktop), ≤ 600 ms/dia (4 países web) e ≤ 65 MB após 30 temporadas (4 países).

**Never:** Corromper o save `1.0.0` original se a migração falhar; quebrar determinismo 1×N threads com múltiplas ligas ativas.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Carregar save dourado `1.0.0` | `.uaifoot` com `format_version` da `1.0.0` | Grava backup, migra para `1.1.0` com `active_nations = [BRA]` e abre no mesmo dia | Se falhar, preserva original intacto |
| Benchmark 8 países (PC) / 4 países (web) | 10 e 30 temporadas simuladas | Dentro das metas de tempo, RAM e tamanho em disco | Falha no job de benchmark se regredir |

</frozen-after-approval>

## Code Map

- `crates/save/src/{format.rs, migration.rs}` -- incremento de `format_version` e função pura `migrate_v1_0_0_to_v1_1_0`
- `tests/golden_save.rs` -- teste de migração a partir do save dourado `1.0.0`
- `crates/cli/src/cmd_bench.rs` -- cenário de benchmark multi-país

## Tasks & Acceptance

**Execution:**
- [ ] `crates/save/src/migration.rs` -- implementar migração `1.0.0 → 1.1.0` com cobertura no save dourado `1.0.0` -- garantir zero perda de carreiras
- [ ] `crates/cli/src/cmd_bench.rs` e `tests/` -- medir 8 países (desktop), 4 países (web) e tamanho de 30 temporadas + determinismo 1×N threads -- provar escalabilidade

**Acceptance Criteria:**
- Given qualquer save dourado `1.0.0`, when aberto na `1.1.0`, then migra automaticamente após backup e continua simulando com determinismo preservado.
- Given 8 países ativos no desktop (8 threads) e 4 na web, when o benchmark roda, then respeita as metas da `v1.1.0`.

## Verification

**Commands:**
- `cargo test --test golden_save` -- expected: migração `1.0.0 → 1.1.0` passa 100%
- `cargo run --release -p uaifoot-cli -- bench --multi-country` -- expected: dentro das metas de tempo e memória
