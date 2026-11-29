---
title: "Story 6.1: App nas duas plataformas com GameClient"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-6-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem uma fronteira única entre a interface React e os hosts desktop e web, telas acabam acopladas a Tauri ou Worker, quebrando a paridade e dificultando testes de contrato.

**Approach:** Definir a interface `GameClient` (`jogo`, `saves`, `settings`) implementada por `TauriClient` e `WorkerClient`, trafegando a mesma string JSON do `uaifoot-engine` com tipos gerados em `bindings.ts`.

## Boundaries & Constraints

**Always:**
- UI em `app/ui` (React 19.3, TypeScript `strict`, Vite 8 com `base: './'`, TanStack Router/Query) comunica apenas via `src/client/GameClient.ts`.
- DTOs seguem `serde_json` em `camelCase`, enums `tag = "type", content = "data"`, `u64` como string, `Money(i64)` em centavos `< 2^53`, mapas como pares e `None` → `null`.
- `app/ui/src/bindings.ts` é gerado por `specta`/`specta-typescript` (`cmd_bindings.rs`) e validado no CI.
- Motor no desktop roda em `engine_thread.rs` fora da thread de UI; na web, `uaifoot-web` (`wasm32` single-thread) roda em `worker.ts`.

**Never:**
- Importar `@tauri-apps/*`, `worker.ts`, `localStorage` ou IndexedDB em `src/screens/*` ou componentes de UI (bloqueado por lint).
- Recalcular regras de jogo ou formatar DTOs divergentes nos adaptadores de transporte.
- Fazer `fetch` externo ou habilitar `unsafe_code` nos crates Rust.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Contrato de View idêntico | Mesma sessão inicial em `TauriClient` e `WorkerClient` | Strings JSON byte-a-byte equivalentes para mesma `View` | Falha explícita no teste de contrato |
| Abertura na rota Sobre | Sessão ativa ou tela inicial em web e desktop | Exibe versão do app e `pack_id` ativo | Exibe fallback `sem-pack` tipado |
| Bindings desatualizados | Alteração em DTO de `uaifoot-engine` sem regenerar `bindings.ts` | CI falha na checagem de diff após `uaifoot bindings` | Erro de build no CI |
| Falha no transporte/Worker | Erro retornado por `invoke` ou `postMessage` | `GameClient` rejeita com erro tipado traduzível via i18n | Toast/tela de erro sem crash da UI |

</frozen-after-approval>

## Code Map

- `app/ui/src/client/GameClient.ts` -- contrato único `GameClient` com grupos `jogo`, `saves` e `settings`
- `app/ui/src/client/TauriClient.ts` -- adaptador desktop via `@tauri-apps/api/core` (`invoke`)
- `app/ui/src/client/WorkerClient.ts` -- adaptador navegador via `postMessage` para `worker.ts`
- `app/ui/src/client/worker.ts` -- host Web Worker carregando `crates/web` (`uaifoot-web`)
- `app/ui/src/bindings.ts` -- definições TypeScript geradas por `specta`/`specta-typescript`
- `app/ui/src/screens/sobre/SobreScreen.tsx` -- rota Sobre exibindo versão do app e `pack_id`
- `app/src-tauri/src/{commands.rs, engine_thread.rs, lib.rs}` -- comandos Tauri e thread dedicada ao `uaifoot-engine`
- `crates/cli/src/cmd_bindings.rs` -- subcomando gerador de `bindings.ts`
- `crates/engine/src/dto.rs` -- contrato `serde_json` + `specta::Type` das Views e comandos

## Tasks & Acceptance

**Execution:**
- [ ] `app/ui/package.json` & `app/ui/vite.config.ts` -- configurar React 19, TS `strict`, Vite 8 (`base: './'`), TanStack Router/Query e regra ESLint bloqueando imports de host/storage em `src/screens/*` -- garantir isolamento de plataforma
- [ ] `crates/engine/src/dto.rs` & `crates/cli/src/cmd_bindings.rs` -- exportar DTOs com `specta` e gerar `app/ui/src/bindings.ts` -- manter contrato único sem deriva
- [ ] `app/ui/src/client/{GameClient.ts, TauriClient.ts, WorkerClient.ts, worker.ts}` -- implementar os dois transportes repassando JSON fiel do engine -- viabilizar paridade desktop/web
- [ ] `app/src-tauri/src/{engine_thread.rs, commands.rs}` & `crates/web/src/lib.rs` -- expor sessão síncrona fora da thread de UI nas duas plataformas -- evitar travamento da UI
- [ ] `app/ui/src/screens/sobre/` & `app/ui/src/__tests__/contract.test.ts` -- implementar rota Sobre e teste comparando JSON entre `TauriClient` mock/host e `WorkerClient` -- validar AC de contrato e lint

**Acceptance Criteria:**
- Given `app/ui` e `app/src-tauri`, when o app abre no navegador ou no desktop, then toda tela consome apenas `GameClient` (`jogo`, `saves`, `settings`), com regra de lint proibindo imports de `@tauri-apps/*`, Worker, `localStorage` e IndexedDB em `src/screens/*`.
- Given uma mesma `View` serializada pelo `uaifoot-engine`, when carregada via `TauriClient` e `WorkerClient`, then ambos entregam a mesma string JSON compatível com `bindings.ts`, e o CI valida `bindings.ts` e compila Tauri em Linux e Windows.
- Given a rota Sobre, when aberta nas duas plataformas, then exibe a versão do app e o `pack_id` ativo.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Manter a serialização JSON dentro do Rust (`uaifoot-engine` e `uaifoot-web`) garante que números `u64`, `Money(i64)` e variantes `tag = "type", content = "data"` nunca sofram coerção no JavaScript antes do consumo tipado.

```ts
export interface GameClient {
  jogo: { newGame(cfg: NewGameRequest): Promise<void>; send(cmd: UserCommand): Promise<void>; view<K extends ViewKey>(key: K): Promise<ViewMap[K]>; };
  saves: { list(): Promise<SaveSlotMeta[]>; load(id: string): Promise<void>; exportBytes(id: string): Promise<Uint8Array>; };
  settings: { get(): Promise<AppSettings>; set(next: AppSettings): Promise<void>; };
}
```

## Verification

**Commands:**
- `cargo run -p uaifoot-cli -- bindings --check` -- expected: `bindings.ts` sincronizado sem diff
- `pnpm --dir app/ui lint && pnpm --dir app/ui test` -- expected: 0 violações de fronteira e teste de contrato JSON verde
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: build limpo sem `unsafe` ou warnings
