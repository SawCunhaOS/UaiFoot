---
title: "Story 3.6: Ranking CBF"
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

**Problem:** Copa do Brasil e Série D dependem do Ranking CBF atualizado a cada temporada para definir classificados, isenções e potes. Sem recalcular o ranking na virada a partir da fórmula configurada e do ano-base do pack, o critério de entrada congelaria no estado inicial.

**Approach:** Modelar os pesos e pontuações por competição/colocação em `crates/rules/src/career_rules.rs`, implementar o cálculo determinístico em `crates/core/src/competitions/cbf_ranking.rs` dentro da etapa `Virada` e conectar as vagas `EntrySource::CbfRanking` à nova tabela no `World`.

## Boundaries & Constraints

**Always:** Executar o recálculo exatamente na posição `acesso/rebaixamento → Ranking CBF` da `Virada`; usar exclusivamente aritmética inteira e ordenação determinística de desempate; ler a fórmula e os dados do ano-base a partir do pack/`World` embutido; atualizar entradas `CbfRanking` para a temporada seguinte.

**Never:** Hardcodar pontuações fixas da CBF fora dos dados do pack/`RuleSet`; usar floats ou `HashMap` no cálculo; alterar dados oficiais da CBF dentro do código ou versionar dados reais no Git.


**Decision (Fórmula do Ranking CBF):** Adotar no `RuleSet` janela ponderada de 5 temporadas (`pesos [5, 4, 3, 2, 1]`) somando pontos por colocação nas Séries A–D e fase alcançada na Copa do Brasil sobre a base 2027.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Virada após temporada simulada | Ano-base do pack + resultados finais das Séries A–D e Copa do Brasil | Recalcula pontos inteiros por clube, grava ranking no `World` e ordena por `(pontos desc, ClubId asc)` | N/A |
| Seleção de entradas `CbfRanking` | Copa do Brasil (28 piores na 1ª fase) e Série D via `EntrySource::CbfRanking` | Preenche exatamente as vagas da nova temporada usando o ranking recém-atualizado | N/A |
| Regra de pontuação ausente no pack | `RuleSet` sem tabela de pontos ou pesos de janela inválidos | Falha na validação do pack sem iniciar o jogo ou mutar estado | `PackError::InvalidRankingRules` / `pack.invalid_ranking_rules` |

</frozen-after-approval>


## Code Map

- `crates/rules/src/career_rules.rs` -- tipos `CbfRankingRules`, pesos por janela e tabela de pontos por divisão/fase
- `crates/core/src/competitions/cbf_ranking.rs` -- atualização da janela histórica de pontos por clube e ordenação determinística
- `crates/core/src/competitions/season_rollover.rs` -- chamada do passo Ranking CBF logo após acesso/rebaixamento na `Virada`
- `crates/core/src/competitions/groups.rs` -- consumo do ranking gravado no `World` por `EntrySource::CbfRanking`
- `crates/engine/src/views/competitions.rs` -- DTO de visualização do Ranking CBF nacional atualizado

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/career_rules.rs` -- definir `CbfRankingRules` (`window_weights`, `division_points`, `cup_stage_points`) em `serde` -- manter fórmula inteiramente em dados
- [ ] `crates/core/src/competitions/cbf_ranking.rs` -- implementar histórico deslizante de pontos por clube e emissão de `Command` para gravar o ranking no `World` -- garantir escrita única e zero float
- [ ] `crates/core/src/competitions/season_rollover.rs` -- encadear recálculo na `Virada` antes da instanciação das novas `CompetitionDef` -- alimentar `CbfRanking` da Copa do Brasil e Série D
- [ ] `crates/core/src/competitions/cbf_ranking.rs` -- adicionar testes unitários cobrindo ano-base, avanço de 5 temporadas e ordenação de vagas -- validar matriz I/O

**Acceptance Criteria:**
- Given a pontuação do ano-base no pack e a fórmula do ranking definida em dados, when a `Virada` é executada ao fim da temporada, then o Ranking CBF é recalculado deterministicamente e gravado no `World`.
- Given competições da temporada seguinte com `EntrySource::CbfRanking` (como os 28 piores clubes da Copa do Brasil na 1ª fase e vagas da Série D), when suas entradas são resolvidas, then os participantes refletem o ranking recém-atualizado.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Cada clube mantém no `World` um vetor fixo de pontos anuais brutos das últimas `N` temporadas iniciando pelo ano-base do pack. Na `Virada`, o cálculo inteiro multiplica cada temporada pelo peso configurado e resolve empates por última colocação de divisão seguida de `ClubId` crescente.

```rust
pub struct CbfRankingRules {
    pub window_weights: Vec<u16>,
    pub league_points_by_tier: BTreeMap<u8, Vec<u32>>,
    pub cup_points_by_stage: BTreeMap<u8, u32>,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core competitions::cbf_ranking` -- expected: recálculo por pesos e preenchimento de vagas `CbfRanking` passam
- `cargo test -p uaifoot-core competitions::season_rollover` -- expected: ordem fixa da `Virada` atualiza ranking antes das novas entradas
