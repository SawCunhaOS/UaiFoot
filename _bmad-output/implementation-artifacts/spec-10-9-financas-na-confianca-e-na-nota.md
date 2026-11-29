---
title: "Story 10.9: Finanças na confiança e na nota"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-10-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** A avaliação da diretoria e a nota anual do técnico consideram apenas desempenho esportivo, permitindo estourar o teto salarial ou acumular prejuízos sem impacto na demissão nem na pontuação de fim de temporada.

**Approach:** Integrar saúde financeira e cumprimento de orçamento/teto com peso alto em `career/confidence.rs`, e incorporar finanças junto à evolução de jovens em `career/season_eval.rs` preservando os testes de jornada `UJ-3`.

## Boundaries & Constraints

**Always:** Pesos, limiares de confiança (50/30/15) e fatores da nota anual (0–10) definidos inteiramente em `crates/rules/src/career_rules.rs` em pontos-base, sem floats. Execução na etapa `Career` e relatórios na `Virada`, respeitando proteção inicial de 6 rodadas quando aplicável. Preservar integridade da jornada `UJ-3` (demissão e reemprego).

**Never:** Hardcodear pesos de confiança no core ou duplicar lógica de avaliação na UI. Quebrar contratos de `UJ-3` por penalidade financeira instantânea no dia 0. Usar `HashMap` ou aritmética de ponto flutuante no cálculo da nota.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Estouro de orçamento | Folha > `wage_cap` ou saldo em deterioração | Confiança da diretoria cai com peso alto conforme `career_rules.rs`, respeitando alertas <50/<30/<15 | N/A |
| Finanças saudáveis | Superávit e teto respeitado na temporada | Bônus ou neutralidade financeira na confiança e componente positivo na nota anual (0–10) | N/A |
| Evolução de jovens | Jovens sub-23 com ganho de atributos na temporada | Incrementa parcela de evolução de jovens na nota anual e aparece no relatório de fim de temporada | N/A |
| Proteção inicial | Primeiras 6 rodadas com folha herdada alta | Não dispara demissão imediata por herança inicial, aplicando avaliação completa após período de proteção | N/A |
| Jornada UJ-3 | Fluxo de queda de confiança <15 e novo contrato | Demissão por crise financeira ou esportiva dispara tela de demissão e novas propostas normalmente | `UJ-3` validado sem regressão |

</frozen-after-approval>

## Code Map

- `crates/rules/src/career_rules.rs` -- pesos em pontos-base da dimensão financeira na confiança da diretoria e composição da nota anual (esportivo + finanças + evolução de jovens)
- `crates/core/src/career/confidence.rs` -- acoplamento de variação de caixa, estouro de teto salarial e crise financeira na confiança `0..=100`
- `crates/core/src/career/season_eval.rs` -- cálculo da nota anual `0–10` incluindo bloco financeiro e evolução de jovens sub-23 no relatório de fim de temporada
- `crates/engine/src/views/career.rs` -- detalhamento dos fatores financeiro e de base nos DTOs da Carreira e Fim de Temporada
- `tests/uj_core.rs` -- manutenção e ampliação dos cenários `UJ-3` cobrindo demissão e avaliação anual

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/career_rules.rs` -- definir pesos altos para finanças/orçamento na confiança e composição da nota anual com finanças e jovens -- centralizar balanceamento nas regras
- [ ] `crates/core/src/career/confidence.rs` -- integrar métricas de orçamento e crise financeira no cálculo periódico da confiança respeitando proteção inicial -- punir má gestão financeira
- [ ] `crates/core/src/career/season_eval.rs` -- incorporar desempenho financeiro e evolução de jovens na nota anual `0–10` -- refletir gestão completa do clube
- [ ] `crates/engine/src/views/career.rs` -- expor justificativas financeiras e de evolução de base nos DTOs `specta` -- manter transparência na UI
- [ ] `tests/uj_core.rs` e `crates/core/tests/` -- validar queda de confiança por orçamento desrespeitado, composição da nota anual e estabilidade completa da suíte `UJ-3` -- garantir zero regressões

**Acceptance Criteria:**
- Given a avaliação contínua de confiança da diretoria, when as finanças do clube pioram ou o orçamento/teto salarial definido é desrespeitado, then a diretoria perde confiança com peso alto conforme definido em `career_rules.rs`, e a nota da temporada (`0–10`) passa a computar finanças e evolução de jovens.
- Given os testes integrados de jornada do usuário, when a suíte `UJ-3` é executada após as alterações de confiança e avaliação anual, then todos os cenários seguem verdes sem regressão.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O cálculo da nota anual e da confiança combina parcelas em pontos-base (`0..=10_000`) antes de arredondar para a escala exibida (`0..=100` na confiança e `0,0..=10,0` em décimos inteiros na nota anual), mantendo determinismo entre arquiteturas.

```rust
pub struct SeasonEvalBreakdown {
    pub sporting_score_tenths: u8,
    pub finance_score_tenths: u8,
    pub youth_growth_tenths: u8,
    pub overall_note_tenths: u8,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core career::confidence career::season_eval` -- expected: penalidades financeiras e nota composta com jovens passam
- `cargo test --test uj_core` -- expected: todos os cenários `UJ-3` (e demais UJs existentes) passam sem falhas
- `cargo test -p uaifoot-engine views::career` -- expected: DTOs atualizados e `bindings.ts` consistente
