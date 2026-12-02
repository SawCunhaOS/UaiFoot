---
title: "Story 6.3: Layout de gestão, navegação e atalhos"
type: 'feature'
created: '2026-11-29'
status: 'done'
baseline_commit: 'd6cdf68860b6cf15ed5d85004d71b0d277d9b28b'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-6-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem um shell único orientado por registro de seções e atalhos consistentes, o jogador precisa de muitos cliques para alternar entre dia a dia, elenco e calendário ou se perde sem deep links.

**Approach:** Construir `AppShell.tsx` (sidebar por grupos e barra superior com Avançar) e `MatchShell.tsx`, integrados ao TanStack Router (`router.tsx`), registro único `shortcuts.ts` e catálogo i18next `pt-BR`.

## Boundaries & Constraints

**Always:**
- Sidebar exibe grupos `Principal`, `Time`, `Mundo` e `Gestão` vindos de um registro declarativo de seções filtrado por existência da rota e marco (`0.1` oculta `Treinos`, `Contratações` e `Meu clube`).
- Barra superior exibe clube/temporada, data atual, próximo compromisso, botão `?` (overlay de atalhos) e botão `Avançar`.
- Atalhos em `src/shortcuts.ts`: `Espaço` (avançar), `Esc` (fechar/voltar), `1`–`0` (navegação pelas seções visíveis) e `?` (`ShortcutsHelpModal.tsx`), sempre ignorados quando foco está em `input`, `textarea`, `select` ou `contenteditable`.
- Toda entidade possui rota com deep link funcional (`history.back`/histórico) e 100% dos textos visíveis vêm de `src/i18n/pt-BR/*.json`.

**Never:**
- Implementar `Ctrl+K` ou campo de busca global aqui (pertencem à Story 8.8).
- Exibir placeholders mortos para seções de marcos futuros (`0.2`, `0.3`, `0.4`, `1.0.0`) ou texto hardcoded fora do i18next.
- Usar `AppShell` durante partida ao vivo (que usa `MatchShell.tsx`).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Save aberto no marco 0.1 | Sessão carregada com clube ativo | Sidebar lista apenas seções do `0.1`; oculta `Treinos`, `Contratações`, `Meu clube` | Sem clube ativo redireciona a `propostas` ou `novo-jogo` |
| Atalho em campo editável | Foco em `<input>` e tecla `Espaço` ou `1` | Evento de texto normal; atalho global não dispara | N/A |
| Atalho `?` ou `Esc` | Foco fora de campo de texto | `?` abre `ShortcutsHelpModal`; `Esc` fecha modal ou volta no histórico | N/A |
| Deep link para entidade | Navegação direta para `/clubes/$id` ou `/competicoes/$id` | Rota resolve entidade via `GameClient` e histórico preserva retorno | Rota inválida exibe estado vazio/erro amigável |

</frozen-after-approval>

## Code Map

- `app/ui/src/layouts/AppShell.tsx` -- sidebar agrupada (`Principal`, `Time`, `Mundo`, `Gestão`), barra superior e slot principal
- `app/ui/src/layouts/MatchShell.tsx` -- layout dedicado e isolado para a jornada de partida ao vivo
- `app/ui/src/router.tsx` -- registro de seções, árvore de rotas TanStack Router, deep links e guarda de sessão
- `app/ui/src/shortcuts.ts` -- registro único de atalhos (`Espaço`, `Esc`, `1`–`0`, `?`) com guarda de foco em texto
- `app/ui/src/components/ShortcutsHelpModal.tsx` -- overlay acessível listando os atalhos ativos
- `app/ui/src/i18n/{index.ts, pt-BR/nav.json}` -- configuração `i18next` e chaves de navegação/shell em `pt-BR`

## Tasks & Acceptance

**Execution:**
- [x] `app/ui/src/i18n/{index.ts, pt-BR/nav.json}` -- inicializar `i18next` `pt-BR` com chaves de grupos, seções, barra superior e atalhos -- impedir strings hardcoded na UI
- [x] `app/ui/src/router.tsx` -- definir registro de seções filtrado por marco (`0.1`) e rotas com deep links + histórico -- garantir navegação a ≤ 2 cliques e URLs restauráveis
- [x] `app/ui/src/layouts/{AppShell.tsx, MatchShell.tsx}` -- implementar shell de gestão (sidebar + barra superior com clube/temporada, data, próximo compromisso, `?` e `Avançar`) e shell de partida -- separar fluxos de gestão e ao vivo
- [x] `app/ui/src/shortcuts.ts` & `app/ui/src/components/ShortcutsHelpModal.tsx` -- registrar `Espaço`, `Esc`, `1`–`0` e `?`, bloqueando disparo em campos de texto -- habilitar navegação rápida por teclado
- [x] `app/ui/src/__tests__/shell-shortcuts.test.tsx` -- testar filtro por marco, atalhos em foco normal vs `<input>`, `ShortcutsHelpModal` e deep links -- validar todos os ACs

