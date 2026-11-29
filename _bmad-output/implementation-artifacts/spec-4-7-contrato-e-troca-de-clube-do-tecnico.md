---
title: "Story 4.7: Contrato e troca de clube do técnico"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-4-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O técnico humano precisa gerir a carreira ao longo da temporada — recebendo propostas mesmo empregado, negociando renovação ou aumento e podendo pedir demissão — sem quebrar a consistência contratual entre clubes e seleções.

**Approach:** Estender `crates/core/src/career/offers.rs`, `crates/core/src/entities/contract.rs` e `crates/core/src/inbox.rs` para suportar propostas em andamento com multa negociável entre clubes, renovação/aumento via Caixa de entrada, cláusula de exclusividade e pedido de demissão com confirmação explícita do valor da multa.

## Boundaries & Constraints

**Always:** Manter determinismo via `SeedTree::stream` (`SystemTag`), `Money(i64)` em centavos e `BTreeMap`/`Arena`; mutar contratos e reputação de fidelidade apenas via `Command` ordenado aplicado em `crates/core/src/apply.rs`; limitar vínculos ativos a no máximo um `Clube` e uma `Selecao` (`exclusividade` veda seleção); expor contratos e ações em DTOs `specta`.

**Never:** Descontar multas no caixa financeiro do clube (entra no Marco 0.2), enviar propostas ao usuário durante exclusividade com seleção sem tratativa, usar `float`/`HashMap`/`unsafe`/I/O no core ou omitir confirmação com valor explícito ao pedir demissão.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Proposta a empregado | Clube demite técnico; usuário compatível empregado | Envia `InboxItem` com proposta e multa; aceite negocia multa entre clubes, troca clube no dia seguinte e reduz fidelidade | N/A |
| Renovação ou aumento | Nota anual boa; `UserCommand::PedirRenovacaoOuAumento` | Diretoria avalia orçamento/confiança e responde na Caixa de entrada com aceite, contraproposta ou recusa | `EngineError::AcaoInvalida` se sem vínculo |
| Cláusula de exclusividade | Contrato ativo com `exclusividade: true` | Bloqueia assumir ou acumular contrato `Selecao` simultâneo | `EngineError::ExclusividadeAtiva` |
| Pedido de demissão | `UserCommand::PedirDemissao { confirmado: false }` ou `true` | Sem confirmação retorna valor da multa (`Money`); confirmado encerra contrato, registra multa (salvo cláusula de saída) e libera técnico | `EngineError::ConfirmacaoNecessaria` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/career_rules.rs` -- parâmetros de multa rescisória, redução de fidelidade, gatilhos de renovação e limites contratuais
- `crates/core/src/entities/contract.rs` -- `Contract`, `ContractKind` (`Clube` | `Selecao`), `exclusividade`, `clausula_saida`, multas bilaterais
- `crates/core/src/career/offers.rs` -- propostas em curso da temporada, negociação de multa com clube atual, renovação/aumento e demissão voluntária
- `crates/core/src/command.rs` & `crates/core/src/apply.rs` -- `UserCommand` e `Command` para troca, renovação, aumento e rescisão contratual
- `crates/engine/src/views/career.rs` & `crates/engine/src/dto.rs` -- DTOs `specta` com contrato vigente, multa calculada e estado de exclusividade

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/career_rules.rs` -- adicionar regras de multa entre clubes, fidelidade e critérios de renovação -- parametrizar negociações
- [ ] `crates/core/src/entities/contract.rs` -- garantir campos `exclusividade`, `clausula_saida` e validação de no máximo 1 `Clube` + 1 `Selecao` -- modelar vínculo completo
- [ ] `crates/core/src/career/offers.rs` -- implementar propostas a técnicos empregados, resposta de renovação/aumento via `InboxItem` e pedido de demissão com confirmação -- completar ciclo contratual
- [ ] `crates/core/src/apply.rs` -- aplicar troca de vínculo, atualização de fidelidade por delta e rescisão atômica -- manter escrita única
- [ ] `crates/engine/src/views/career.rs` -- expor visualização de contrato, multa de saída e ações disponíveis -- suportar UI e testes
- [ ] `crates/core/src/career/offers.rs` -- escrever testes unitários cobrindo troca empregado, exclusividade, renovação e demissão -- validar matriz I/O e determinismo

**Acceptance Criteria:**
- Given um clube que demite o técnico durante a temporada, when procura substituto compatível, then pode enviar proposta ao usuário empregado; aceitar exige multa (negociável entre o interessado e o clube atual), reduz a reputação de fidelidade e efetiva a troca no dia seguinte.
- Given um contrato com cláusula de exclusividade ativa, when tenta acumular contrato de `Selecao`, then o core bloqueia a acumulação com erro tipado.
- Given nota da temporada boa, when o usuário solicita renovação ou aumento, then a diretoria responde pela Caixa de entrada aceitando, contrapondo ou recusando.
- Given pedido de demissão do usuário, when solicitado sem confirmação ou confirmado, then exige confirmação prévia exibindo o valor da multa e aplica a multa ao confirmar (salvo cláusula de saída).

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Toda transição contratual passa por comandos emitidos no estágio `Career` ou `ComandosDoUsuario` e efetivados em `apply.rs`, evitando estados intermediários com dois clubes ativos. O cálculo de multa de saída usa aritmética inteira em `Money(i64)` proporcional aos meses restantes de contrato e teto configurado em `career_rules.rs`.

```rust
pub enum ResignResult {
    NeedsConfirmation { penalty: Money, waived_by_exit_clause: bool },
    Resigned { penalty_charged: Money },
}
pub fn request_contract_renewal(world: &World, coach: CoachId, ask_salary: Money) -> Vec<Command>;
pub fn request_resignation(world: &World, coach: CoachId, confirmed: bool) -> Result<Vec<Command>, CareerError>;
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core career::offers` -- expected: todos os testes de troca de clube, exclusividade, renovação e demissão passam com mesmo hash em 1×N threads
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero warnings ou violações de lints determinísticos
