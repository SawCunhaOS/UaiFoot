---
title: "Story 21.1: Comparador de jogadores lado a lado"
type: 'feature'
created: '2026-12-01'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-21-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Com 16 atributos, posições com familiaridade e características, comparar um titular com um alvo de mercado ou reserva exige abrir e fechar gavetas de ficha alternadamente.

**Approach:** Criar `ViewRequest::ComparePlayers { player_a, player_b, position }` no engine e um modal/gaveta dupla `PlayerCompareModal.tsx` acessível em 1 clique a partir de Elenco, Ficha do jogador, Busca global, Contratações e Leilões.

## Boundaries & Constraints

**Always:** Calcular todas as diferenças (`delta`) e força efetiva por posição no engine (`crates/engine/src/views/players.rs`); destacar vantagem com número + sinal (`+7` / `-4`) além de cor (acessibilidade AA); manter `1366×768` sem scroll horizontal e fechar com `Esc` devolvendo foco.

**Never:** Revelar potencial numérico oculto (exibir apenas a faixa qualitativa para juniores); calcular força efetiva no TypeScript.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Comparar dois jogadores de linha | `player_a`, `player_b`, posição selecionável | Exibe lado a lado os 16 atributos agrupados, força efetiva na posição, características, idade, forma, média ★ e salário/contrato | N/A |
| Jogador inexistente | ID inválido | Retorna erro tipado sem crash | `EngineError::NotFound` + `ToastBanner` |

</frozen-after-approval>

## Code Map

- `crates/engine/src/views/players.rs` -- `PlayerComparisonDto` (atributos, deltas inteiros, força efetiva na posição escolhida)
- `app/ui/src/components/PlayerCompareModal.tsx` -- visualização lado a lado com seletor de posição e troca rápida do segundo jogador

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/views/players.rs` -- implementar `ViewRequest::ComparePlayers` com deltas e força efetiva por posição -- manter zero cálculo na UI
- [ ] `app/ui/src/components/PlayerCompareModal.tsx` -- montar modal acessível e integrar botão "Comparar" em `PlayerDrawer`, Elenco, Busca e Contratações/Leilões -- acesso em ≤ 2 cliques

**Acceptance Criteria:**
- Given dois jogadores quaisquer do `World`, when o usuário abre o Comparador, then vê todos os 16 atributos, deltas numéricos, características, posições, forma e força efetiva lado a lado com acessibilidade AA e teclado completo.

## Verification

**Commands:**
- `cargo test -p uaifoot-engine -- compare_players` -- expected: projeção e deltas inteiros validados
- `pnpm --filter @uaifoot/ui test PlayerCompare` -- expected: renderização e navegação por teclado passam

## Referência Visual do Protótipo (`Docs/prototipo-final-uaifoot.html`)
- Permitir selecionar **2 a 3 jogadores** diretamente por checkbox nas tabelas (Elenco, Busca, Leilão) para abrir o Comparador lado a lado com destaque do melhor valor em cada linha.
