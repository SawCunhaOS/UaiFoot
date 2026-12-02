---
title: "Story 6.16: Erros tratados e relatório de bug"
type: 'feature'
created: '2026-11-29'
status: 'done'
baseline_commit: 'e9d9065ea4dd978738f720b58354a8cd7342f3af'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-6-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Falhas inesperadas no motor Rust ou pânicos no Web Worker não podem derrubar a interface em tela branca nem impedir o diagnóstico, pois o autor precisa de artefatos reproduzíveis para investigar bugs de determinismo e carreira.

**Approach:** Capturar erros do motor e pânicos do Worker na camada `GameClient`, exibir mensagem traduzida em `ErrorReportScreen.tsx` e empacotar último autosave, log de replay e logs `tracing` em um `.zip` salvo na pasta de saves (desktop) ou baixado (navegador).

## Boundaries & Constraints

**Always:**
- Converter erros do `uaifoot-engine` e pânicos de `uaifoot-web` em erro estruturado no `GameClient` com chave i18n em `src/i18n/pt-BR/*.json`.
- Manter gravação de log rotativo e do arquivo `.zip` no desktop exclusivamente em `app/src-tauri/src/{io_thread.rs, bug_report.rs}`.
- Incluir no `.zip` exatamente: último autosave `.uaifoot` (se existir), log de replay e log `tracing` (arquivo rotativo no desktop; `log_buffer.rs` em memória na web).
- Garantir acessibilidade AA e foco visível `#4ADE80` em `ErrorReportScreen.tsx`, com botão principal ≥ 44 px.

**Never:**
- Expor stack traces crus sem chave i18n na UI, enviar telemetria automática pela rede (`fetch` externo proibido) ou acessar `std::fs` fora do host desktop.
- Usar `unwrap()`/`expect()`/`panic!()` nos módulos de captura ou empacotamento.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Erro tratado do motor | `EngineError` retornado por `send`/`advance`/`load` | `GameClient` traduz para erro tipado; UI exibe `ErrorReportScreen` com mensagem i18n | N/A |
| Pânico no Web Worker | Pânico capturado por `panic_guard.rs` durante execução WASM | `WorkerClient` rejeita operação, anexa últimos logs de `log_buffer.rs` e exibe `ErrorReportScreen` | Reinício seguro do Worker disponível |
| Exportar relatório no desktop | Usuário aciona "Gerar relatório" com autosave e logs existentes | `bug_report.rs` gera `.zip` via `io_thread.rs` na pasta de saves e retorna caminho | Toast/mensagem com erro de E/S i18n |
| Exportar relatório sem autosave prévio | Erro ocorre antes do primeiro autosave existir | `.zip` é gerado normalmente contendo replay disponível (ou vazio) e logs `tracing` | N/A |

</frozen-after-approval>

## Code Map

- `crates/web/src/panic_guard.rs` -- hook de pânico WASM que registra mensagem e notifica o Worker sem abortar silenciosamente
- `crates/web/src/log_buffer.rs` -- buffer circular em memória para eventos `tracing` na web
- `app/src-tauri/src/bug_report.rs` -- montagem do `.zip` desktop (último autosave + replay + log `tracing` rotativo) gravado via `io_thread.rs`
- `app/src-tauri/src/commands.rs` -- comando Tauri para geração do relatório e exposição de erros estruturados
- `app/ui/src/client/{GameClient.ts, TauriClient.ts, WorkerClient.ts, bugReportZip.ts}` -- normalização de erros/pânicos e montagem do `.zip` para download no navegador
- `app/ui/src/components/ErrorReportScreen.tsx` -- tela acessível de erro tratado e acionamento do relatório

## Tasks & Acceptance

