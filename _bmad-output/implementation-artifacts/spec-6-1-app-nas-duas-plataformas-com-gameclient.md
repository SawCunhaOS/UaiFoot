---
title: "Story 6.1: App nas duas plataformas com GameClient"
type: 'feature'
created: '2026-11-29'
status: 'done'
baseline_revision: 'cb360ecf169494d6d22a557a9e3c25ffc58f91c1'
followup_review_recommended: true
deferred:
  - summary: >-
      Sessão real de jogo (new_game, send e saves persistidos) permanece delegada às Stories 6.6, 6.12 e 6.13.
    evidence: |-
      Ambos os hosts validam DTOs e serializam views canônicas via uaifoot_engine::dto, mas carregamento de pack e persistência pertencem às stories dedicadas do Épico 6.
    location: >-
      app/src-tauri/src/engine_thread.rs
    severity: medium
  - summary: >-
      Persistência de tema/escala no ThemeProvider e tradução i18n detalhada de erros/recuperação de Worker ficam para Stories 6.14 e 6.16.
    evidence: |-
      GameClient.settings.set e GameClientError.code já estão expostos; a integração de tela de configurações e recuperação de pânico pertence às Stories 6.14 e 6.16.
    location: >-
      app/ui/src/theme/ThemeProvider.tsx
    severity: low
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
- [x] `app/ui/package.json` & `app/ui/vite.config.ts` -- configurar React 19, TS `strict`, Vite 8 (`base: './'`), TanStack Router/Query e regra ESLint bloqueando imports de host/storage em `src/screens/*` -- garantir isolamento de plataforma
- [x] `crates/engine/src/dto.rs` & `crates/cli/src/cmd_bindings.rs` -- exportar DTOs com `specta` e gerar `app/ui/src/bindings.ts` -- manter contrato único sem deriva
- [x] `app/ui/src/client/{GameClient.ts, TauriClient.ts, WorkerClient.ts, worker.ts}` -- implementar os dois transportes repassando JSON fiel do engine -- viabilizar paridade desktop/web
- [x] `app/src-tauri/src/{engine_thread.rs, commands.rs}` & `crates/web/src/lib.rs` -- expor sessão síncrona fora da thread de UI nas duas plataformas -- evitar travamento da UI
- [x] `app/ui/src/screens/sobre/` & `app/ui/src/__tests__/contract.test.ts` -- implementar rota Sobre e teste comparando JSON entre `TauriClient` mock/host e `WorkerClient` -- validar AC de contrato e lint

