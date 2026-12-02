---
title: "Story 6.17: Site offline, seguro e versionado"
type: 'feature'
created: '2026-11-29'
status: 'done'
baseline_revision: '1ae17d4583378d94625a5d027ff765eca747ac3d'
followup_review_recommended: true
deferred:
  - summary: >-
      Inclusão de artefatos .wasm e .uaipack no precache depende da empacotagem web nas Stories 6.6/6.13/9.6.
    evidence: |-
      precache-plugin.mjs já inclui automaticamente .wasm e .uaipack presentes em dist/, mas o build web atual ainda não copia esses artefatos.
    location: >-
      app/ui/scripts/precache-plugin.mjs
    severity: medium
  - summary: >-
      Validação de CSP em WebView Tauri real fica para a suíte tauri-driver da Story 6.18.
    evidence: |-
      tauri.conf.json foi alinhado e verificado em paridade com index.html; execução em WebView Tauri real pertence à Story 6.18.
    location: >-
      app/src-tauri/tauri.conf.json
    severity: low
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-6-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O jogo web precisa operar sem internet após a primeira visita, bloquear injeção de scripts ou vazamento de dados por requisições externas e permitir atualizações em `/vX.Y.Z/` sem corromper partidas nem apagar versões anteriores.

**Approach:** Aplicar CSP estrita por `<meta>` (e em `tauri.conf.json`), configurar `vite.config.ts` com `base: './'` e registrar um Service Worker versionado (`public/sw.js`) que pré-cacheia os ativos locais e só ativa a versão nova após confirmação do usuário via banner.

## Boundaries & Constraints

**Always:**
- Definir CSP `script-src 'self' 'wasm-unsafe-eval'` via `<meta>` em `app/ui/index.html` e em `app/src-tauri/tauri.conf.json`, sem `unsafe-inline` para scripts.
- Garantir zero `fetch` ou conexão para fora da origem (`connect-src 'self'`, fontes e `.uaipack` locais).
- Pré-cachear HTML, JS, WASM, `.uaipack` padrão e fontes locais (`public/fonts/{Inter,SpaceGrotesk}`) no Service Worker versionado por `/vX.Y.Z/`.
- Ativar novo Service Worker (`SKIP_WAITING`) somente após clique explícito no banner de recarga, mantendo versões antigas acessíveis em seus respectivos caminhos.

**Never:**
- Usar `skipWaiting()` automático na instalação do Service Worker nem limpar caches de outras versões `/vA.B.C/`.
- Incluir CDNs de fontes, analytics, ou `unsafe-inline`/`unsafe-eval` para scripts na CSP.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Primeira visita online | Navegador carrega `/v0.1.0/` com rede | SW instala precache completo (HTML, JS, WASM, `.uaipack`, fontes) sem erros de CSP | Falha de precache mantém SW antigo ativo |
| Reabertura offline | Navegador sem rede reabre `/v0.1.0/` | App inicia offline normalmente usando cache versionado e IndexedDB local | Banner discreto se recurso não cacheado falhar |
| Nova versão publicada | Usuário jogando `/v0.1.0/` detecta SW waiting em `/v0.1.1/` ou atualização | Banner oferece recarregar; SW novo só ativa e recarrega após confirmação explícita | Usuário pode adiar reload sem perder estado |
| Tentativa de script inline ou `fetch` externo | Script inline ou requisição fora de `'self'` | Bloqueado pela CSP no navegador e no Tauri (`tauri.conf.json`) | Evento `securitypolicyviolation` registrado localmente |

</frozen-after-approval>

## Code Map

- `app/ui/index.html` -- `<meta http-equiv="Content-Security-Policy">` estrita sem `unsafe-inline` e registro inicial
- `app/src-tauri/tauri.conf.json` -- CSP espelhada no host desktop Tauri
- `app/ui/vite.config.ts` -- `base: './'` e manifesto de ativos para build versionado em subdiretório
- `app/ui/public/sw.js` -- Service Worker versionado com precache completo e ativação controlada por mensagem `SKIP_WAITING`
- `app/ui/src/layouts/AppShell.tsx` -- exibição do banner de nova versão disponível usando `ToastBanner.tsx`
- `app/ui/e2e/offline-csp.spec.ts` -- validação automatizada de offline, zero requisições externas, CSP e atualização confirmada

## Tasks & Acceptance

**Execution:**
- [x] `app/ui/index.html` e `app/src-tauri/tauri.conf.json` -- configurar CSP `script-src 'self' 'wasm-unsafe-eval'` sem `unsafe-inline` para scripts -- atender NFR-3 e AD-13
- [x] `app/ui/vite.config.ts` -- garantir `base: './'` e emissão determinística da lista de ativos para precache -- suportar deploy `/vX.Y.Z/`
- [x] `app/ui/public/sw.js` -- implementar cache versionado (HTML, JS, WASM, `.uaipack`, fontes) e espera por `SKIP_WAITING` -- impedir troca brusca durante partida
- [x] `app/ui/src/layouts/AppShell.tsx` -- escutar `updatefound`/`waiting` do SW e exibir banner de reload confirmado -- preservar partida ativa até o usuário confirmar
- [x] `app/ui/e2e/offline-csp.spec.ts` -- testar navegação offline, bloqueio CSP, ausência de `fetch` externo e fluxo de reload confirmado -- validar critérios de aceite

