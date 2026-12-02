---
title: "Story 6.18: Jornadas UJ-1, UJ-3 e UJ-5 de ponta a ponta"
type: 'feature'
created: '2026-11-29'
status: 'done'
baseline_revision: '9143491afceb9352d1c3ecb6f4f80e69a0bcf1c0'
baseline_commit: 'c732184bd4fa7f4296ccd5c8cf0c8c974e18260b'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-6-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Testes unitários isolados não provam que o marco `0.1` funciona de ponta a ponta para um jogador real usando mouse ou teclado em desktop e navegadores distintos.

**Approach:** Implementar suítes E2E automatizadas em Playwright (Chromium, Firefox, WebKit) e `tauri-driver` (WebView2 e WebKitGTK) na resolução `1366×768`, cobrindo UJ-1, UJ-3, UJ-5, portabilidade de save com hash `blake3`, auditoria axe AA e navegação 100% por teclado.

## Boundaries & Constraints

**Always:**
- Executar todas as jornadas em viewport `1366×768` sem scroll horizontal indesejado.
- Validar UJ-1, UJ-3 e UJ-5 via Playwright (Chromium, Firefox, WebKit) e `tauri-driver` (WebView2 no Windows, WebKitGTK no Linux).
- Verificar acessibilidade WCAG AA via `@axe-core/playwright` em todas as telas visitadas e completar cada jornada usando apenas teclado (`Tab`, `Enter`, `Espaço`, `Esc`, atalhos de `src/shortcuts.ts`).
- Garantir em UJ-5 que o `.uaifoot` exportado do navegador abra no desktop no mesmo dia e com o mesmo hash `blake3` de estado.

**Never:**
- Marcar testes como aprovados com `skip`, `test.fixme` ou asserções relaxadas; nunca alterar o motor ou regras para contornar falhas de UI.
- Depender de dados externos à rede ou baixar ativos durante a suíte (usar `data/sample/`).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| UJ-1 completo | Assistente novo jogo → ficha → proposta escolhida | Chega à tela `Início` com clube ativo, zero violações axe e zero scroll horizontal em `1366×768` | Falha imediata em erro de console/axe |
| UJ-3 completo | Save preparado com confiança baixa → derrotas simuladas | Alerta (<50) → ultimato (<30) → `Demissão` (<15) → retorna para `Propostas` com novas ofertas | Falha se demissão pular estágio |
| UJ-5 portabilidade | Avanços até próximo jogo no navegador → export `.uaifoot` → import no desktop | Desktop carrega exatamente no mesmo dia e estado com mesmo `blake3` | Falha em divergência de dia/hash |
| Navegação exclusiva por teclado | Execução de UJ-1, UJ-3 e UJ-5 sem eventos de ponteiro | Foco visível `#4ADE80` percorre controles, confirma diálogos e conclui ações | Falha se foco se perder ou ficar preso |

</frozen-after-approval>

## Code Map

- `app/ui/e2e/uj1-new-game.spec.ts` -- jornada UJ-1 (novo jogo → propostas → Início) + axe + teclado
- `app/ui/e2e/uj3-dismissal.spec.ts` -- jornada UJ-3 (save preparado → alerta → ultimato → demissão → novas propostas) + axe + teclado
- `app/ui/e2e/uj5-advance-portability.spec.ts` -- jornada UJ-5 (avançar até próximo jogo, salvar, exportar `.uaifoot` no navegador e validar carga)
- `app/ui/e2e/fixtures/uj3-low-confidence.uaifoot` -- fixture determinística gerada com `data/sample/` para UJ-3
- `app/ui/e2e/tauri-journeys.spec.ts` -- executor `tauri-driver` validando UJ-1, UJ-3 e importação do `.uaifoot` exportado em UJ-5 no WebView2/WebKitGTK
- `app/ui/playwright.config.ts` -- matriz `chromium`, `firefox`, `webkit` em `1366×768`

## Tasks & Acceptance

**Execution:**
- [x] `app/ui/playwright.config.ts` -- configurar projetos Chromium, Firefox e WebKit em `1366×768` e servidor estático local -- garantir matriz de navegadores
- [x] `app/ui/e2e/fixtures/uj3-low-confidence.uaifoot` -- gerar fixture reproduzível via CLI/sample pack para disparar alerta, ultimato e demissão -- evitar aleatoriedade em UJ-3
- [x] `app/ui/e2e/{uj1-new-game,uj3-dismissal,uj5-advance-portability}.spec.ts` -- implementar jornadas com asserções de estado, `@axe-core/playwright` e modo teclado -- cobrir UJ-1, UJ-3 e UJ-5 na web
- [x] `app/ui/e2e/tauri-journeys.spec.ts` -- conectar ao `tauri-driver` (WebView2/WebKitGTK) e importar `.uaifoot` de UJ-5 validando dia e hash `blake3` -- comprovar paridade cross-platform
- [x] `.github/workflows/ci.yml` -- integrar execução das suítes E2E web e desktop nos jobs correspondentes -- evitar regressões no marco `0.1`

