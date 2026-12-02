---
title: "Story 6.13: Salvar e carregar no navegador"
type: 'feature'
created: '2026-11-29'
status: 'done'
baseline_revision: 'e96b0e6b14d61f1bd997889ac1eb25497099ff5c'
followup_review_recommended: true
deferred:
  - summary: >-
      Promoção do banner de persistência negada para o shell global (fora de SavesScreen) pode ser avaliada na Story 6.18/16.2.
    evidence: |-
      SavesScreen exibe o banner persistente com ação de exportar conforme Code Map da Story 6.13.
    location: >-
      app/ui/src/screens/saves/SavesScreen.tsx
    severity: low
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-6-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O jogador web precisa persistir carreiras no navegador com segurança contra concorrência entre abas e exportá-las/importá-las para continuar no desktop com paridade exata.

**Approach:** Centralizar `IndexedDB` exclusivamente no Web Worker (`idbStorage.ts`) com transação única por gravação, Web Locks por save, pedido de `navigator.storage.persist()` e troca de `.uaifoot` validada por `uaifoot-web`.

## Boundaries & Constraints

**Always:**
- Apenas `app/ui/src/client/worker.ts` (via `idbStorage.ts`) abre e escreve no `IndexedDB`; `main` thread nunca acessa `IndexedDB`.
- Cada save é gravado em transação única (`readwrite`) protegido por `navigator.locks.request("uaifoot:save:" + slotId, { ifAvailable: true }, ...)`.
- Chamar `navigator.storage.persist()`; se `false`/negado, exibir `ToastBanner` persistente alertando risco de limpeza e sugerindo exportar `.uaifoot`.
- Save exportado no navegador abre no desktop (e vice-versa) no mesmo dia e com o mesmo hash `blake3`.

**Never:**
- Permitir duas abas gravarem ou possuírem o mesmo save simultaneamente sem aviso à segunda aba.
- Confiar em arquivo `.uaifoot` importado sem validação de `uaifoot-save` no Worker (`uaifoot-web`).
- Bloquear a UI durante exportação/importação de `Blob`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Salvar no Worker | Comando `save_slot` em aba única | Worker adquire Web Lock exclusivo e grava blob + metadado em transação única no `IndexedDB` | Erro de cota (`QuotaExceededError`) retorna mensagem i18n sugerindo excluir/exportar |
| Segunda aba no mesmo save | Aba B tenta abrir/salvar slot já bloqueado pela Aba A | `ifAvailable: true` falha ao adquirir lock e retorna estado bloqueado | Banner/aviso claro informando que outra aba é dona do save |
| Persistência negada | `navigator.storage.persist()` retorna `false` | Carrega normalmente exibindo banner de aviso com botão de exportar | N/A |
| Portabilidade `.uaifoot` | Exportação web importada no desktop e vice-versa | Carrega no mesmo `Date` com hash `blake3` idêntico do estado | `format_version` ou checksum inválido exibe erro tratado |

</frozen-after-approval>

## Code Map

- `app/ui/src/client/idbStorage.ts` -- dono único do `IndexedDB` no Worker: schema de slots/metadados, transação única por save e wrapper de `navigator.locks`
- `app/ui/src/client/worker.ts` -- handlers `list_saves`, `save_slot`, `load_slot`, `delete_slot`, `export_save`, `import_save` delegando serialização/validação a `uaifoot-web`
- `app/ui/src/client/WorkerClient.ts` -- implementação de `GameClient.saves`, consulta de `navigator.storage.persist()` e download/upload de `.uaifoot`
- `app/ui/src/screens/saves/SavesScreen.tsx` -- banner de persistência negada com ação de exportar e aviso de aba duplicada
- `app/ui/e2e/saves-portability.spec.ts` -- teste E2E cobrindo gravação, bloqueio multi-aba e ida/volta `.uaifoot` entre navegador e engine/desktop

## Tasks & Acceptance

**Execution:**
- [x] `app/ui/src/client/idbStorage.ts` -- implementar store `saves` no `IndexedDB` exclusivo do Worker com transação única e Web Lock por `slotId` -- impedir corrupção e escrita concorrente
- [x] `app/ui/src/client/worker.ts` & `app/ui/src/client/WorkerClient.ts` -- integrar `uaifoot-web` para validar `.uaifoot` importado/exportado, gerenciar Web Locks e checar `navigator.storage.persist()` -- garantir paridade com `TauriClient`
- [x] `app/ui/src/screens/saves/SavesScreen.tsx` -- exibir banner quando `persist()` for negado (com atalho para exportar) e aviso quando outra aba detiver o lock -- cumprir UX e resiliência
- [x] `app/ui/e2e/saves-portability.spec.ts` -- testar save no navegador, importação de `.uaifoot` gerado pelo desktop/CLI (e vice-versa) conferindo mesmo dia e hash `blake3` -- validar UJ-5 e FR-17

