---
title: "Story 2.8: Notas em estrelas e efeitos na moral"
type: 'feature'
created: '2026-11-29'
status: 'done'
baseline_revision: '49c89b48c42abb48f6abe7fd6b24fcfb872ec588'
route: 'dispatch'
review_loop_iteration: 0
followup_review_recommended: false
deferred:
  - summary: >-
      Reconciliar o dono formal de `Campo::JogadorMoral` em `world.rs` entre `Stage::Club` e `Stage::PostMatch` quando a recuperação diária de moral entrar na Story 2.9.
    evidence: |-
      `PostMatch::run` emite `Command::DeltaMoral` conforme exigido pela spec, enquanto `Campo::JogadorMoral` segue declarado como `Dono::Etapa(Stage::Club)` em `crates/core/src/world.rs`.
    location: >-
      crates/core/src/world.rs:180
    severity: medium
  - summary: >-
      Emitir eventos de jogo específicos para cortes, passes-chave, cruzamentos e finalizações no alvo sem defesa difícil no motor minuto a minuto.
    evidence: |-
      `Atuacao` e `compute_player_rating` suportam todos os 20 itens da tabela, mas `minute.rs` não altera o stream de RNG atual nem cria novos `GameEventKind`.
    location: >-
      crates/core/src/match_sim/minute.rs:258
    severity: low
  - summary: >-
      Resetar `SeasonRatingStats` na virada de temporada (`Stage::Virada`).
    evidence: |-
      Escopo de virada de temporada pertence aos épicos de calendário/temporada; na Story 2.8 o acumulador registra a temporada corrente.
    location: >-
      crates/core/src/entities/player.rs:132
    severity: low
  - summary: >-
      Permitir passar `regras: &str` explicitamente para `player_view` e incluir `clube`/`posicao`/`minutos` em `PlayerMatchRating` se a UI exigir agrupamento histórico pós-transferência.
    evidence: |-
      `PlayerMatchRating` segue exatamente a estrutura definida na spec e `player_view` preserva a assinatura pública atual de `uaifoot-engine`.
    location: >-
      crates/engine/src/views/player.rs:9
    severity: low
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
- [x] `crates/rules/src/player_rules.rs` -- definir `RatingTableDef` em inteiros configurável no pack RON -- evitar constantes espalhadas no motor
- [x] `crates/core/src/match_sim/ratings.rs` -- implementar cômputo da nota, regra `"s/n"`, detalhamento de itens e escolha do craque -- garantir transparência e arredondamento exato em meias estrelas
- [x] `crates/core/src/cycle.rs` -- aplicar em `PostMatch` variação de moral (`≥ 8` sobe, craque sobe e marca dobro do bicho, `≤ 4` cai), seleção da rodada e média sazonal -- respeitar escrita única e escopo do `0.1`
- [x] `crates/engine/src/views/match_live.rs` -- expor extrato de itens/pontos por jogador e `PlayerView` com média (`≥ 10` jogos) -- viabilizar inspeção na UI e CLI
- [x] `crates/core/src/match_sim/ratings.rs` -- testar todos os itens da tabela, bordas (`"s/n"`, `< 40%`, nota `0,5`/`10,0`) e média sazonal -- validar paridade e determinismo