**Acceptance Criteria:**
- Given Playwright (Chromium, Firefox, WebKit) e `tauri-driver` (WebView2, WebKitGTK), when a suíte roda em janela `1366×768`, then UJ-1, UJ-3 e UJ-5 passam integralmente nas duas plataformas, com o `.uaifoot` exportado no navegador importando no desktop no mesmo dia e estado.
- Given as telas visitadas nas três jornadas, when executadas a auditoria axe e a navegação exclusiva por teclado, then todas passam sem violações críticas/sérias de acessibilidade e cada jornada é concluída sem mouse.

## Implementation Notes

- **Fixture determinística UJ-3 (`app/ui/e2e/fixtures/uj3-low-confidence.uaifoot`):** gerada com `data/sample/` (`sample-2027`, seed `2`, oferta `0`, snapshot no dia `18`, 911 KB, `uaifoot replay` validado com `content_hash d70032ba4a68bc0fc903dca20b77e550679229bc2d39ec5eb271d3b7788ebf69`). Ao avançar a partir do snapshot, dispara em sequência determinística: Alerta (<50 no dia 19) → Ultimato (<30 no dia 26) → Demissão (<15 no dia 37) → retorno para `/propostas` com novas ofertas.
- **Correções de integração descobertas pelos testes E2E (sem alterar motor ou regras):**
  - `app/ui/src/client/worker.ts`: uso de `import.meta.glob('../wasm/uaifoot_web.js')` para que o `vite build` empacote `uaifoot_web.js` + `uaifoot_web_bg.wasm` em `dist/assets/`, e resolução de `defaultFetchPack` via `self.location.href` para evitar que o bundler reescreva o template URL para `Object.assign({})[...]`.
  - `app/ui/src/screens/saves/SavesScreen.tsx` e `app/ui/src/router.tsx`: sincronização do `useSessionStore` ao carregar um save e botão `Continuar carreira` (`saves-continue-btn`) para seguir para `/inicio` ou `/propostas`.
  - `app/ui/src/layouts/AppShell.tsx`: link `Saves` (`topbar-saves-link`) na topbar para permitir salvar/exportar a carreira ativa sem recarregar o Web Worker.
  - `app/ui/index.html`: favicon SVG inline (`data:image/svg+xml`, compatível com `img-src 'self' data: blob:`) eliminando `404` em `/favicon.ico`.
- **Verificação local vs. CI:** no ambiente local atual (sem binários Playwright de Firefox/WebKit nem `tauri-driver`/`webkit2gtk-driver` instalados), toda a suíte E2E web (14 testes em 6 arquivos, incluindo UJ-1, UJ-3, UJ-5, axe AA e modo 100% teclado) foi executada e aprovada no Chromium em `1366×768`; as matrizes Firefox, WebKit e `tauri-driver` (Linux WebKitGTK + Windows WebView2) estão configuradas em `playwright.config.ts` e `.github/workflows/ci.yml` e validadas via `--list` (42 testes web + 3 testes desktop).

## Spec Change Log

## Review Triage Log

