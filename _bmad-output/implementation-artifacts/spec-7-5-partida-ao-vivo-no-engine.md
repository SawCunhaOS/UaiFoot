---
title: "Story 7.5: Partida ao vivo no engine"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-7-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O engine precisa executar o dia de jogo do usuário minuto a minuto com todos os jogos paralelos sincronizados e intervenções táticas no minuto corrente, sem jamais divergir do resultado obtido ao pular direto ao fim.

**Approach:** Estender `advance()` em `crates/engine/src/session.rs` para retornar `PreMatch(match_id)` no dia de jogo do usuário e implementar `match_step(until: MatchStepTarget)` sobre `MatchState` persistido em `World` (`crates/core/src/match_sim/`), registrando `Send`, `Advance` e `MatchStep` no replay em `crates/save/src/replay.rs`.

## Boundaries & Constraints

**Always:** Usar RNG stateless via `SeedTree::stream` indexado por `(data, minuto, lance)` para que `match_step(Minuto(1))` × N e `match_step(Fim)` produzam o exato mesmo hash sem intervenção (AD-3); aplicar `UserCommand` ao vivo (substituição, tática, postura, preleção, seguir no sacrifício) somente no minuto atual com registro `(data, etapa, minuto)` no replay; pausar automaticamente no intervalo e em lesão que exija troca; recusar `save()` com partida aberta.

**Never:** Criar temporizadores `1×/2×/4×` ou `std::time` dentro do core/engine; permitir `PostMatch..DayReport` antes que todas as partidas da data terminem; usar `HashMap` ou float no cálculo minuto a minuto.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Dia com jogo do usuário | `session.advance()` em dia de `MatchDay` do clube gerido | Para antes de `MatchDay`, instancia `MatchState` das partidas do dia e retorna `PreMatch(match_id)` | N/A |
| Passo a passo vs salto ao fim | Mesma seed sem intervenções: `N` × `match_step(Minuto(1))` vs `match_step(Fim)` | Todas as partidas avançam juntas; ao fim rodam `PostMatch..DayReport` com hash final idêntico | N/A |
| Pausa automática obrigatória | Intervalo (45'+acréscimos) ou lesão que exige troca na partida do usuário | `match_step` interrompe imediatamente com motivo da pausa mesmo se `until == Fim` | N/A |
| Intervenção no minuto corrente | `UserCommand` de troca, postura, tática, preleção ou sacrifício (`−40%`) | Aplicado no minuto atual do `MatchState` e gravado no log de replay | Rejeita fora de fase válida com `EngineError` |
| Save durante jogo aberto | `session.save()` enquanto existe `MatchState` ativo em `World` | Recusa operação sem corromper save nem memória | `EngineError::MatchInProgress` |

</frozen-after-approval>

## Code Map

- `crates/core/src/match_sim/{mod.rs, state.rs, minute.rs, laws.rs}` -- `MatchState` persistível no `World`, avanço por minuto, pausas de intervalo/lesão e modo sacrifício `−40%`
- `crates/core/src/{command.rs, apply.rs, world.rs}` -- comandos ao vivo no minuto atual e guarda de estado de partida aberta
- `crates/engine/src/session.rs` -- `advance() -> AdvanceStop::PreMatch(MatchId)` e `match_step(until: MatchStepUntil)`
- `crates/engine/src/dto.rs` -- DTOs `AdvanceOutcome` e `MatchStepOutcome` exportados via `specta`
- `crates/save/src/replay.rs` -- gravação e reprodução de `ReplayEntry::{Send, Advance, MatchStep}` com `(data, etapa, minuto)`
- `tests/determinism.rs` -- novo cenário de partida ao vivo com intervenção comparando Linux/Windows/WASM e passo vs salto

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/match_sim/{state.rs, minute.rs, laws.rs}` -- tornar `MatchState` serializável no `World`, avançar 1 minuto de todas as partidas da data em ordem determinística e emitir parada automática em intervalo/lesão -- cumprir AD-3 e FR-13
- [ ] `crates/core/src/{command.rs, apply.rs}` -- aceitar substituição, tática, postura, preleção e sacrifício durante partida aberta -- cumprir AD-2 e log de replay
- [ ] `crates/engine/src/session.rs` -- implementar retorno `PreMatch(match_id)`, `match_step(until)`, disparo de `PostMatch..DayReport` apenas ao término global e bloqueio de `save()` com partida aberta -- cumprir AD-4
- [ ] `crates/save/src/replay.rs` e `tests/determinism.rs` -- registrar `MatchStep` no replay e adicionar teste comparando `match_step(1) × N` vs `match_step(Fim)` mais partida com intervenção -- garantir equivalência de hash

**Acceptance Criteria:**
- Given um dia com partida do usuário, when `advance()` é chamado, then devolve `PreMatch(match_id)`, `match_step(until: Minuto | Fim)` avança todas as partidas do dia em conjunto e `PostMatch` só executa quando todas encerram.
- Given ausência de intervenção, when compara-se `match_step(1)` × N com `match_step(Fim)`, then ambos produzem exatamente o mesmo hash de `World`.
- Given uma partida aberta, when o usuário envia substituição, tática, postura, preleção ou "seguir no sacrifício", then o comando é aplicado no minuto atual e entra no replay; o engine pausa sozinho no intervalo e em lesão que exige troca; `save()` é recusado.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Para manter invariância entre `match_step(1)` e `match_step(Fim)`, o motor deriva sub-streams por `(match_id, minute)` via `SeedTree::stream` em vez de consumir um estado mutável compartilhado entre jogos da rodada, e mantém o vetor de `LiveMatchEntry` ordenado por `MatchId`.

```rust
pub enum MatchStepUntil {
    Minutes(u16),
    End,
}

pub enum AdvanceOutcome {
    Stopped(StopReason),
    PreMatch(MatchId),
}
```

## Verification

**Commands:**
- `cargo test --test determinism` -- expected: equivalência `match_step(1) × N == match_step(Fim)` e replay com intervenção passam
- `cargo test -p uaifoot-engine session_live_match` -- expected: `PreMatch`, pausas automáticas e recusa de `save()` passam