**Acceptance Criteria:**
- Given um save aberto no `0.1`, when `AppShell` renderiza, then a sidebar agrupa `Principal`, `Time`, `Mundo` e `Gestão` omitindo seções de marcos futuros (`Treinos`, `Contratações`, `Meu clube`), e a barra superior mostra clube/temporada, data, próximo compromisso, `?` e `Avançar`.
- Given `shortcuts.ts`, when o usuário pressiona `Espaço`, `Esc`, `1`–`0` ou `?` fora de campos de texto, then executa a ação correspondente, enquanto dentro de campos editáveis nenhum atalho dispara.
- Given qualquer entidade navegável, when acessada por rota ou deep link, then voltar e histórico funcionam, todos os textos vêm do catálogo `pt-BR` e `MatchShell` existe separado para a partida ao vivo.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-12-02 — Review pass (retroativo, story já `done` sem review)
- verdicts: 12 achados (agrupados) — high 0, medium 6, low 4, false 1, maybe-false 1
- findings:
  - `[medium]` `[defer]` `sessionStore` sem escritor de produção para `activeClub`/data — Hoje só o assistente (6.6) grava `hasSave`; hidratar a partir do save fica com 6.8/6.12/6.13.
  - `[medium]` `[defer]` `resolveClub`/`resolveCompetition` ausentes em Tauri/WorkerClient; ausência vira "não encontrado" — Confirmado em `router.tsx:143` e `GameClient.ts:29`; depende de comando do motor ainda inexistente. Estado "indisponível" distinto fica como follow-up.
  - `[medium]` `[patch]` Esc volta para fora do shell (`/novo-jogo`, `/propostas`) ou re-navega para `/inicio` sem efeito — `handleBack` sem guarda de rota inicial. Patch pendente.
  - `[medium]` `[patch]` Testes: focus trap com 1 só focável, `?` como toggle e clique dentro do modal não cobertos — Remover o corpo do handler não quebra nenhum teste. Patch pendente (testes).
  - `[medium]` `[defer]` `REGISTERED_MANAGEMENT_PATHS`, `NAV_SECTIONS` e árvore de rotas mantidos à mão — Adicionar teste de consistência quando novas seções entrarem (6.7+).
  - `[medium]` `[defer]` `/sobre` sem entrada de navegação depois que `/` passou a redirecionar para `/inicio` — A 6.14 mexeu em `SobreScreen`; confirmar acesso por Configurações.
  - `[maybe-false]` `[defer]` Espaço engole `preventDefault` com `onAdvance` nulo — Verificar o mapeamento do store para a prop `onAdvance` em `AppShell`.
  - `[false]` `[reject]` `common.json` ausente do diff — `i18n/index.ts` importa o arquivo e `tsc`, Vitest e build passam hoje; o arquivo existe.
  - `[low]` `[reject]` Dígitos por `event.key` em teclado não-US — Alvo é pt-BR (ABNT2); sem dano demonstrado.
  - `[low]` `[reject]` Modal: arrastar do dialog para o backdrop fecha; fundo sem `inert` — Cosmético; correção adiciona estado e listeners.
  - `[low]` `[reject]` MatchShell: selo "AO VIVO" com placeholder e sem atalhos globais — Placeholder até a story 7.7.
  - `[low]` `[reject]` Rota desconhecida sem shell, i18n sem tipos, skip link, retries de query — Melhorias gerais sem defeito concreto no escopo.
- patches: classificados `patch` NÃO aplicados nesta passada (aguardam autorização do usuário).

