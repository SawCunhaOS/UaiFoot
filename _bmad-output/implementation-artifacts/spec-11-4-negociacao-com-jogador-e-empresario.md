---
title: "Story 11.4: Negociação com jogador e empresário"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-11-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Mesmo após o acordo entre clubes, falta a etapa pessoal com o atleta e seu empresário para definir salário, luvas, multa e duração antes de concretizar a transferência.

**Approach:** Implementar em `crates/core/src/market/agent_negotiation.rs` a negociação de termos pessoais modulada pela personalidade do empresário e pelo atributo `Negociação` do técnico, efetivando contrato, movimentação na data certa e prévia de impacto no orçamento e folha.

## Boundaries & Constraints

**Always:** Usar inteiros e pontos-base `0..10_000` com `SeedTree` determinístico (AD-3); aplicar mutações apenas em `apply.rs` respeitando dono único por campo e `desde: Date` (`D+1` ou abertura da janela) (AD-2); atualizar caixa, luvas e folha em `living_world/finance.rs`; mostrar impacto financeiro no `ConfirmDialog` via DTOs (AD-5).

**Never:** Não usar float para calcular redução por `Negociação` (1–20); não mover atleta para o clube antes da data efetiva acordada.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Empresário `ganancioso`, `leal` ou `apressado` | Acordo prévio entre clubes abre negociação pessoal | Pedidas de salário/luvas/multa e limite de rodadas variam pela personalidade | N/A |
| Atributo `Negociação` alto (ex.: 18) | Técnico envia contraproposta com salário reduzido | Tolerância do empresário melhora e pedida cai em pontos-base determinísticos | N/A |
| Acordo pessoal fechado | Termos aceitos com data efetiva (imediata ou próxima janela) | Cria `PlayerContract`, agenda transferência e exibe impacto em orçamento/folha | `CoreError::ExceedsWageCap` se estourar teto |
| Paciência do empresário esgotada | Usuário insiste abaixo do piso além do limite de rodadas | Negociação encerrada e acordo entre clubes cancelado com aviso na Caixa | `NegotiationClosed::WalkedAway` |

</frozen-after-approval>

## Code Map

- `crates/core/src/entities/player.rs` -- enum `AgentPersonality` (`Ganancioso`, `Leal`, `Apressado`)
- `crates/core/src/market/agent_negotiation.rs` -- `PersonalTalk`, cálculo de exigências, efeito de `Coach.negotiation` e efetivação agendada
- `crates/core/src/living_world/finance.rs` -- prévia e débito de luvas/salário no orçamento de transferências e teto salarial
- `crates/core/src/command.rs` -- `UserCommand::ProposePersonalTerms` e `UserCommand::ConfirmSigning`
- `crates/core/src/apply.rs` -- criação de `PlayerContract`, transferência imediata ou agendada em `ScheduledTransfer`
- `crates/engine/src/views/market.rs` -- DTO de negociação pessoal com impacto financeiro para `ConfirmDialog`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/entities/player.rs` -- adicionar `AgentPersonality` (`Ganancioso`, `Leal`, `Apressado`) atribuída de forma determinística na criação/geração do atleta -- diferenciar comportamento negocial
- [ ] `crates/core/src/market/agent_negotiation.rs` -- implementar pedidas iniciais, número máximo de rodadas e desconto escalado pelo atributo `Negociação` (1–20) do técnico -- modelar negociação jogador/empresário
- [ ] `crates/core/src/apply.rs` e `crates/core/src/living_world/finance.rs` -- criar `PlayerContract` ao fechar acordo, mover jogador na data certa e calcular prévia/aplicação no orçamento e folha -- garantir consistência financeira e temporal
- [ ] `crates/engine/src/views/market.rs` -- expor estado da negociação pessoal, paciência do empresário e delta de orçamento/folha para confirmação -- suportar `ConfirmDialog.tsx`
- [ ] `crates/core/src/market/agent_negotiation.rs` -- testar as 3 personalidades, efeito de `Negociação` 1 vs 20 e transferência agendada -- validar determinismo e bordas

**Acceptance Criteria:**
- Given um acordo fechado com o clube, when começa a negociação pessoal, then a personalidade do empresário (`ganancioso`, `leal`, `apressado`) altera exigências e prazos, e o atributo `Negociação` do técnico melhora os valores aceitos.
- Given um acordo pessoal fechado, when o usuário confirma a contratação, then o diálogo mostra o efeito no orçamento e na folha salarial, o contrato é criado e o jogador se transfere na data certa.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Para manter aritmética 100% inteira, o bônus do atributo `Negociação` (`1..=20`) reduz a pedida base em `delta_bps = (negotiation - 10) * 150` (pontos-base) limitado ao piso de reserva do atleta, enquanto `Apressado` reduz o número de rodadas de 4 para 2.

```rust
pub struct BudgetImpactPreview {
    pub transfer_budget_delta: Money,
    pub wage_bill_delta: Money,
    pub remaining_budget: Money,
    pub remaining_wage_cap: Money,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core market::agent_negotiation` -- expected: testes das 3 personalidades, atributo `Negociação` e agendamento passam
- `cargo test --test determinism` -- expected: hash idêntico em fluxos completos clube → jogador → empresário
