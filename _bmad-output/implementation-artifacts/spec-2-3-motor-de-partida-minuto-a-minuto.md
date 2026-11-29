---
title: "Story 2.3: Motor de partida minuto a minuto"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-2-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Mesmo com jogadores (Story 2.1) e regras/árbitros (Story 2.2) carregados, o projeto ainda não simula uma partida minuto a minuto nem executa a rodada paralela `MatchDay` ou o subcomando CLI de teste, faltando provar que a força define probabilidades e nunca o placar (FR-11).

**Approach:** Implementar em `uaifoot-core::match_sim` a máquina de estados determinística de 90 minutos + acréscimos ponderada por pontos-base e streams `SeedTree` por minuto, acoplar a simulação paralela ordenada de `Fixture`s na etapa `MatchDay`, e expor `uaifoot match` na CLI.

## Boundaries & Constraints

**Always:** Derivar cada sorteio de minuto a partir de `SeedTree::stream(seed, SystemTag::Partida, proposito, data, match_id, minuto)` usando amostragem inteira sem `gen_range` e aritmética em pontos-base (`0..=10_000`). Emitir `GameEvent`s contendo somente variante no passado, IDs tipados e números inteiros. Executar as partidas do dia em `MatchDay` via `par_map_sorted` produzindo hash idêntico em 1 ou N threads e no `wasm32`.

**Never:** Inserir código de roteiro, handicap oculto, limitador de goleada ou reequilíbrio artificial de tabela; concatenar texto humano narrativo dentro do `core`; usar floats/`HashMap`; ou antecipar cartões/substituições/W.O. (Story 2.4), VAR (Story 2.5) e prorrogação/pênaltis (Story 2.6).


**Decision (Nível de caos):** `nivel_caos` usa escala inteira `0..=100` (padrão `50`) em pontos-base modulando a amplitude do fator do dia (`±5%` em `0`, `±10%` em `50`, `±18%` em `100`) e o bônus de jogo da vida/zebra.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Partida avulsa pela CLI | `uaifoot match --home A --away B --seed 42` com dois clubes de XI titular válido | Percorre 1º e 2º tempos (`90` min + `1..=6` de acréscimo cada), imprime placar e lista de `GameEvent`s estruturados | N/A |
| Modificadores de pré-jogo e zebra limpa | Confronto pequeno × grande (copa, clássico ou amistoso) | Aplica em pontos-base fatores do dia por atleta (`±10%` base, modulados por `nivel_caos`), dia do goleiro, trave, desvio e bônus de "jogo da vida", sem travar o vencedor | N/A |
| Dia com múltiplas partidas em `MatchDay` | Data do calendário com `N` `Fixture`s (incluindo amistosos de `calendario-2027.ron`) | `par_map_sorted` simula todas concorrentemente e aplica resultados ordenados por `MatchId`, gerando o mesmo `content_hash` com 1 ou 8 threads | N/A |
| Clube inexistente ou XI incompleto | `--home` aponta slug ausente ou clube com menos de 11 titulares válidos | Falha limpa antes do minuto 1 sem pânico | `EngineError::ClubNotFound` / `CoreError::InvalidLineup` |

</frozen-after-approval>


## Code Map

