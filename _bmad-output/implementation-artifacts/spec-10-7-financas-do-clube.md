---
title: "Story 10.7: Finanças do clube"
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

**Problem:** Clubes iniciam sem razão financeiro ativo nem variação diária de caixa, tornando folhas salariais, premiações e bilheterias irrelevantes na gestão esportiva do 0.1.

**Approach:** Implementar o razão financeiro em `Money(i64)` centavos no módulo `living_world/finance.rs`, movimentando receitas e despesas exclusivamente por comandos delta auditáveis com relatório mensal no `MonthStart` e visualização no Início.

## Boundaries & Constraints

**Always:** `Money(i64)` em centavos (`< 2^53` no JSON), sem floats (`float_arithmetic = deny`) nem `HashMap`. Toda alteração de saldo ocorre por `Command` delta usando `checked_add`/`checked_sub` em `apply.rs`, preservando conservação estrita do dinheiro validada por `proptest`. Bicho do craque do jogo pago em dobro após partidas. Relatório mensal gerado apenas no `MonthStart`.

**Never:** Alterar saldo de clube diretamente fora do fluxo de `Command` delta. Incluir gestão de sócio-torcedor, preços dinâmicos de setores ou patrocínios avançados (marco 0.4). Permitir overflow silencioso ou divergência entre soma dos lançamentos e caixa atual.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Bilheteria e bicho | Partida concluída com público, preço padrão e craque eleito | Mandante recebe `publico * preco`; clube paga bicho dobrado ao craque em `PostMatch`/`Club` | N/A |
| TV, prêmios e vendas | Rodada, classificação ou venda simplificada no dia | Lançamentos de TV por divisão/posição, premiação e vendas creditados por comando delta | N/A |
| Folha, manutenção e juros | Fechamento mensal ou saldo negativo diário | Débito de folha salarial, custo fixo de manutenção e juros sobre dívida via delta | N/A |
| Relatório no MonthStart | Transição para dia 1 do mês | Consolida entradas/saídas do mês no histórico financeiro e zera acumuladores correntes | N/A |
| Overflow em Money | Soma ou subtração excede `i64::MAX`/`MIN` | Falha explícita sem wrap ou truncamento silencioso | `CoreError::MoneyOverflow` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/club_rules.rs` -- alíquotas de TV por divisão/posição, bicho base, multiplicador do craque, manutenção mensal e taxa de juros
- `crates/core/src/types.rs` -- `Money(i64)` com operações `checked_add`/`checked_sub` e invariantes de serialização segura
- `crates/core/src/living_world/finance.rs` -- razão financeiro, cálculo de bilheteria, TV, premiações, bicho dobrado, folha, manutenção, juros e fechamento `MonthStart`
- `crates/core/src/command.rs` e `crates/core/src/apply.rs` -- `Command::AdjustClubCash { club_id, delta, category }` e atualização determinística do histórico
- `crates/engine/src/views/home.rs` -- inclusão de caixa atual, folha mensal e DTO `FinanceReportView` com mês corrente e histórico
- `app/ui/src/screens/inicio/` -- cartões de caixa e folha no Início e subvisão/modal de relatório financeiro mensal com `i18n/pt-BR/`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/club_rules.rs` -- parametrizar receitas de TV, manutenção, juros e bicho -- manter economia calibrável por pack
- [ ] `crates/core/src/living_world/finance.rs` -- implementar lançamentos diários, bilheteria, bicho dobrado do craque, folha, manutenção, juros e relatório `MonthStart` -- consolidar razão financeiro determinístico
- [ ] `crates/core/src/apply.rs` -- aplicar exclusivamente comandos delta em `Money(i64)` com `checked_*` e registro de categorias -- assegurar dono único e conservação
- [ ] `crates/engine/src/views/home.rs` -- projetar caixa, folha e histórico mensal em DTOs `specta` -- alimentar UI sem lógica local
- [ ] `app/ui/src/screens/inicio/` -- exibir caixa, folha e tela/painel de relatório financeiro mensal e histórico -- cumprir UX-DR46 com acessibilidade AA
- [ ] `crates/core/tests/` -- escrever `proptest` de conservação de dinheiro e testes de fechamento mensal e bicho dobrado -- garantir invariantes numéricos

**Acceptance Criteria:**
- Given clubes com caixa inicial carregado do pack, when os dias avançam, then receitas (bilheteria `público × preço`, TV por divisão/posição, premiações, vendas e amistosos) e despesas (folha, manutenção, multas, juros e bicho dobrado do craque do jogo) são aplicadas exclusivamente por comandos delta em `Money`, com `proptest` comprovando conservação do dinheiro e relatório mensal emitido no `MonthStart` com histórico.
- Given a UI no Início, when o usuário consulta as finanças do clube, then visualiza o saldo em caixa e o valor da folha e consegue acessar o relatório financeiro detalhando o mês atual e os meses anteriores.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Toda movimentação financeira emite um lançamento tipado associado a uma categoria contábil, garantindo que a soma algébrica dos deltas desde o `caixa_inicial` iguale exatamente o saldo corrente do clube em qualquer instante da simulação.

```rust
pub enum FinanceCategory {
    MatchGate,
    FriendlyFee,
    TvRights,
    PrizeMoney,
    PlayerSale,
    Wages,
    ManOfTheMatchBonus,
    Maintenance,
    DebtInterest,
}

pub struct MonthlyFinanceReport {
    pub year: i32,
    pub month: u8,
    pub opening_balance: Money,
    pub closing_balance: Money,
    pub breakdown: BTreeMap<FinanceCategory, Money>,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core living_world::finance` -- expected: `proptest` de conservação e testes de bilheteria/bicho/MonthStart passam 100%
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero usos de float, `HashMap` ou operações unchecked em `Money`
- `pnpm --dir app/ui test` -- expected: testes de renderização de caixa, folha e histórico financeiro passam
