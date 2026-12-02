
- source_spec: `_bmad-output/implementation-artifacts/spec-6-2-tokens-temas-e-tipografia.md`
  summary: Reescrever ou adaptar URLs de fontes locais (`/fonts/...`) para funcionar sob subpath versionado (`/vX.Y.Z/`) na Story 6.17.
  evidence: `app/ui/src/theme/global.css` declara `@font-face` apontando para `/fonts/...` (padrão Vite `public/`), o que exige ajuste de base/rewriting ao publicar em `/vX.Y.Z/` na Story 6.17.

- source_spec: `_bmad-output/implementation-artifacts/spec-6-15-fim-de-temporada-e-demissao.md`
  summary: Corrigir ordem de `wasm.autosave_bytes()` e `wasm.session_summary_json()` em `app/ui/src/client/worker.ts` (Story 6.10) para que o `contentHash` bata com os bytes gravados.
  evidence: Em `worker.ts:344-368`, `session_summary_json()` roda antes de `autosave_bytes()` executar `Command::ZerarDiasDesdeAutosave`, gerando divergência no hash armazenado no IndexedDB.
  status: resolvido na Story 6.10.
- source_spec: `_bmad-output/implementation-artifacts/spec-6-15-fim-de-temporada-e-demissao.md`
  summary: Endurecer `useAdvance` e `AppShell` da Story 6.10 (cancelamento no unmount, data pt-BR no `ProgressModal`, fechamento do dropdown com `Escape`/clique fora/`advanceLocked`, remoção de `AdvanceEvent` morto e cobertura de testes de avanço/autosave/paridade web).
  evidence: Código pré-existente da Story 6.10 presente no diff da 6.15 apresentou lacunas de cancelamento no unmount (`useAdvance.ts`), data ISO no `ProgressModal`, menu aberto com `advanceLocked` (`AppShell.tsx`) e ausência de testes de loop/autosave/web host.
  status: resolvido na Story 6.10.
- source_spec: `_bmad-output/implementation-artifacts/spec-6-15-fim-de-temporada-e-demissao.md`
  summary: Executar auditoria `@axe-core/playwright` em browser real nas rotas `/fim-temporada` e `/demissao` (1366×768) na Story 6.18.
  evidence: `app/ui/package.json` instala apenas `@axe-core/playwright` (não há `axe-core`/`vitest-axe` no Vitest), então os testes unitários validam landmarks, headings, rótulos e `role="meter"`, ficando a checagem axe completa no E2E da 6.18.

- source_spec: `_bmad-output/implementation-artifacts/spec-6-16-erros-tratados-e-relatorio-de-bug.md`
  summary: Corrigir ordem de `wasm.autosave_bytes()` e `wasm.session_summary_json()` em `saves_autosave` (`app/ui/src/client/worker.ts`) para manter `contentHash` consistente após zerar `dias_desde_autosave`.
  evidence: Pré-existente da Story 6.10 no working tree; `session_summary_json()` calcula o hash antes de `autosave_bytes()` zerar `dias_desde_autosave`.
  status: resolvido na Story 6.10.
- source_spec: `_bmad-output/implementation-artifacts/spec-6-16-erros-tratados-e-relatorio-de-bug.md`
  summary: Adicionar testes unitários para `advance_step_json` e `saves_autosave` no Worker (`app/ui/src/client/worker.ts`) e `advance_step_json_inner`/`autosave_bytes_inner` em `crates/web/src/lib.rs`.
  evidence: Pré-existente da Story 6.10 no working tree; nenhuma suíte atual exercita essas rotas web/WASM.
  status: resolvido na Story 6.10.

- source_spec: `_bmad-output/implementation-artifacts/spec-6-10-avancar-o-tempo-sem-travar-a-ui.md`
  summary: Confirmar/reverter o autosave quando a gravação falha e rotacionar slots na web.
  evidence: Contador e log de replay são zerados antes do `putSlot`/escrita em disco; a web usa só o slot `autosave-1`.

- source_spec: `_bmad-output/implementation-artifacts/spec-6-10-avancar-o-tempo-sem-travar-a-ui.md`
  summary: Disparar autosave nos avanços feitos pela tela de Propostas.
  evidence: `useOffers.ts` envia `avancarDia` por `send`, que não devolve `autosaveDue`.

- source_spec: `_bmad-output/implementation-artifacts/spec-6-11-calendario.md`
  summary: Marcar o prazo da meta como provisório quando há rodada sem sorteio antes dele e alinhar a contagem com os jogos visíveis (amistosos).
  evidence: `prazo_da_meta` conta só partidas existentes; o core conta amistosos em `games_remaining`.

- source_spec: `_bmad-output/implementation-artifacts/spec-6-11-calendario.md`
  summary: Verificar o calendário em navegador real (1366×768, contraste, alvos, Home/End na grade).
  evidence: axe roda em jsdom sem `color-contrast`; não há e2e de `/calendario`.
