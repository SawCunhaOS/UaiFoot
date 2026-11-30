---
title: "Story 2.9: Recuperação diária, moral e forma"
type: 'feature'
created: '2026-11-29'
status: 'done'
baseline_revision: '52e2574f8b6ec33cb46174f7b61763589bfaf2c8'
route: 'dispatch'
review_loop_iteration: 0
followup_review_recommended: false
deferred:
  - summary: >-
      Reconciliar o mapeamento estático `Campo::dono` com os comandos delta saturados emitidos nas barreiras `PostMatch` e `Club`.
    evidence: |-
      `world.rs` documenta o compartilhamento por delta comutativo/saturado entre `PostMatch` e `Club` (como previsto nas Design Notes da spec), mantendo um dono canônico em `Campo::dono()`.
    location: >-
      crates/core/src/world.rs:166
    severity: medium
  - summary: >-
      Distinguir reservas não utilizados na súmula (`Lineup::reservas`) de profissionais não relacionados e incluir juniores relacionados no banco em `PostMatchRecovery`.
    evidence: |-
      `Sumula` hoje armazena apenas `atuacoes` (quem entrou em campo); `PostMatchRecovery` aplica o delta de banco a todos os profissionais `apto` ausentes de `sumula.atuacoes`.
    location: >-
      crates/core/src/living_world/recovery.rs:78
    severity: low
  - summary: >-
      Expor `lesao_desde` e `suspensao_desde` em `SquadPlayerView` caso a UI precise detalhar indisponibilidade futura (`D+1`).
    evidence: |-
      `SquadPlayerView` já expõe `disponivel`, `dias_lesao` e `jogos_suspensao`; datas futuras podem ser adicionadas quando a tela de elenco (Epic 7) demandar.
    location: >-
      crates/engine/src/views/squad.rs:12
    severity: low
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-2-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem evolução diária entre as rodadas, o desgaste de partidas seguidas, as baixas por lesão ou suspensão e o efeito psicológico de resultados e banco não pesam nos jogos seguintes.

**Approach:** Implementar a evolução determinística de condição física, moral e forma recente em `uaifoot-core` guiada por tabelas inteiras de `uaifoot-rules`, aplicando deltas saturados nas barreiras `PostMatch` e `Club`.

## Boundaries & Constraints

**Always:** Manter determinismo bit a bit sem floats no core (`float_arithmetic = deny`); alterar `condicao` e `moral` só por `Command` delta saturado (`0..=100`) em `apply(&mut World, Command)` ordenado por `OrderKey`; respeitar dono único por campo em `World` e vigência `desde: Date` (`D+1`) em lesões e suspensões; calcular `forma` apenas sobre notas válidas (ignorando `"s/n"`).

**Never:** Mudar atributos base ou idade (estáticos no `0.1`); incluir planos de treino (`0.2`), salário atrasado (`0.2`) ou satisfação contratual/camisa (`0.3`); usar `HashMap`, I/O ou `Set` absoluto em acumuladores fora da `Virada`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Dia sem jogo (recuperação) | Atleta com `condicao = 68`, `resistencia = 82`, `idade = 23`, sem atuar em `D` | `condicao` sobe na barreira `Club` conforme tabela `(resistencia, idade)` até `100` | N/A |
| Jovem vs veterano cansado | Mesma `resistencia` e `condicao = 60`, idades `21` e `35`, sem jogo em `D` | Atleta de `21` anos recupera mais pontos inteiros que o de `35` anos | N/A |
| Contagem de lesão e suspensão | Lesão ativa (`dias = 1`, `desde <= D`) ou clube jogando com atleta suspenso | Lesão zera liberando em `D+1`; suspensão desconta `1` partida cumprida pelo clube | N/A |
| Moral saturada nos extremos | Titular vence com `moral = 98`; reserva não utilizado perde com `moral = 3` | Deltas saturam exatamente em `100` e `0` sem overflow ou underflow | N/A |
| Forma recente com `"s/n"` | Histórico recente mistura entrada `< 15` min sem lance (`"s/n"`) e notas válidas | `forma` reflete as últimas notas válidas em meias estrelas, ignorando `"s/n"` | N/A |
| Regra inválida no pack | `jogadores.ron` com faixa etária lacunar ou ganho diário zero | `pack validate` rejeita antes de montar `World` | `PackError::InvalidPlayerRules` (`thiserror`) |

