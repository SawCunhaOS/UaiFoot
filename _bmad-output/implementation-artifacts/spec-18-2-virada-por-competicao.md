---
title: "Story 18.2: Virada de temporada por competição (calendário sul-americano e europeu)"
type: 'feature'
created: '2026-12-01'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-18-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Uma única data global de `Virada` (31/12) funciona para o Brasil, mas impede que ligas europeias (agosto–maio, virada em junho) convivam com ligas sul-americanas (janeiro–dezembro) no mesmo save.

**Approach:** Adicionar `virada: Option<DiaDoAno>` opcional em `CompetitionDef` (com fallback para `Calendario.virada`), permitindo que `season_rollover.rs` execute acesso/rebaixamento, premiações de liga e montagem da temporada seguinte na data de virada de cada bloco/país sem conflito com Data FIFA.

## Boundaries & Constraints

**Always:** Manter `#[serde(default)]` em `CompetitionDef.virada` para 100% de retrocompatibilidade com packs `1.0.0`; garantir que a compactação global de histórico rode uma vez por ano sem perder temporadas ativas em andamento; validar `virada` como data existente em ano comum (sem 29/02).

**Never:** Interromper uma liga europeia no meio em 31/12 ou resetar `notas_temporada` de jogadores cuja liga ainda está em andamento; criar conflito de jogo no mesmo dia para o mesmo clube.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Pack `1.0.0` sem `virada` na competição | `virada: None` | Usa `Calendario.virada` (comportamento idêntico ao `1.0.0`) | N/A |
| Brasil (virada 31/12) + Inglaterra (virada 30/06) | Ambas ativas simultaneamente | Cada liga faz acesso/rebaixamento e inicia nova temporada em sua própria data sem interferir na outra | N/A |
| Data inválida (29/02) | `virada: Some((mes: 2, dia: 29))` | Recusado por `pack validate` | `PackError::InvalidCompetition` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/competition.rs` -- `CompetitionDef.virada: Option<DiaDoAno>`
- `crates/pack/src/validate.rs` -- validação de `CompetitionDef.virada`
- `crates/core/src/competitions/season_rollover.rs` -- execução da virada por competição/país mantendo ordem determinística

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/competition.rs` e `crates/pack/src/validate.rs` -- adicionar `virada: Option<DiaDoAno>` e validar data -- manter retrocompatibilidade total
- [ ] `crates/core/src/competitions/season_rollover.rs` -- separar virada de competição (acesso/rebaixamento/nova edição) da virada anual global (compactação) -- permitir calendários jan–dez e ago–mai juntos
- [ ] `crates/core/tests/` -- simular 5 temporadas com Brasil + liga europeia simultâneas sem conflito e com hash determinístico -- provar estabilidade multi-calendário

**Acceptance Criteria:**
- Given um save com uma liga sul-americana (virada dez) e uma liga europeia (virada jun), when 5 temporadas são simuladas, then cada liga conclui todas as rodadas, aplica acessos/rebaixamentos em sua data e não há nenhum conflito de agenda.

## Verification

**Commands:**
- `cargo test -p uaifoot-core -- multi_calendar_rollover` -- expected: 5 temporadas multi-calendário passam com determinismo
