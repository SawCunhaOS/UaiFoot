---
title: "Story 7.9: Pós-jogo com notas e cálculo"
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

**Problem:** Ao término da partida, o técnico precisa auditar o desempenho individual de todos os atletas, entender como cada nota foi composta e visualizar imediatamente o impacto na tabela da competição.

**Approach:** Expor os dados de `ratings.rs` na View pós-jogo (`crates/engine/src/views/match_live.rs`) com breakdown item a item, destaque de craque/seleção da rodada e renderizar na UI usando `StarRating.tsx`, painel expansível acessível e o componente compartilhado de classificação resumida.

## Boundaries & Constraints

**Always:** Calcular notas (`0,5`–`10` em meias estrelas ou `s/n` se `< 15 min` sem lance), craque do jogo e seleção da rodada (`≥ 8`) exclusivamente em `crates/core/src/match_sim/ratings.rs` e expor via View; fornecer valor numérico acessível (`aria-label`) junto às estrelas; reutilizar o mesmo componente compartilhado de mini-classificação usado no Início sem importar entre pastas `screens/`.

**Never:** Calcular pesos de nota ou arredondamento de estrelas no frontend; exibir notas para atletas `s/n` ou omitir memória de cálculo expansível; importar `screens/inicio/` dentro de `screens/partida/`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Atleta titular ou reserva ≥ 15 min | Partida encerrada (`MatchPhase::Finished`) | Exibe `StarRating` (`0,5`–`10`), valor numérico acessível e botão expansível com itens somados na View | N/A |
| Reserva entra tarde sem lance | `< 15 min` jogados e nenhum lance decisivo | Exibe `"s/n"` no lugar das estrelas e explica motivo no detalhe expansível | N/A |
| Destaque de craque e seleção | Maior nota da partida e notas `≥ 8,0` | Craque do jogo recebe badge destacado; atletas `≥ 8,0` recebem selo de seleção da rodada | N/A |
| Classificação após rodada | `PostMatch..DayReport` concluídos | Mini-tabela de classificação da competição aparece já atualizada com o resultado recém-encerrado | N/A |
| Resumo de impacto, reação e estádio | Liga, grupos ou mata-mata encerrado | Exibe pontos ganhos (`+3`/`+1`/`+0`) + variação de posição (`antes → depois`) ou status de classificação/eliminação no mata-mata; reação da torcida e da diretoria (variação de confiança + comentário); lotação do estádio (`público / capacidade` e `%`) e renda/lucro líquido quando finanças estiverem ativas (`0.2`/`0.4`) | Em jogo fora de casa sem divisão de renda, mostra apenas público/lotação sem lucro de bilheteria |

</frozen-after-approval>

## Code Map

- `crates/core/src/match_sim/ratings.rs` -- geração da nota em meias estrelas, `s/n`, itens de cálculo, craque e impacto na moral
- `crates/engine/src/views/match_live.rs` -- `PostMatchDto` com listas de atletas, `ratingBreakdown`, craque, seleção da rodada e `standingsSummary`
- `crates/engine/src/dto.rs` -- tipos `PlayerMatchRatingDto` e `RatingFactorDto` via `specta`
- `app/ui/src/components/StarRating.tsx` -- exibição visual `0,5`–`10` ou `"s/n"` com leitura acessível
- `app/ui/src/components/DataTable.tsx` -- base do widget compartilhado de classificação resumida (Início e Pós-jogo)
- `app/ui/src/components/PlayerDrawer.tsx` -- aberto ao clicar em qualquer jogador avaliado
- `app/ui/src/screens/partida/PostMatchScreen.tsx` -- tela pós-jogo com notas, cálculo expansível, destaques e classificação
- `app/ui/src/i18n/pt-BR/match.json` -- chaves dos fatores de cálculo e badges de pós-jogo

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/views/match_live.rs` e `dto.rs` -- expor `PostMatchDto` com notas, `s/n`, `RatingFactorDto[]`, craque, seleção da rodada e classificação resumida -- manter transparência matemática
- [ ] `app/ui/src/components/StarRating.tsx` -- suportar escala `0,5`–`10` em meias estrelas, estado `s/n` e `aria-label` numérico -- cumprir UX-DR16 e AA
- [ ] `app/ui/src/screens/partida/PostMatchScreen.tsx` -- montar lista de notas com linha expansível por jogador, selos de craque/seleção, `PlayerDrawer` e classificação compartilhada -- entregar fechamento do dia de jogo
- [ ] `crates/core/src/match_sim/ratings.rs` e `app/ui/src/__tests__/PostMatchScreen.test.tsx` -- testar nota `s/n`, ordenação, expansão por teclado e consistência numérica -- validar regressões

**Acceptance Criteria:**
- Given o fim da partida, when a tela pós-jogo abre, then cada jogador tem estrelas de 0,5 a 10 (ou "s/n") com valor numérico acessível, e um painel expansível mostra item a item o cálculo vindo da View.
- Given as notas calculadas, when renderizadas, then o craque do jogo é destacado, os jogadores da seleção da rodada são marcados e a classificação resumida da competição (o mesmo componente do Início) aparece atualizada.
- Given o fim da partida, when o resumo pós-jogo é exibido, then mostra os detalhes da partida (placar, estatísticas, autores de gols), o impacto no campeonato (pontos ganhos e mudança de posição em liga/grupos, ou avanço/eliminação em mata-mata), a reação da torcida e da diretoria (variação de confiança e avaliação) e a lotação do estádio com renda/lucro líquido (quando finanças estiverem ativas a partir do `0.2`/`0.4`).

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Para preservar o isolamento entre telas, o componente de mini-classificação reside em `app/ui/src/components/` e consome o mesmo DTO resumido tanto em `screens/inicio/` quanto em `screens/partida/PostMatchScreen.tsx`.

```rust
#[derive(Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PlayerMatchRatingDto {
    pub player_id: u32,
    pub rating_tenths: Option<u8>, // None => "s/n"; Some(5..=100) em passos de 5
    pub is_man_of_the_match: bool,
    pub is_team_of_round: bool,
    pub factors: Vec<RatingFactorDto>,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core match_sim::ratings` -- expected: notas `0,5`–`10`, `s/n` e craque validados
- `pnpm --filter uaifoot-ui test PostMatchScreen` -- expected: estrelas, expansão acessível e classificação atualizada passam

## Referência Visual do Protótipo (`Docs/prototipo-final-uaifoot.html`)
- Exibir o resumo de impacto pós-jogo em **4 blocos estruturados**: (1) Campeonato & Posição (pontos + variação de posição), (2) Destaques da Partida (craque + posse/chutes/gols), (3) Torcida & Diretoria (deltas de confiança e avaliação), e (4) Estádio (lotação %, renda bruta, despesas e lucro líquido a partir do 0.2/0.4).