**Acceptance Criteria:**
- Given uma partida encerrada, when `PostMatch` calcula as notas, then cada jogador recebe `0,5–10` em meias estrelas usando a tabela inteira do `RuleSet` (base `5,5` ± `0,5` por 5 pts ante `72`, gol `+1,5`, assistência `+1,0`, sofreu pênalti `+0,5`, finalização no alvo/desarme/corte `+0,25`, passe-chave/cruzamento/falta sofrida `+0,1`, defesa do goleiro `+0,5`, gol sofrido `-0,5` goleiro / `-0,25` defensores, pênalti perdido `-1,0`, falta `-0,1`, amarelo `-0,5`, expulsão `-2,0`, gol contra `-1,5`, vitória `+0,5`, derrota `-0,5`, condição final `< 40%` `-0,5`).
- Given um atleta com `< 15` minutos sem lance, when avaliado, then recebe `"s/n"` sem afetar a média.
- Given notas calculadas, when efeitos são aplicados, then nota `≥ 8` sobe moral e entra na seleção da rodada, o craque sobe moral e marca dobro do bicho, nota `≤ 4` cai moral, a View lista itens/pontos e a média exige mínimo de 10 jogos.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-11-30 — Review pass
- verdicts: 24 findings — high 0, medium 7, low 12, false 5, maybe-false 0
- findings:
  - `[low]` `[defer]` `minute.rs` não incrementa `cortes`, `passes_chave`, `cruzamentos` nem `finalizacoes_no_alvo` fora de defesa difícil — adiado para não alterar o stream de RNG das partidas sem novos `GameEventKind`.
  - `[medium]` `[defer]` `Campo::JogadorMoral` permanece sob `Stage::Club` em `world.rs` enquanto `PostMatch` emite `DeltaMoral` — adiado para reconciliação com a Story 2.9 (recuperação diária de moral).
  - `[medium]` `[patch]` `craque_bicho_dobrado` não era limpo em partidas seguintes — corrigido em `crates/core/src/apply.rs` atribuindo `player.estado.craque_bicho_dobrado = craque;`.
  - `[low]` `[defer]` `SeasonRatingStats` sem reset em `Stage::Virada` — adiado para o épico de virada de temporada.
  - `[false]` `[reject]` `RegistrarNotasPartida` sem guarda de sobrescrita e `PostMatch` com `if let Ok` — `PostMatch` só processa `sumula` recém-criada em `MatchDay` com resultado válido e `apply` valida `fixture.resultado.is_none()`.
  - `[false]` `[reject]` `compute_match_ratings_for_result` com `PlayerId` ausente usando `condicao = 100` — `Arena` nunca remove jogadores e `MatchDay` só popula `Atuacao` a partir de `world.jogadores`.
  - `[low]` `[reject]` `check_ratings` sem validar sinal de cada peso individual — custo de complexidade desproporcional para uso real.
  - `[low]` `[defer]` `player_view` consulta `"padrao"` como fallback para `min_jogos_media_temporada` — adiado para evitar quebra de assinatura pública de `uaifoot-engine`.
  - `[low]` `[defer]` `PlayerMatchRating` / `PlayerRatingView` sem `clube`/`posicao`/`minutos` — segue exatamente o struct definido na spec; adiado.
  - `[false]` `[reject]` `cartao`/`lesionar` chamam `atuar(id)` — titulares e reservas já são registrados via `atuar_em` antes de qualquer lance, então `or_insert_with` nunca cria ficha vazia.
  - `[low]` `[patch]` `assign_man_of_the_match` não limpava flags prévias — corrigido resetando `is_man_of_the_match = false` antes de eleger o craque.
  - `[false]` `[reject]` Craque eleito mesmo se maior nota `<= 4,0` — comportamento alinhado literalmente à matriz da spec ("maior nota vence").
  - `[medium]` `[patch]` `table.nota_minima > 1000` causaria panic em `clamp(min_pts, 1_000)` — corrigido em `crates/core/src/match_sim/ratings.rs` usando `.clamp(50, 1_000)`.
  - `[medium]` `[patch]` `craque_bicho_dobrado` persistia `true` (edge-case-hunter) — mesma causa raiz corrigida em `crates/core/src/apply.rs`.
  - `[false]` `[reject]` `atuacao.jogador` ausente em `world.jogadores` durante `PostMatch` — inalcançável porque `Arena` é append-only e `MatchDay` usa apenas jogadores existentes.
  - `[low]` `[patch]` `assign_man_of_the_match` com flag pré-existente (edge-case-hunter) — mesma causa raiz corrigida em `crates/core/src/match_sim/ratings.rs`.
  - `[low]` `[patch]` `SeasonRatingStats::registrar` continuava somando `soma_meias_estrelas` após `jogos_avaliados == u16::MAX` — corrigido em `crates/core/src/entities/player.rs`.
  - `[low]` `[patch]` `resolve` em `apply.rs` ignorava `Command::RegistrarNotaJogador` com `Ref::Tmp` — corrigido adicionando o braço de resolução em `crates/core/src/apply.rs`.
  - `[medium]` `[patch]` Cobertura end-to-end de `registrar_estatisticas` e `atuar_em` via `MatchDay` + `PostMatch` — adicionado teste `ratings_end_to_end_match_day_and_post_match_populate_stats_and_items`.
  - `[medium]` `[patch]` Caminho de sucesso de `match_ratings_view` em `Fixture` encerrada sem teste — estendido `match_ratings_view_refuses_unfinished_and_projects_finished_match`.
  - `[medium]` `[patch]` Caminho de sucesso de `compute_match_ratings_from_state` sem teste — adicionado `ratings_compute_from_finished_state_succeeds`.
  - `[low]` `[patch]` Projeção `PlayerView.historico_notas` sem asserção em teste — estendido `player_view_hides_season_average_under_ten_games_and_shows_at_ten`.
  - `[low]` `[patch]` Guarda `MatchNotFinished` de `Command::RegistrarNotasPartida` em `apply` sem teste — adicionado `ratings_apply_registrar_notas_refuses_unfinished_fixture`.
  - `[low]` `[patch]` Ramos de `check_ratings` (`forca_referencia`, `limiar_condicao_baixa`, `nota_maxima`, `moral_nota_baixa_limiar_meias`) sem teste — adicionados casos em `rejects_incoherent_ratings`.

