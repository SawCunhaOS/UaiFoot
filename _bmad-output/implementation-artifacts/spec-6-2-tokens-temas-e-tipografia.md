---
title: "Story 6.2: Tokens, temas e tipografia"
type: 'feature'
created: '2026-11-29'
status: 'done'
baseline_commit: 'd147dca2b2a821d22a1540943c3bf8fc91c1920d'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-6-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Cores hardcoded e fontes externas quebram o modo offline, geram baixo contraste em telas densas de gestão e causam estouro horizontal em resoluções como `1366×768`.

**Approach:** Centralizar tokens semânticos de tema escuro e claro, espaçamentos, raios e escala tipográfica em `src/theme/tokens.ts`, servindo `Inter` e `Space Grotesk` localmente e auditando contraste AA via axe.

## Boundaries & Constraints

**Always:**
- Tema escuro usa exatamente fundos `#0F1512`, `#17201B`, `#1E2A23`, bordas `#2A3830`, `#22302A`, texto `#E8EFEA`, `#9FB0A5`, acento `#4ADE80`, âmbar `#F5B841`, vermelho `#F87171` e azul `#93C5FD` mapeados a papéis semânticos (`sucesso`, `alerta`, `perigo`, `info`, `zonas`).
- Tema claro define os mesmos papéis semânticos preservando contraste mínimo WCAG AA (4,5:1 texto normal, 3:1 texto grande/ícones).
- Fontes `Inter` e `Space Grotesk` carregadas apenas de `app/ui/public/fonts/` sem Google Fonts ou rede.
- Alvos interativos com mínimo de `36px` (`44px` nos controles principais), foco visível com `#4ADE80` e layout sem scroll horizontal em `1366×768` mesmo com escala de fonte ampliada.

**Never:**
- Usar cores hexadecimais soltas fora de `tokens.ts` ou requisições externas de CSS/fontes.
- Remover anel de foco (`outline: none` sem substituto visível `#4ADE80`).
- Depender apenas de cor para comunicar estado (apoio textual entra na Story 6.5).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Tema escuro padrão | Preferência `theme: 'dark'` | Aplica variáveis CSS com paleta `#0F1512`/`#4ADE80` e papéis semânticos | Fallback seguro para `'dark'` |
| Troca para tema claro | Preferência `theme: 'light'` | Alterna todas as variáveis mantendo papéis e contraste AA | N/A |
| Escala de fonte ampliada | `fontScale: 1.15` ou `1.25` em `1366×768` | Textos escalam via `rem` sem scroll horizontal no shell | Overflow controlado por quebra/grid |
| Navegação por teclado | `Tab` sobre botões e inputs | Anel de foco `#4ADE80` visível e alvos ≥ 36 px (≥ 44 px principais) | N/A |

</frozen-after-approval>

## Code Map

- `app/ui/src/theme/tokens.ts` -- definição tipada de cores semânticas (`dark`/`light`), espaçamentos, raios, tamanhos de alvo e escala tipográfica
- `app/ui/src/theme/ThemeProvider.tsx` -- provedor aplicando `data-theme` e variável `--font-scale` no `:root`
- `app/ui/src/theme/global.css` -- `@font-face` locais, variáveis CSS, estilos base de foco `#4ADE80` e utilitários de alvo mínimo
- `app/ui/public/fonts/{Inter,SpaceGrotesk}/` -- arquivos `.woff2` locais versionados no repositório
- `app/ui/e2e/theme-a11y.spec.ts` -- auditoria Playwright + `@axe-core/playwright` em `1366×768` para os dois temas

## Tasks & Acceptance

**Execution:**
- [x] `app/ui/public/fonts/` & `app/ui/src/theme/global.css` -- incluir arquivos `.woff2` de `Inter` e `Space Grotesk` e declarar `@font-face` locais + anel de foco `#4ADE80` -- eliminar dependência externa e garantir legibilidade
- [x] `app/ui/src/theme/tokens.ts` -- definir paletas `dark` e `light` por papéis semânticos, escala de espaçamento, raios e alvos (`36px`/`44px`) -- padronizar design system
- [x] `app/ui/src/theme/ThemeProvider.tsx` -- sincronizar tema e escala de fonte no DOM com atualização reativa sem reload -- permitir ajuste imediato pelo usuário
- [x] `app/ui/e2e/theme-a11y.spec.ts` -- rodar axe nos temas escuro e claro em `1366×768` verificando contraste AA e ausência de scroll horizontal em escala aumentada -- assegurar acessibilidade contínua