</frozen-after-approval>

## Code Map

- `crates/rules/src/player_rules.rs` -- `RecoveryRules` com tabela `(resistencia, idade)`, janela de `forma` e deltas de `moral`
- `data/sample/regras/jogadores.ron` e `crates/pack/src/validate.rs` -- parâmetros do pack fictício e validação de faixas
- `crates/core/src/entities/player.rs` -- janela circular das últimas notas válidas e estado diário de participação
- `crates/core/src/living_world/recovery.rs` e `crates/core/src/living_world/mod.rs` -- sistemas `&World -> Vec<Command>` para `PostMatch` e `Club`
- `crates/core/src/command.rs`, `crates/core/src/apply.rs`, `crates/core/src/cycle.rs` e `crates/core/src/world.rs` -- comandos delta saturados, dono por campo e barreiras
- `crates/engine/src/views/player.rs` e `crates/engine/src/views/squad.rs` -- projeção de `condicao`, `moral`, `forma` e indisponibilidade nos DTOs

## Tasks & Acceptance

**Execution:**
- [x] `crates/rules/src/player_rules.rs` -- definir `RecoveryRules` serde puro para recuperação, forma e moral -- elimina constantes mágicas no core
- [x] `data/sample/regras/jogadores.ron` -- parametrizar curvas e validar cobertura em `crates/pack/src/validate.rs` -- garante integridade na carga do pack
- [x] `crates/core/src/entities/player.rs` -- guardar janela fixa das últimas notas válidas e flag de atuação no dia -- provê base determinística ao cálculo diário
- [x] `crates/core/src/command.rs` -- adicionar deltas de `condicao`/`moral`, atualização de `forma` e decremento de lesão/suspensão em `crates/core/src/apply.rs` e `crates/core/src/world.rs` -- preserva escrita única AD-2
- [x] `crates/core/src/living_world/recovery.rs` -- implementar sistemas pós-jogo e fechamento diário acoplados em `crates/core/src/cycle.rs` -- cumpre evolução entre partidas respeitando `desde = D+1`
- [x] `crates/engine/src/views/player.rs` -- expor `forma` e contadores em `player.rs` e `crates/engine/src/views/squad.rs` (incrementando `format_version` em `crates/save/src/format.rs` se `SimState` mudar) -- alinha DTOs e save
- [x] `crates/core/src/living_world/recovery.rs` -- criar testes unitários e `proptest` cobrindo matriz I/O, saturação e vigência `D+1` -- garante regressão zero

