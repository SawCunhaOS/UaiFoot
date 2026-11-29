---
title: "Story 3.9: Dez temporadas e metas de desempenho"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-3-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** É preciso comprovar continuamente que o calendário nacional roda por uma década sem pânico, mantém determinismo após viradas de temporada e respeita os orçamentos rígidos de desempenho no desktop e WASM (NFR-1).

**Approach:** Implementar o runner headless `uaifoot sim --seasons 10`, estender `tests/determinism.rs` para cruzar uma `Virada` completa e automatizar `uaifoot bench` + `criterion` nos jobs semanal e pré-release com falha em qualquer regressão.

## Boundaries & Constraints

**Always:**
- Cumprir metas desktop (8 threads): dia cheio (~200 partidas) ≤ 100 ms, temporada sem UI ≤ 30 s, novo jogo ≤ 3 s, carregar ≤ 2 s, RAM ≤ 1 GB.
- Cumprir metas WASM single-thread: dia cheio ≤ 500 ms, temporada ≤ 2 min, Worker ≤ 512 MB.
- Garantir hash `blake3` idêntico entre 1×N threads e Linux/Windows/WASM mesmo após `Virada` de temporada.
- Manter zero `unwrap`, `expect`, `panic`, float, `HashMap` e I/O dentro de `crates/core`.

**Never:**
- Abrandar limites de benchmark para passar o CI ou medir apenas cenários triviais sem dia cheio (~200 jogos).
- Usar threads fora de `par_map_sorted` (`parallel`) ou relógio de parede na simulação.
- Encerrar temporada no runner com competições pendentes ou partidas órfãs.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Simulação longa | `uaifoot sim --seasons 10` sobre `data/sample/` | Conclui 10 temporadas sem erro/pânico e todas as competições encerradas por ano | N/A |
| Determinismo com virada | Sessão de referência cruzando `Virada` em 1×8 threads | Hash `blake3` final e intermediários idênticos | N/A |
| Orçamento desktop/WASM | `uaifoot bench` + `criterion` em 8 threads e WASM | Todas as métricas abaixo dos tetos NFR-1 | N/A |
| Regressão ou inconclusão | Latência/RAM acima da meta ou torneio aberto no fim do ano | CLI e job de CI falham com relatório do orçamento violado | `SimError` / `BenchRegression` |

</frozen-after-approval>

## Code Map

- `crates/cli/src/cmd_sim.rs` -- subcomando `uaifoot sim --seasons N` com verificação anual de integridade das competições
- `crates/cli/src/cmd_bench.rs` -- subcomando `uaifoot bench` medindo `new_game`, `load`, dia cheio (~200 jogos), temporada e pico de RAM
- `crates/core/benches/` -- suíte `criterion` para regressão micro e macro do motor
- `tests/ten_seasons.rs` -- teste de integração executando 10 temporadas em `data/sample/` sem erro/pânico
- `tests/determinism.rs` -- sessão de referência estendida para incluir `Virada` completa em 1×N threads
- `.github/workflows/ci.yml` -- execução semanal e pré-release em desktop (8 threads) e `wasm`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/cli/src/cmd_sim.rs` -- implementar `uaifoot sim --seasons N` validando ao fim de cada ano que todas as competições ativas concluíram sem erros ou pânicos -- verificar critério funcional do marco 0.1
- [ ] `crates/cli/src/cmd_bench.rs` e `criterion` -- medir dia cheio (~200 jogos), temporada sem UI, `new_game`, `load` e RSS, falhando com código != 0 acima dos tetos -- automatizar verificação do NFR-1
- [ ] `tests/ten_seasons.rs` e `tests/determinism.rs` -- testar 10 temporadas seguidas e estender a sessão de referência para atravessar uma `Virada` (1×N threads) -- garantir determinismo AD-3 contínuo
- [ ] `.github/workflows/ci.yml` -- configurar jobs semanal e pré-release desktop (8 threads) e WASM com falha automática em regressão acima da meta -- proteger desempenho em releases

**Acceptance Criteria:**
- Given `data/sample/` completo, when `uaifoot sim --seasons 10` roda, then termina sem erro ou pânico, conclui todas as competições em cada ano e a sessão de referência de determinismo passa incluindo uma `Virada` de temporada.
- Given `uaifoot bench` + `criterion`, when o job semanal e o de pré-release rodam no desktop (8 threads) e no build WASM, then dia cheio (~200 jogos) ≤ 100 ms, temporada ≤ 30 s, novo jogo ≤ 3 s, carregar ≤ 2 s e memória ≤ 1 GB no desktop (e temporada ≤ 2 min, dia cheio ≤ 500 ms no WASM), falhando o job em qualquer regressão acima da meta.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O comando `uaifoot bench` executa o mesmo perfil em modo nativo (8 threads) e exporta métricas estruturadas para comparação direta contra os tetos fixos do NFR-1 antes de retornar exit code.

```rust
pub struct BenchBudgets {
    pub full_day_ms: u64,   // 100 desktop | 500 wasm
    pub season_ms: u64,     // 30_000 desktop | 120_000 wasm
    pub new_game_ms: u64,   // 3_000
    pub load_ms: u64,       // 2_000
    pub max_rss_mib: u64,   // 1024 desktop | 512 wasm
}
```

## Verification

**Commands:**
- `cargo run -p uaifoot-cli --release -- sim --pack data/sample --seasons 10` -- expected: 10 temporadas concluídas sem erro/pânico e todas as competições finalizadas
- `cargo run -p uaifoot-cli --release -- bench --pack data/sample --check-budgets` -- expected: todas as metas desktop ≤ orçamento
- `cargo test --test ten_seasons --test determinism` -- expected: 100% dos testes passando
