---
title: "Story 12.2: Obras e estrutura"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-12-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem obras de estádio, centro de treinamento (CT) e categorias de base, clubes não conseguem expandir receitas de bilheteria nem acelerar evolução física/técnica e geração de novos atletas ao longo de temporadas.

**Approach:** Implementar catálogo de obras estruturais com custo, prazo e impacto temporário na capacidade em `uaifoot-core`, integrando sua conclusão aos sistemas de treino e geração anual de regens.

## Boundaries & Constraints

**Always:**
- Debitar o custo integral em `Money(i64)` (`checked_sub`) no início da obra após confirmação explícita do `UserCommand`.
- Reduzir temporariamente a capacidade ativa apenas nos setores interditados durante a execução e aplicar o bônus estrutural somente na data de conclusão.
- Processar progresso diário das obras exclusivamente na etapa `Club` do ciclo (`cycle.rs`) emitindo `Command` ordenado para `apply.rs`.
- Manter IA de clubes gerenciando obras próprias dentro do orçamento, pulando clubes com `Coach.controle == Usuario`.

**Never:**
- Permitir início de obra sem saldo suficiente ou duplicar obra incompatível no mesmo setor/nível simultaneamente.
- Recalcular ganho de treino ou regens com float ou RNG fora de `SeedTree::stream`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Início de obra válida | Caixa cobre ampliação de arquibancada | Débito imediato; obra entra em andamento; capacidade reduzida durante prazo | N/A |
| Conclusão na etapa `Club` | `remaining_days == 0` para CT ou base | Nível de CT/base sobe; evento registrado em `events.rs`; capacidade restaurada/ampliada | N/A |
| Efeito em treino e base | CT nível elevado; `Virada` com base melhorada | `training.rs` aplica multiplicador de CT; `retirement.rs` gera regens com mais potencial/quantidade | N/A |
| Saldo insuficiente ou obra ativa | Caixa menor que custo ou obra já em curso | Comando recusado sem debitar caixa nem alterar `Stadium` | Erro tipado `InsufficientFunds` / `ProjectInProgress` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/club_rules.rs` -- catálogo `FacilityProjectDef` (ampliação de setores, cobertura, gramado, iluminação, camarotes, CT, base), custos, prazos e bônus
- `crates/core/src/entities/stadium.rs` -- níveis estruturais de estádio, CT e base, mais `ActiveConstruction` e capacidade interditada
- `crates/core/src/club_mgmt/stadium.rs` -- validação de pré-requisitos, débito inicial, interdição parcial e avanço/conclusão diária
- `crates/core/src/living_world/training.rs` -- leitura do nível de CT para ganho semanal/diário de treino
- `crates/core/src/living_world/retirement.rs` -- leitura do nível de base para quantidade e potencial de regens na `Virada`
- `crates/core/src/command.rs` -- `UserCommand::StartClubConstruction` e comandos internos em `apply.rs`
- `crates/core/src/events.rs` -- eventos no passado de início e entrega de obra com IDs/números

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/club_rules.rs` -- catalogar tipos de obra (`Setor`, `Cobertura`, `Gramado`, `Iluminacao`, `Camarotes`, `CT`, `Base`) com custo, prazo e redução temporária -- centralizar balanceamento
- [ ] `crates/core/src/entities/stadium.rs` -- adicionar `ct_level`, `youth_level`, `roof_level`, `lighting_level` e fila `ActiveConstruction` -- persistir estado no `SimState`
- [ ] `crates/core/src/club_mgmt/stadium.rs` -- implementar início com validação de caixa, interdição temporária e conclusão na etapa `Club` -- garantir aplicação atômica via `apply.rs`
- [ ] `crates/core/src/living_world/training.rs` -- aplicar modificador inteiro do nível de CT na evolução de treino -- conectar infraestrutura ao elenco
- [ ] `crates/core/src/living_world/retirement.rs` -- escalar quantidade e teto de potencial dos regens anuais pelo nível da base -- provar retorno de investimento a médio prazo
- [ ] `crates/core/src/club_mgmt/stadium.rs` -- criar testes cobrindo saldo insuficiente, queda temporária de capacidade, conclusão e efeitos em treino/regens -- assegurar determinismo

**Acceptance Criteria:**
- Given a lista de obras (ampliação de setores, cobertura, gramado, iluminação, camarotes, CT e base), when o usuário inicia uma obra com custo e prazo confirmados, then o custo é debitado do caixa no início, a capacidade ativa cai durante a execução quando aplicável e o ganho definitivo só entra ao término do prazo.
- Given obras concluídas de CT e base, when ocorrem sessões em `training.rs` e geração de regens em `retirement.rs`, then o CT acelera a evolução dos atletas e a base eleva a quantidade e a qualidade potencial dos regens anuais.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Cada obra opera como máquina de estados finita: `Available -> InProgress(days_left) -> Completed`, mantendo capacidade bruta separada da capacidade interditada para que a Story 12.1 calcule ocupação sem acoplamento circular.

```rust
pub enum ConstructionKind {
    ExpandSector(SectorKind),
    Roof,
    PitchUpgrade,
    Floodlights,
    VipBoxes,
    TrainingCenter,
    YouthAcademy,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core club_mgmt::stadium living_world::training living_world::retirement` -- expected: obras, débitos, interdição e bônus de CT/base validados
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: compilação limpa conforme invariantes AD-1..AD-3
