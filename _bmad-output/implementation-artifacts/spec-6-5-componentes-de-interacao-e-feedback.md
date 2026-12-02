---
title: "Story 6.5: Componentes de interação e feedback"
type: 'feature'
created: '2026-11-29'
status: 'done'
baseline_commit: 'd3b94c61106c904e771347cdf962326225ebc147'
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
- [x] `app/ui/src/components/PillTabs.tsx` & `MeterBar.tsx` -- implementar abas ARIA com navegação por setas e medidor com texto obrigatório (`valor · rótulo`) -- eliminar dependência exclusiva de cor
- [x] `app/ui/src/components/ConfirmDialog.tsx` & `ProgressModal.tsx` -- implementar focus trap, retorno de foco ao elemento gatilho, resumo de efeito e botão de cancelamento opcional -- proteger ações críticas e longas
- [x] `app/ui/src/components/{ToastBanner.tsx, EmptyState.tsx, AttributeTooltip.tsx, TutorialCoachmark.tsx}` -- implementar avisos `aria-live`, estado vazio explicativo, tooltip em hover+focus e tutorial desligável -- completar kit de interação
- [x] `app/ui/src/__tests__/feedback-components.test.tsx` -- testar teclado em `PillTabs`, texto do `MeterBar`, retorno de foco do `ConfirmDialog`, cancelamento e foco no `AttributeTooltip` -- verificar todos os ACs

**Acceptance Criteria:**
- Given `PillTabs`, `MeterBar` e `ConfirmDialog`, when utilizados, then abas respondem a teclado conforme ARIA tabs, medidor exibe valor e rótulo textual (`48 · alerta`) e diálogo exibe resumo do efeito prendendo e devolvendo o foco.
- Given `ProgressModal`, `EmptyState`, `ToastBanner`, `AttributeTooltip` e `TutorialCoachmark`, when acionados, then carregamento exibe progresso e cancelamento quando suportado, estado vazio explica o porquê, tooltip abre no hover e no foco e tutorial é opcional e desligável.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-12-02 — Review pass (retroativo, story já `done` sem review)
- verdicts: 11 achados (agrupados) — high 0, medium 7, low 3, false 0, maybe-false 1
- findings:
  - `[medium]` `[patch]` Esc só funciona com foco dentro do diálogo (após desabilitar botão o foco vai ao `body`) — `ConfirmDialog.tsx:101` e `ProgressModal.tsx:103` tratam Esc no `onKeyDown` do dialog; 3 camadas concordam. Patch pendente: tratar Esc no listener do `useFocusTrap` ou refocar o contêiner.
  - `[medium]` `[patch]` `AttributeTooltip` dentro de modal: Esc fecha o tooltip e também o modal — Listener em `window` roda depois do React. Patch pendente: fase de captura.
  - `[medium]` `[patch]` `ToastBanner` não pausa com hover/foco (WCAG 2.2.1) — Toast com ação some enquanto o usuário alcança o botão. Patch pendente.
  - `[medium]` `[patch]` Animações novas fora do bloco `prefers-reduced-motion` — Barra indeterminada, contagem do toast e transições. Patch pendente.
  - `[medium]` `[patch]` Lacunas de teste: backdrop ocioso/`closeOnBackdrop={false}`, clamp do progresso, foco do `ProgressModal` sem cancelar — Mutações nesses ramos não quebram testes. Patch pendente (testes).
  - `[medium]` `[defer]` `useFocusTrap`: pilha de modais, filtro de visibilidade, `inert`, sem teste direto — Só relevante com modais empilhados; tratar quando houver o caso.
  - `[medium]` `[defer]` Adoção em telas parcial (SavesScreen e assistente já usam; demissão/multa/avanço ainda não) — Adoção ocorre nas stories 6.15, 7.x e 8.x.
  - `[maybe-false]` `[defer]` `aria-busy` no dialog vs `aria-live`; `aria-describedby` só com tooltip aberto — Verificar em leitor de tela (NVDA/VoiceOver).
  - `[low]` `[reject]` Coachmark sem guard por ref contra duplo clique — O atributo `disabled` já bloqueia o 2º clique; duplo clique no mesmo tick é desprezível.
  - `[low]` `[reject]` `setTimeout` > 2^31, reset do timer ao trocar mensagem, live region montada com texto — Entradas fora do uso real.
  - `[low]` `[reject]` Arrastar do dialog ao backdrop, `Infinity` no MeterBar, 99,6% → 100%, ids duplicados no PillTabs — Cosmético ou entrada inválida; sem dano demonstrado.
