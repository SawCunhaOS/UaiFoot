---
title: "Story 6.5: Componentes de interação e feedback"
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

**Problem:** Controles ad-hoc sem foco gerenciado, barras apenas coloridas ou carregamentos sem cancelamento tornam ações críticas (demissão, multa, avanço) confusas e inacessíveis por teclado ou leitor de tela.

**Approach:** Construir os componentes reutilizáveis `PillTabs`, `MeterBar`, `ConfirmDialog`, `ToastBanner`, `ProgressModal`, `EmptyState`, `AttributeTooltip` e `TutorialCoachmark` com semântica WAI-ARIA completa e feedback textual explícito.

## Boundaries & Constraints

**Always:**
- `PillTabs.tsx` implementa `role="tablist"`, `role="tab"`, `aria-selected` e navegação por setas (`ArrowLeft`/`ArrowRight`, `Home`/`End`).
- `MeterBar.tsx` exibe sempre valor numérico + rótulo textual ao lado da barra (ex.: `48 · alerta`), nunca comunicando estado apenas por cor.
- `ConfirmDialog.tsx` prende o foco (`focus trap`) enquanto aberto, devolve o foco ao gatilho ao fechar e exibe explicitamente o resumo do efeito/multa antes de confirmar.
- `ProgressModal.tsx` mostra barra/progresso, estado e botão de cancelamento quando `onCancel` é fornecido.
- `AttributeTooltip.tsx` abre tanto por hover quanto por foco de teclado; `TutorialCoachmark.tsx` é opcional e pode ser desligado via `GameClient.settings`.

**Never:**
- Usar `window.confirm`, `window.alert` ou modais sem retorno de foco.
- Renderizar estado vazio silencioso sem explicar o motivo e próximo passo ao jogador.
- Disparar persistência de preferências do tutorial direto no `localStorage` dentro do componente (usar callback/prop para `GameClient.settings`).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Navegação em PillTabs | Foco na aba 1 e tecla `ArrowRight` | Move seleção/foco para aba 2 e atualiza `aria-selected` | Volta ao início após última aba |
| Medidor em zona crítica | `value: 48, label: 'alerta', tone: 'warning'` | Barra âmbar + texto visível `48 · alerta` | Valores fora de `0..100` são clampados |
| Confirmação com multa | `ConfirmDialog` aberto com `effectSummary` | Foco preso no diálogo; `Esc` cancela e restaura foco no botão original | Confirmação assíncrona exibe erro inline |
| Progresso cancelável | `ProgressModal` com `cancellable: true` | Mostra progresso atual e aciona `onCancel` ao clicar/pressionar `Esc` | Estado `cancelling` desabilita clique duplo |
| Dica de atributo / tutorial | Foco via `Tab` em `AttributeTooltip` ou tutorial desligado | Tooltip abre no foco; `TutorialCoachmark` não renderiza quando desativado | N/A |

</frozen-after-approval>

## Code Map

- `app/ui/src/components/PillTabs.tsx` -- abas estilo pílula com padrão WAI-ARIA Tabs e setas de teclado
- `app/ui/src/components/MeterBar.tsx` -- medidor acessível exibindo barra + valor + rótulo textual semântico
- `app/ui/src/components/ConfirmDialog.tsx` -- diálogo modal com resumo de efeito, focus trap e retorno de foco
- `app/ui/src/components/ToastBanner.tsx` -- notificações e banners inline acessíveis (`aria-live`)
- `app/ui/src/components/ProgressModal.tsx` -- modal de progresso com suporte a cancelamento
- `app/ui/src/components/EmptyState.tsx` -- estado vazio padronizado explicando o porquê e ação sugerida
- `app/ui/src/components/AttributeTooltip.tsx` -- explicação de atributo disparada por hover e foco
- `app/ui/src/components/TutorialCoachmark.tsx` -- dica contextual opcional com opção de desligar

## Tasks & Acceptance

**Execution:**
- [ ] `app/ui/src/components/PillTabs.tsx` & `MeterBar.tsx` -- implementar abas ARIA com navegação por setas e medidor com texto obrigatório (`valor · rótulo`) -- eliminar dependência exclusiva de cor
- [ ] `app/ui/src/components/ConfirmDialog.tsx` & `ProgressModal.tsx` -- implementar focus trap, retorno de foco ao elemento gatilho, resumo de efeito e botão de cancelamento opcional -- proteger ações críticas e longas
- [ ] `app/ui/src/components/{ToastBanner.tsx, EmptyState.tsx, AttributeTooltip.tsx, TutorialCoachmark.tsx}` -- implementar avisos `aria-live`, estado vazio explicativo, tooltip em hover+focus e tutorial desligável -- completar kit de interação
- [ ] `app/ui/src/__tests__/feedback-components.test.tsx` -- testar teclado em `PillTabs`, texto do `MeterBar`, retorno de foco do `ConfirmDialog`, cancelamento e foco no `AttributeTooltip` -- verificar todos os ACs

**Acceptance Criteria:**
- Given `PillTabs`, `MeterBar` e `ConfirmDialog`, when utilizados, then abas respondem a teclado conforme ARIA tabs, medidor exibe valor e rótulo textual (`48 · alerta`) e diálogo exibe resumo do efeito prendendo e devolvendo o foco.
- Given `ProgressModal`, `EmptyState`, `ToastBanner`, `AttributeTooltip` e `TutorialCoachmark`, when acionados, then carregamento exibe progresso e cancelamento quando suportado, estado vazio explica o porquê, tooltip abre no hover e no foco e tutorial é opcional e desligável.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Centralizar um utilitário leve de focus trap em `ConfirmDialog` e `ProgressModal` (salvando `document.activeElement` na abertura e restaurando em `useEffect` cleanup) evita bugs de foco perdido em WebKitGTK e WebView2.

```tsx
export interface MeterBarProps {
  value: number;
  statusLabel: string;
  tone: 'success' | 'warning' | 'danger' | 'info';
  ariaLabel: string;
}
```

## Verification

**Commands:**
- `pnpm --dir app/ui test src/__tests__/feedback-components.test.tsx` -- expected: todos os testes unitários de ARIA, foco, tooltips e estados verdes
- `pnpm --dir app/ui exec tsc --noEmit` -- expected: compilação estrita sem erros

## Referência de Feedback Visual (`Docs/prototipo-final-uaifoot.html`)
- **Modais e gavetas sem piscamento:** ao atualizar o conteúdo de um modal ou gaveta já aberto, reutilizar o container existente preservando o scroll interno (nunca destruir e re-animar o backdrop).
- **Retorno visual rico:** toasts com barra de progresso regressiva, pulso na data da barra superior ao avançar o calendário e pílulas flutuantes de variação financeira (`+R$` / `-R$`) em transações, obras e bilheteria.