**Acceptance Criteria:**
- Given o host web, when o usuário salva, then o Worker é o único dono do IndexedDB e grava cada save numa única transação, com Web Locks por save (uma aba dona por vez; a segunda aba vê aviso).
- Given o navegador, when `navigator.storage.persist()` é chamado e negado, then mostra banner avisando que o navegador pode apagar dados e sugerindo exportar.
- Given um save exportado no navegador, when é importado no desktop (e vice-versa), then abre no mesmo dia com o mesmo hash, e um teste e2e cobre esse caminho.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-12-02 — Review pass
- verdicts: 9 findings — high 1, medium 6, low 2, false 0, maybe-false 0
- findings:
  - `[high]` `[patch]` `idbStorage.ts`/`worker.ts` liberando locks de slots anteriores antes de confirmar sucesso de I/O e WASM — alterado para adquirir o lock alvo primeiro e chamar `releaseOtherLocks` só após sucesso (com rollback em caso de erro).
  - `[medium]` `[patch]` `acquireSlotLock` com race em chamadas concorrentes na mesma aba, ausência de `tx.onabort`/`tx.onerror` em `getSlot`/`listSlots`, `db.onclose`/`try/catch` em `openDb`, diacríticos em `sanitizeSlotId` e duplicação de `WebSaveStatus` — corrigidos em `idbStorage.ts`.
  - `[medium]` `[patch]` `saves_import_bytes` sobrescrevendo slot existente em colisão, `new_game_json` sem liberar locks e erro não estruturado sem IndexedDB — adicionada deduplicação `-2`/`-3`, `releaseAllLocks()` e `StorageIoError`.
  - `[medium]` `[patch]` `defaultPickImportFile` podendo travar sem evento `cancel` ou estourar memória em arquivo grande, e `URL.revokeObjectURL` em 1s — adicionado fallback `focus`, checagem `MAX_SAVE_BYTES` e timeout de 60s.
  - `[medium]` `[patch]` `SavesScreen` não invalidando `STORAGE_STATUS_QUERY_KEY` após save/load bem-sucedido — adicionada invalidação para limpar `duplicate-tab-banner`.
  - `[medium]` `[patch]` Cobertura de testes para `saves.delete`, troca de slot ativo, rollback de lock em erro WASM e `hash_mismatch`/`limit_exceeded`/`corrupted` em `crates/web/src/lib.rs` — testes adicionados.
  - `[low]` `[defer]` Banner de persistência negada no shell global fora de `SavesScreen` — escopo opcional para Story 6.18/16.2.
  - `[low]` `[reject]` Serialização dupla em `saves_save` — impacto desprezível mantendo contrato WASM simples e auditável.
  - `[low]` `[reject]` `Transferable` em `postMessage` — `Blob`/Worker já rodam assincronamente sem bloquear a UI.

## Auto Run Result

- **Resumo:** Persistência web centralizada no Web Worker (`app/ui/src/client/idbStorage.ts`) com transação única `readwrite` no `IndexedDB`, coordenação multi-aba via Web Locks (`uaifoot:save:<slotId>`), validação/codificação `.uaifoot` em `crates/web/src/lib.rs` (`uaifoot-web`), pedido de `navigator.storage.persist()` com banner persistente e atalho de exportação, aviso de aba duplicada e teste E2E validando ida/volta `.uaifoot` com mesma data e hash `blake3` contra o CLI/engine.
- **Arquivos alterados:** `crates/web/src/lib.rs`, `app/ui/src/client/{GameClient.ts,WorkerClient.ts,idbStorage.ts,types.ts,worker.ts}`, `app/ui/src/screens/saves/SavesScreen.tsx`, `app/ui/src/i18n/pt-BR/common.json`, `app/ui/src/__tests__/idbStorage.test.tsx`, `app/ui/e2e/saves-portability.spec.ts`.
- **Review findings:** 6 patches aplicados (1 `high`, 5 `medium`), 1 deferido, 2 rejeitados.
- **Follow-up review recommendation:** `true` (1 `high` e 5 `medium` corrigidos; todos verificados por testes unitários e E2E Playwright).
- **Verificação:** `cargo test -p uaifoot-web` (7/7), `cargo clippy -p uaifoot-web --all-targets -- -D warnings`, `pnpm --dir app/ui lint && typecheck && test` (93/93) `&& build && test:e2e saves-portability` (2/2).

## Design Notes

O Worker encapsula `idbStorage.ts` para que componentes React e `main.tsx` só enxerguem `GameClient.saves`, mantendo a fronteira limpa e permitindo que `Web Locks` coordenem abas mesmo em threads separadas.

```ts
export interface WebSaveStatus {
  persisted: boolean;
  lockHeldByOtherTab: boolean;
}
await navigator.locks.request(`uaifoot:save:${slotId}`, { ifAvailable: true }, async (lock) => {
  if (!lock) throw new SaveLockedError(slotId);
  return writeSingleIdbTransaction(db, slotId, payload);
});
```

## Verification

**Commands:**
- `pnpm --filter @uaifoot/ui test idbStorage` -- expected: transação única, erro de lock e fluxo de persistência passam
- `pnpm --filter @uaifoot/ui test:e2e saves-portability` -- expected: save exportado no web abre com mesmo dia e hash `blake3` no desktop/CLI e vice-versa
