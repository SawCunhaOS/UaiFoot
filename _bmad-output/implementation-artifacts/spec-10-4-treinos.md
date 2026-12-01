---
title: "Story 10.4: Treinos"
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

**Problem:** Sem agenda de treinos controlável, o técnico não consegue gerenciar desgaste semanal, recuperar atletas, acelerar familiaridade tática nem direcionar evolução de atributos antes das partidas.

**Approach:** Criar comandos de usuário e execução diária em `training.rs` para intensidade semanal, plano diário e foco individual (com política padrão equilibrada), expondo `views/training.rs` e a tela isolada `app/ui/src/screens/treinos/` com previsão de efeitos e alertas âmbar.

## Boundaries & Constraints

**Always:** Habilitar o item `Treinos` em `AppShell.tsx` sem liberar `Contratações` ou `Meu clube` do `0.3`/`0.4`; manter dia de jogo fixo na agenda semanal; aplicar política padrão equilibrada se o usuário não configurar plano; zero lógica de cálculo na UI React (toda previsão e alertas vêm de `views/training.rs` via `GameClient` + `specta`); contraste AA, navegação por teclado, alvos ≥ 36 px e `MeterBar.tsx` acessível com número + texto/ícone.

**Never:** Permitir alterar dia de jogo na grade de treino; calcular risco, ganho ou condição no TypeScript; usar `HashMap` ou floats no core; misturar `treinos/` com outras rotas (`screens/` independentes).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Plano customizado | Intensidade (`Leve`/`Normal`/`Forte`), dias (`Fisico`/`Tatico`/`Tecnico`/`BolasParadas`/`Recuperacao`/`Folga`) e focos individuais | `Club` aplica deltas em condição, familiaridade tática, grupos de atributos e risco de lesão | N/A |
| Sem plano manual | Clube sem customização ou sob política padrão | Política padrão aplica agenda semanal equilibrada adaptada a jogos próximos | N/A |
| Delegar ao auxiliar técnico | Toggle "Auxiliar decide o treino semanal" ativado (`UserCommand::SetTrainingAutoByAssistant(true)`) | Auxiliar escolhe automaticamente o foco semanal (recuperação, tático, técnico ou físico) conforme desgaste e próximo jogo, sem exigir ajuste manual toda semana | N/A |
| Alertas de preparação | `Fisico` na véspera do jogo, formação nova sem `Tatico` ou `Forte` com elenco desgastado | `TrainingView` retorna flags de aviso tipados exibidos em âmbar `#F5B841` na UI | N/A |
| Alterar dia de jogo | `UserCommand::SetTrainingDay` tentando sobrescrever data com partida marcada | Comando recusado preservando o slot fixo de jogo | `CommandError::MatchDaySlotLocked` + chave i18n |

</frozen-after-approval>

## Code Map

- `crates/rules/src/club_rules.rs` -- efeitos inteiros por tipo de sessão, multiplicadores de intensidade (`Leve`/`Normal`/`Forte`) e plano padrão
- `crates/core/src/living_world/training.rs` -- resolução do treino diário em `Club`, impacto em condição, entrosamento/familiaridade, progresso de atributos e risco de lesão
- `crates/core/src/command.rs` e `crates/core/src/apply.rs` -- `UserCommand::{SetTrainingIntensity, SetTrainingDayPlan, SetPlayerTrainingFocus}`
- `crates/engine/src/views/training.rs` e `app/ui/src/bindings.ts` -- `TrainingView`, previsão para próximo jogo e alertas (`PhysicalEve`, `NewFormationNoTactics`, `HeavyLoadFatigued`)
- `app/ui/src/layouts/AppShell.tsx` e `app/ui/src/screens/treinos/` -- ativação do menu e tela com controles e `MeterBar.tsx`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/club_rules.rs` e `crates/core/src/living_world/training.rs` -- implementar intensidade, 6 tipos de sessão + jogo fixo, foco individual e política padrão equilibrada -- conectar `10.1` e `10.3`
- [ ] `crates/core/src/command.rs`, `crates/core/src/apply.rs` e `crates/engine/src/views/training.rs` -- validar comandos (bloqueando dia de jogo) e gerar `TrainingView` com previsão e alertas -- manter zero regra na UI
- [ ] `app/ui/src/layouts/AppShell.tsx`, `app/ui/src/screens/treinos/` e `app/ui/src/i18n/pt-BR/` -- habilitar rota `Treinos` e construir interface acessível com avisos âmbar `#F5B841` -- cumprir UX-DR45
- [ ] `crates/core/tests/training_tests.rs` e `app/ui/src/__tests__/treinos.test.tsx` -- cobrir efeitos da semana, política padrão, bloqueio de dia de jogo e exibição dos alertas -- validar ponta a ponta

**Acceptance Criteria:**
- Given a tela Treinos habilitada na barra lateral no `0.2`, when o usuário define intensidade (`Leve`/`Normal`/`Forte`), plano diário (`Físico`, `Tático`, `Técnico`, `Bolas paradas`, `Recuperação`, `Folga`; dia de jogo fixo) e treinos individuais, then o engine aplica efeitos em condição, entrosamento, grupos de atributos e risco de lesão.
- Given a preparação para a próxima partida, when a tela carrega `TrainingView`, then exibe o efeito previsto e os avisos aplicáveis (físico na véspera, sem tático com formação nova, intensidade forte com time desgastado).
- Given nenhum plano definido pelo usuário, when a semana é simulada, then a política padrão aplica automaticamente um plano equilibrado.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O plano semanal armazena 7 slots (`TrainingSession::Match` imutável em dias com `Fixture`) mais um mapa ordenado `BTreeMap<PlayerId, AttributeGroup>` para foco individual; a simulação da semana vindoura na view apenas projeta os mesmos coeficientes do `RuleSet` sem mutar o `World`.

```rust
pub enum TrainingIntensity { Light, Normal, Heavy }
pub enum TrainingSlot { Physical, Tactical, Technical, SetPieces, Recovery, Rest, Match }
pub enum TrainingWarning { PhysicalOnMatchEve, NewFormationWithoutTactical, HeavyLoadFatiguedSquad }
pub struct TrainingView { pub weekly_plan: [TrainingSlot; 7], pub forecast: TrainingForecastDto, pub warnings: Vec<TrainingWarning> }
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core training` -- expected: aplicação de efeitos, política padrão e bloqueio de dia de jogo passam
- `pnpm --filter uaifoot-ui test treinos` -- expected: renderização da grade, avisos âmbar e chamadas `GameClient` passam
