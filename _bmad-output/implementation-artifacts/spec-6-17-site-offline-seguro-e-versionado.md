---
title: "Story 6.17: Site offline, seguro e versionado"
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
- [ ] `app/ui/index.html` e `app/src-tauri/tauri.conf.json` -- configurar CSP `script-src 'self' 'wasm-unsafe-eval'` sem `unsafe-inline` para scripts -- atender NFR-3 e AD-13
- [ ] `app/ui/vite.config.ts` -- garantir `base: './'` e emissão determinística da lista de ativos para precache -- suportar deploy `/vX.Y.Z/`
- [ ] `app/ui/public/sw.js` -- implementar cache versionado (HTML, JS, WASM, `.uaipack`, fontes) e espera por `SKIP_WAITING` -- impedir troca brusca durante partida
- [ ] `app/ui/src/layouts/AppShell.tsx` -- escutar `updatefound`/`waiting` do SW e exibir banner de reload confirmado -- preservar partida ativa até o usuário confirmar
- [ ] `app/ui/e2e/offline-csp.spec.ts` -- testar navegação offline, bloqueio CSP, ausência de `fetch` externo e fluxo de reload confirmado -- validar critérios de aceite

**Acceptance Criteria:**
- Given o build web publicado, when carregado, then a CSP `script-src 'self' 'wasm-unsafe-eval'` vai por `<meta>` (e no Tauri pela config) sem `unsafe-inline` para script, e nenhum `fetch` sai da origem.
- Given a primeira visita concluída, when a rede é desligada, then o Service Worker serve HTML, JS, WASM, `.uaipack` e fontes do precache versionado e o jogo abre offline.
- Given uma versão nova publicada em `/vX.Y.Z/`, when o usuário está jogando, then um banner oferece recarregar, a versão nova só ativa no reload confirmado e a versão antiga segue acessível em seu caminho.

## Implementation Notes

## Spec Change Log

## Review Triage Log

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
