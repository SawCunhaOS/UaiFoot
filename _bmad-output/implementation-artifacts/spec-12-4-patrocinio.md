---
title: "Story 12.4: Patrocínio"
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

**Problem:** Sem patrocínios estruturados em cotas com fixos e metas esportivas, o orçamento depende quase só de bilheteria e transferências, tirando peso estratégico de campanhas de copa, tabela e permanência.

**Approach:** Implementar as quatro cotas de patrocinadores fictícios (`master`, `material esportivo`, `secundárias`, `naming rights`), propostas via Caixa com negociação de valor/duração, pagamento recorrente, bônus por meta, multa e rescisão automática por rebaixamento.

## Boundaries & Constraints

**Always:**
- Usar apenas marcas fictícias carregadas de `data/sample/patrocinadores.json` via `crates/pack`.
- Entregar propostas e contrapropostas pela `inbox.rs` com prazo e `politica_padrao`, mutando contratos apenas via `UserCommand` e `apply.rs`.
- Pagar fixos mensais/anuais em `MonthStart` ou assinatura via `finance.rs`, e avaliar metas diárias em `Club` e metas de tabela/título na `Virada`.
- Aplicar saída automática sem bônus final em caso de rebaixamento, e cobrar multa rescisória em quebra antecipada pelo clube.

**Never:**
- Usar marcas reais, fechar contrato acima de 1 cota por slot ocupado sem rescindir a anterior, ou processar negociação na UI.
- Misturar cálculo de público médio (vem de `12.1`) ou usar `float`/`HashMap` nas avaliações de metas.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Proposta por campanha/reputação | Slot `Master` vago; reputação compatível | Chega `InboxItem` com ofertas de marcas fictícias e faixas de negociação | N/A |
| Negociação aceita | Usuário ajusta valor e duração dentro do limite | Contrato ativo; fixo programado; metas registradas para acompanhamento | N/A |
| Cumprimento de meta ou queda | Título/G5/público médio ou rebaixamento | Bônus creditado em `Money(i64)` na confirmação; queda encerra contrato automaticamente | N/A |
| Contraproposta abusiva ou rescisão sem caixa | Valor fora da tolerância ou multa > saldo | Patrocinador recusa contraproposta / bloqueia rescisão sem saldo | Erro tipado `OfferRejected` / `InsufficientFunds` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/club_rules.rs` -- regras das 4 cotas (`Master`, `KitSupplier`, `Secondary`, `NamingRights`), frequência de pagamento, bônus, multas e tolerância de negociação
- `crates/core/src/entities/sponsor.rs` -- `SponsorBrand`, `SponsorSlot`, `SponsorContract`, `SponsorGoal`, `SponsorOffer`
- `crates/core/src/club_mgmt/sponsorship.rs` -- geração determinística de propostas, contraproposta, assinatura, rescisão com multa, avaliação de metas e saída por rebaixamento
- `crates/core/src/inbox.rs` -- entrega de propostas de patrocínio com prazo de expiração e `politica_padrao`
- `crates/core/src/living_world/finance.rs` -- créditos fixos mensais/anuais, % de vendas de material, bônus de metas e débito de multa
- `crates/core/src/cycle.rs` -- hooks em `Club`, `MonthStart` e `Virada` (`season_rollover.rs`)
- `crates/pack/src/loader.rs` -- validação e carga de `data/sample/patrocinadores.json`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/club_rules.rs` -- modelar parâmetros de valor base por divisão/reputação, metas e multas por cota -- calibrar economia por série
- [ ] `crates/core/src/entities/sponsor.rs` -- definir contratos ativos, cotas (`Master`, `Material`, `Secundarias`, `NamingRights`) e metas (`Title`, `ContinentalSpot`, `StayUp`, `CupStage`, `LeaguePos`, `AvgAttendance`) -- estruturar estado do mundo
- [ ] `crates/core/src/club_mgmt/sponsorship.rs` -- implementar geração de ofertas via `SeedTree::stream`, negociação de valor/duração, rescisão com multa e saída no rebaixamento -- cumprir fluxo completo da cota
- [ ] `crates/core/src/cycle.rs` -- conectar pagamentos recorrentes em `MonthStart`, vendas/metas parciais em `Club` e metas finais/queda na `Virada` -- garantir disparo único de bônus
- [ ] `crates/core/src/club_mgmt/sponsorship.rs` -- escrever testes para as 4 cotas, contraproposta recusada, multa rescisória, público médio em `naming rights` e rebaixamento -- validar invariantes

**Acceptance Criteria:**
- Given as cotas `master`, `material esportivo`, `secundárias` e `naming rights` de marcas fictícias, when chegam propostas baseadas em reputação, divisão e campanha, then o usuário aceita, recusa ou negocia valor e duração pela Caixa, com fixo, metas, multa rescisória e saída automática no rebaixamento.
- Given contratos ativos, when vencem ciclos de pagamento, metas de título/vaga/fase/posição/público médio ou rescisão, then os valores fixos e bônus entram no caixa conforme as regras de cada cota sem duplicidade.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Para evitar pagamento duplo de metas progressivas (ex.: avançar fases de copa), cada `SponsorGoal` mantém `paid: bool` e `progress_current`/`target`, sendo quitado apenas na transição de `paid: false -> true` via `apply.rs`.

```rust
pub enum SponsorSlot { Master, KitSupplier, Secondary(u8), NamingRights }

pub struct SponsorContract {
    pub brand_id: u32,
    pub slot: SponsorSlot,
    pub fixed_amount: Money,
    pub goals: Vec<SponsorGoal>,
    pub termination_fee: Money,
    pub ends_on: Date,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core club_mgmt::sponsorship` -- expected: negociação, pagamentos, metas e saída por rebaixamento validados
- `cargo test -p uaifoot-pack` -- expected: carga e validação de `patrocinadores.json` sem erros
