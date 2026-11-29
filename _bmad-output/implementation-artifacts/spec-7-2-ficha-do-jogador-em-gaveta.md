---
title: "Story 7.2: Ficha do jogador em gaveta"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-7-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O usuário precisa consultar atributos técnicos, físicos, mentais e de goleiro, além de estado atual e média de atuações de qualquer atleta sem perder a tela corrente de elenco, tática, pré-jogo ou pós-jogo.

**Approach:** Criar `PlayerDrawerView` em `crates/engine/src/views/player.rs` e o componente global `app/ui/src/components/PlayerDrawer.tsx` controlado por deep link em `router.tsx` e foco acessível via `uiStore.ts`.

## Boundaries & Constraints

**Always:** Abrir a gaveta a partir de qualquer nome de atleta clicável ou acionável via teclado (`Enter`/`Space`); implementar focus trap completo e fechamento por `Esc` devolvendo foco ao elemento disparador; suportar deep link via query/param em `router.tsx`; entregar atributos inteiros `1–99` e média de estrelas apenas pelo engine (AD-5).

**Never:** Exibir salário, duração de contrato, valor de mercado ou satisfação no marco 0.1; calcular estrelas ou agrupamentos de atributos no cliente; usar strings literais fora de `app/ui/src/i18n/pt-BR/*.json`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Abertura por clique ou teclado | Nome do atleta em Elenco, Tática, Pré-jogo ou Pós-jogo | Abre `PlayerDrawer` com camisa/número, bandeira, posição, idade, traços, força, clube/divisão, média ★ (jogos), 4 grupos e estado | N/A |
| Abertura por deep link | URL com parâmetro de atleta válido na rota atual | Monta gaveta automaticamente após carregar `PlayerDrawerView` | N/A |
| Navegação e retorno de foco | Usuário pressiona `Tab` dentro da gaveta e depois `Esc` | Foco permanece preso na gaveta e `Esc` devolve foco ao gatilho original | N/A |
| Atleta sem jogos na temporada | `matches_played == 0` | Exibe traço/rótulo `s/n` e contagem `0 jogos` no cabeçalho | N/A |
| `PlayerId` inexistente no `World` | Deep link manipulado ou inválido | Engine retorna erro tipado; UI fecha gaveta e mostra banner i18n | `EngineError::NotFound` |

</frozen-after-approval>

## Code Map

- `crates/engine/src/views/player.rs` -- projeção de `PlayerDrawerView` com grupos Técnicos, Físicos, Mentais e Goleiro
- `crates/engine/src/dto.rs` -- structs `PlayerDrawerView` e `AttributeGroupDto` exportadas via `specta`
- `app/ui/src/api/usePlayerDrawer.ts` -- query `GameClient` sob demanda pelo `playerId` ativo
- `app/ui/src/store/uiStore.ts` -- referência do elemento disparador para restauração de foco
- `app/ui/src/router.tsx` -- parâmetro de search/deep link (`?player=<id>`) sincronizado com a gaveta
- `app/ui/src/components/PlayerDrawer.tsx` -- gaveta reutilizável com `KitSvg`, `CountryFlag`, `StarRating`, `MeterBar` e `AttributeTooltip`
- `app/ui/src/i18n/pt-BR/player.json` -- rótulos dos 4 grupos de atributos, características e estados

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/{dto.rs, views/player.rs}` -- expor `PlayerDrawerView` com clube/divisão, camisa, nacionalidade, características (até 2), força, média ★ + jogos, 4 grupos `1–99` e estado -- manter fonte única de verdade
- [ ] `app/ui/src/{router.tsx, store/uiStore.ts, api/usePlayerDrawer.ts}` -- conectar abertura por deep link e rastreio do gatilho de foco -- preservar contexto da rota ativa
- [ ] `app/ui/src/components/PlayerDrawer.tsx` -- implementar header com `KitSvg`/`CountryFlag`, barra de atributos por grupo, focus trap e fechamento por `Esc` -- cumprir UX-DR19 e acessibilidade AA
- [ ] `crates/engine/tests/` e `app/ui/src/__tests__/PlayerDrawer.test.tsx` -- testar abertura, grupos `1–99`, deep link, `Esc` com retorno de foco e ausência de salário/satisfação -- cobrir matriz I/O

**Acceptance Criteria:**
- Given qualquer nome de jogador na UI, when acionado por clique ou teclado, then abre `PlayerDrawer` exibindo camisa e número, bandeira, nome, posição, idade, características, força, clube/divisão, média ★ (jogos), atributos por grupo e estado.
- Given a gaveta aberta, when o usuário pressiona `Esc`, then a gaveta fecha, limpa o parâmetro de deep link e devolve o foco ao botão ou link que a abriu.
- Given o marco 0.1, when a gaveta é inspecionada no DOM e no DTO, then não há nenhum campo ou texto de salário nem satisfação.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

`PlayerDrawerView` agrupa os atributos nas quatro categorias canônicas do domínio e omite campos de contrato até os épicos de finanças/mercado, enquanto `PlayerDrawer.tsx` armazena `lastFocusedElement` antes de mover o foco para o botão de fechar.

```ts
export interface PlayerDrawerState {
  playerId: number | null;
  open: (playerId: number, triggerEl?: HTMLElement | null) => void;
  close: () => void;
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-engine player_drawer` -- expected: `PlayerDrawerView` serializa grupos e trata `PlayerId` ausente
- `pnpm --filter @uaifoot/ui test PlayerDrawer` -- expected: testes de focus trap, retorno de foco no `Esc` e deep link passam
