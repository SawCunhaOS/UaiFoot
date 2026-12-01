---
title: "Story 19.3: Fechamento da v1.1.0"
type: 'feature'
created: '2026-12-01'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-19-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Antes de publicar a `v1.1.0`, é preciso comprovar que ligas estrangeiras jogáveis, virada multi-calendário, leilões, peneiras e migração de saves `1.0.0 → 1.1.0` funcionam em conjunto sem regressão em nenhum portão anterior.

**Approach:** Executar a suíte integrada de fechamento da `v1.1.0`: migração dos saves dourados `1.0.0`, simulação multi-país (4 e 8 países) por 10 e 30 temporadas, testes de determinismo bit a bit em Linux/Windows/WASM e e2e das novas telas em desktop e navegador.

## Boundaries & Constraints

**Always:** Todos os portões `0.1` a `1.0.0` seguem verdes; migração `1.0.0 → 1.1.0` passa com backup verificado; save de 30 temporadas com 4 países ≤ 65 MB; zero warnings de `clippy -D warnings`, `cargo deny check` e `architecture_lints`.

**Never:** Quebrar compatibilidade com saves `1.0.0`; regredir desempenho do modo Brasil-único em relação à `1.0.0`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Regressão `1.0.0` | Suíte completa `0.1..1.0.0` | 100% verde com mesma performance no modo Brasil | Falha no CI |
| Novo ciclo `1.1.0` | Pack multi-país + 4 países + leilões + peneiras por 10 temporadas | Sem erro, sem conflito de datas, hash idêntico em 1×N threads e WASM | Falha no CI |
| Migração `1.0.0 → 1.1.0` | Save dourado `1.0.0` | Abre, migra após backup e simula +5 temporadas sem erro | Falha no CI |

</frozen-after-approval>

## Code Map

- `tests/` -- suíte integrada `v1.1.0` (multi-país, leilão, peneira, migração dourada)
- `.github/workflows/release.yml` -- publicação da release estável `v1.1.0`

## Tasks & Acceptance

**Execution:**
- [ ] `tests/` -- criar teste integrado simulando 10 temporadas com 4 países ativos (América do Sul + Europa), leilões e peneiras + verificação de determinismo 1×N threads -- validar todos os sistemas juntos
- [ ] `app/ui/e2e/` -- validar jornadas de seleção de países, leilão e peneira no desktop e navegador com auditoria `axe` -- assegurar qualidade visual e acessibilidade
- [ ] `tests/golden_save.rs` -- congelar novo save dourado `v1.1.0` mantendo o teste de migração a partir do `1.0.0` -- continuidade da cadeia de migrações

**Acceptance Criteria:**
- Given o candidato `v1.1.0`, when todos os portões de CI rodam em Linux, Windows e WebAssembly, then todos os critérios da `1.0.0` e da `1.1.0` (multi-país, leilões, peneiras e migração `1.0.0 → 1.1.0`) passam 100%.

## Verification

**Commands:**
- `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo deny check` -- expected: 100% verde
- `pnpm --filter @uaifoot/ui test:e2e` -- expected: todas as jornadas `0.1..1.1.0` passam