**Acceptance Criteria:**
- Given o build web publicado, when carregado, then a CSP `script-src 'self' 'wasm-unsafe-eval'` vai por `<meta>` (e no Tauri pela config) sem `unsafe-inline` para script, e nenhum `fetch` sai da origem.
- Given a primeira visita concluída, when a rede é desligada, then o Service Worker serve HTML, JS, WASM, `.uaipack` e fontes do precache versionado e o jogo abre offline.
- Given uma versão nova publicada em `/vX.Y.Z/`, when o usuário está jogando, then um banner oferece recarregar, a versão nova só ativa no reload confirmado e a versão antiga segue acessível em seu caminho.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-12-02 — Review pass
- verdicts: 10 findings — high 1, medium 6, low 2, false 1, maybe-false 0
- findings:
  - `[high]` `[patch]` `registerServiceWorker` usando `./sw.js` relativo sem `scope` explícito e rodando em `vite dev` — derivado `swUrl`/`scope` de `detectVersionBasepath` e pulado registro em `import.meta.env.DEV`.
  - `[medium]` `[patch]` `observeServiceWorkerRegistration` ignorando `registration.installing` pré-existente e `applyServiceWorkerUpdate` sem `try/catch` nem limpeza em `controllerchange`/`redundant` — corrigido ciclo de vida completo.
  - `[medium]` `[patch]` `app/ui/public/sw.js` com `cache.put()` no mesmo `try/catch` de `fetch()`, risco de cache de fallback HTML em não-navegação e precache sem `cache: 'reload'` — isolado `cache.put()`, exigido `status === 200` não-HTML e precache com `{ cache: 'reload' }`.
  - `[medium]` `[patch]` `SwStatusBanners` ausente em `/sobre`, `MatchShell` e 404 — montado uma única vez no `rootRoute` (`app/ui/src/router.tsx`).
  - `[medium]` `[patch]` CSP sem `form-action 'self'` e `precache-plugin.mjs` com replace sem validação de placeholders — adicionado `form-action 'self'` em web/Tauri e validação estrita em `precache-plugin.mjs`.
  - `[medium]` `[patch]` Cobertura de testes para `setupSwMessageListener`, `registerServiceWorker`, `registration.installing`, paridade CSP e fluxo E2E de `503` + `sw-offline-error-banner` — testes unitários e E2E adicionados.
  - `[medium]` `[defer]` Artefatos `.wasm` e `.uaipack` ainda não copiados para `app/ui/dist/` — empacotagem web pertence às Stories 6.6/6.13/9.6.
  - `[low]` `[defer]` Teste de CSP em WebView Tauri real — pertence à suíte `tauri-driver` da Story 6.18.
  - `[low]` `[reject]` Relaxamento de CSP apenas em `vite dev` (`apply: 'serve'`) — necessário para React Fast Refresh; build de produção permanece 100% estrito.
  - `[false]` `[reject]` Suposta limpeza de caches de outras versões `/vA.B.C/` — `sw.js` filtra estritamente por `scopePrefix` do próprio escopo.

## Auto Run Result

- **Resumo:** CSP estrita (`script-src 'self' 'wasm-unsafe-eval'`, `connect-src 'self'`, `form-action 'self'`, sem `unsafe-inline` para scripts) aplicada em `app/ui/index.html` e `app/src-tauri/tauri.conf.json`, plugin de precache determinístico (`precache-manifest.json` + stamp de versão/revisão em `sw.js`), Service Worker versionado por escopo `/vX.Y.Z/` com ativação apenas após confirmação explícita (`SKIP_WAITING`), registro local de `securitypolicyviolation` e banners de atualização/erro offline na raiz de rotas.
- **Arquivos alterados:** `app/src-tauri/tauri.conf.json`, `app/ui/index.html`, `app/ui/vite.config.ts`, `app/ui/public/sw.js`, `app/ui/scripts/{precache-plugin.mjs,precache-plugin.d.mts}`, `app/ui/src/pwa/serviceWorker.ts`, `app/ui/src/components/SwStatusBanners.tsx`, `app/ui/src/i18n/pt-BR/common.json`, `app/ui/src/layouts/AppShell.tsx`, `app/ui/src/main.tsx`, `app/ui/src/router.tsx`, `app/ui/src/__tests__/offline-sw.test.tsx`, `app/ui/e2e/offline-csp.spec.ts`.
- **Review findings:** 6 patches aplicados (1 `high`, 5 `medium`), 2 deferidos, 2 rejeitados.
- **Follow-up review recommendation:** `true` (1 `high` e 5 `medium` corrigidos; risco residual: precache de `.wasm` e `.uaipack` reais quando forem incluídos no bundle web).
- **Verificação:** `pnpm --dir app/ui lint`, `pnpm --dir app/ui typecheck`, `pnpm --dir app/ui test` (76/76), `pnpm --dir app/ui build`, `pnpm --dir app/ui exec playwright test e2e/offline-csp.spec.ts` (3/3).

## Design Notes

O Service Worker nunca assume o controle automaticamente em partidas em andamento; a transição ocorre apenas por protocolo de mensagens explícito:
```javascript
self.addEventListener('message', (event) => {
  if (event.data?.type === 'SKIP_WAITING') {
    self.skipWaiting();
  }
});
```
Em `vite.config.ts`, `base: './'` assegura que todos os caminhos de módulo, Worker, WASM, fontes (`Inter`, `SpaceGrotesk`) e `.uaipack` sejam relativos ao prefixo `/vX.Y.Z/`, permitindo coexistência de múltiplas versões estáticas sem colisão de rotas ou caches.

## Verification

**Commands:**
- `pnpm --dir app/ui build` -- expected: build estático com `base: './'` e `sw.js` copiado sem erros
- `pnpm --dir app/ui exec playwright test e2e/offline-csp.spec.ts` -- expected: abertura offline, zero requisições externas, CSP válida e reload confirmado aprovados
