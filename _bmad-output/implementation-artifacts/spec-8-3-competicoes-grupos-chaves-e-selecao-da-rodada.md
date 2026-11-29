---
title: "Story 8.3: Competições: grupos, chaves e seleção da rodada"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-8-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Competições mistas ou eliminatórias (Série C/D, copas e 27 estaduais) exigem visualização dedicada de grupos, chaves de mata-mata, campeões, seleção da rodada/campeonato e lista de UFs além da tabela simples.

**Approach:** Estender `crates/engine/src/views/competitions.rs` com DTOs de grupos, chaves de mata-mata (ida/volta/pênaltis), painel de campeão/vice, seleção da rodada (nota ≥ 8,0) e do campeonato (média em meias estrelas, mín. 10 jogos) e listagem dos 27 Estaduais em `app/ui/src/screens/competicoes/`.

## Boundaries & Constraints

**Always:**
- Elegibilidade da seleção da rodada (nota ≥ 8,0) e da seleção do campeonato (média em meias estrelas com mínimo de 10 partidas) é calculada no `engine`, nunca na UI.
- Chaves de mata-mata exibem placar de ida, volta e pênaltis quando aplicável, preservando ordenação determinística (`BTreeMap`/`Vec`).
- Aba `Estaduais` lista todas as 27 UFs em ordem alfabética determinística com `Campeão`, `Vice`, `Final` e `Clubes`.
- Campo tático da seleção exibe `KitSvg.tsx` e `StarRating.tsx`, abrindo `PlayerDrawer.tsx` ao clicar em qualquer atleta.

**Never:**
- Calcular médias de notas ou selecionar os 11 melhores no frontend.
- Usar `HashMap`/`HashSet` no `core` ou `engine` ao agrupar grupos, chaves ou UFs.
- Omitir UFs sem título definido na temporada em curso (exibir estado `"Em andamento"`).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Fase de grupos + mata-mata | Copa do Brasil, Copa do Nordeste ou Série D | Subvisões mostram tabelas por grupo e árvore de chaves com ida/volta e pênaltis | N/A |
| Competição encerrada | Final concluída com vencedor definido | Cards destacados de `Campeão` e `Vice` no topo da competição | N/A |
| Seleção da rodada / campeonato | Rodada concluída ou ≥ 10 rodadas disputadas | Campo tático com 11 camisas (`KitSvg`), nome clicável e média `StarRating` | Menos de 10 jogos exibe estado explicativo para seleção do campeonato |
| Aba Estaduais (27 UFs) | Temporada em andamento ou encerrada | Tabela/cards das 27 UFs com `Campeão`, `Vice`, placar da `Final` e lista de `Clubes` | UF em disputa mostra `Em andamento` sem erro |

</frozen-after-approval>

## Code Map

- `crates/core/src/competitions/{groups.rs,knockout.rs,history.rs}` -- leitura de fases de grupos, chaves, pênaltis e pódio estadual/nacional
- `crates/engine/src/views/competitions.rs` -- projeção de `GroupsDto`, `KnockoutBracketDto`, `TeamOfRoundDto`, `StateChampsListDto`
- `crates/engine/src/dto.rs` -- enums `#[serde(tag = "type", content = "data")]` e structs `camelCase`
- `app/ui/src/bindings.ts` -- atualização de bindings `specta`
- `app/ui/src/components/KitSvg.tsx` -- camisas dos clubes na formação da seleção da rodada/campeonato
- `app/ui/src/components/StarRating.tsx` -- média em meias estrelas na seleção do campeonato
- `app/ui/src/screens/competicoes/` -- subcomponentes de grupos, chaves de mata-mata, campo da seleção e grade das 27 UFs

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/views/competitions.rs`, `dto.rs` -- projetar grupos, chaves com ida/volta/pênaltis, cards campeão/vice, seleção da rodada (nota ≥ 8,0) e do campeonato (mín. 10 jogos) e lista das 27 UFs -- concentrar regras no `engine`
- [ ] `app/ui/src/screens/competicoes/` -- construir visualizações de grupos, árvore de mata-mata, campo tático com `KitSvg`/`StarRating` e aba `Estaduais` (27 UFs) -- cobrir UX-DR32
- [ ] `crates/engine/tests/`, `app/ui/src/__tests__/CompeticoesExtra.test.tsx` -- testar critérios ≥ 8,0 e ≥ 10 jogos, desempate por pênaltis e completude das 27 UFs -- garantir bordas e determinismo

**Acceptance Criteria:**
- Given competições com grupos ou mata-mata, when a aba abre, then mostra grupos, chave do mata-mata com placares de ida, volta e pênaltis, e cards de campeão e vice quando encerrada.
- Given a seleção da rodada (nota ≥ 8,0) e do campeonato (mín. 10 jogos), when visualizadas, then aparecem em campo com camisas (`KitSvg.tsx`) e média em meias estrelas (`StarRating.tsx`).
- Given a aba `Estaduais`, when selecionada, then lista as 27 UFs com `Campeão`, `Vice`, `Final` e `Clubes`.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Quando nenhum atleta de determinada posição atinge nota ≥ 8,0 na rodada, a View informa explicitamente a lacuna ou estado vazio sem relaxar silenciosamente o critério de corte.

```rust
#[derive(Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct KnockoutTieDto {
    pub tie_id: String,
    pub home_club_id: String,
    pub away_club_id: String,
    pub leg1_score: Option<String>,
    pub leg2_score: Option<String>,
    pub penalties_score: Option<String>,
    pub winner_club_id: Option<String>,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-engine competitions` -- expected: grupos, mata-mata com pênaltis, seleções e 27 UFs validados
- `pnpm --dir app/ui test -- CompeticoesExtra` -- expected: renderização de chaves, campo com camisas e lista das 27 UFs passam
