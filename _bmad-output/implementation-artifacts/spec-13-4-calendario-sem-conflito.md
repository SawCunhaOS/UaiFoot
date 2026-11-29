---
title: "Story 13.4: Calendário sem conflito"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-13-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Inserir Libertadores, Sul-Americana e Recopa no calendário brasileiro pode colidir com Séries A–D, estaduais, Copa do Brasil, copas regionais e datas FIFA, quebrando a regra de no máximo um jogo por dia por clube.

**Approach:** Alocar todas as rodadas continentais nas janelas do `calendario-2027.ron` em rodada concentrada, preservar a exclusão das copas regionais para classificados Conmebol e validar 10 temporadas junto dos portões de 0.1 a 0.4.

## Boundaries & Constraints

**Always:** Garantir zero conflito de datas por clube (máximo 1 partida/dia), prioridade da seleção em data FIFA com delegação ao auxiliar, exclusão de clubes Conmebol em Copa do Nordeste, Copa Verde e Copa Sul-Sudeste, e metas de desempenho/memória (desktop ≤ 30 s/temporada, ≤ 1 GB RAM; web ≤ 2 min/temporada, ≤ 512 MB).

**Never:** Permitir duas partidas do mesmo clube no mesmo dia, rodar copas regionais com clubes da Libertadores/Sul-Americana, regredir metas de gols/jogo (2,8–3,3) ou quebrar determinismo entre plataformas.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Montagem de calendário anual | Estaduais, Séries A–D, CdB, regionais, datas FIFA e 3 continentais | Todas as datas preenchidas sem clube com 2 jogos no mesmo dia | N/A |
| Exclusão de copas regionais | Clube classificado para Libertadores ou Sul-Americana | Fica automaticamente fora de Nordeste, Verde e Sul-Sudeste | N/A |
| Conflito potencial por adiamento | Clube avança simultaneamente na CdB, Série A e Libertadores | Motor realoca janela livre respeitando intervalo mínimo e FIFA | Rejeita pack se não houver slot livre |
| Simulação longa de 10 temporadas | `ten_seasons` + portões 0.1–0.4 + `bench` | Zero pânicos, zero conflitos, metas de tempo/RAM/gols verdes | Falha explícita em CI se regredir |

</frozen-after-approval>

## Code Map

- `data/sample/calendario-2027.ron` -- slots dedicados para prévia, grupos, mata-mata, finais continentais e Recopa
- `crates/core/src/competitions/calendar.rs` -- alocação sem colisão por `(ClubId, Date)`, rodada concentrada e prioridade FIFA
- `crates/core/src/competitions/continental.rs` -- integração da exclusão regional para clubes em competições Conmebol
- `crates/engine/src/views/calendar.rs` -- exposição das partidas continentais na tela Calendário e Feed
- `app/ui/src/screens/calendario/` -- exibição de jogos continentais com filtro e marcação sem sobreposição
- `crates/cli/src/{cmd_sim.rs, cmd_bench.rs}` -- simulação headless e benchmark de 10 temporadas
- `tests/{ten_seasons.rs, twenty_seasons.rs, determinism.rs}` -- regressão completa do marco 0.5 e portões anteriores

## Tasks & Acceptance

**Execution:**
- [ ] `data/sample/calendario-2027.ron` e `crates/core/src/competitions/calendar.rs` -- alocar datas continentais concentradas sem colisão com torneios nacionais ou datas FIFA -- eliminar lacunas e choques de agenda
- [ ] `crates/core/src/competitions/continental.rs` -- validar e aplicar exclusão de Copa do Nordeste, Copa Verde e Copa Sul-Sudeste aos clubes em Conmebol -- manter consistência com o Épico 3
- [ ] `crates/engine/src/views/calendar.rs` e `app/ui/src/screens/calendario/` -- refletir datas continentais no calendário e notificações do usuário -- fechar integração visual do 0.5
- [ ] `tests/{ten_seasons.rs, twenty_seasons.rs, determinism.rs}` e `crates/cli/src/cmd_bench.rs` -- rodar 10 temporadas com checagem de conflito zero e portões 0.1–0.4 -- certificar qualidade e desempenho do marco 0.5

**Acceptance Criteria:**
- Given clubes disputando competições continentais, when o calendário anual é montado, then as datas continentais são preenchidas, nenhum clube joga duas vezes no mesmo dia e esses clubes permanecem fora das copas regionais.
- Given a simulação completa de 10 temporadas, when os testes e benchmarks executam, then todas as temporadas terminam sem conflito de datas ou pânico e mantêm verdes os critérios de 0.1 a 0.4, determinismo e metas de tempo/memória.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O alocador em `calendar.rs` indexa ocupação por `BTreeMap<(ClubId, Date), MatchId>` antes de consolidar cada `Fixture` na `Virada` e durante remarcações de mata-mata. Clubes inscritos em Libertadores ou Sul-Americana são filtrados na origem das chaves regionais, liberando datas de meio de semana para o calendário Conmebol e preservando janelas FIFA para convocações.

```rust
pub fn assert_no_daily_conflicts(fixtures: &[Fixture]) -> Result<(), CalendarConflictError>;

pub fn is_excluded_from_regional_cup(world: &World, club: ClubId, season: u32) -> bool;
```

## Verification

**Commands:**
- `cargo test --test ten_seasons` -- expected: 10 temporadas concluídas com zero conflitos de data e portões 0.1–0.4 verdes
- `cargo test --test determinism` -- expected: hash blake3 idêntico em 1 e N threads após 10 temporadas
- `cargo run -p uaifoot-cli -- bench --seasons 10` -- expected: desktop ≤ 30 s/temporada e RAM ≤ 1 GB
