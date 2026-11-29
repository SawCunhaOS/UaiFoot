---
title: "Story 6.18: Jornadas UJ-1, UJ-3 e UJ-5 de ponta a ponta"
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
- [ ] `app/ui/playwright.config.ts` -- configurar projetos Chromium, Firefox e WebKit em `1366×768` e servidor estático local -- garantir matriz de navegadores
- [ ] `app/ui/e2e/fixtures/uj3-low-confidence.uaifoot` -- gerar fixture reproduzível via CLI/sample pack para disparar alerta, ultimato e demissão -- evitar aleatoriedade em UJ-3
- [ ] `app/ui/e2e/{uj1-new-game,uj3-dismissal,uj5-advance-portability}.spec.ts` -- implementar jornadas com asserções de estado, `@axe-core/playwright` e modo teclado -- cobrir UJ-1, UJ-3 e UJ-5 na web
- [ ] `app/ui/e2e/tauri-journeys.spec.ts` -- conectar ao `tauri-driver` (WebView2/WebKitGTK) e importar `.uaifoot` de UJ-5 validando dia e hash `blake3` -- comprovar paridade cross-platform
- [ ] `.github/workflows/ci.yml` -- integrar execução das suítes E2E web e desktop nos jobs correspondentes -- evitar regressões no marco `0.1`

**Acceptance Criteria:**
- Given Playwright (Chromium, Firefox, WebKit) e `tauri-driver` (WebView2, WebKitGTK), when a suíte roda em janela `1366×768`, then UJ-1, UJ-3 e UJ-5 passam integralmente nas duas plataformas, com o `.uaifoot` exportado no navegador importando no desktop no mesmo dia e estado.
- Given as telas visitadas nas três jornadas, when executadas a auditoria axe e a navegação exclusiva por teclado, then todas passam sem violações críticas/sérias de acessibilidade e cada jornada é concluída sem mouse.

## Implementation Notes

## Spec Change Log

## Review Triage Log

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
