---
title: "Story 6.2: Tokens, temas e tipografia"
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
- [ ] `app/ui/public/fonts/` & `app/ui/src/theme/global.css` -- incluir arquivos `.woff2` de `Inter` e `Space Grotesk` e declarar `@font-face` locais + anel de foco `#4ADE80` -- eliminar dependência externa e garantir legibilidade
- [ ] `app/ui/src/theme/tokens.ts` -- definir paletas `dark` e `light` por papéis semânticos, escala de espaçamento, raios e alvos (`36px`/`44px`) -- padronizar design system
- [ ] `app/ui/src/theme/ThemeProvider.tsx` -- sincronizar tema e escala de fonte no DOM com atualização reativa sem reload -- permitir ajuste imediato pelo usuário
- [ ] `app/ui/e2e/theme-a11y.spec.ts` -- rodar axe nos temas escuro e claro em `1366×768` verificando contraste AA e ausência de scroll horizontal em escala aumentada -- assegurar acessibilidade contínua

**Acceptance Criteria:**
- Given `theme/tokens.ts`, when o tema escuro ou claro é aplicado, then os papéis semânticos usam as cores especificadas e a auditoria automatizada (axe no Playwright) confirma contraste AA nos dois temas.
- Given `Inter` e `Space Grotesk` servidas localmente, when o usuário ajusta a escala de fonte em `1366×768`, then o layout permanece funcional sem scroll horizontal no shell, com alvos ≥ 36 px (≥ 44 px nos principais) e foco visível em `#4ADE80`.

## Implementation Notes

## Spec Change Log

## Review Triage Log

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
