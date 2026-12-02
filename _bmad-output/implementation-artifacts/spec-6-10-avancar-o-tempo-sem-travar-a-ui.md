---
title: "Story 6.10: Avançar o tempo sem travar a UI"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: false
baseline_revision: 'e9d9065ea4dd978738f720b58354a8cd7342f3af'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-6-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Avançar vários dias até o próximo jogo na thread principal congelaria animações e impediria cancelamento, enquanto urgências ou autosaves precisam de coordenação limpa entre motor, host e UI.

**Approach:** Orquestrar `engine::run_until` no `engine_thread.rs` (desktop) e no Web Worker `worker.ts` (web) via `GameClient.jogo.runUntil` e `useAdvance.ts`, mostrando `ProgressModal` cancelável entre dias, invalidando TanStack Query por dia, bloqueando com urgentes e gravando autosaves em paralelo sem pausar.

## Boundaries & Constraints

**Always:** Executar `run_until` fora da thread de renderização; permitir cancelar entre dias sem corromper o dia corrente; invalidar queries do TanStack Query ao término de cada dia avançado; bloquear botão Avançar exibindo o motivo quando houver urgentes pendentes; navegar automaticamente para a Caixa de entrada em `Para(interruptor)`; gravar autosave em segundo plano quando `autosave_devido = true` sem pausar o avanço e exibir `ToastBanner` discreto.

**Never:** Executar simulação na thread de UI, ignorar `urgentPendingCount > 0`, permitir segundo avanço concorrente ou pausar o fluxo para esperar I/O síncrono de autosave no meio da semana.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Avanço até próximo jogo | 0 urgentes, `Target::NextMatch` | `ProgressModal` mostra data/etapa, invalida queries por dia e para no dia do jogo | N/A |
| Cancelamento pelo usuário | Clique em Cancelar ou `Esc` durante multi-dia | Para limpo após fechar o dia corrente e atualiza UI na nova data | N/A |
| Bloqueio por urgente | `urgentPendingCount > 0` | Botão Avançar desabilitado com tooltip/rótulo informando pendências | N/A |
| Interruptor e autosave | `Para(interruptor)` + `autosave_devido = true` | Navega para `/inbox`, dispara gravação assíncrona e exibe toast discreto | Toast de erro se disco/IDB falhar |

</frozen-after-approval>

## Code Map

- `crates/engine/src/lib.rs` -- `engine::run_until` retornando `AdvanceStepResult` (`Continue`, `Paused(InterruptReason)`, `MatchReady`) e flag `autosave_devido`
- `app/src-tauri/src/engine_thread.rs` -- loop assíncrono de `run_until` emitindo eventos de progresso por dia e despachando autosave para `io_thread.rs`
- `app/ui/src/client/worker.ts` -- loop equivalente no Web Worker postando progresso por dia e salvando no `idbStorage.ts`
- `app/ui/src/api/useAdvance.ts` -- hook de avanço (1 dia / até próximo jogo), cancelamento entre dias e invalidação TanStack Query
- `app/ui/src/layouts/AppShell.tsx` -- botão Avançar, menu dropdown, estado bloqueado com motivo e atalho `Espaço`
- `app/ui/src/components/ProgressModal.tsx` e `ToastBanner.tsx` -- barra de progresso com cancelamento e aviso discreto de autosave

## Tasks & Acceptance

**Execution:**
- [x] `crates/engine/src/lib.rs` e `app/src-tauri/src/engine_thread.rs` -- garantir sinalização por dia de `run_until`, suporte a cancelamento entre dias e disparo de autosave para `io_thread.rs` -- cumprir FR-8 e NFR-1
- [x] `app/ui/src/client/worker.ts` -- replicar emissão de progresso diário, cancelamento e autosave assíncrono no `WorkerClient` -- garantir paridade web/desktop
- [x] `app/ui/src/api/useAdvance.ts` -- invalidar queries por dia, bloquear avanço com urgentes, redirecionar para `/inbox` em `Para(interruptor)` e mostrar `ToastBanner` em `autosave_devido` -- manter UI sempre responsiva
- [x] `app/ui/src/__tests__/advance.test.tsx` -- testar avanço 1 dia / próximo jogo, cancelamento entre dias, bloqueio por urgente, redirecionamento e toast de autosave -- validar comportamento completo

**Acceptance Criteria:**
- Given o botão Avançar e seu menu (dia a dia / até o próximo jogo), when o usuário avança, then o host roda `engine::run_until` fora da thread de renderização, a UI mostra progresso com cancelamento entre dias, invalida TanStack Query a cada dia, bloqueia o botão com motivo se houver urgentes e navega à Caixa de entrada em `Para(interruptor)`.
- Given `autosave_devido = true` ao fechar um dia, when a gravação ocorre, then o host salva sem pausar o jogo e exibe um toast discreto.

## Implementation Notes