- `crates/core/src/match_sim/{mod.rs, state.rs, minute.rs}` -- define `MatchInput`, `MatchState`, `MatchPhase`, `MatchResult`, modificadores de pré-jogo e resolução minuto a minuto (posse pelo meio-campo, chance `ataque × defesa`, conclusão `finalizacao × goleiro`)
- `crates/core/src/events.rs` -- estende `GameEventKind` com `Gol`, `Assistencia`, `Chute`, `Desarme`, `Escanteio`, `Falta`, `DefesaDificil`, `GolContra`, `Penalti` e `Impedimento` (apenas IDs e inteiros)
- `crates/core/src/competitions/calendar.rs` -- modela `Fixture` e partidas avulsas (amistosos) indexadas por `Date` e `MatchId`
- `crates/core/src/{cycle.rs, command.rs, apply.rs}` -- implementa o sistema da barreira `MatchDay` usando `par_map_sorted` e persistindo `MatchResult` via `Command`
- `crates/pack/src/{schema.rs, validate.rs, loader.rs}` -- lê `data/sample/calendario-2027.ron` com amistosos fictícios para exercitar `MatchDay`
- `crates/engine/src/session.rs` e `crates/cli/src/{main.rs, cmd_sim.rs}` -- expõem simulação isolada e o subcomando `uaifoot match --home A --away B --seed N`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/events.rs` -- adicionar variantes de lance de partida em `GameEventKind` contendo estritamente tipo, `MatchId`, `ClubId`, `PlayerId` e minuto/acréscimo inteiros -- fornece telemetria pura sem strings para CLI e futuras Views
- [ ] `crates/core/src/match_sim/state.rs` -- criar `MatchInput`, `MatchState`, `MatchPhase`, `MatchResult` e cálculo inicial de força efetiva (`atributos × encaixe × moral × condicao × fator_casa`) e fatores do dia/jogo da vida parametrizados -- isola o estado da máquina minuto a minuto
- [ ] `crates/core/src/match_sim/minute.rs` -- implementar `step_minute` sorteando acréscimos (`1..=6`/tempo), disputa de posse, criação de chance, trave/desvio e finalização × goleiro via `SeedTree::stream`, exportando em `match_sim/mod.rs` -- materializa o motor probabilístico sem roteiro
- [ ] `crates/core/src/competitions/calendar.rs` -- definir `Fixture`, carregar amistosos em `crates/pack` e `data/sample/calendario-2027.ron`, e conectar `MatchDay` em `cycle.rs`/`apply.rs` com `par_map_sorted` -- integra partidas ao ciclo diário paralelo
- [ ] `crates/cli/src/cmd_sim.rs` -- adicionar subcomando `uaifoot match --home <slug> --away <slug> --seed <u64>` apoiado na fachada `crates/engine/src/session.rs` -- permite inspeção direta de partidas pelo terminal
- [ ] `tests/determinism.rs` -- validar reprodutibilidade bit a bit de `uaifoot match` e igualdade de `content_hash` em `MatchDay` entre 1 thread, N threads e `wasm32` -- comprova paralelismo determinístico

**Acceptance Criteria:**
- Given dois clubes com XI escalado e um `MatchId`, when `uaifoot match --home A --away B --seed N` é executado, then a partida avança pelos 90 minutos mais acréscimos sorteados (`1..=6` por tempo), resolvendo posse pelo meio-campo, chance por `ataque × defesa` e conclusão por `finalizacao × goleiro` com streams independentes `(seed, SystemTag::Partida, MatchId, minuto)` e emitindo `GameEvent`s estruturados (gol, assistência, chute, desarme, escanteio, falta, defesa difícil, gol contra, pênalti, impedimento) apenas com tipo, IDs e números.
- Given a força efetiva calculada por `atributos × encaixe_tatico × moral × condicao × fator_casa`, when a partida inicia, then fatores do dia por jogador (`±10%` base), dia do goleiro, trave, desvio e bônus de "jogo da vida" (pequeno contra grande, maior em copa e clássico) entram como probabilidades em pontos-base, sem nenhum código de roteiro, limitador ou equilíbrio artificial.
- Given entidades `Fixture`/`Match` e amistosos declarados em `data/sample/calendario-2027.ron`, when o dia corrente possui partidas agendadas, then a etapa `MatchDay` simula todas em paralelo via `par_map_sorted` produzindo estado e hash idênticos com 1 ou N threads.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Cada minuto deriva o próprio gerador `ChaCha8` a partir de `(seed, SystemTag::Partida, proposito, data, match_id, minuto_absoluto)`. Assim, acréscimos variáveis no 1º tempo ou eventos futuros (VAR/trocas nas próximas stories) não deslocam a sequência pseudoaleatória de outros minutos nem criam dependência de ordem entre threads:

```rust
pub fn step_minute(state: &mut MatchState, rules: &RuleSet, seed: u64) -> Vec<GameEvent> {
    let mut rng = SeedTree::stream_minute(
        seed, SystemTag::Partida, Purpose::LanceMinuto, state.date, state.match_id, state.clock_tick,
    );
    let posse_mandante = rng.roll_ratio_bps(state.meio_casa_bps, state.meio_fora_bps);
    resolve_attack_sequence(state, rules, posse_mandante, &mut rng)
}
```

## Verification

**Commands:**
- `cargo run -p uaifoot-cli -- match --home atletico-serra --away uniao-vale --seed 2027` -- expected: executa os dois tempos com acréscimos `1..=6` e imprime eventos estruturados reproduzíveis na mesma seed
- `cargo test -p uaifoot-core --features parallel` -- expected: testes de `step_minute` e `MatchDay` passam com hash idêntico entre 1 e múltiplas threads
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero avisos e ausência total de floats no core