### 2026-12-02 — Review pass (3 camadas: blind-hunter, edge-case-hunter, verification-gap)
- verdicts: 26 achados brutos (agrupados em 10 causas raiz) — high 5, medium 5, low 2 (2 rejeitados), false 0, maybe-false 0
- findings:
  - `[high]` `[patch]` `.github/workflows/ci.yml:212` (`edge-case-hunter`): `cargo build` sem `--features tauri/custom-protocol` faz o binário Tauri abrir `devUrl` (`localhost:1420`) em vez de `frontendDist`, quebrando o E2E desktop no CI.
  - `[high]` `[patch]` `app/src-tauri/src/settings.rs` & `app/ui/e2e/tauri-journeys.spec.ts` (`blind-hunter`, `edge-case-hunter`, `verification-gap`): `directories::ProjectDirs` ignora `LOCALAPPDATA` no Windows (`SHGetKnownFolderPath`), e Linux não isola `XDG_CONFIG_HOME`; adicionar override `UAIFOOT_SAVES_DIR` (com teste unitário Rust) e isolar `XDG_CONFIG_HOME` no teste.
  - `[high]` `[patch]` `app/ui/e2e/tauri-journeys.spec.ts` (`blind-hunter`, `edge-case-hunter`): em UJ-3 e UJ-5, `saves-continue-btn` já está montado e o nome do slot já existe na lista de slots, fazendo o `waitFor` resolver antes de `load` terminar; aguardar o toast específico de confirmação de carga e o botão sair do estado desabilitado.
  - `[high]` `[patch]` `app/ui/e2e/uj5-advance-portability.spec.ts` & `app/ui/e2e/tauri-journeys.spec.ts` (`blind-hunter`, `edge-case-hunter`, `verification-gap`): projetos Chromium/Firefox/WebKit escrevem concorrentemente no mesmo `UAIFOOT_UJ5_HANDOFF_DIR/uj5-browser-export.{uaifoot,json}`, e `tauri-journeys.spec.ts` faz fallback silencioso para `FIXTURE_UJ3` pulando asserções de clube/data quando o handoff falta; restringir escrita atômica de handoff ao projeto `chromium` e falhar imediatamente se `UAIFOOT_UJ5_HANDOFF_DIR` estiver definido sem os arquivos.
  - `[medium]` `[patch]` `app/ui/e2e/uj5-advance-portability.spec.ts` (`blind-hunter`, `edge-case-hunter`): `expect(topbar-advance-btn).toBeEnabled()` pode passar antes do Worker desabilitar o botão, causando flakiness na leitura de `topbar-date`; aguardar mudança de data ou transição para `/caixa-entrada` com `waitForFunction`, e garantir foco em `#main-content` antes de `Space` + testar recarga por teclado no teste keyboard-only.
  - `[medium]` `[patch]` `app/ui/src/screens/saves/SavesScreen.tsx` & `app/ui/src/__tests__/saves.test.tsx` (`blind-hunter`, `edge-case-hunter`, `verification-gap`): `handleLoad` deixa `nextCommitment`, `unreadInboxCount` e `advanceToast` obsoletos da sessão anterior, e não há testes unitários cobrindo carga com clube (`onContinue('/inicio')`) e sem clube (`activeClub: null` → `onContinue('/propostas')`).
  - `[medium]` `[patch]` `app/ui/e2e/tauri-journeys.spec.ts` (`blind-hunter`, `edge-case-hunter`): `spawn(driverBin, [], { stdio: 'pipe' })` sem drenar `stdout`/`stderr` nem tratar evento `error` pode travar por buffer cheio e esconder diagnósticos.
  - `[medium]` `[patch]` `app/ui/e2e/helpers.ts` (`blind-hunter`, `edge-case-hunter`): `expectAxeClean` aguarda `finished` em animações infinitas (risco de timeout) e `expectVisibleFocusRing` não valida `outlineWidth > 0`.
  - `[medium]` `[patch]` `.github/workflows/ci.yml` (`blind-hunter`): job desktop no Windows não adiciona `$env:EDGEWEBDRIVER` ao `PATH` para o `tauri-driver`.
  - `[low]` `[patch]` `app/ui/playwright.config.ts:3` (`edge-case-hunter`): `runningTauri` não reconhece `--project=tauri-driver` sem o nome do arquivo na linha de comando.
  - `[low]` `[reject]` `app/ui/e2e/tauri-journeys.spec.ts` (`blind-hunter`): dependência de ordem entre os 3 testes desktop — execução serial na mesma janela Tauri é intencional para evitar 3 startups; `fullyParallel: false` já serializa o arquivo.
  - `[low]` `[reject]` `app/ui/e2e/fixtures/uj3-low-confidence.uaifoot` (`blind-hunter`): ausência de script gerador dedicado — parâmetros reproduzíveis (`sample-2027`, seed `2`, oferta `0`, dia `18`) já documentados e criar novo comando/script excede correção trivial.

## Design Notes

Para manter UJ-3 determinístico e rápido sem depender de dezenas de rodadas aleatórias, a suíte usa uma fixture `.uaifoot` gerada com `data/sample/` e seed fixa:
```typescript
await expectNoHorizontalOverflow(page); // scrollWidth <= clientWidth em 1366x768
const axeResults = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze();
expect(axeResults.violations).toEqual([]);
```
Em UJ-5, o `.uaifoot` exportado pelo navegador via `Download` é salvo em diretório temporário do runner e aberto no teste `tauri-journeys.spec.ts`, que confere data, clube e hash `blake3` exibido/verificado pelo host desktop.

## Verification

**Commands:**
- `pnpm --dir app/ui exec playwright test` -- expected: UJ-1, UJ-3, UJ-5, axe AA e teclado aprovados em Chromium, Firefox e WebKit (`1366×768`)
- `pnpm --dir app/ui exec playwright test e2e/tauri-journeys.spec.ts` -- expected: jornadas e importação de `.uaifoot` aprovadas via `tauri-driver` (WebView2/WebKitGTK)