**Execution:**
- [x] `crates/web/src/{panic_guard.rs, log_buffer.rs}` -- implementar hook de pânico e buffer circular de logs `tracing` -- garantir diagnóstico completo em `wasm32`
- [x] `app/src-tauri/src/{bug_report.rs, commands.rs, io_thread.rs}` -- configurar log `tracing` rotativo e gerar `.zip` na pasta de saves via escrita atômica -- respeitar AD-2 e NFR-8
- [x] `app/ui/src/client/{GameClient.ts, TauriClient.ts, WorkerClient.ts, bugReportZip.ts}` -- mapear erros/pânicos para chaves i18n e montar `.zip` no navegador para download -- paridade entre plataformas
- [x] `app/ui/src/components/ErrorReportScreen.tsx` -- renderizar mensagem i18n, botão de gerar relatório e retorno seguro -- cumprir UX-DR44 e contraste AA
- [x] `app/ui/src/__tests__/bugReport.test.ts` e testes Rust em `app/src-tauri` -- cobrir pânico no Worker, geração de `.zip` com/sem autosave e chaves i18n -- validar matriz I/O

**Acceptance Criteria:**
- Given um erro do engine ou um pânico no Worker, when acontece, then o `GameClient` o converte em erro tratado, a UI mostra a mensagem por chave i18n em `ErrorReportScreen.tsx` e oferece gerar o relatório.
- Given o acionamento do relatório de bug, when concluído, then gera um `.zip` com último autosave, log de replay e log `tracing` (arquivo rotativo no desktop salvo na pasta de saves; buffer em memória na web baixado no navegador).

## Implementation Notes

## Spec Change Log

## Review Triage Log