**Acceptance Criteria:**
- Given um dia sem jogo para um jogador, when o dia fecha, then a `condicao` física recupera em pontos inteiros conforme `resistencia` e `idade` até `100`, lesões ativas (`desde <= D`) e suspensões contam para baixo liberando em `D+1` ao zerar, e a `forma` recente reflete as últimas notas válidas (ignorando `"s/n"`).
- Given o fechamento de partidas e do dia, when os efeitos psicológicos são aplicados, then a `moral` sobe com vitórias e titularidade e cai com derrotas e banco, sempre via comando delta ordenado por `OrderKey` com saturação em `0..=100`.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-11-30 — Review pass
- verdicts: 19 findings — high 0, medium 7, low 10, false 2, maybe-false 0
- findings:
  - `[low]` `[reject]` `check_player` em `validate.rs` continua validando `estado.moral` e `estado.forma` iniciais em `1..=99` — valores iniciais de pack permanecem `1..=99` enquanto saturação em runtime é `0..=100`.
  - `[medium]` `[defer]` `Campo::dono()` estático vs deltas saturados em `PostMatch` e `Club` — documentado em `world.rs` e previsto nas Design Notes; adiado.
  - `[medium]` `[patch]` Substituto com `minutos == 0` em `sumula.atuacoes` podia cair no ramo de banco não utilizado — corrigido em `crates/core/src/living_world/recovery.rs` tratando toda entrada de `sumula.atuacoes` como atuação.
  - `[low]` `[defer]` `PostMatchRecovery` aplica delta de banco a todos os profissionais `apto` ausentes de `sumula.atuacoes` e ignora juniores — adiado até `Sumula` carregar a lista de reservas.
  - `[low]` `[patch]` `DailyRecovery` usava `BTreeSet<ClubId>` para `clubes_que_jogaram`, colapsando múltiplos jogos no mesmo dia em `jogos: 1` — corrigido com `BTreeMap<ClubId, u8>` contando todas as partidas encerradas no dia.
  - `[low]` `[defer]` `SquadPlayerView` sem `lesao_desde`/`suspensao_desde` — adiado para a tela de elenco (Epic 7).
  - `[low]` `[reject]` `check_recovery_rules` sem impor monotonicidade de `ganho_condicao` — custo de restrição desproporcional para packs customizados.
  - `[medium]` `[patch]` Cobertura de testes ausente para `idade_em` pré-aniversário, janela `MAX_JANELA_FORMA`, e deltas de moral não saturados — corrigido com 3 novos testes em `crates/core/src/living_world/recovery.rs`.
  - `[low]` `[patch]` Casos negativos de `delta_moral_titular` e `delta_moral_banco` ausentes em `pack.rs` — adicionados em `rejects_invalid_recovery_rules_with_invalid_player_rules`.
  - `[false]` `[reject]` Checkboxes do spec não marcados durante a implementação — o fechamento do spec ocorre na finalização do workflow (step-04).
  - `[false]` `[reject]` `sumula.atuacoes` com `PlayerId` ausente de `world.jogadores` — inalcançável pois `Arena` é append-only e `MatchDay` só inclui atletas existentes.
  - `[medium]` `[patch]` Substituto `minutos == 0` (edge-case-hunter) — mesma causa raiz corrigida em `crates/core/src/living_world/recovery.rs`.
  - `[low]` `[patch]` Múltiplas partidas no mesmo dia para suspensão (edge-case-hunter) — mesma causa raiz corrigida em `crates/core/src/living_world/recovery.rs`.
  - `[medium]` `[patch]` `ratings.rs` ainda fazia `clamp(1, 99)` em `condicao_final` enquanto `DeltaCondicao` usa `0..=100` — corrigido para `.min(100)` em `crates/core/src/match_sim/ratings.rs`.
  - `[medium]` `[patch]` Gap de verificação: bônus de titularidade, `Atuacao.titular` e guarda `apto` em `PostMatchRecovery` — coberto por `post_match_moral_deltas_cover_roles_unavailable_draw_and_match_state_titular`.
  - `[medium]` `[patch]` Gap de verificação: fatiamento da janela de forma e limite `MAX_JANELA_FORMA` — coberto por `form_window_caps_at_max_and_averages_newest_janela`.
  - `[low]` `[patch]` Gap de verificação: projeção `disponivel == false` em `player_view` e `squad_view` — estendido `squad_and_player_views_project_form_and_availability`.
  - `[low]` `[patch]` Gap de verificação: `Player::idade_em` antes do aniversário — coberto por `age_before_birthday_uses_lower_age_band_and_multi_match_day_decrements_all`.
  - `[low]` `[patch]` Gap de verificação: sinais de `delta_moral_titular` e `delta_moral_banco` em `check_recovery_rules` — coberto em `rejects_invalid_recovery_rules_with_invalid_player_rules`.

## Auto Run Result

