---
title: "Story 6.10: Avançar o tempo sem travar a UI"
type: 'feature'
created: '2026-11-29'
status: 'in-progress'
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
- [ ] `crates/engine/src/lib.rs` e `app/src-tauri/src/engine_thread.rs` -- garantir sinalização por dia de `run_until`, suporte a cancelamento entre dias e disparo de autosave para `io_thread.rs` -- cumprir FR-8 e NFR-1
- [ ] `app/ui/src/client/worker.ts` -- replicar emissão de progresso diário, cancelamento e autosave assíncrono no `WorkerClient` -- garantir paridade web/desktop
- [ ] `app/ui/src/api/useAdvance.ts` -- invalidar queries por dia, bloquear avanço com urgentes, redirecionar para `/inbox` em `Para(interruptor)` e mostrar `ToastBanner` em `autosave_devido` -- manter UI sempre responsiva
- [ ] `app/ui/src/__tests__/advance.test.tsx` -- testar avanço 1 dia / próximo jogo, cancelamento entre dias, bloqueio por urgente, redirecionamento e toast de autosave -- validar comportamento completo

**Acceptance Criteria:**
- Given o botão Avançar e seu menu (dia a dia / até o próximo jogo), when o usuário avança, then o host roda `engine::run_until` fora da thread de renderização, a UI mostra progresso com cancelamento entre dias, invalida TanStack Query a cada dia, bloqueia o botão com motivo se houver urgentes e navega à Caixa de entrada em `Para(interruptor)`.
- Given `autosave_devido = true` ao fechar um dia, when a gravação ocorre, then o host salva sem pausar o jogo e exibe um toast discreto.

## Implementation Notes

## Spec Change Log

## Review Triage Log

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