## Auto Run Result

- **Resumo:** Implementada a tabela de notas em inteiros (`RatingTableDef` em `RuleSet`), apuração determinística em centésimos quantizada para meias estrelas (`0,5..=10,0` ou `"s/n"`), eleição do craque com desempate por `PlayerId`, aplicação na etapa `PostMatch` via `Command`/`apply` (moral saturada, `craque_bicho_dobrado` sem movimentar caixa, eventos no passado e média sazonal com mínimo de 10 jogos) e projeções em `uaifoot-engine` (`MatchRatingsView`, `PlayerView`), com atualização do pack (`SCHEMA_VERSION = 10`) e formato de save (`FORMAT_VERSION = 12`).
- **Arquivos alterados:**
  - `crates/rules/src/player_rules.rs`, `crates/rules/src/lib.rs`: `RatingTableDef` em inteiros e campo `notas` em `RuleSet`.
  - `crates/pack/src/manifest.rs`, `crates/pack/src/validate.rs`, `crates/pack/src/loader.rs`, `crates/pack/tests/pack.rs`, `data/sample/manifest.ron`, `data/sample/regras/padrao.ron`: `SCHEMA_VERSION = 10`, validação `check_ratings` e dados do pack de amostra.
  - `crates/core/src/match_sim/ratings.rs`, `crates/core/src/match_sim/state.rs`, `crates/core/src/match_sim/laws.rs`, `crates/core/src/match_sim/minute.rs`, `crates/core/src/match_sim/mod.rs`, `crates/core/src/match_sim/tests.rs`: cálculo de notas, captura de estatísticas em `Atuacao` e testes unitários/end-to-end.
  - `crates/core/src/entities/player.rs`, `crates/core/src/entities/mod.rs`, `crates/core/src/competitions/calendar.rs`, `crates/core/src/command.rs`, `crates/core/src/apply.rs`, `crates/core/src/cycle.rs`, `crates/core/src/events.rs`, `crates/core/src/error.rs`, `crates/core/src/world.rs`, `crates/core/src/lib.rs`: `SeasonRatingStats`, `craque_bicho_dobrado`, `Fixture::notas`, `CoreError::MatchNotFinished`, comandos/eventos e integração em `PostMatch`.
  - `crates/engine/src/views/match_live.rs`, `crates/engine/src/views/player.rs`, `crates/engine/src/views/mod.rs`, `crates/engine/src/dto.rs`, `crates/engine/src/session.rs`, `crates/engine/src/lib.rs`: `MatchRatingsView`, `PlayerView` com média sazonal/histórico e `MatchReport.notas`.
  - `crates/save/src/format.rs`, `tests/determinism.rs`, `tests/golden/save-v12.uaifoot`, `tests/golden/save-v12.hash`: `FORMAT_VERSION = 12` e golden save v12 congelado.
- **Revisão:** Patches aplicados: 13 linhas/achados (0 `high`, 6 `medium`, 7 `low`, cobrindo 5 correções de código e 6 gaps de verificação); 4 itens adiados em `deferred:`; 6 achados rejeitados (5 `false`, 1 `low` de custo desproporcional).
- **Recomendação de follow-up:** `false` (patches aplicados: `high` 0, `medium` 6, `low` 7 — todos os ajustes de código e os 6 gaps de verificação foram cobertos por testes executados e validados, sem risco não verificado remanescente).
- **Verificação:**
  - `cargo test -p uaifoot-core ratings` — 12 passed, 0 failed.
  - `cargo test -p uaifoot-engine --lib views::match_live` — 2 passed, 0 failed.
  - `cargo test -p uaifoot-pack --test pack rejects_incoherent_ratings` — 1 passed, 0 failed.
  - `cargo test --workspace` — todos os testes do workspace passaram.
  - `cargo clippy --workspace --all-targets -- -D warnings` — 0 warnings.
- **Riscos residuais:** `cortes`, `passes_chave` e `cruzamentos` permanecem `0` em partidas simuladas até o motor minuto a minuto emitir tais eventos; `Campo::JogadorMoral` será reconciliado junto com a Story 2.9.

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
