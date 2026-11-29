---
title: "Story 14.3: Prêmios"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-14-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Grandes campanhas de técnicos, atletas e artilheiros passam sem reconhecimento mensal ou anual, deixando o mundo vivo e o histórico do usuário sem marcos de premiação (FR-34).

**Approach:** Gerar técnico do mês em `MonthStart` e prêmios anuais na `Virada` (técnico do ano, técnico revelação, Bola de Ouro, seleção/craque do campeonato e prêmio ao clube pelo artilheiro de cada competição), gravando eventos no feed e troféus no histórico do usuário.

## Boundaries & Constraints

**Always:** Usar média em meias estrelas com mínimo de `10` jogos para seleção/craque do campeonato; usar desempate inteiro determinístico (pontos, saldo, jogos, `Id`); emitir `GameEventKind` no passado apenas com IDs e números; registrar premiação financeira do artilheiro no clube via delta `Money(i64)` `checked_*`; persistir prêmios do usuário em histórico e galeria de troféus refletida em `carreira/` e `meu-clube/`.

**Never:** Usar floats ou ordenação instável para desempate de prêmios; incluir strings formatadas dentro de `GameEventKind`; calcular prêmios anuais antes da conclusão das competições na `Virada`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Técnico do mês | Mês encerrado em `MonthStart` com ≥ 1 rodada disputada | Elege técnico do mês por aproveitamento/média e publica no feed | N/A |
| Mês sem jogos | Mês sem partidas oficiais (férias/pré-temporada) | Nenhum prêmio de técnico do mês é emitido no ciclo | N/A |
| Prêmios na `Virada` | Temporada encerrada com artilheiros e notas registradas | Saem técnico do ano, revelação, Bola de Ouro, craque/seleção (mín. 10 jogos) e bônus de artilharia ao clube | N/A |
| Usuário premiado | Usuário vence prêmio mensal ou anual | Entra no histórico da Carreira e na galeria de troféus em Carreira e Meu Clube | N/A |
| Empate em critério | Dois candidatos empatam em pontuação de prêmio | Desempate determinístico por critérios secundários e menor `Id` | N/A |

</frozen-after-approval>

## Code Map

- `crates/rules/src/career_rules.rs` -- define `AwardWeightsRule` (pesos por título, aproveitamento, média e bônus de artilheiro)
- `crates/core/src/career/progression.rs` -- calcula técnico do mês, técnico do ano, técnico revelação, Bola de Ouro e prêmios de competição
- `crates/core/src/competitions/season_rollover.rs` -- invoca premiações anuais na `Virada` antes da compactação
- `crates/core/src/events.rs` -- adiciona variantes `GameEventKind` de prêmios no pretérito com IDs e valores
- `crates/engine/src/views/{career.rs, my_club.rs, competitions.rs, feed.rs}` -- expõe prêmios, artilheiros e galeria de troféus
- `app/ui/src/screens/{carreira, meu-clube, fim-temporada}/` -- exibe galeria de troféus, premiações e destaques com `StarRating.tsx` e `FeedTicker.tsx`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/career_rules.rs` -- adicionar pesos e critérios inteiros das premiações mensais e anuais -- parametrizar no `RuleSet`
- [ ] `crates/core/src/career/progression.rs` -- implementar `evaluate_monthly_coach_award` e `evaluate_annual_awards` -- incluir mínimo 10 jogos e bônus de artilharia
- [ ] `crates/core/src/events.rs` -- registrar eventos de feed para cada prêmio emitido -- seguir padrão IDs/números sem strings
- [ ] `crates/engine/src/views/` -- atualizar views de Carreira, Meu Clube, Competições e Feed e regenerar `bindings.ts` -- ligar troféus e feed
- [ ] `app/ui/src/screens/{carreira, meu-clube, fim-temporada}/` -- exibir galeria de troféus e lista de premiados -- seguir i18n pt-BR e contraste AA
- [ ] `tests/uj_core.rs` -- testar `MonthStart`, `Virada`, desempate determinístico, bônus de artilheiro e galeria do usuário -- cobrir casos de borda

**Acceptance Criteria:**
- Given `MonthStart` e `Virada`, when os sistemas executam com jogos válidos, then são eleitos técnico do mês, técnico do ano, técnico revelação, Bola de Ouro, seleção/craque do campeonato (mín. 10 jogos) e prêmio ao clube do artilheiro de cada competição, com eventos no feed.
- Given um prêmio conquistado pelo usuário, when emitido no core, then o registro entra no histórico de carreira e aparece na galeria de troféus.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Todos os escores de premiação usam aritmética inteira com multiplicadores do `RuleSet` (pontos conquistados, média de meias estrelas escalada por 10 e peso de divisão) e fallback determinístico pelo identificador da entidade. O prêmio ao clube pelo artilheiro gera comando de receita em `Money(i64)` na `Virada`.

```rust
pub enum AwardKind {
    CoachOfTheMonth, CoachOfTheYear, BreakthroughCoach,
    GoldenBall, LeagueBestPlayer, LeagueTopScorerClub,
}
pub fn evaluate_monthly_coach_award(world: &World, rules: &CareerRules) -> Vec<Command>;
pub fn evaluate_annual_awards(world: &World, rules: &CareerRules) -> Vec<Command>;
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core -- career::progression competitions::season_rollover` -- expected: prêmios mensais/anuais, artilharia e troféus validados
- `cargo run -p uaifoot-cli -- sim --seasons 2 --seed 7` -- expected: eventos de prêmio gerados em `MonthStart` e `Virada` sem panics
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero warnings
