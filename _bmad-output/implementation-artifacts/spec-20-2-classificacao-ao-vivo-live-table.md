---
title: "Story 20.2: Classificação ao vivo (Live Table) na rodada simultânea"
type: 'feature'
created: '2026-12-01'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-20-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Nas rodadas decisivas de título, acesso ou rebaixamento, ver apenas os placares paralelos não mostra imediatamente quem está subindo ou caindo na tabela naquele minuto.

**Approach:** Calcular uma tabela projetada em `crates/engine/src/views/match_live.rs` somando os placares parciais da rodada em andamento sobre a tabela oficial, e exibi-la num painel/aba "Classificação ao vivo" dentro da tela ao vivo (tanto em "Minha partida" quanto em "Todas as partidas simultâneas").

## Boundaries & Constraints

**Always:** Calcular a Live Table como projeção pura somente leitura em `views/match_live.rs` (nunca mutando a tabela oficial no `World` antes de `PostMatch`); aplicar exatamente os mesmos critérios de desempate (`Tiebreaker`) e zonas (`ZoneDef`) da competição; indicar variação de posição (`▲ +2`, `▼ -1`, `—`) com texto e ícone (não só cor).

**Never:** Alterar pontuação oficial antes do fim da rodada ou divergir do resultado final ao clicar em "Pular para o resultado".

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Gol em qualquer jogo da rodada | `match_step(Minuto)` altera placar parcial | Live Table recalcula pontos, saldo, posição e delta (`▲`/`▼`) instantaneamente | N/A |
| Rodada de mata-mata (sem tabela) | Jogo eliminatório | Aba "Classificação ao vivo" exibe placar agregado / chaveamento em vez de tabela | N/A |

</frozen-after-approval>

## Code Map

- `crates/engine/src/views/match_live.rs` -- `LiveStandingRow` e projeção pura da tabela somando resultados parciais
- `app/ui/src/screens/partida/LiveMatchScreen.tsx` -- painel/aba "Classificação ao vivo" com zonas textuais e variação de posição

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/views/match_live.rs` -- implementar projeção de tabela ao vivo reutilizando os critérios de desempate da liga -- garantir exatidão 100% igual ao pós-jogo
- [ ] `app/ui/src/screens/partida/LiveMatchScreen.tsx` -- adicionar painel/aba "Classificação ao vivo" acessível ao lado da narração e da grade simultânea -- emoção em tempo real

**Acceptance Criteria:**
- Given uma rodada de liga em andamento na tela ao vivo, when sai um gol em qualquer jogo da rodada, then a Classificação ao vivo atualiza pontos, saldo, posições, deltas (`▲`/`▼`) e zonas sem alterar o estado oficial antes de `PostMatch`.

## Verification

**Commands:**
- `cargo test -p uaifoot-engine -- live_table` -- expected: tabela ao vivo no minuto 90 bate 100% com a tabela oficial pós-jogo

## Referência Visual do Protótipo (`Docs/prototipo-final-uaifoot.html`)
- Além da Live Table com setas `▲`/`▼` em tempo real, manter a tabela de **jogos em paralelo** visível na coluna lateral com destaque visual imediato (`flash-goal`) na linha do jogo em que acabou de sair gol.
