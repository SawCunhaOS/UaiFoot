---
title: "Story 10.8: Orçamento da diretoria e crise financeira"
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

**Problem:** Mesmo com razão financeiro ativo, clubes sem limites definidos pela diretoria nem penalidades para dívidas prolongadas podem operar no vermelho indefinidamente sem impacto no elenco ou restrição esportiva.

**Approach:** Estender `living_world/finance.rs` e `season_rollover.rs` para fixar orçamento de transferências e teto salarial na `Virada`, e aplicar escalada determinística de crise financeira (atraso salarial, venda forçada simplificada e transfer ban) com eventos no feed e Inbox.

## Boundaries & Constraints

**Always:** Orçamento e teto calculados na `Virada` após relatórios/metas e antes de `CompetitionDef`, usando aritmética inteira sobre caixa e projeção de receitas. Atraso salarial reduz moral via comandos ordenados em `Club`. Venda forçada no 0.2 transfere atleta apenas para clube IA/gerado com caixa válido ou saída simplificada determinística. Feed e `InboxItem` gerados apenas quando pertinente, destacando o clube do usuário na Caixa.

**Never:** Implementar negociação completa de mercado, contratos individuais ou agentes livres (Épico 11 / marco 0.3). Quebrar elenco abaixo do mínimo regulamentar na venda forçada. Permitir que clube em transfer ban execute contratações futuras ou ignore o teto sem registro.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Virada financeira | Clube saudável com caixa e receita anual | Diretoria fixa `transfer_budget` e `wage_cap` proporcionais em `Money` | N/A |
| Atraso salarial | Saldo negativo prolongado por N meses (regra) | Marca atraso salarial, derruba moral do elenco, emite evento no feed e `InboxItem` se clube do usuário | N/A |
| Venda forçada | Dívida persiste após atraso salarial e elenco > mínimo | Vende ativo elegível para clube IA/gerado em venda simplificada, credita caixa via delta e notifica | N/A |
| Transfer ban | Dívida crítica atinge limiar máximo de meses/valor | Ativa flag `transfer_ban` no clube, gera evento no feed e `InboxItem` ao usuário | N/A |
| Elenco mínimo | Clube em crise com número mínimo de atletas | Pula venda forçada sem deixar elenco inválido e aplica transfer ban/aviso | Log determinístico em `DayReport` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/club_rules.rs` -- percentuais de orçamento/teto por perfil de diretoria, gatilhos de meses no vermelho para atraso, venda forçada e transfer ban
- `crates/core/src/living_world/finance.rs` -- cálculo anual de orçamento/teto e máquina de estados de crise financeira em `Club`/`MonthStart`
- `crates/core/src/competitions/season_rollover.rs` -- invocação do orçamento da diretoria na etapa correta da `Virada`
- `crates/core/src/entities/club.rs` -- campos `transfer_budget: Money`, `wage_cap: Money`, `financial_crisis_months: u8`, `transfer_ban: bool`
- `crates/core/src/events.rs` e `crates/core/src/inbox.rs` -- `GameEventKind::WageDelay | ForcedSale | TransferBan` e criação de `InboxItem` para o clube do usuário
- `crates/engine/src/views/{home.rs, inbox.rs}` -- exposição de orçamento, teto, status de crise e alertas na UI

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/club_rules.rs` -- adicionar regras de cálculo de orçamento/teto e limiares de crise financeira -- evitar números mágicos no core
- [ ] `crates/core/src/entities/club.rs` -- incluir estado de orçamento, teto salarial, contador de crise e flag de transfer ban -- manter persistência compatível no `SimState`
- [ ] `crates/core/src/living_world/finance.rs` -- implementar geração de orçamento/teto na `Virada` e progressão mensal de atraso salarial, queda de moral, venda forçada simplificada e transfer ban -- fechar ciclo econômico do clube
- [ ] `crates/core/src/events.rs` e `crates/core/src/inbox.rs` -- emitir eventos no feed para qualquer clube e `InboxItem` ao clube do usuário -- informar decisões e consequências
- [ ] `crates/engine/src/views/home.rs` -- expor orçamento, teto salarial e alertas de crise nos DTOs `specta` -- atualizar visualização sem lógica na UI
- [ ] `crates/core/tests/` -- testar `Virada`, atraso salarial com queda de moral, venda forçada respeitando elenco mínimo e transfer ban determinístico -- cobrir todos os estados de crise

**Acceptance Criteria:**
- Given a execução da `Virada`, when a diretoria define os parâmetros da nova temporada, then fixa o orçamento de transferências e o teto salarial conforme o caixa e as receitas projetadas do clube.
- Given um clube com saldo negativo prolongado ao longo dos meses, when os limiares de crise são atingidos, then ocorrem sequencialmente atrasos salariais com queda de moral do elenco, venda forçada simplificada para clube gerado ou da IA e, no limite, aplicação de transfer ban, cada etapa gerando evento no feed e item na Caixa de entrada quando envolver o clube do usuário.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

A crise financeira progride por estágios discretos avaliados no `MonthStart` usando apenas contadores inteiros e comparações em `Money(i64)`. A venda forçada no 0.2 escolhe deterministicamente o jogador de maior valor de mercado acima do piso mínimo de elenco.

```rust
pub enum CrisisStage {
    Healthy,
    Warning,
    WageArrears { months: u8 },
    ForcedSaleTriggered,
    TransferBanned,
}

pub struct BoardBudget {
    pub transfer_budget: Money,
    pub wage_cap: Money,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core living_world::finance crisis` -- expected: orçamento na Virada, atraso, venda forçada e transfer ban validados deterministicamente
- `cargo test -p uaifoot-save golden_save` -- expected: `format_version` atualizado se necessário e migração/save dourado válidos
- `cargo test -p uaifoot-engine views::home` -- expected: DTOs de orçamento e crise compilam e serializam corretamente