- **Resumo:** Implementada a evolução diária determinística em inteiros de condição física, moral, forma recente e contagem regressiva de lesões/suspensões (`D+1`) guiada por `RecoveryRules` em `uaifoot-rules`/`regras/jogadores.ron`, com validação `PackError::InvalidPlayerRules`, sistemas `PostMatchRecovery` e `DailyRecovery` nas barreiras `PostMatch` e `Club`, deltas saturados `0..=100` em `apply`, projeções em `PlayerView` e `SquadView`, `SCHEMA_VERSION = 11` e `FORMAT_VERSION = 13`.
- **Arquivos alterados:**
  - `crates/rules/src/player_rules.rs`, `crates/rules/src/lib.rs`: `RecoveryRules` serde puro e campo `recuperacao` em `PlayerRulesDef`.
  - `data/sample/regras/jogadores.ron`, `data/sample/manifest.ron`, `crates/pack/src/{error.rs, loader.rs, manifest.rs, validate.rs}`, `crates/pack/tests/pack.rs`: `SCHEMA_VERSION = 11`, `PackError::InvalidPlayerRules` e validação `check_recovery_rules`.
  - `crates/core/src/living_world/{recovery.rs, mod.rs}`, `crates/core/src/entities/{player.rs, mod.rs}`, `crates/core/src/match_sim/{state.rs, laws.rs, ratings.rs, tests.rs}`, `crates/core/src/{command.rs, apply.rs, cycle.rs, cycle_post_match_tests.rs, world.rs, lib.rs}`, `crates/core/Cargo.toml`, `Cargo.lock`: `PostMatchRecovery`, `DailyRecovery`, `DeltaCondicao`, `DecrementarLesao`, `DecrementarSuspensao`, `AtualizarForma`, `RegistrarAtuacaoDia`, `ultimas_notas_validas` e suíte unitária + `proptest`.
  - `crates/engine/src/{dto.rs, lib.rs, views/{mod.rs, player.rs, squad.rs}}`: `forma_estrelas`, `disponivel` e `squad_view`.
  - `crates/save/src/format.rs`, `tests/determinism.rs`, `tests/golden/save-v13.{uaifoot,hash}`: `FORMAT_VERSION = 13` e golden save v13 congelado.
- **Revisão:** Patches aplicados: 12 linhas/achados (0 `high`, 6 `medium`, 6 `low`, cobrindo 3 correções de código e 5 gaps de verificação); 3 itens adiados em `deferred:`; 4 achados rejeitados (2 `false`, 2 `low`).
- **Recomendação de follow-up:** `false` (patches aplicados: `high` 0, `medium` 6, `low` 6 — todas as correções e gaps de verificação foram cobertos por testes executados e validados, sem risco não verificado remanescente).
- **Verificação:**
  - `cargo test -p uaifoot-core living_world::recovery` — 12 passed, 0 failed.
  - `cargo run -p uaifoot-cli -- pack validate data/sample` — exited 0 (`data/sample: ok`).
  - `cargo clippy --workspace --all-targets -- -D warnings` — 0 warnings.
  - `cargo test --workspace` — todas as suítes passaram.
- **Riscos residuais:** `PostMatchRecovery` trata profissionais não relacionados da mesma forma que reservas não utilizados até que `Sumula` armazene `Lineup::reservas`.

## Design Notes

Para coexistir com os deltas por nota da Story 2.8 respeitando dono único por campo (AD-2), `moral` e `condicao` recebem apenas deltas inteiros comutativos saturados (`0..=100`). Lesões geradas no dia `D` entram com `desde = D + 1`, evitando desconto prematuro no mesmo dia.

```rust
pub struct RecoveryRules {
    pub ganho_condicao: [[u8; 4]; 4], // [faixa_resistencia][faixa_idade]
    pub janela_forma: u8,             // últimas N notas válidas (1..=20)
    pub delta_moral_vitoria: i8,
    pub delta_moral_derrota: i8,
    pub delta_moral_titular: i8,
    pub delta_moral_banco: i8,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core living_world::recovery` -- expected: suíte unitária e `proptest` aprovada com saturação exata
- `cargo run -p uaifoot-cli -- validate data/sample` -- expected: validação do pack conclui com código `0`
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero avisos e zero float no core