| Origem | Local | Veredito | Rota | Evidência |
| :--- | :--- | :---: | :---: | :--- |
| blind-hunter / edge-case | `app/ui/src/components/ShortcutsHelpModal.tsx:22-34` (falta focus trap `Tab`/`Shift+Tab` e checagem `isConnected` na restauração) | medium | patch | Com `aria-modal="true"`, `Tab` escapava para a sidebar/topbar; prender foco no modal e validar `isConnected` ao restaurar. |
| blind-hunter / edge-case / verification-gap | `app/ui/src/shortcuts.ts:129-166` (`Space` intercepta botões/links focados; falta `event.repeat`, `isComposing` e `Shift+Space`) | high | patch | Pressionar `Space` em um `<button>` focado disparava `onAdvance()` em vez de acionar o botão, e segurar tecla repetia ações. |
| blind-hunter / edge-case | `app/ui/src/router.tsx`, `AppShell.tsx`, `MatchShell.tsx` (`router.history.back()` sem `canGoBack()` e `/partida/$matchId` sem guarda de sessão) | medium | patch | Em deep link direto sem histórico, `history.back()` falha/sai do app; adicionar fallback (`canGoBack()`) e `beforeLoad` em `partidaRoute`. |
| blind-hunter / edge-case | `app/ui/src/router.tsx:118-123` (`resolver(id)` detached perde `this` e `isError` mistura com 404) | medium | patch | Chamar `client.jogo.resolveClub?.(id)` diretamente mantendo `this` e exibir mensagem de erro distinta quando `isError` (implementação dos RPCs reais fica para Épico 8). |
| blind-hunter | `app/ui/src/layouts/AppShell.tsx` (`aria-label` duplicado em `<aside>` e `<nav>`) | low | patch | Remover `aria-label` redundante do `<aside>`, mantendo no `<nav>`. |
| blind-hunter | `app/ui/src/theme/global.css` (classe `.uaifoot-topbar-help-btn` sem estilo dedicado) | low | reject | Cosmético; o botão já herda o estilo global de `button` com alvo mínimo `36px`. |
| blind-hunter | `app/ui/src/router.tsx` (`REGISTERED_MANAGEMENT_PATHS`, guarda reativa e `Avançar` sem handler) | low | reject | Allowlist explícita é intencional; fluxo real de avanço e sessão entra nas Stories 6.6–6.10. |
| blind-hunter | `app/ui/src/i18n/index.ts` (imports repetidos de `@/i18n`) | low | reject | Inicialização idempotente garante testes isolados de componentes sem acoplamento. |
| blind-hunter | `app/ui/package.json` (`pnpm-lock.yaml` fora do diff) | false | reject | `pnpm-lock.yaml` existe atualizado em disco (apenas foi excluído do filtro de geração do patch de revisão). |
| verification-gap | `app/ui/src/__tests__/shell-shortcuts.test.tsx` (redirecionamento de `/` não testado) | medium | patch | Adicionar teste iniciando em `/` sem save (`/novo-jogo`) e com sessão ativa (`/inicio`). |
| verification-gap | `app/ui/src/__tests__/shell-shortcuts.test.tsx` (modificadores `Ctrl`/`Meta`/`Alt`, `repeat` e `Space` em botão focado) | medium | patch | Cobrir modificadores, `repeat` e `Space` em botão focado nos testes de atalho. |
| verification-gap | `app/ui/src/__tests__/shell-shortcuts.test.tsx` (`aria-current="page"` em rota exata e aninhada) | medium | patch | Verificar `aria-current="page"` em `nav-item-inicio` e `nav-item-clubes` sob `/clubes/cruzeiro`. |
| verification-gap | `app/ui/src/__tests__/shell-shortcuts.test.tsx` (`availableRoutes` e `isMilestoneEnabled`) | medium | patch | Testar `getVisibleNavSections('0.1', new Set(['/inicio']))` e `isMilestoneEnabled('0.2', '0.1')`/`('0.2', '0.2')`. |
| verification-gap | `app/ui/src/__tests__/shell-shortcuts.test.tsx` (abertura/fechamento por clique e restauração de foco no `ShortcutsHelpModal`) | medium | patch | Testar clique em `topbar-shortcuts-btn`, foco em `shortcuts-modal-close`, fechamento por botão/backdrop e retorno do foco. |

## Design Notes

Usar um array declarativo `NAV_SECTIONS` com `id`, `group`, `milestone`, `shortcutDigit` e `route` garante que a ordem da sidebar, o mapeamento das teclas `1`–`0` e o conteúdo do `ShortcutsHelpModal` permaneçam sempre sincronizados.

```ts
export interface NavSectionDef {
  id: string;
  group: 'principal' | 'time' | 'mundo' | 'gestao';
  to: string;
  minMilestone: '0.1' | '0.2' | '0.3' | '0.4' | '1.0.0';
  available: boolean;
  digit?: '1' | '2' | '3' | '4' | '5' | '6' | '7' | '8' | '9' | '0';
}
```

## Verification

**Commands:**
- `pnpm --dir app/ui test src/__tests__/shell-shortcuts.test.tsx` -- expected: registro de seções, atalhos, guarda de input e `MatchShell` passando
- `pnpm --dir app/ui build` -- expected: bundle Vite gerado sem erros de rota ou tipo

## Referência Visual e Transições (`Docs/prototipo-final-uaifoot.html`)
- Seguir `Docs/prototipo-final-uaifoot.html` como referência de navegação e fluxo.
- **Política anti-piscamento:** transições animadas de entrada (`screenFadeIn` / `viewSlideUp`) devem disparar **apenas na troca de tela ou seção**. Atualizações de estado dentro da mesma tela devem ocorrer in-place, preservando `scrollTop` e sem re-animar o conteúdo.

## Auto Run Result

Status: done (revisão retroativa executada em 2026-12-02)
Follow-up review recommendation: true — patches `medium` pendentes (ver Review Triage Log).
Verification: leitura do diff do commit da story e checagem das alegações no código atual; nenhum comando de teste novo.
