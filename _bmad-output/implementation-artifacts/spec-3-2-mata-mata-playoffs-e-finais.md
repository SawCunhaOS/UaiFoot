---
title: "Story 3.2: Mata-mata, playoffs e finais"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
deferred:
  - summary: >-
      Partida eliminatória não realizada trava a chave pelo resto da temporada.
    evidence: |-
      jogar emite PartidaNaoRealizada sem W.O. nem remarcação; sem ida, a volta também falha em desempate_da_partida.
    location: >-
      crates/core/src/cycle.rs
    severity: medium
  - summary: >-
      A nova temporada sobrescreve a chave anterior e o campeão se perde.
    evidence: |-
      abrir_rodada substitui world.chaves[fase]; nada arquiva campeão (Stories 3.5 e 3.8).
    location: >-
      crates/core/src/apply.rs
    severity: medium
baseline_revision: 'b245c9189020631777e2ecae583407f6bfd86f45'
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
- [x] `crates/rules/src/competition.rs` -- definir `LegMode::{Single, TwoLegs}`, `HomeRule::{Draw, BetterSeed, NeutralVenue}` e restrições de pote -- cobrir todos os formatos eliminatórios no pack
- [x] `crates/core/src/competitions/knockout.rs` -- implementar sorteio por `SystemTag::Sorteio`, criação ordenada de `Fixture`/`MatchId`, agregado sem gol fora e disparo de pênaltis -- garantir avanço correto em jogo único, playoff e final
- [x] `crates/engine/src/views/competitions.rs` -- expor árvore de chaves, placar agregado e resultado de pênaltis -- manter UI apenas como consumidora de DTOs
- [x] `tests/determinism.rs` -- testar sorteios repetidos com mesma seed e empates indo aos pênaltis em `Knockout`, `Playoff` e `Final` -- assegurar paridade determinística

**Acceptance Criteria:**
- Given `StageDef` do tipo `Knockout`, `Playoff` ou `Final` com jogo único ou ida/volta, regra de mando (`Draw`, `BetterSeed` ou `NeutralVenue`) e pênaltis sem gol fora, when a fase é sorteada ou montada, then o sorteio usa `(seed, SystemTag::Sorteio, competição, fase)` e obedece potes e cruzamentos do pack.
- Given empate no jogo único ou no placar agregado da volta, when o tempo regulamentar termina, then o motor executa disputa direta de pênaltis (sem gol fora) e emite `Command` avançando o vencedor para a fase seguinte.

## Implementation Notes

- `Knockout` joga rodadas até o campeão (`log2(n)`), `Playoff` joga uma rodada (`n/2` vencedores) e `Final` exige 2 clubes; `datas` traz uma data por jogo de cada rodada.
- Campanha = ordem de `participantes`. `DrawConstraint::{Open, TwoPots, Seeded}` vale na primeira rodada; as seguintes seguem a chave, sem novo sorteio (mandos continuam sorteados por rodada em `Draw`/`NeutralVenue`).
- Divergências do esboço em Design Notes: `LegMode` sem `extra_time`/`away_goals` (pênaltis diretos, sem gol fora); `NeutralVenue { stadium: String }` usa o `id` textual do pack; `resolve_tie` recebe os clubes e devolve `Result`.
- `AberturaDeLigas` abre também as rodadas eliminatórias e `RegistroDeLigas` emite `Command::AvancarVencedor`; `rng.rs` e `shootout.rs` foram reutilizados sem mudança.
- `World::chaves` mudou o layout do save: `FORMAT_VERSION` 15 e novo save dourado.
- Fora do escopo: artilharia e prêmios de fases eliminatórias. Uma partida não realizada deixa a chave parada.

## Spec Change Log

## Review Triage Log

