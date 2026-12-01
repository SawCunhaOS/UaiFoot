---
title: "Story 6.3: Layout de gestão, navegação e atalhos"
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
- [ ] `app/ui/src/i18n/{index.ts, pt-BR/nav.json}` -- inicializar `i18next` `pt-BR` com chaves de grupos, seções, barra superior e atalhos -- impedir strings hardcoded na UI
- [ ] `app/ui/src/router.tsx` -- definir registro de seções filtrado por marco (`0.1`) e rotas com deep links + histórico -- garantir navegação a ≤ 2 cliques e URLs restauráveis
- [ ] `app/ui/src/layouts/{AppShell.tsx, MatchShell.tsx}` -- implementar shell de gestão (sidebar + barra superior com clube/temporada, data, próximo compromisso, `?` e `Avançar`) e shell de partida -- separar fluxos de gestão e ao vivo
- [ ] `app/ui/src/shortcuts.ts` & `app/ui/src/components/ShortcutsHelpModal.tsx` -- registrar `Espaço`, `Esc`, `1`–`0` e `?`, bloqueando disparo em campos de texto -- habilitar navegação rápida por teclado
- [ ] `app/ui/src/__tests__/shell-shortcuts.test.tsx` -- testar filtro por marco, atalhos em foco normal vs `<input>`, `ShortcutsHelpModal` e deep links -- validar todos os ACs

**Acceptance Criteria:**
- Given um save aberto no `0.1`, when `AppShell` renderiza, then a sidebar agrupa `Principal`, `Time`, `Mundo` e `Gestão` omitindo seções de marcos futuros (`Treinos`, `Contratações`, `Meu clube`), e a barra superior mostra clube/temporada, data, próximo compromisso, `?` e `Avançar`.
- Given `shortcuts.ts`, when o usuário pressiona `Espaço`, `Esc`, `1`–`0` ou `?` fora de campos de texto, then executa a ação correspondente, enquanto dentro de campos editáveis nenhum atalho dispara.
- Given qualquer entidade navegável, when acessada por rota ou deep link, then voltar e histórico funcionam, todos os textos vêm do catálogo `pt-BR` e `MatchShell` existe separado para a partida ao vivo.

## Implementation Notes

## Spec Change Log

## Review Triage Log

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