**Acceptance Criteria:**
- Given `theme/tokens.ts`, when o tema escuro ou claro é aplicado, then os papéis semânticos usam as cores especificadas e a auditoria automatizada (axe no Playwright) confirma contraste AA nos dois temas.
- Given `Inter` e `Space Grotesk` servidas localmente, when o usuário ajusta a escala de fonte em `1366×768`, then o layout permanece funcional sem scroll horizontal no shell, com alvos ≥ 36 px (≥ 44 px nos principais) e foco visível em `#4ADE80`.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-12-02 — Review pass (retroativo, story já `done` sem review)
- verdicts: 11 achados (agrupados por causa raiz; 4 camadas) — high 0, medium 5, low 3, false 0, maybe-false 3
- findings:
  - `[medium]` `[patch]` Playwright e2e (tema/a11y) não roda no CI — `.github/workflows/ci.yml` não tem passo e2e (grep sem ocorrências); regressões de CSS passariam. Patch pendente: job `pnpm test:e2e`.
  - `[medium]` `[patch]` Anel de foco do tema claro (#4ADE80) ~1,6:1 contra fundos claros — Cálculo de contraste do token contra #F2F6F3/#FFFFFF fica abaixo de 3:1 (não-texto); nenhum teste cobre. Patch pendente: foco escuro no tema claro + teste.
  - `[medium]` `[defer]` e2e/axe só em `/sobre`; `incomplete` do axe ignorado — Telas densas reais vêm nas stories seguintes; ampliar a auditoria quando existirem.
  - `[medium]` `[defer]` `app_info_json` web e `commands.rs` sem teste de paridade — Valores são placeholders até a story de configurações; teste de uma linha quando o contrato for real.
  - `[medium]` `[defer]` `playwright.config.ts` fixa `/usr/bin/google-chrome`; alias `@` via `URL.pathname` quebra no Windows — Só importa quando o e2e entrar no CI Linux+Windows; resolver junto do job e2e.
  - `[maybe-false]` `[defer]` `ThemeProvider` pode lançar síncrono se `client.settings` faltar — Verificar se o tipo `GameClient.settings` é obrigatório; se for, é violação de contrato e não defeito.
  - `[maybe-false]` `[defer]` Fontes com `url('/fonts/...')` sob `base: './'` em subcaminho — Verificar build servido em subcaminho (a story 6.17 trata base versionada).
  - `[maybe-false]` `[defer]` Teste de corrida de settings tardio com asserção fraca (`await Promise.resolve()`) — Rodar mutação removendo o guard `userModifiedThemeRef` para ver se o teste falha.
  - `[low]` `[reject]` Cleanup no unmount do ThemeProvider; flash escuro→claro — Efeito só em testes/HMR; flash mitigado por `applyThemeToDocument` em `main.tsx`.
  - `[low]` `[reject]` Nits de scaffold: janela mínima, CSP `unsafe-inline`, bundle inativo, ícone único, `appVersion` fixa — Escopo de infraestrutura da 6.1/6.17; sem dano ao usuário na 6.2.
  - `[low]` `[reject]` min-height em inputs não textuais, fonte base ignora preferência do SO, anel de foco clipado em bordas — Cosmético; correção exigiria novas ramificações sem dano demonstrado.
- patches: classificados `patch` NÃO aplicados nesta passada (aguardam autorização do usuário).

| Origem | Local | Veredito | Rota | Evidência |
| :--- | :--- | :---: | :---: | :--- |
| blind-hunter | `app/ui/src/theme/global.css` (`/fonts/...` com `base: './'`) | medium | defer | Em deploy sob subpath `/vX.Y.Z/` (Story 6.17), URLs root-absolute precisam de reescrita; em dev/root atual funciona conforme Code Map (`public/fonts/`). |
| blind-hunter | `app/ui/src/theme/tokens.ts` (foco `#4ADE80` no tema claro) | false | reject | Requisito explícito da spec congelada (`foco visível em #4ADE80` nos dois temas). |
| blind-hunter / edge-case / verification-gap | `app/ui/src/theme/global.css` & `app/ui/e2e/theme-a11y.spec.ts` (`overflow-x: hidden` mascara overflow e quebra `sticky`) | medium | patch | `overflow-x: hidden` em `#root`/`body` bloqueia `position: sticky` e oculta overflow interno em `documentElement.scrollWidth`; trocar para `overflow-x: clip` e verificar `#root.scrollWidth <= #root.clientWidth`. |
| blind-hunter | `app/ui/src/screens/sobre/SobreScreen.tsx` (`filterQuery` sem uso e botão `"Confirmar preferência"` chamando `toggleTheme`) | low | patch | Estado morto e rótulo desalinhado com a ação; ajustar rótulo para `"Alternar tema"` e filtrar badges semânticos por `filterQuery`. |
| blind-hunter / edge-case | `app/ui/src/theme/ThemeProvider.tsx:71-91` (race condition em `settings.get()` vs clique prévio do usuário) | medium | patch | Se o usuário mudar tema/escala antes do `settings.get()` resolver, a resposta tardia sobrescreve a escolha; adicionar refs `userModifiedThemeRef`/`userModifiedScaleRef`. |
| blind-hunter | `app/ui/src/theme/ThemeProvider.tsx` (persistência via `settings.set`) | false | reject | Fora do escopo da 6.2 (`GameClient.settings.set` entra na Story 6.14). |
| blind-hunter | `app/ui/src/theme/ThemeProvider.tsx` (`root.style.fontSize` duplicado com CSS `calc()`) | low | patch | `html { font-size: calc(...) }` já aplica a escala; manter `--font-scale` como fonte única sem sobrepor `style.fontSize` inline. |
| blind-hunter | `app/ui/src/theme/global.css` (seletor `input` amplo estica checkbox/radio/hidden) | medium | patch | Restringir `min-height: var(--target-min)` a `input:not([type='checkbox']):not([type='radio']):not([type='hidden'])`. |
| blind-hunter / edge-case | `app/ui/src/__tests__/theme.test.tsx:91` (contraste omite `bg.subtle`) | low | patch | Adicionar `palette.bg.subtle` ao loop de verificação WCAG AA. |
| blind-hunter / verification-gap | `app/ui/src/__tests__/theme.test.tsx:179-205` (falta teste de rejeição e valores inválidos de `settings.get()`) | medium | patch | Adicionar casos de rejeição e payload inválido/fora de faixa no `ThemeProvider` e limpar atributos do `documentElement` no `afterEach`. |
| blind-hunter / verification-gap | `app/ui/package.json` (sem script `test:e2e`) | medium | patch | Adicionar `"test:e2e": "playwright test"` em `app/ui/package.json` (job CI entra na 6.1/6.18). |
| blind-hunter | `app/ui/src/theme/tokens.ts` (`--font-mono` usa `Space Grotesk`) | low | reject | Cosmético e intencional conforme referência visual (`Space Grotesk` + `tabular-nums`). |
| blind-hunter | `app/ui/eslint.config.js` & `global.css` (`src/theme/**` fora da regra de fronteira e `--hero-glow-default` sem uso) | low | patch | Incluir `src/theme/**` na regra ESLint de fronteira e usar `var(--hero-glow-default)` no fallback de `.uaifoot-hero-match-glow`. |
| edge-case | `app/ui/playwright.config.ts:4-33` (`PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH` em `use` em vez de `use.launchOptions`) | medium | patch | Aninhar `executablePath` dentro de `launchOptions`. |
| edge-case | `app/ui/e2e/theme-a11y.spec.ts:13-18` (URLs `data:`/`blob:` falham `externalRequests`) | low | patch | Filtrar apenas protocolos `http:` e `https:`. |

## Design Notes

Centralizar tokens como CSS custom properties geradas a partir de `tokens.ts` permite alternar temas e escalas instantaneamente sem re-renderizar árvores inteiras, mantendo tipagem forte no TypeScript.

```ts
export type SemanticTone = 'success' | 'warning' | 'danger' | 'info' | 'zonePromotion' | 'zoneRelegation';
export interface ThemeTokens {
  bg: { base: string; surface: string; elevated: string };
  border: { default: string; subtle: string };
  text: { primary: string; secondary: string };
  accent: string;
  semantic: Record<SemanticTone, string>;
}
```

## Verification

**Commands:**
- `pnpm --dir app/ui test` -- expected: validação unitária de tokens e `ThemeProvider` verde
- `pnpm --dir app/ui exec playwright test e2e/theme-a11y.spec.ts` -- expected: 0 violações de contraste AA no axe em `dark` e `light` e `scrollWidth <= clientWidth` em `1366×768`

## Referência Visual do Protótipo (`Docs/prototipo-final-uaifoot.html`)
- Seguir `Docs/prototipo-final-uaifoot.html` como referência visual oficial do frontend.
- Incluir micro-interações e profundidade visual: barra superior translúcida (*glassmorphism*), cards com luz superior sutil, pílulas de força coloridas por faixa (`elite`/`good`/`mid`), card Hero do próximo jogo com gradiente ambiente das cores dos clubes, ponto pulsante `● AO VIVO` no ticker e suporte obrigatório a `prefers-reduced-motion: reduce`.

## Auto Run Result

Status: done (revisão retroativa executada em 2026-12-02)
Follow-up review recommendation: true — patches `medium` pendentes (ver Review Triage Log).
Verification: leitura do diff do commit da story e checagem das alegações no código atual; nenhum comando de teste novo.