- patches: classificados `patch` NÃO aplicados nesta passada (aguardam autorização do usuário).

| Origem | Local | Veredito | Rota | Evidência |
| :--- | :--- | :---: | :---: | :--- |
| edge-case / blind-hunter / verification-gap | `app/ui/src/components/ProgressModal.tsx:75-87` (`handleCancel` sem `catch` vaza unhandled rejection) | high | patch | Adicionar `catch` exibindo erro inline (`role="alert"`) com fallback `feedback.cancelErrorFallback` em `common.json`. |
| edge-case / blind-hunter | `app/ui/src/components/focusTrap.ts:34-86` (`initialFocusRef` desabilitado e fuga de foco quando botão entra em `disabled`) | medium | patch | Validar se `initialFocusRef` está habilitado/visível, filtrar `[hidden]`/`[inert]` e escutar `Tab` em `document` enquanto o modal estiver aberto. |
| edge-case / blind-hunter | `app/ui/src/components/PillTabs.tsx:117-130` (`tabIndex=-1` em todas as abas se `activeId` for inválido/desabilitado e interceptação de `Alt`/`Ctrl`/`Meta`) | medium | patch | Garantir `tabIndex={0}` na primeira aba habilitada como fallback e ignorar atalhos com `altKey`/`ctrlKey`/`metaKey`. |
| edge-case / blind-hunter | `app/ui/src/components/ToastBanner.tsx:38-48` (`durationMs=Infinity` e reset do timer a cada re-render por dependência em `onDismiss`) | medium | patch | Checar `Number.isFinite(durationMs)` e armazenar `onDismiss` em `useRef` para não reiniciar `setTimeout` em re-renders; colorir `.uaifoot-toast-progress` conforme o `tone`. |
| edge-case / blind-hunter | `app/ui/src/components/AttributeTooltip.tsx:26-61` (`Escape` não fecha tooltip aberto só por hover; `onBlur` reabre se hovered; `aria-expanded` sem clique) | medium | patch | Escutar `Escape` em `window` enquanto aberto, só limpar `dismissedByEscape` no `onBlur` se `!hovered`, e remover `aria-expanded` do gatilho puro de hover/foco. |
| edge-case / blind-hunter | `app/ui/src/components/ConfirmDialog.tsx:74-79` (clique duplo no mesmo tick antes do re-render de `submitting`) | medium | patch | Usar `submittingRef` síncrono para bloquear execução concorrente de `onConfirm`. |
| blind-hunter | `app/ui/src/components/EmptyState.tsx:1224-1240` (`role="status"` + `aria-live` envolvendo `<button>` interativo) | medium | patch | Trocar por `<section aria-labelledby={titleId}>` sem sobrescrever landmark com live region. |
| verification-gap | `app/ui/src/__tests__/feedback-components.test.tsx` (`ConfirmDialog` em andamento não testado) | medium | patch | Adicionar teste com promise pendente validando botões desabilitados, bloqueio de clique duplo, `Escape` e backdrop. |
| verification-gap | `app/ui/src/__tests__/feedback-components.test.tsx` (`TutorialCoachmark` erro assíncrono e lock não testados) | medium | patch | Testar rejeição (`role="alert"`), fallback de mensagem e estado pendente (`Salvando preferência...`) com bloqueio de clique duplo. |
| verification-gap | `app/ui/src/__tests__/feedback-components.test.tsx` (`ToastBanner` cleanup no unmount e botões `action`/`dismiss`) | medium | patch | Testar unmount antes de `durationMs`, clique em fechar manual, `action.onClick`, além de `ProgressModal` rejeitando `onCancel`, `PillTabs` fallback e `AttributeTooltip` `Escape` no hover. |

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

## Auto Run Result

Status: done (revisão retroativa executada em 2026-12-02)
Follow-up review recommendation: true — patches `medium` pendentes (ver Review Triage Log).
Verification: leitura do diff do commit da story e checagem das alegações no código atual; nenhum comando de teste novo.
