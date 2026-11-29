---
title: "Story 3.4: Calendário integrado e datas"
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

**Problem:** Estaduais, Séries A–D, copas regionais e Copa do Brasil disputam o mesmo calendário anual com janelas estreitas, pausas seletivas em Copa do Mundo e reservas para torneios continentais. Sem um alocador integrado, clubes jogariam duas vezes no mesmo dia ou sofreriam colisões fatais.

**Approach:** Implementar o gerador e resolvedor de calendário em `crates/core/src/competitions/calendar.rs` lendo janelas e flags do pack (`CompetitionDef`), alocando rodadas inteiras sem sobreposição por clube e expondo a agenda em `crates/engine/src/views/calendar.rs`.

## Boundaries & Constraints

**Always:** Garantir que cada rodada inteira ocorra numa única `Date`, que nenhum `ClubId` tenha dois jogos no mesmo dia e que competições ocupem datas distintas segundo o pack; respeitar flag de pausa de Copa do Mundo (Série A para, Série B continua); excluir classificados Conmebol das regionais e reservar datas continentais vazias até o marco 0.5.

**Never:** Hardcodar datas fixas de calendário fora do pack; gerar conflitos silenciosos no mesmo dia para um clube; acoplar simulação continental antes do Épico 13 (0.5).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Temporada completa 2027 | Estaduais (11 datas, 12 Paulista), A (28/01), B (21/03), C/D (05/04), regionais (25/03–07/06), CdB meio de semana até dez | Todas as rodadas recebem `Date` válida, zero clubes atuam duas vezes no mesmo dia | N/A |
| Ano de Copa do Mundo + Conmebol | Flag `world_cup_pause: true` na Série A e `false` na B; clubes com vaga Conmebol | Série A pausa na janela FIFA/Copa enquanto Série B segue; clubes Conmebol ficam fora das regionais com datas continentais livres | N/A |
| Janela insuficiente para rodadas | Pack com menos datas livres que rodadas exigidas ou conflito insolúvel | Falha antes de iniciar temporada retornando competição e rodada sem data | `CalendarError::NoAvailableSlot` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/competition.rs` -- `ScheduleWindow`, `PreferredWeekday`, `world_cup_pause`, `continental_reserve`
- `crates/core/src/competitions/calendar.rs` -- alocação determinística de rodadas em `Date`, checagem de conflito por clube e filtro pré-0.5 de classificados Conmebol
- `crates/core/src/cycle.rs` -- disparo das rodadas do dia na etapa `MatchDay`
- `crates/pack/src/validate.rs` -- checagem estática de capacidade das janelas de datas do calendário do pack
- `crates/engine/src/views/calendar.rs` -- DTO de agenda mensal/anual do clube e das competições

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/competition.rs` -- modelar janelas de datas, dias preferenciais (fim de semana/meio de semana), pausas de Copa do Mundo e bloqueio Conmebol -- parametrizar calendário real no pack
- [ ] `crates/core/src/competitions/calendar.rs` -- implementar alocador por prioridade de competição e verificação invariante de unicidade `(ClubId, Date)` -- impedir dois jogos no mesmo dia
- [ ] `crates/core/src/competitions/calendar.rs` -- aplicar exclusão de clubes Conmebol das copas regionais mantendo slots continentais vazios até 0.5 -- atender contrato entre marcos 0.1 e 0.5
- [ ] `crates/engine/src/views/calendar.rs` -- expor calendário integrado filtrado por clube e competição -- alimentar tela de calendário

**Acceptance Criteria:**
- Given janelas do pack (estaduais jan–mar com até 11 datas, 12 no Paulista; Série A a partir de 28/01; Série B 21/03; C/D 05/04; regionais 25/03–07/06; Copa do Brasil no meio de semana até dezembro), when a temporada é montada, then cada rodada recebe uma única data, nenhum clube joga duas vezes no mesmo dia e competições distintas respeitam datas separadas conforme o pack.
- Given ano com Copa do Mundo ou clubes classificados para Conmebol antes do 0.5, when o calendário é gerado, then a Série A pausa enquanto a Série B continua (via flag do pack), e clubes da Conmebol ficam fora das regionais com as datas continentais vazias.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O alocador mantém um mapa ordenado `BTreeMap<Date, BTreeSet<ClubId>>` e percorre as competições em ordem determinística de prioridade definida no pack. Slots marcados como `continental_date` ou `world_cup_window` bloqueiam apenas as competições com a respectiva flag ativa.

```rust
pub struct ScheduleWindow {
    pub start: Date, pub end: Date, pub slot_kind: SlotKind,
    pub world_cup_pause: bool, pub exclude_continental_from_regional: bool,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core competitions::calendar` -- expected: zero colisões `(ClubId, Date)` em temporada padrão e ano de Copa do Mundo
- `cargo test -p uaifoot-pack validate` -- expected: calendário com janelas insuficientes é rejeitado com erro explícito
