---
title: "Story 10.3: Lesões por condição e sequência"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-10-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem risco de lesão atrelado ao desgaste acumulado, o usuário pode repetir os mesmos onze titulares indefinidamente sem sofrer consequências esportivas para falta de rodízio.

**Approach:** Estender `injuries.rs` com modelo inteiro de risco por condição baixa, sequência de partidas e carga de treino físico intenso, registrando indisponibilidade `D+1` em `PostMatch` (jogo) e `Club` (treino) com severidade de dias a meses.

## Boundaries & Constraints

**Always:** Avaliar lesões de partida em `PostMatch` definindo retorno e disponibilidade a partir de `D+1` (`desde: Date`); avaliar lesões de treino em `Club`; usar tabelas de probabilidade e duração inteiras em `player_rules.rs` com `SystemTag::Injuries`; emitir `GameEvent` e `InboxItem` para o clube do usuário quando aplicável; respeitar `LawsDef` em substituições/sacrifício na partida.

**Never:** Usar aritmética de ponto flutuante ou `HashMap`; permitir que jogador lesionado permaneça escalável no dia seguinte (`D+1`); aplicar mutações fora de `apply.rs`; introduzir departamento médico avançado ou fisioterapeutas de marcos futuros.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Sequência desgastante | Condição baixa (`< limiar_fadiga`) e múltiplos jogos seguidos em janela curta | Risco em pontos-base multiplica conforme `InjuryRules` e sorteia gravidade (dias, semanas ou meses) | N/A |
| Treino físico intenso | Sessão `Fisico` combinada com intensidade `Forte` e condição baixa | Passo em `Club` pode disparar lesão muscular com duração proporcional e aviso no `InboxItem` | N/A |
| Disponibilidade D+1 | Lesão registrada em `PostMatch` na data `D` | Campo `lesao` marca indisponibilidade a partir de `D + 1`, bloqueando escalação automática seguinte | Bloqueio limpo na validação tática |
| Recuperação diária | Avanço diário em `recovery.rs` até `data_retorno` | Quando `world.date >= data_retorno`, lesão é limpa via `Command` e atleta volta a ficar disponível | Saturação de condição no retorno |

</frozen-after-approval>

## Code Map

- `crates/rules/src/player_rules.rs` -- `InjuryRules` com limiares de condição, multiplicador por sequência, risco em treino físico e faixas de duração (dias a meses)
- `crates/core/src/entities/player.rs` -- estado `InjuryState { tipo, desde: Date, retorno: Date, gravidade }` e contador de sequência recente de jogos
- `crates/core/src/living_world/injuries.rs` -- cálculo de risco em `PostMatch` (desgaste de jogo) e `Club` (treino físico intenso)
- `crates/core/src/living_world/recovery.rs` -- contagem regressiva diária de lesão e alta médica automática
- `crates/core/src/cycle.rs` e `crates/core/src/events.rs` -- integração em `PostMatch`/`Club` e notificação via `GameEventKind::PlayerInjured`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/player_rules.rs` e `crates/core/src/entities/player.rs` -- modelar `InjuryRules`, faixas de duração (leve/média/grave) e registro de sequência de minutos/jogos -- padronizar risco em pontos-base
- [ ] `crates/core/src/living_world/injuries.rs` -- calcular probabilidade combinada de condição baixa + sequência em `PostMatch` (disponibilidade `D+1`) e risco em treino físico intenso em `Club` -- penalizar falta de rodízio
- [ ] `crates/core/src/living_world/recovery.rs` e `crates/core/src/apply.rs` -- processar alta médica diária e aplicar comandos de lesão/recuperação -- garantir consistência de estado
- [ ] `crates/core/tests/injuries_tests.rs` -- testar aumento de incidência sob fadiga e sequência, lesões em treino físico, durações de dias a meses e bloqueio `D+1` -- validar determinismo

**Acceptance Criteria:**
- Given jogadores com condição baixa e sequência de jogos, when jogam e passa o estágio `PostMatch`, then o risco de lesão cresce conforme o `RuleSet`, gera lesões com duração de dias a meses e atualiza indisponibilidade a partir de `D+1`.
- Given sessões de treino físico intenso (especialmente em jogadores desgastados), when o estágio `Club` processa o dia, then lesões de treino também podem ocorrer com notificação determinística ao clube.
- Given um atleta lesionado até `retorno`, when a simulação avança dia a dia até `retorno`, then ele permanece inelegível até a alta e retorna disponível no dia previsto.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O risco diário/pós-jogo combina três fatores inteiros em pontos-base (`base_bps + deficit_condicao_bps * peso + jogos_sequencia * peso_seq`), evitando multiplicações encadeadas sujeitas a explosão e mantendo calibração transparente no `RuleSet`.

```rust
pub struct InjuryRules {
    pub match_base_risk_bps: u32,
    pub low_condition_threshold: u8,
    pub sequence_window_days: u8,
    pub heavy_physical_training_bps: u32,
    pub severity_buckets: [(u16, u16, u16); 3], // (peso_bps, min_dias, max_dias)
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core injuries` -- expected: testes de risco por fadiga/sequência, treino físico e retorno `D+1` passam
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero warnings e lints arquiteturais verdes
