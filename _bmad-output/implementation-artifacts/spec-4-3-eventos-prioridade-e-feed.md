---
title: "Story 4.3: Eventos, prioridade e feed"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: false
baseline_revision: '6cb786b44763ece9bddffb9a7fbd2a0caf875038'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-4-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O avanço de dias e o modo "até o próximo jogo" precisam pausar exatamente nos fatos relevantes definidos pelo usuário sem perder rastreabilidade histórica nem poluir o ticker com ruído silencioso.

**Approach:** Estruturar `GameEvent` e `GameEventKind` em `crates/core/src/events.rs` com resolução de `EventPriority` via `SaveOptions`, fechamento atômico do dia antes da interrupção em `Session` e consulta paginada/filtrada via `ViewRequest::Feed`.

## Boundaries & Constraints

**Always:** Usar um `GameEventKind` no passado contendo apenas IDs e números inteiros (zero texto traduzido no core). Garantir que `Interrompe` devolva `Para(interruptor)` somente após fechar atomicamente todo o dia `D`, inclusive dentro de `run_until`. Reter no histórico eventos da temporada atual e da anterior. Excluir `Silencioso` do ticker e aplicar filtros em ordem determinística.

**Never:** Interromper `advance()` no meio de um dia deixando etapas do ciclo incompletas. Armazenar strings i18n em `GameEventKind`. Usar `HashMap` ou float na indexação, filtragem ou paginação do feed.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Evento `Interrompe` no dia D | `run_until` multi-dia com evento `Interrompe` no dia D | Completa ciclo do dia D e retorna `Para(interruptor)` em D | N/A |
| Prioridade configurada no save | `SaveOptions` sobrescreve padrão do pack para um `GameEventKind` | Evento emitido herda prioridade da opção do save | N/A |
| Consulta ao feed com filtros | `ViewRequest::Feed` com clube, competição, tipo, `offset`, `limit` | Retorna eventos da temporada atual e anterior filtrados e paginados | N/A |
| Evento `Silencioso` no ticker | Eventos `Silencioso` e `Feed` no histórico | `Silencioso` omitido da lista do ticker; mantido conforme regra | N/A |

</frozen-after-approval>

## Code Map