- Um dia por chamada: `dto::advance_step` roda `engine::run_until` ate `data + 1`; o laco (parada no jogo, cancelamento entre dias) fica em `useAdvance.ts`, igual para `TauriClient` e `WorkerClient`. Nao ha eventos de progresso emitidos pelo host nem o tipo `AdvanceEvent`.
- Autosave: `useAdvance` chama `jogo.autosave()` sem esperar; no desktop `GameSession::autosave_snapshot` zera contador/log na thread do motor e a `io_thread` comprime e grava; na web, um unico slot `autosave-1`.
- A rota da Caixa de entrada e `/caixa-entrada` (a matriz diz `/inbox`).
- Se a gravacao do autosave falhar, contador e log ja foram zerados: a proxima tentativa sai no proximo intervalo.

## Spec Change Log

## Review Triage Log

### 2026-12-02 — Review pass
- verdicts: 10 achados (agrupados por causa raiz; 4 camadas) — high 0, medium 7, low 3, false 0, maybe-false 0
- findings:
  - `[medium]` `[patch]` Passo `blocked` encerra em silêncio e não tem teste (motor nem UI); regressão geraria laço sem fim — Levar à caixa de entrada com aviso e testar.
  - `[medium]` `[patch]` Toasts de autosave se perdem em fim de temporada/demissão; autosave devido é descartado se outro está em voo; sucesso tardio sobrescreve toast de erro — 3 camadas.
  - `[medium]` `[patch]` Erro de `advanceStep` mostra texto cru do motor e não tem teste — Mensagem traduzida; detalhe só no log.
  - `[medium]` `[patch]` Atalhos globais continuam ativos sob o `ProgressModal` — Suspender enquanto o modal está aberto.
  - `[medium]` `[patch]` Lacunas de teste: `nextMatch` nulo, ausência de modal no dia a dia (teste não observa), mapeamento `TauriClient`, comando `save_autosave` zerando o contador — Mutações passam despercebidas.
  - `[low]` `[patch]` Plural de `advance.blocked`; botão Cancelar sem estado "cancelando"; toast sem `key` não reinicia o timer; alvo do próximo jogo lido uma só vez — Correções pequenas.
  - `[medium]` `[defer]` Falha de gravação do autosave depois de zerar contador/log (desktop e web); slot único `autosave-1` na web — Exige protocolo de confirmação/rollback e rotação de slots no IndexedDB.
  - `[medium]` `[defer]` Avanços pela tela de Propostas (`avancarDia`) não disparam autosave — Unificar no `useAdvance` em story própria.
  - `[low]` `[defer]` Ordem snapshot vs próximo dia no desktop; foco não volta ao botão Avançar; teclado do menu; demissão se o shell desmontar no meio do passo — Janelas estreitas ou a11y a tratar na 6.18.
  - `[low]` `[reject]` Laço no `useAdvance` em vez de `runUntil` no host; rota `/caixa-entrada` — Desvio documentado nas Implementation Notes; a simulação segue fora da thread de render.

## Design Notes

O protocolo de progresso unificado permite que `TauriClient` e `WorkerClient` entreguem os mesmos eventos ao `useAdvance.ts`:

```ts
export type AdvanceEvent =
  | { type: 'DayAdvanced'; date: string; autosaveDue: boolean }
  | { type: 'Stopped'; reason: 'Done' | 'Cancelled' | 'MatchDay' | 'Interrupt'; route?: '/inbox' | '/fim-temporada' | '/demissao' };
```

## Verification

**Commands:**
- `cargo test -p uaifoot-engine run_until` -- expected: `run_until` respeita interruptores, metas de próximo jogo e `autosave_devido`
- `pnpm --filter @uaifoot/ui test advance` -- expected: suite Vitest de avanço, cancelamento, bloqueio e toast passa

## Auto Run Result

Status: done
Review: 4 camadas em 2026-12-02 (diff restrito aos arquivos de avanço/autosave, pois parte da 6.10 foi commitada junto com 6.15/6.16 em 1e59a8a); triagem no Review Triage Log.
Patches aplicados: passo `blocked` leva à caixa de entrada; toast de autosave sobrevive à navegação e autosave pendente não se perde; erro de avanço traduzido; atalhos suspensos sob o modal; testes faltantes; plural, estado "cancelando", releitura do próximo jogo.
Deferidos: falha de gravação após zerar contador/log, slot único na web, avanços pela tela de Propostas sem autosave, ordem snapshot/dia no desktop, foco e teclado do menu.
Verification: cargo fmt/clippy -D warnings, cargo test --workspace (600 ok), bindings --check, app/src-tauri fmt/clippy/test (26 ok), tsc, eslint, vitest (208 ok). `cargo deny check` falha em advisories (pin-project-lite yanked no lock), pré-existente.
Follow-up review recommended: false.
Residual risks: não testado no app real (desktop/navegador) nem build wasm.
