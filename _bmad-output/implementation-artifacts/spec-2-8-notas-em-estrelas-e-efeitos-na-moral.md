---
title: "Story 2.8: Notas em estrelas e efeitos na moral"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-2-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem notas objetivas item a item após cada partida, o jogador não compreende o desempenho individual nem há gatilho determinístico para atualizar moral, seleção da rodada e destaque do craque do jogo.

**Approach:** Definir a tabela de pontuação em inteiros (`RuleSet`), calcular na etapa `PostMatch` a nota `0,5–10` em meias estrelas com extrato detalhado de itens, aplicar os efeitos de moral e craque via `Command`/`apply`, e expor extrato e média da temporada em `uaifoot-engine`.

## Boundaries & Constraints

**Always:** Determinismo estrito AD-3 com pontuação inteira em décimos ou pontos-base em `uaifoot-core` (conversão para display apenas em `engine::views`), escrita única AD-2 na barreira `PostMatch` com saturação de moral e emissão de `GameEvent` no passado.

**Never:** Movimentar caixa financeiro pelo dobro do bicho do craque (entra no marco `0.2`), usar ponto flutuante em `uaifoot-core` ou exibir média de temporada para atletas com menos de 10 jogos avaliados.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Partida encerrada | Atleta com `≥ 15` min ou lance decisivo, força `77`, gol e vitória | Base `6,0` (`5,5 + 0,5`), `+1,5` gol, `+0,5` vitória → `8,0` em meia estrela; extrato salvo; moral `+1` e elegível à seleção da rodada | N/A |
| Poucos minutos ou condição baixa | Atleta `< 15` min sem lance; outro termina `< 40%` de condição | Primeiro recebe `"s/n"` (não conta na média); segundo sofre `-0,5` no cálculo e nota `≤ 4,0` reduz moral | N/A |
| Craque do jogo | Empate ou liderança na maior nota da partida | Maior nota vence (desempate determinístico por `PlayerId`), sobe moral e marca flag `craque_bicho_dobrado` | N/A |
| Cálculo antes do apito final | Chamada de apuração com `MatchPhase != Finished` | Recusa apuração sem alterar notas ou moral | `CoreError::MatchNotFinished` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/player_rules.rs` -- `RatingTableDef` com base `5,5` ante `72` e tabela inteira de bônus/penalidades
- `crates/core/src/match_sim/ratings.rs` -- cálculo item a item, arredondamento para meia estrela (`0,5..10,0`), regra `"s/n"` e craque do jogo
- `crates/core/src/entities/player.rs` -- acumulador de média na temporada (mínimo 10 jogos) e histórico recente
- `crates/core/src/cycle.rs` -- disparo da apuração de notas e deltas de moral na barreira `PostMatch`
- `crates/core/src/events.rs` -- eventos de craque do jogo e seleção da rodada
- `crates/engine/src/views/match_live.rs` -- lista detalhada de itens e pontos de cada nota pós-jogo
- `crates/engine/src/views/player.rs` -- projeção de estrelas e média da temporada (`None` se `< 10` jogos)

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/player_rules.rs` -- definir `RatingTableDef` em inteiros configurável no pack RON -- evitar constantes espalhadas no motor
- [ ] `crates/core/src/match_sim/ratings.rs` -- implementar cômputo da nota, regra `"s/n"`, detalhamento de itens e escolha do craque -- garantir transparência e arredondamento exato em meias estrelas
- [ ] `crates/core/src/cycle.rs` -- aplicar em `PostMatch` variação de moral (`≥ 8` sobe, craque sobe e marca dobro do bicho, `≤ 4` cai), seleção da rodada e média sazonal -- respeitar escrita única e escopo do `0.1`
- [ ] `crates/engine/src/views/match_live.rs` -- expor extrato de itens/pontos por jogador e `PlayerView` com média (`≥ 10` jogos) -- viabilizar inspeção na UI e CLI
- [ ] `crates/core/src/match_sim/ratings.rs` -- testar todos os itens da tabela, bordas (`"s/n"`, `< 40%`, nota `0,5`/`10,0`) e média sazonal -- validar paridade e determinismo

**Acceptance Criteria:**
- Given uma partida encerrada, when `PostMatch` calcula as notas, then cada jogador recebe `0,5–10` em meias estrelas usando a tabela inteira do `RuleSet` (base `5,5` ± `0,5` por 5 pts ante `72`, gol `+1,5`, assistência `+1,0`, sofreu pênalti `+0,5`, finalização no alvo/desarme/corte `+0,25`, passe-chave/cruzamento/falta sofrida `+0,1`, defesa do goleiro `+0,5`, gol sofrido `-0,5` goleiro / `-0,25` defensores, pênalti perdido `-1,0`, falta `-0,1`, amarelo `-0,5`, expulsão `-2,0`, gol contra `-1,5`, vitória `+0,5`, derrota `-0,5`, condição final `< 40%` `-0,5`).
- Given um atleta com `< 15` minutos sem lance, when avaliado, then recebe `"s/n"` sem afetar a média.
- Given notas calculadas, when efeitos são aplicados, then nota `≥ 8` sobe moral e entra na seleção da rodada, o craque sobe moral e marca dobro do bicho, nota `≤ 4` cai moral, a View lista itens/pontos e a média exige mínimo de 10 jogos.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Toda pontuação interna usa centésimos inteiros (`550` para `5,5`, `150` para `+1,5`, `10` para `+0,1`), somados a partir de `RatingBreakdownItem` e quantizados ao múltiplo de `50` (`0,5` estrela) mais próximo dentro do intervalo `[50, 1000]`.

```rust
pub struct PlayerMatchRating {
    pub player_id: PlayerId,
    pub half_stars: Option<u8>, // None => "s/n"; 1..=20 => 0.5..=10.0
    pub items: Vec<RatingBreakdownItem>,
    pub is_man_of_the_match: bool,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core ratings` -- expected: todos os testes da tabela de notas, `"s/n"`, moral, craque e média sazonal passam
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero warnings ou `float_arithmetic` no core