**Acceptance Criteria:**
- Given `app/ui` e `app/src-tauri`, when o app abre no navegador ou no desktop, then toda tela consome apenas `GameClient` (`jogo`, `saves`, `settings`), com regra de lint proibindo imports de `@tauri-apps/*`, Worker, `localStorage` e IndexedDB em `src/screens/*`.
- Given uma mesma `View` serializada pelo `uaifoot-engine`, when carregada via `TauriClient` e `WorkerClient`, then ambos entregam a mesma string JSON compatível com `bindings.ts`, e o CI valida `bindings.ts` e compila Tauri em Linux e Windows.
- Given a rota Sobre, when aberta nas duas plataformas, then exibe a versão do app e o `pack_id` ativo.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-12-02 — Review pass
- verdicts: 15 findings — high 1, medium 9, low 3, false 2, maybe-false 0
- findings:
  - `[high]` `[patch]` `.github/workflows/ci.yml` (`desktop` job) sem `app/ui/dist` antes de compilar `app/src-tauri` — adicionado `mkdir -p app/ui/dist` no job `desktop`.
  - `[medium]` `[patch]` `app/src-tauri/src/commands.rs` com handlers síncronos bloqueando a thread principal — convertidos para `async fn` com `tauri::async_runtime::spawn_blocking`.
  - `[medium]` `[patch]` `crates/web/src/lib.rs` mapeando erros de domínio para `WebError::Serializacao` — adicionada variante `WebError::Estado` mapeada para `'engine'` e `SyntaxError` mapeado para `'serialization'`.
  - `[medium]` `[patch]` `app/ui/src/client/worker.ts` sem `default` em `fallbackViewJson`/`handleRequest` e sem validação em `settings_set_json` — adicionados `default` throws, validação de `AppSettings` e testes em `src/__tests__/worker.test.ts`.
  - `[medium]` `[patch]` `app/ui/src/client/TauriClient.ts` sem validação de tipo em `saves.exportBytes` — adicionado guard lançando `GameClientError('invalid_response', ...)`.
  - `[medium]` `[patch]` `app/ui/src/client/WorkerClient.ts` sem `try/catch` em `postMessage` nem listener `messageerror` — adicionados tratamento de erro com limpeza de `pending` e listener `messageerror`.
  - `[medium]` `[patch]` `app/ui/eslint.config.js` sem `Worker` em `no-restricted-properties` e padrão `../*/*` em `src/screens/**` — regras reforçadas.
  - `[medium]` `[patch]` `crates/cli/src/cmd_bindings.rs` aceitando `--check` como caminho de `--out` e sem testes de `parse`/`run` — corrigido parser e adicionados testes de geração, CRLF, drift e arquivo ausente.
  - `[medium]` `[patch]` `crates/engine/src/dto.rs` com `font_scale` anotado como `i32`, `MoneyCents` sem validação `< 2^53` e `upcoming_matches` contando jogos encerrados — corrigidos DTOs, regenerado `bindings.ts` e adicionados testes.
  - `[medium]` `[patch]` Cobertura de testes de payloads/args em `contract.test.ts` e comandos IPC nos hosts Rust (`engine_thread.rs` e `crates/web/src/lib.rs`) — testes adicionados.
  - `[medium]` `[defer]` Sessão ativa real (`new_game`/`send`/saves persistidos) nos hosts — escopo explícito das Stories 6.6, 6.12 e 6.13.
  - `[low]` `[defer]` Persistência de tema no `ThemeProvider.tsx` e tradução i18n de `GameClientError.code` / recriação de Worker após pânico — escopo das Stories 6.14 e 6.16.
  - `[low]` `[reject]` `app_version` lida de `uaifoot-engine` — todos os crates do workspace compartilham `version.workspace = true`.
  - `[false]` `[reject]` Ausência de `bindings.ts` validado no CI — `.github/workflows/ci.yml` executa `cargo run --locked -p uaifoot-cli -- bindings --check`.
  - `[false]` `[reject]` Suposta deriva entre `TauriClient` e `WorkerClient` — ambos repassam o JSON canônico produzido por `uaifoot_engine::dto`.

## Auto Run Result

- **Resumo:** Contrato `GameClient` (`jogo`, `saves`, `settings`) implementado ponta a ponta entre `app/ui`, `app/src-tauri` (thread dedicada + comandos `async`) e `crates/web` (`wasm32` + `worker.ts`), com DTOs canônicos em `uaifoot-engine::dto`, geração de `app/ui/src/bindings.ts` via `uaifoot bindings [--check]`, regras ESLint de isolamento e jobs de CI (`bindings --check`, `ui`, `desktop`).
- **Arquivos alterados:** `Cargo.toml`, `Cargo.lock`, `deny.toml`, `.github/workflows/ci.yml`, `crates/engine/{Cargo.toml,src/dto.rs}`, `crates/cli/{Cargo.toml,src/main.rs,src/cmd_bindings.rs}`, `crates/web/src/{lib.rs,panic_guard.rs}`, `app/src-tauri/{Cargo.lock,src/{commands.rs,engine_thread.rs,lib.rs}}`, `app/ui/{eslint.config.js,src/bindings.ts,src/client/{GameClient.ts,TauriClient.ts,WorkerClient.ts,types.ts,worker.ts},src/__tests__/{contract.test.ts,worker.test.ts,shell-shortcuts.test.tsx,theme.test.tsx}}`.
- **Review findings:** 10 patches aplicados (1 `high`, 9 `medium`), 2 deferidos (`6.6`/`6.12`/`6.13`/`6.14`/`6.16`), 3 rejeitados (1 `low`, 2 `false`).
- **Follow-up review recommendation:** `true` (1 `high` e 9 `medium` corrigidos nesta passagem; risco residual: paridade de sessão ativa será exercitada ponta a ponta na Story 6.6).
- **Verificação:** `cargo run -p uaifoot-cli -- bindings --check`, `pnpm --dir app/ui lint && typecheck && test && build` (69/69), `cargo clippy -p uaifoot-engine -p uaifoot-cli -p uaifoot-web --all-targets -- -D warnings`, `cargo clippy --manifest-path app/src-tauri/Cargo.toml --all-targets -- -D warnings`, `cargo test` em `uaifoot-engine` (16/16), `uaifoot-cli` (8/8), `uaifoot-web` (5/5) e `uaifoot-desktop` (4/4).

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
