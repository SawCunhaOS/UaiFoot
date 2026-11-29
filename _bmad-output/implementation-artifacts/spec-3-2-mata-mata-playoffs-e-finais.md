---
title: "Story 3.2: Mata-mata, playoffs e finais"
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

**Problem:** Competições brasileiras como Copa do Brasil, playoffs de acesso da Série B e finais estaduais combinam jogos únicos, ida e volta, mandos por campanha ou sede neutra e decisão por pênaltis. Sem um motor único orientado a dados, cada torneio exigiria código específico.

**Approach:** Estender `StageDef` em `crates/rules/src/competition.rs` com `Knockout`, `Playoff` e `Final`, implementando sorteio, pareamento, agregado sem gol fora e avanço de vencedor em `crates/core/src/competitions/knockout.rs` sobre `SeedTree` e o motor de pênaltis do Épico 2.

## Boundaries & Constraints

**Always:** Derivar sorteios exclusivamente por `SeedTree::stream(seed, SystemTag::Sorteio, competição, fase, ...)`; manter escrita única via `Command`/`apply`; usar inteiros puros sem `HashMap` ou floats; manter ordem determinística de criação `(competição, fase, chave)` para `Fixture` e `MatchId`.

**Never:** Aplicar critério de gol qualificado fora de casa; usar `rand::thread_rng` ou `unwrap`; acoplar nomes de torneios no código Rust; avançar perdedor ou ignorar empate no agregado sem disputar pênaltis.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Ida e volta com empate no agregado | `StageDef::Knockout` (2 jogos), placar agregado igual após volta | Dispara disputa direta de pênaltis via `shootout` e avança o vencedor | N/A |
| Sorteio com potes ou cruzamento fixo | Restrições de pote único ou chaveamento por campanha no pack | Sorteia pares via `SystemTag::Sorteio` respeitando potes e manda jogo único/volta conforme regra | N/A |
| Número ímpar de classificados ou sede ausente | Chave eliminatória sem potência de 2 ou `NeutralVenue` sem estádio válido | Recusa configuração na validação do pack ou no pré-sorteio sem pânico | `CoreError::InvalidBracket` / `competitions.invalid_bracket` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/competition.rs` -- variantes `StageDef::{Knockout, Playoff, Final}`, `LegMode`, `HomeRule`, `DrawConstraint`
- `crates/core/src/competitions/knockout.rs` -- sorteio determinístico de chaves, definição de mandos, cálculo de agregado sem gol fora e promoção do vencedor
- `crates/core/src/match_sim/shootout.rs` -- disputa de pênaltis acionada ao fim de jogo único ou volta empatada
- `crates/core/src/rng.rs` -- derivação de stream `SystemTag::Sorteio` para potes e mandos
- `crates/engine/src/views/competitions.rs` -- DTO de chaveamento eliminatório com placares de ida, volta e pênaltis

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/competition.rs` -- definir `LegMode::{Single, TwoLegs}`, `HomeRule::{Draw, BetterSeed, NeutralVenue}` e restrições de pote -- cobrir todos os formatos eliminatórios no pack
- [ ] `crates/core/src/competitions/knockout.rs` -- implementar sorteio por `SystemTag::Sorteio`, criação ordenada de `Fixture`/`MatchId`, agregado sem gol fora e disparo de pênaltis -- garantir avanço correto em jogo único, playoff e final
- [ ] `crates/engine/src/views/competitions.rs` -- expor árvore de chaves, placar agregado e resultado de pênaltis -- manter UI apenas como consumidora de DTOs
- [ ] `tests/determinism.rs` -- testar sorteios repetidos com mesma seed e empates indo aos pênaltis em `Knockout`, `Playoff` e `Final` -- assegurar paridade determinística

**Acceptance Criteria:**
- Given `StageDef` do tipo `Knockout`, `Playoff` ou `Final` com jogo único ou ida/volta, regra de mando (`Draw`, `BetterSeed` ou `NeutralVenue`) e pênaltis sem gol fora, when a fase é sorteada ou montada, then o sorteio usa `(seed, SystemTag::Sorteio, competição, fase)` e obedece potes e cruzamentos do pack.
- Given empate no jogo único ou no placar agregado da volta, when o tempo regulamentar termina, then o motor executa disputa direta de pênaltis (sem gol fora) e emite `Command` avançando o vencedor para a fase seguinte.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Cada confronto eliminatório armazena `leg1_match` e opcionalmente `leg2_match`, avaliando `aggregate_home` e `aggregate_away` por soma simples de gols antes de invocar `shootout`. Em `BetterSeed`, o clube de melhor índice prévio decide o segundo jogo em casa ou o mando único.

```rust
pub enum HomeRule { Draw, BetterSeed, NeutralVenue { stadium_id: u32 } }
pub enum LegMode { Single { extra_time: bool }, TwoLegs { away_goals: bool } }
pub fn resolve_tie(leg1: &MatchResult, leg2: Option<&MatchResult>, penalty_winner: Option<ClubId>) -> ClubId;
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core competitions::knockout` -- expected: testes de sorteio, ida/volta, agregado sem gol fora e pênaltis passam
- `cargo test --test determinism` -- expected: chaves sorteadas produzem hash idêntico entre execuções
