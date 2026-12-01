---
title: "Story 3.4: Calendário integrado e datas"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
deferred:
  - summary: >-
      Falha de alocação ou vaga curta em tempo de jogo deixa fases sem abrir, em silêncio.
    evidence: |-
      AberturaDeLigas usa agenda_do_mundo(..).unwrap_or_default(); clubes barrados não são descontados no validate; temporadas além do horizonte de 28 anos não são conferidas.
    location: >-
      crates/core/src/competitions/mod.rs
    severity: medium
  - summary: >-
      O conjunto de clubes possíveis é conservador e pode recusar calendários viáveis.
    evidence: |-
      FromOutcome herda todos os clubes da origem e CbfRanking ignora count, inclusive em fases com data fixa; a alocação é gulosa. Deve aparecer no calendário real da Story 3.7.
    location: >-
      crates/core/src/competitions/calendar.rs
    severity: medium
baseline_revision: '05a033029dc630879df353bd0454160d2da6de51'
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
- [x] `crates/rules/src/competition.rs` -- modelar janelas de datas, dias preferenciais (fim de semana/meio de semana), pausas de Copa do Mundo e bloqueio Conmebol -- parametrizar calendário real no pack
- [x] `crates/core/src/competitions/calendar.rs` -- implementar alocador por prioridade de competição e verificação invariante de unicidade `(ClubId, Date)` -- impedir dois jogos no mesmo dia
- [x] `crates/core/src/competitions/calendar.rs` -- aplicar exclusão de clubes Conmebol das copas regionais mantendo slots continentais vazios até 0.5 -- atender contrato entre marcos 0.1 e 0.5
- [x] `crates/engine/src/views/calendar.rs` -- expor calendário integrado filtrado por clube e competição -- alimentar tela de calendário

**Acceptance Criteria:**
- Given janelas do pack (estaduais jan–mar com até 11 datas, 12 no Paulista; Série A a partir de 28/01; Série B 21/03; C/D 05/04; regionais 25/03–07/06; Copa do Brasil no meio de semana até dezembro), when a temporada é montada, then cada rodada recebe uma única data, nenhum clube joga duas vezes no mesmo dia e competições distintas respeitam datas separadas conforme o pack.
- Given ano com Copa do Mundo ou clubes classificados para Conmebol antes do 0.5, when o calendário é gerado, then a Série A pausa enquanto a Série B continua (via flag do pack), e clubes da Conmebol ficam fora das regionais com as datas continentais vazias.

## Implementation Notes

- Pack: `CompetitionDef.{window, world_cup_pause, exclude_continental}`, `Calendario.{conmebol, continental_reserve, world_cup_windows}`; `datas` vazia numa fase = alocada na `window`. `FORMAT_VERSION` 17.
- Flags ficam na competicao (valem tambem para datas fixas), nao em `ScheduleWindow` como no esboco das Design Notes. Prioridade = ordem de `calendario.competicoes`.
- `agendar` (core) e usado por `pack validate`, pelo ciclo (`AberturaDeLigas`) e pela `calendar_view`; clubes sao `id`s de pack. `cycle.rs` nao precisou mudar.
- Conflito usa os clubes *possiveis* de cada fase (conservador); datas fixas que colidem agora sao recusadas (dois testes antigos ajustados).

## Spec Change Log

## Review Triage Log

