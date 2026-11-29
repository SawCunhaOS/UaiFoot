---
title: "Story 6.13: Salvar e carregar no navegador"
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
- [ ] `app/ui/src/client/idbStorage.ts` -- implementar store `saves` no `IndexedDB` exclusivo do Worker com transação única e Web Lock por `slotId` -- impedir corrupção e escrita concorrente
- [ ] `app/ui/src/client/worker.ts` & `app/ui/src/client/WorkerClient.ts` -- integrar `uaifoot-web` para validar `.uaifoot` importado/exportado, gerenciar Web Locks e checar `navigator.storage.persist()` -- garantir paridade com `TauriClient`
- [ ] `app/ui/src/screens/saves/SavesScreen.tsx` -- exibir banner quando `persist()` for negado (com atalho para exportar) e aviso quando outra aba detiver o lock -- cumprir UX e resiliência
- [ ] `app/ui/e2e/saves-portability.spec.ts` -- testar save no navegador, importação de `.uaifoot` gerado pelo desktop/CLI (e vice-versa) conferindo mesmo dia e hash `blake3` -- validar UJ-5 e FR-17

**Acceptance Criteria:**
- Given o host web, when o usuário salva, then o Worker é o único dono do IndexedDB e grava cada save numa única transação, com Web Locks por save (uma aba dona por vez; a segunda aba vê aviso).
- Given o navegador, when `navigator.storage.persist()` é chamado e negado, then mostra banner avisando que o navegador pode apagar dados e sugerindo exportar.
- Given um save exportado no navegador, when é importado no desktop (e vice-versa), then abre no mesmo dia com o mesmo hash, e um teste e2e cobre esse caminho.

## Implementation Notes

## Spec Change Log

## Review Triage Log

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
