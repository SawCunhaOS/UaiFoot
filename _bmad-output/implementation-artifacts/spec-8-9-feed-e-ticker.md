---
title: "Story 8.9: Feed e ticker"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-8-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem um fluxo contínuo de notícias filtráveis e um ticker durante o avanço de dias e rodadas, o mundo simulado parece estático e o jogador perde acontecimentos fora do seu clube.

**Approach:** Expor eventos tipados de `GameEvent` via `crates/engine/src/views/feed.rs` e montá-los no catálogo `i18n` com `textRng.ts`, renderizando o feed no Início/página própria, o `FeedTicker.tsx` no rodapé e preferências de prioridade enviadas via `DefinirOpcao`.

## Boundaries & Constraints

**Always:** Montar frases exclusivamente em `app/ui/src/i18n/` com `textRng.ts` a partir de variantes no passado, IDs e inteiros de `GameEvent`; aplicar mudanças de prioridade (`Interrompe | Feed | Silencioso`) somente a partir do dia seguinte via `UserCommand::DefinirOpcao`; excluir eventos `Silencioso` do `FeedTicker.tsx`; tornar cada nome citado clicável para sua ficha ou `PlayerDrawer`; limitar histórico à temporada atual e anterior.

**Never:** Armazenar texto pronto de notícia no `SimState`; disparar eventos `Silencioso` no ticker ou interromper o avanço; mutar opções fora de `ComandosDoUsuario`; usar `localStorage` para regras de prioridade do save.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Feed com filtros combinados | Usuário filtra por clube, competição e tipo | Engine retorna eventos paginados da temporada atual/anterior; nomes abrem fichas correspondentes | N/A |
| Ticker durante avanço | Dias avançam com eventos `Feed` e `Silencioso` | `FeedTicker.tsx` exibe somente `Feed`/`Interrompe` em rotação legível; `Silencioso` nunca aparece | N/A |
| Alteração de prioridade | Usuário muda tipo para `Silencioso` no dia D | UI envia `DefinirOpcao`; alteração é gravada e aplicada somente a partir de D+1 (`DayReport`/`ComandosDoUsuario`) | Erro tipado `options.unknown_event_kind` se tipo inválido |
| Entidade de temporada antiga | Evento cita entidade compactada ou sem página | Nome exibido como texto simples sem quebrar link nem rota | N/A |

</frozen-after-approval>

## Code Map

- `crates/engine/src/views/feed.rs` -- `build_feed_view(&World, &FeedRequest)` filtrando por clube, competição e `GameEventKind` com paginação
- `crates/core/src/{events.rs, command.rs, apply.rs}` -- suporte a prioridade `Interrompe | Feed | Silencioso` agendada para D+1 via `DefinirOpcao`
- `app/ui/src/i18n/pt-BR/feed.json` -- templates de notícias por `GameEventKind` com interpolação determinística via `textRng.ts`
- `app/ui/src/components/FeedTicker.tsx` -- barra de rodapé ligada ao `AppShell` exibindo eventos recentes não silenciosos durante o avanço
- `app/ui/src/screens/inicio/` e rota de feed -- painel compacto no Início, visão completa com filtros e seletor de prioridade por tipo

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/{events.rs, apply.rs}` -- garantir tabela de prioridades por `GameEventKind` em `SimState` com ativação diferida para D+1 ao receber `DefinirOpcao` -- evitar efeito retroativo no mesmo dia
- [ ] `crates/engine/src/views/feed.rs` e `crates/engine/src/dto.rs` -- implementar paginação, filtros (clube, competição, tipo) e stream de eventos recentes para `FeedTicker` -- manter filtragem no engine
- [ ] `app/ui/src/i18n/pt-BR/feed.json` e `app/ui/src/components/FeedTicker.tsx` -- renderizar eventos via `textRng.ts` com links interativos por entidade e ticker sem eventos `Silencioso` -- cumprir `FR-19` e `UX-DR11`
- [ ] `app/ui/src/screens/inicio/` e `crates/core` -- adicionar tela/painel de feed com filtros e controle de prioridade via `DefinirOpcao` -- fechar UX completa
- [ ] `crates/core` e `app/ui/src/__tests__/feed.test.tsx` -- testar ativação em D+1, filtragem, exclusão de `Silencioso` no ticker e links -- cobrir matriz I/O

**Acceptance Criteria:**
- Given a tela de feed (no Início e em página própria), when abre, then lista eventos da temporada atual e anterior montados pelo catálogo i18n com filtros por clube, competição e tipo, onde cada nome citado abre sua ficha, e o `FeedTicker` no rodapé exibe os eventos durante o avanço excluindo sempre os `Silencioso`.
- Given a configuração de prioridade por tipo de evento, when o usuário altera um tipo para `Interrompe`, `Feed` ou `Silencioso`, then a alteração é enviada por `DefinirOpcao` e passa a valer a partir do dia seguinte.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Cada evento carrega apenas tokens estruturados (`EntityRefDto`) para que o formatador React construa links clicáveis sem parsing frágil de string. A fila pendente de mudança de prioridade é aplicada na transição diária antes do próximo `DayReport`.

```rust
pub enum EventPriority { Interrompe, Feed, Silencioso }

pub struct FeedEventDto {
    pub id: String,
    pub date: String,
    pub kind: String,
    pub priority: EventPriority,
    pub seed: String,
    pub refs: Vec<EntityRefDto>,
    pub values: Vec<i64>,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core -p uaifoot-engine feed` -- expected: testes de prioridade D+1, filtragem e DTO de feed passam
- `pnpm --filter @uaifoot/ui test feed` -- expected: testes Vitest de montagem i18n, links clicáveis e exclusão de `Silencioso` no `FeedTicker` passam