### 2026-12-01 — Review pass
- verdicts: 42 findings — high 2, medium 16, low 21, false 3, maybe-false 0
- findings:
  - `[high]` `[patch]` Blind: clube que perde por W.O. no jogo decisivo avançava se líder no agregado — confirmado em verificar_wo; vencedor do W.O. gravado e honrado por resolve_tie antes do agregado.
  - `[medium]` `[defer]` Blind: partida não realizada trava a chave — sem regra de W.O./remarcação no intent.
  - `[low]` `[reject]` Blind: registro engole erros do confronto — só ocorre com partida não realizada, já adiado.
  - `[low]` `[reject]` Blind: fase pode não abrir sem diagnóstico — pack validado; relatório de erro é complexidade nova.
  - `[low]` `[reject]` Blind: abrir_rodada não confere datas/tipo/regras — emissor único e interno.
  - `[low]` `[reject]` Blind: apply não impõe pareamento da 1ª rodada — emissor único e interno.
  - `[low]` `[reject]` Blind: fases não encadeiam — Story 3.3.
  - `[low]` `[reject]` Blind: sede neutra não chega à Fixture — nenhuma partida tem estádio ainda; consumidores são do Epic 12.
  - `[medium]` `[defer]` Blind: histórico e campeão perdidos — Stories 3.5/3.8.
  - `[low]` `[reject]` Blind: BracketView sem rodadas futuras nem campeão — telas são do Epic 8.
  - `[medium]` `[patch]` Blind: inversão dos pênaltis em ida e volta sem teste — adicionado a_two_leg_shootout_shows_in_the_tie_order.
  - `[medium]` `[patch]` Blind: golden não congela o layout das chaves — golden_session ganhou fases eliminatórias; v15 regenerado.
  - `[low]` `[patch]` Blind: casos de validação ausentes — datas invertidas, repetidas e 512 clubes.
  - `[medium]` `[defer]` Edge: perna não jogada trava a temporada — mesmo item da partida não realizada.
  - `[medium]` `[defer]` Edge: ida não jogada derruba a volta — mesmo item.
  - `[high]` `[patch]` Edge: perdedor por W.O. lidera o agregado e avança — corrigido com o item do W.O.
  - `[low]` `[reject]` Edge: AbrirRodada aceita datas passadas ou volta antes da ida — emissor único; datas validadas no pack.
  - `[medium]` `[patch]` Gap: campo_neutro sem asserção — desempate_da_partida conferido.
  - `[medium]` `[patch]` Gap: inversão dos pênaltis na View — coberta pelo teste de ida e volta.
  - `[medium]` `[patch]` Gap: mando por campanha após a 1ª rodada — the_better_seed_hosts_the_return_in_every_round.
  - `[medium]` `[patch]` Gap: recusas de AbrirRodada sem caso — oito casos com partidas novas e controle positivo.
  - `[medium]` `[patch]` Gap: chave com data já passada — teste cobre não abrir em 2026 e abrir em 2027.
  - `[low]` `[patch]` Gap: ordem das datas eliminatórias sem teste — casos adicionados.
  - `[medium]` `[defer]` Gap: partida não realizada trava a chave — mesmo item.
  - `[low]` `[reject]` Intent: entradas por fase não encadeiam — Story 3.3.
  - `[low]` `[reject]` Intent: campanha é a ordem do pack — entrada por origem é a Story 3.3.
  - `[low]` `[reject]` Intent: vencedores só avançam dentro da fase — Story 3.3.
  - `[low]` `[reject]` Intent: restrições valem só na 1ª rodada — escolha coerente com chave fixa.
  - `[false]` `[reject]` Intent: sem potes definidos no pack — TwoPots e Seeded vêm do pack e cobrem pote único e cruzamento.
  - `[low]` `[reject]` Intent: sede neutra só vira flag — mesmo caso do estádio na Fixture.
  - `[false]` `[reject]` Intent: estádio fora de validate_stage — check_stages roda em todo carregamento de pack.
  - `[low]` `[reject]` Intent: ciclo descarta InvalidBracket — pack já recusa antes.
  - `[low]` `[reject]` Intent: registro descarta erro — só no caso já adiado.
  - `[medium]` `[defer]` Intent: erro de desempate vira PartidaNaoRealizada — mesmo item.
  - `[medium]` `[defer]` Intent: chave parada sem resultado — mesmo item.
  - `[false]` `[reject]` Intent: erros de fase não-liga rotulados invalid_bracket — rótulo correto para fase eliminatória.
  - `[low]` `[reject]` Intent: sem dados nem consumidor — Story 3.7 e Epic 8.
  - `[medium]` `[patch]` Intent: linha 1 da matriz sem Knockout ida e volta empatado — coberta pelo novo teste.
  - `[low]` `[reject]` Intent: variação do stream por competição/fase não isolada — SeedTree já testado.
  - `[low]` `[reject]` Intent: não abertura silenciosa não afirmada — data passada coberta pelo novo teste.
  - `[medium]` `[patch]` Intent: campo_neutro na partida sem teste — coberto.
  - `[low]` `[reject]` Intent: ordem de criação entre competições indireta — coberta pela igualdade 1×N threads.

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

## Auto Run Result

Status: done

**Resumo:** motor eliminatório dirigido pelo pack (Knockout, Playoff, Final) com sorteio por seed, ida e volta sem gol fora, pênaltis, avanço do vencedor, validação e View de chaves.

**Arquivos principais:**
- `crates/rules/src/competition.rs` — fases eliminatórias e validação.
- `crates/core/src/competitions/knockout.rs` (+ testes) — sorteio, mandos, rodadas e desempate.
- `crates/core/src/{apply,command,world,cycle,error,lib}.rs`, `competitions/mod.rs` — comandos `AbrirRodada`/`AvancarVencedor`, `World.chaves` e ciclo.
- `crates/core/src/match_sim/laws.rs` — vencedor por W.O. sempre avança no jogo decisivo.
- `crates/pack/src/{validate,error,loader}.rs` — recusa `competitions.invalid_bracket`.
- `crates/engine/src/views/competitions.rs` — `bracket_view`.
- `crates/save`, `tests/golden*` — `FORMAT_VERSION` 15 e golden v15.

**Revisão:** patches — high 1 (W.O.), medium 6 (testes de pênaltis, campo neutro, mando, recusas, data passada, golden), low 1 (validação). Adiados: 2 itens (ver `deferred`). Rejeitados: ver Review Triage Log.

**Revisão de acompanhamento recomendada:** sim. Risco não verificado: a mudança de regra do W.O. em `verificar_wo`/`resolve_tie` entrou como patch, sem passar pelas camadas independentes.

**Verificação:** `cargo fmt --check` ok; clippy `-D warnings` sem avisos; `cargo test --workspace` 308 passaram; `cargo test -p uaifoot-core competitions::knockout` 7 passaram; `cargo deny check` ok.

**Riscos residuais:** Windows e WASM não executados localmente; `data/sample` sem fases eliminatórias (Story 3.7); decisões de interpretação a confirmar: `Knockout` joga até o campeão, `Playoff` é uma rodada, campanha é a ordem dos `participantes`, sem novo sorteio entre rodadas.
