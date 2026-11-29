---
title: "Story 12.6: Fechamento do marco 0.4"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-12-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem validação longa e calibragem após as Stories 12.1–12.5, receitas de bilheteria, sócio-torcedor, aluguel, manutenção, obras e patrocínios podem inflacionar ou quebrar caixas de clubes em várias temporadas e mascarar regressões de público, lesões ou determinismo.

**Approach:** Estender o simulador de 20 temporadas e o calibrador via CLI com métricas financeiras e de público por divisão, calibrar `club_rules.rs` sobre `data/sample/` e verificar critérios novos e legados na suíte de integração.

## Boundaries & Constraints

**Always:** Manter determinismo bit a bit em 1×N threads e entre Linux, Windows e WASM (AD-3); aplicar mutações apenas via `Command`/`apply.rs` sem float, `HashMap` ou I/O no `uaifoot-core` (AD-1/AD-2); cumprir metas de desktop (dia cheio ≤ 100 ms e temporada ≤ 30 s); manter verdes todos os invariantes de `0.1`, `0.2` e `0.3` e atualizar `golden_save` se `SimState` elevar `format_version`.

**Never:** Alterar fórmulas quebrando regras das Stories 12.1–12.4, antecipar competições continentais jogáveis (`0.5`) ou histórico multidecadal (`1.0.0`), relaxar asserções para esconder desvios ou usar rede.


**Decision (Calibragem financeira 0.4):** Exigir que bilheteria + sócio-torcedor + patrocínio cubram entre `60%` e `110%` da folha salarial anual conforme divisão e campanha, sem inflação descontrolada em 20 temporadas.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Simulação 20 temporadas | Seed fixa em `data/sample/`, divisões A–D | Relatório mostra bilheteria e patrocínio por divisão nas faixas e critérios `0.1`–`0.3` verdes | N/A |
| Variação preço e fase | Ingresso alto vs. moderado; disputa de título vs. Z-4 ou protesto | Público e ocupação caem com preço alto ou torcida < 30 e sobem em fases decisivas | N/A |
| Determinismo 1×N e replay | Mesma seed e comandos em 1 thread, N threads e replay `.uaifoot` | `blake3` de estado final e métricas idêntico bit a bit | N/A |
| Faixa ou tempo violado | Parâmetro fora da faixa ou temporada > 30 s | `calibrate` e testes listam divisão, métrica e valor fora do limite e falham | Erro tipado / exit != 0 |

</frozen-after-approval>


## Code Map

- `crates/rules/src/club_rules.rs` -- coeficientes e faixas calibradas de bilheteria, sócio, obras, manutenção e patrocínio
- `crates/cli/src/cmd_sim.rs` e `cmd_calibrate.rs` -- agregação e relatório de 20 temporadas por divisão
- `crates/cli/src/cmd_bench.rs` -- medição de dia cheio ≤ 100 ms e temporada ≤ 30 s
- `tests/{twenty_seasons.rs, determinism.rs, golden_save.rs}` -- regressão de 20 temporadas, determinismo e `format_version`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/cli/src/cmd_sim.rs` e `crates/cli/src/cmd_calibrate.rs` -- agregar bilheteria, sócio-torcedor, manutenção/obras, aluguel, patrocínio fixo/bônus, ocupação média e elasticidade de público por preço e fase por divisão -- gerar evidência auditável do marco 0.4 (NFR-11)
- [ ] `crates/rules/src/club_rules.rs` e `data/sample/` -- calibrar parâmetros após rodar 20 temporadas via CLI -- equilibrar receitas por divisão sem quebrar critérios de `0.1`–`0.3`
- [ ] `tests/twenty_seasons.rs`, `tests/determinism.rs` e `tests/golden_save.rs` -- testar matriz I/O, variação de público por preço/fase, 1×N threads, replay e compatibilidade de save -- garantir zero regressão determinística

**Acceptance Criteria:**
- Given o relatório de simulação de 20 temporadas, when roda sobre `data/sample/`, then mostra a contribuição de bilheteria e patrocínio no caixa por divisão dentro das faixas documentadas e variação de público com preço e fase.
- Given a suíte completa de regressão e benchmark, when executada após a calibragem final, then todos os critérios anteriores (`0.1`–`0.3`) seguem verdes com dia cheio ≤ 100 ms e temporada ≤ 30 s.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Os agregadores da CLI lêem apenas eventos e snapshots imutáveis de `World` ao fim de cada temporada, preservando o núcleo puro e sem float. As métricas usam `Money(i64)` e pontos-base inteiros por divisão:

```rust
pub struct DivisionClubMetrics {
    pub division_tier: u8,
    pub ticket_bp_of_payroll: u32,
    pub sponsor_bp_of_payroll: u32,
    pub maintenance_and_works: Money,
    pub avg_occupancy_bp: u32,
    pub attendance_delta_price_phase_bp: i32,
}
```

## Verification

**Commands:**
- `cargo run -p uaifoot-cli -- calibrate --pack data/sample --seasons 20` -- expected: métricas dentro das faixas e exit code 0
- `cargo test --test twenty_seasons --test determinism --test golden_save` -- expected: todos os testes verdes
- `cargo run -p uaifoot-cli -- bench --pack data/sample` -- expected: dia cheio ≤ 100 ms e temporada ≤ 30 s