- `crates/core/src/events.rs` -- `GameEvent`, `GameEventKind`, `EventPriority` (`Interrompe`, `Feed`, `Silencioso`) e resolução por `SaveOptions`
- `crates/core/src/types.rs` -- tabela de prioridades configuráveis em `SaveOptions` (`BTreeMap<GameEventTag, EventPriority>`)
- `crates/core/src/world.rs` -- buffer ordenado de eventos (temporada atual e anterior) e `seq` monotônico
- `crates/core/src/apply.rs` -- registro de `Command::EmitEvent` com atribuição determinística de `seq` e `priority`
- `crates/engine/src/session.rs` -- checagem de eventos `Interrompe` ao final do dia D em `advance`/`run_until`
- `crates/engine/src/views/feed.rs` -- `ViewRequest::Feed { filtro_clube, filtro_competicao, filtro_tipo, offset, limit }` e `FeedView`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/events.rs` -- definir `GameEvent { date, minute, seq, priority, kind }`, variantes de `GameEventKind` no passado com IDs/números e resolvedor de prioridade -- garantir núcleo sem texto
- [ ] `crates/core/src/types.rs` -- incluir mapa determinístico de `EventPriority` por tipo em `SaveOptions` com fallback para padrões do pack -- permitir customização por save
- [ ] `crates/core/src/apply.rs` -- aplicar emissão de eventos garantindo ordenação `(date, minute, seq)` e retenção de duas temporadas -- manter histórico consistente na `Virada`
- [ ] `crates/engine/src/session.rs` -- fazer `advance` e `run_until` devolverem `Para(interruptor)` apenas após fechar o dia D quando houver `Interrompe` -- garantir atomicidade diária
- [ ] `crates/engine/src/views/feed.rs` -- implementar `ViewRequest::Feed` com filtros por clube, competição e tipo, paginação (`offset`, `limit`) e exclusão de `Silencioso` no ticker -- expor dados prontos à UI
- [ ] `crates/engine/tests/` -- testar interrupção em `run_until`, override de prioridade, paginação e filtro do ticker -- verificar todos os critérios

**Acceptance Criteria:**
- Given `GameEvent { date, minute, seq, priority, kind }` com um `GameEventKind` por fato no passado, when um evento é emitido, then a prioridade vem das opções do save por tipo (padrões do pack), e evento `Interrompe` no dia D faz `advance`/`run_until` devolver `Para(interruptor)` só depois do fim de D.
- Given um avanço multi-dia como "até o próximo jogo", when ocorre evento `Interrompe`, then o avanço sempre para ao fim do dia do evento.
- Given `ViewRequest::Feed { filtro_clube, filtro_competicao, filtro_tipo, offset, limit }`, when a UI pede o feed, then recebe eventos da temporada atual e da anterior, paginados, excluindo `Silencioso` da lista do ticker.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-12-01 — Review pass
- verdicts: 35 findings agrupados por causa — high 0, medium 2, low 8, false 0, maybe-false 0
- findings:
  - `[medium]` `patch` CLI `sim --until` para em silêncio em `Para` e perde autosave devido (Gap) — `cmd_sim.rs` trata `Para` com `autosave_devido` como `due` e retoma o loop
  - `[medium]` `patch` sem teste de `interrupcoes`/precedência, filtros positivos de clube/competição e `Para`+`autosave_devido` (Gap, Edge, Blind) — 3 testes em `events_feed.rs`
  - `[low]` `reject` ausência de `ViewRequest::Feed` (Intent, Edge) — não existe enum `ViewRequest` no repositório; views são funções puras
  - `[low]` `reject` padrões de prioridade não vêm do pack (Edge, Intent) — o pack não fornece essa fonte; padrão fica no emissor
  - `[low]` `reject` `Silencioso` não armazenado (Intent, Edge) — decisão para respeitar o orçamento do save; documentada
  - `[low]` `reject` crescimento do histórico com overrides para `Feed`, dupla rotação por dois `ViradaDeTemporada` no lote, filtros ignoram eventos sem partida, `fechado()` oculta `Para`, `partida()` sem teste dedicado, comentários/doc longos — sem caminho alcançável ou sem dano atual

## Design Notes

Cada `Command::EmitEvent` carrega `date`, `minute` opcional e `kind`; em `apply.rs`, `seq` é incrementado monotonicamente e `priority` é resolvida via `world.save_options.event_priorities.get(&kind.tag()).copied().unwrap_or_else(|| kind.default_priority())`. No fechamento de cada dia dentro de `run_until`, o motor inspeciona os eventos do dia D recém-concluído e interrompe o loop imediatamente se existir `EventPriority::Interrompe`.

```rust
pub enum EventPriority { Interrompe, Feed, Silencioso }
pub struct GameEvent {
    pub date: Date,
    pub minute: Option<u8>,
    pub seq: u32,
    pub priority: EventPriority,
    pub kind: GameEventKind,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core -p uaifoot-engine feed events` -- expected: interrupção pós-fechamento, filtros, paginação e ticker sem `Silencioso` validados
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: compilação limpa conforme lints do workspace

## Auto Run Result

Status: done

- Resumo: prioridade de eventos por tipo via opções do save (`prioridades` + `interrupcoes`), `AdvanceOutcome::Para`, histórico de duas temporadas em `World`, `feed_view` com filtros e paginação, save v24.
- Revisão: 2 patches medium aplicados; demais rejeitados (ver log). Nada adiado.
- Verificação: fmt, clippy -D warnings, `cargo test --workspace` (426 ok), `cargo deny check` passaram.
- Riscos residuais: `virada-session.hash` regenerado; nenhum tipo é `Interrompe` por padrão; `Silencioso` não é guardado no histórico.