| Camada | Achado | Veredito | Rota | Evidência |
|--------|--------|----------|------|-----------|
| blind-hunter | `saves_autosave` calcula `contentHash` antes de `autosave_bytes()` zerar `dias_desde_autosave` (`worker.ts`) | medium | defer | Confirmado em `app/ui/src/client/worker.ts`; trecho pré-existente da Story 6.10 no working tree. |
| blind-hunter | `replay_log_json` roda dentro de `panic_guard::guard` e falha pós-pânico poluindo `log_buffer` (`crates/web/src/lib.rs`) | high | patch | Confirmado: `replay_log_json` usa `panic_guard::guard`, retornando `Inutilizada` e gravando erro espúrio no buffer após pânico WASM. |
| blind-hunter | `SetSavesDir` em runtime diverge do diretório inicial de `init_rotating_log` (`lib.rs`, `io_thread.rs`, `bug_report.rs`) | medium | patch | Confirmado: `init_rotating_log` fixa `<saves_dir_inicial>/logs` enquanto `write_bug_report_in_dir` lê `current_dir/logs`. |
| blind-hunter | `restartWorker()` não limpa `lastPanicLogs` e deduplicação de logs só checa adjacência (`WorkerClient.ts`) | medium | patch | Confirmado em `WorkerClient.ts`: logs antigos vazam após reinício e sequências multi-linha repetem no `tracing.log`. |
| blind-hunter | `WorkerClient.bugReport.generate()` sem timeout em `bug_report_collect` (`WorkerClient.ts`) | high | patch | Confirmado: Worker travado sem evento `error` mantém `generate()` pendurado indefinidamente. |
| blind-hunter | Fluxo de recuperação (`AppErrorBoundary` limpa estado antes de `await onRecover`, `router.tsx` não navega para `/inicio`, `handleRecover` sem `catch`) | high | patch | Confirmado em `ErrorReportScreen.tsx` e `router.tsx`: rota quebrada re-renderiza antes da navegação e rejeições escapam sem tratamento. |
| blind-hunter | `AppErrorBoundary` descarta detalhes diagnósticos de erros React do relatório (`ErrorReportScreen.tsx`) | medium | patch | Confirmado: `componentDidCatch` é no-op e erros React não entram nos logs anexados ao `.zip`. |
| blind-hunter | `save_slot` e `save_autosave` não usam `tracing::error!` + `to_ipc_string()`, e `generate_bug_report` engole erro de `replay_log_json` (`commands.rs`) | medium | patch | Confirmado em `app/src-tauri/src/commands.rs`: erros do motor caem como `transport` no `TauriClient`. |
| blind-hunter | `read_latest_log_bytes` lê arquivo inteiro com `fs::read` antes de fatiar e `extra_logs` não tem limite (`bug_report.rs`) | medium | patch | Confirmado em `app/src-tauri/src/bug_report.rs`: leitura sem `seek` pode consumir memória excessiva em logs grandes. |
| blind-hunter | `includedLogs` vs entrada `tracing.log` vazia e parsers ZIP de teste sem validação de Central Directory/EOCD (`bug_report.rs`, `bugReportZip.ts`) | medium | patch | `tracing.log` presente respeita a spec, mas os parsers de teste realmente ignoram Central Directory e EOCD. |
| blind-hunter | Lacunas de acessibilidade/foco em `ErrorReportScreen` (`role="alertdialog"` em `<main>`, sem `aria-modal` e sem foco inicial) | medium | patch | Confirmado em `ErrorReportScreen.tsx`: sobrescreve landmark `<main>` e não move foco ao montar. |
| blind-hunter | `init_rotating_log` ignora erro silenciosamente (`lib.rs`) e falta paridade de `bugReport`/`recover` em `contract.test.ts` | low | patch | Confirmado: registro em `eprintln!` e teste de paridade são correções diretas. |
| edge-case-hunter | `WorkerClient.ts:452-468`: Worker travado em `bug_report_collect` sem timeout | high | patch | Confirmado; mesma causa raiz do achado de timeout em `WorkerClient.ts`. |
| edge-case-hunter | `WorkerClient.ts:281-288`: `restartWorker` não limpa `lastPanicLogs` | medium | patch | Confirmado; mesma causa raiz do vazamento de `lastPanicLogs`. |
| edge-case-hunter | `WorkerClient.ts:470-475`: deduplicação adjacente repete sequências multi-linha | medium | patch | Confirmado; mesma causa raiz da deduplicação em `WorkerClient.ts`. |
| edge-case-hunter | `ErrorReportScreen.tsx:48-56`: `handleRecover` sem `catch` gera unhandled rejection | medium | patch | Confirmado; mesma causa raiz do fluxo de recuperação. |
| edge-case-hunter | `ErrorReportScreen.tsx:164-167`: `AppErrorBoundary.handleRecover` limpa estado antes de `await onRecover` | high | patch | Confirmado; mesma causa raiz do fluxo de recuperação. |
| edge-case-hunter | `router.tsx:407-417`: `defaultErrorComponent` chama `reset()` sem navegar para `/inicio` | high | patch | Confirmado; mesma causa raiz do fluxo de recuperação. |
| edge-case-hunter | `io_thread.rs:318-325`: `SetSavesDir` diverge de `init_rotating_log` | medium | patch | Confirmado; mesma causa raiz do diretório de logs rotativos. |
| edge-case-hunter | `bug_report.rs:99-107`: `fs::read` sem limite antes de fatiar `MAX_LOG_BYTES` | medium | patch | Confirmado; mesma causa raiz da leitura não limitada de logs. |
| edge-case-hunter | `bug_report.rs:235-241`: tenta apenas `.first()` nos autosaves rotacionados | low | patch | Confirmado: usar `find_map` faz fallback direto para o autosave anterior válido se o mais novo estiver ilegível. |
| edge-case-hunter | `commands.rs:176-178`: `save_autosave` usa `e.to_string()` em vez de `e.to_ipc_string()` | medium | patch | Confirmado; mesma causa raiz da serialização IPC em `commands.rs`. |
| edge-case-hunter | `bugReportZip.ts:180-199`: `parseStoreZipEntries` sem checagem de limites em ZIP truncado | medium | patch | Confirmado; mesma causa raiz da validação dos parsers ZIP de teste. |
| edge-case-hunter | `bugReportZip.ts:51-132`: `buildZipBytes` sem checagem de limites ZIP32 (>65535 entradas / >4GiB) | low | reject | Rejeitado: improvável em uso real (3 entradas fixas e logs limitados) e exige guardas extras desnecessárias. |
| edge-case-hunter | `types.ts:295-305`: `saveError.code === 'io_error'` genérico mapeado para `common:errors.reportIoError` | medium | patch | Confirmado: erros de E/S de save comum exibem mensagem de falha de relatório de bug. |
| edge-case-hunter | `main.tsx:22-48`: pânicos assíncronos no Worker / rejeições não chegam ao `ErrorReportScreen` | high | patch | Confirmado: `AppErrorBoundary` e `router` não capturam rejeições assíncronas; adicionar listener global de pânico/unhandledrejection no `AppErrorBoundary` e disparo no `WorkerClient` em pânico resolve sem ampliar API pública. |
| verification-gap | `save_slot` e `save_autosave` não adotam `EngineThreadError::to_ipc_string()` | medium | patch | Pré-verificado pela camada verification-gap; mesma causa raiz de `commands.rs`. |
| verification-gap | Contrato JSON de `EngineThreadError::to_ipc_string()` sem teste em Rust | medium | patch | Pré-verificado pela camada verification-gap; adicionar teste unitário em `engine_thread.rs`. |
| verification-gap | Busca de autosave no IndexedDB em `bug_report_collect` nunca exercitada em teste | medium | patch | Pré-verificado pela camada verification-gap; adicionar teste com mock `storage` em `bugReport.test.ts`. |
| verification-gap | `advance_step_json`/`saves_autosave` (web) e `advance_step_json_inner`/`autosave_bytes_inner` sem testes | medium | defer | Pré-verificado; superfície pré-existente da Story 6.10 no working tree, fora do escopo da Story 6.16. |
| verification-gap | `replay_log_json` com sessão ativa e bypass pós-pânico de `log_lines_json` sem testes | medium | patch | Pré-verificado pela camada verification-gap; cobrir em `engine_thread.rs` e `crates/web/src/lib.rs`. |
| verification-gap | Parsers ZIP de teste ignoram Central Directory e EOCD | medium | patch | Pré-verificado pela camada verification-gap; mesma causa raiz dos parsers ZIP. |
| verification-gap | `createAppRouter` `defaultErrorComponent` sem teste de rota com erro | medium | patch | Pré-verificado pela camada verification-gap; adicionar teste em `bugReport.test.ts`. |
| verification-gap | (Other) `saves_autosave` chama `session_summary_json()` antes de `autosave_bytes()` (`worker.ts:350-370`) | medium | defer | Confirmado; mesma causa raiz pré-existente da Story 6.10 (ver primeiro item). |

## Design Notes

O fluxo de erro separa captura, formatação e empacotamento sem vazar detalhes de plataforma para `src/screens/*`:
```typescript
export interface AppHandledError {
  code: string;
  i18nKey: string;
  canExportReport: boolean;
  recoverable: boolean;
}
```
No desktop, `bug_report.rs` lê o autosave mais recente e o log rotativo em `io_thread.rs` e escreve `uaifoot-bug-<timestamp>.zip` atomicamente (`.tmp` + `sync_all` + `rename`). Na web, `bugReportZip.ts` consulta o último autosave no `idbStorage.ts` via `worker.ts` e os logs de `log_buffer.rs` para disparar o download local via `Blob`.

## Verification

**Commands:**
- `cargo test -p uaifoot-web` -- expected: testes de `panic_guard` e `log_buffer` aprovados
- `cargo test --manifest-path app/src-tauri/Cargo.toml` -- expected: geração de `.zip` e rotação de logs aprovadas
- `pnpm --dir app/ui test` -- expected: suíte Vitest de `ErrorReportScreen`, `WorkerClient` e `bugReportZip` aprovada
