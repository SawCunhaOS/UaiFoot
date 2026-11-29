---
title: "Story 4.3: Eventos, prioridade e feed"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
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