### 2026-12-01 — Review pass
- verdicts: 36 findings — high 0, medium 18, low 16, false 2, maybe-false 0
- findings:
  - `[medium]` `[defer]` Blind: erro de alocação engolido no ciclo — o validate barra antes; falta propagar em execução.
  - `[medium]` `[defer]` Blind: exclusão Conmebol pode esvaziar uma entrada.
  - `[medium]` `[defer]` Blind: conjunto de clubes possíveis largo demais.
  - `[low]` `[reject]` Blind: descanso só dentro da fase — o intent exige apenas datas distintas.
  - `[low]` `[reject]` Blind: preferência de dia cai por inteiro — preferência é flexível; ajuste por rodada adiciona lógica.
  - `[low]` `[reject]` Blind: origem com janela ignora dependente de data fixa — o erro é explícito no validate.
  - `[low]` `[reject]` Blind: check_capacity sem teto e incompleto — pack irrealista; teto adiciona regra.
  - `[medium]` `[patch]` Blind: View lista rodadas que nunca serão jogadas — fases perdidas são omitidas; teste.
  - `[medium]` `[patch]` Blind: comportamento da View sem teste — asserções adicionadas.
  - `[low]` `[reject]` Blind: listas do calendário validadas só em parte — duplicata é cosmética.
  - `[low]` `[reject]` Blind: nenhum dado distribuído usa o calendário — Story 3.7.
  - `[medium]` `[patch]` Gap: clubes barrados só testados pelo ranking — FromOutcome e StateQualifiers cobertos.
  - `[medium]` `[patch]` Gap: rodadas pendentes, eliminação e filtro de mês sem asserção — cobertos.
  - `[medium]` `[patch]` Gap: amistosos sem teste — recusa no build e janela que os evita.
  - `[medium]` `[patch]` Gap: fase fixa antes da origem com janela sem teste — caso adicionado.
  - `[medium]` `[patch]` Gap: grupos e ida e volta com janela nunca alocados — teste ponta a ponta.
  - `[medium]` `[patch]` Gap: origens encadeadas e exclusão no alocador sem teste — caso adicionado.
  - `[low]` `[patch]` Gap: preferência de fim de semana sem asserção — adicionada.
  - `[low]` `[patch]` Gap: recusas novas sem caso negativo — adicionadas.
  - `[medium]` `[patch]` Gap: View mostra fase que não abrirá — corrigido.
  - `[medium]` `[defer]` Gap: conjuntos largos recusam packs de data fixa antes válidos.
  - `[medium]` `[defer]` Edge: vagas curtas por clubes barrados.
  - `[medium]` `[defer]` Edge: fases de data fixa com clubes disjuntos recusadas.
  - `[low]` `[reject]` Edge: piso encadeado ignora min_gap_days — o intent exige apenas datas distintas.
  - `[medium]` `[patch]` Edge: View lista fase não aberta com data passada — corrigido.
  - `[low]` `[reject]` Edge: pack com muitos anos trava a validação — irrealista.
  - `[low]` `[reject]` Edge: reserva continental repetida — cosmético.
  - `[low]` `[reject]` Intent: 2027 só em teste sintético — Story 3.7.
  - `[medium]` `[defer]` Intent: falha antes da temporada só no validate — mesmo item do erro engolido.
  - `[low]` `[reject]` Intent: garantia no planejador, não no apply — emissor único e interno.
  - `[medium]` `[defer]` Intent: clubes possíveis sem retrocesso — mesmo item do conjunto largo.
  - `[low]` `[reject]` Intent: dia da semana é preferência — leitura compatível com o pack.
  - `[false]` `[reject]` Intent: reserva continental depende da lista — o intent reserva datas para classificados Conmebol.
  - `[low]` `[reject]` Intent: pausa só nas janelas do pack — dados vêm do pack.
  - `[false]` `[reject]` Intent: datas fixas em conflito agora são recusadas — é o comportamento pedido.
  - `[low]` `[reject]` Intent: final da copa em dezembro não imposta — a janela é dado do pack.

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

## Auto Run Result

Status: done

**Resumo:** alocador de calendário por janelas do pack, sem dois jogos do mesmo clube no dia, com pausa de Copa, exclusão e reserva Conmebol, validação de capacidade no pack e View de agenda.

**Arquivos principais:**
- `crates/rules/src/competition.rs` — janelas, flags e campos do calendário.
- `crates/core/src/competitions/calendar.rs` (+ testes) — alocador e `CalendarError`.
- `crates/core/src/competitions/{mod,knockout,groups}.rs` — abertura pela agenda e clubes barrados.
- `crates/pack/src/validate/calendar.rs` — checagem de capacidade.
- `crates/engine/src/views/calendar.rs` — `calendar_view`.
- `crates/save`, `tests/golden*` — `FORMAT_VERSION` 17 e golden v17.

**Revisão:** patches — 1 ajuste medium na View (omite fases que não abrirão) e testes. Adiados: 2 itens (ver `deferred`). Rejeitados: ver Review Triage Log.

**Revisão de acompanhamento recomendada:** sim. Risco não verificado: o filtro novo de fases encerradas na View entrou como patch sem revisão independente.

**Verificação:** `cargo fmt --check` ok; clippy `-D warnings` sem avisos (um `type_complexity` em teste foi corrigido); `cargo test --workspace` 342 passaram; `competitions::calendar` 6 passaram; `uaifoot-pack validate` 7 passaram; `cargo deny check` ok.

**Riscos residuais:** Windows e WASM não executados localmente; calendário real só em teste sintético (Story 3.7); custo diário da agenda não medido (Story 3.9).
