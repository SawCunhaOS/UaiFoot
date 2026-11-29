---
title: "Story 2.9: Recuperação diária, moral e forma"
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
- [ ] `crates/rules/src/player_rules.rs` -- definir `RecoveryRules` serde puro para recuperação, forma e moral -- elimina constantes mágicas no core
- [ ] `data/sample/regras/jogadores.ron` -- parametrizar curvas e validar cobertura em `crates/pack/src/validate.rs` -- garante integridade na carga do pack
- [ ] `crates/core/src/entities/player.rs` -- guardar janela fixa das últimas notas válidas e flag de atuação no dia -- provê base determinística ao cálculo diário
- [ ] `crates/core/src/command.rs` -- adicionar deltas de `condicao`/`moral`, atualização de `forma` e decremento de lesão/suspensão em `crates/core/src/apply.rs` e `crates/core/src/world.rs` -- preserva escrita única AD-2
- [ ] `crates/core/src/living_world/recovery.rs` -- implementar sistemas pós-jogo e fechamento diário acoplados em `crates/core/src/cycle.rs` -- cumpre evolução entre partidas respeitando `desde = D+1`
- [ ] `crates/engine/src/views/player.rs` -- expor `forma` e contadores em `player.rs` e `crates/engine/src/views/squad.rs` (incrementando `format_version` em `crates/save/src/format.rs` se `SimState` mudar) -- alinha DTOs e save
- [ ] `crates/core/src/living_world/recovery.rs` -- criar testes unitários e `proptest` cobrindo matriz I/O, saturação e vigência `D+1` -- garante regressão zero

**Acceptance Criteria:**
- Given um dia sem jogo para um jogador, when o dia fecha, then a `condicao` física recupera em pontos inteiros conforme `resistencia` e `idade` até `100`, lesões ativas (`desde <= D`) e suspensões contam para baixo liberando em `D+1` ao zerar, e a `forma` recente reflete as últimas notas válidas (ignorando `"s/n"`).
- Given o fechamento de partidas e do dia, when os efeitos psicológicos são aplicados, then a `moral` sobe com vitórias e titularidade e cai com derrotas e banco, sempre via comando delta ordenado por `OrderKey` com saturação em `0..=100`.

## Implementation Notes

## Spec Change Log

## Review Triage Log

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
