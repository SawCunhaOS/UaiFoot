---
title: "Story 6.16: Erros tratados e relatório de bug"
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
- [ ] `crates/web/src/{panic_guard.rs, log_buffer.rs}` -- implementar hook de pânico e buffer circular de logs `tracing` -- garantir diagnóstico completo em `wasm32`
- [ ] `app/src-tauri/src/{bug_report.rs, commands.rs, io_thread.rs}` -- configurar log `tracing` rotativo e gerar `.zip` na pasta de saves via escrita atômica -- respeitar AD-2 e NFR-8
- [ ] `app/ui/src/client/{GameClient.ts, TauriClient.ts, WorkerClient.ts, bugReportZip.ts}` -- mapear erros/pânicos para chaves i18n e montar `.zip` no navegador para download -- paridade entre plataformas
- [ ] `app/ui/src/components/ErrorReportScreen.tsx` -- renderizar mensagem i18n, botão de gerar relatório e retorno seguro -- cumprir UX-DR44 e contraste AA
- [ ] `app/ui/src/__tests__/bugReport.test.ts` e testes Rust em `app/src-tauri` -- cobrir pânico no Worker, geração de `.zip` com/sem autosave e chaves i18n -- validar matriz I/O

**Acceptance Criteria:**
- Given um erro do engine ou um pânico no Worker, when acontece, then o `GameClient` o converte em erro tratado, a UI mostra a mensagem por chave i18n em `ErrorReportScreen.tsx` e oferece gerar o relatório.
- Given o acionamento do relatório de bug, when concluído, then gera um `.zip` com último autosave, log de replay e log `tracing` (arquivo rotativo no desktop salvo na pasta de saves; buffer em memória na web baixado no navegador).

## Implementation Notes

## Spec Change Log

## Review Triage Log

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
