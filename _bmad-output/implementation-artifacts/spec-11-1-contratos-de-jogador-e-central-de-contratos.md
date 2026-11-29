---
title: "Story 11.1: Contratos de jogador e Central de contratos"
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

**Problem:** O elenco ainda não modela cláusulas completas de contrato de atleta nem alerta o técnico antes do vencimento, levando à perda involuntária de jogadores sem reposição.

**Approach:** Estender `Contract` com salário, duração, multa, bônus e cláusula de aumento em `uaifoot-core`, emitir alertas determinísticos aos 12 e 6 meses na etapa `Market`, e expor a Central de contratos e colunas contratuais no Elenco via DTOs `specta`.

## Boundaries & Constraints

**Always:** Determinismo estrito (AD-3) com `Money(i64)` em centavos, `Date`, `BTreeMap`/`Vec` e zero float ou `HashMap`; escrita única em `apply.rs` via `Command` ordenado por `order_key` (AD-2); `GameEvent` com variante no passado; atualização de `format_version` em `crates/save/src/format.rs` se `SimState` mudar; UI exclusiva via `GameClient` (AD-5) com textos em `app/ui/src/i18n/pt-BR/`, alvos ≥ 36 px e navegação por teclado.

**Never:** Não implementar fluxo de negociação entre clubes ou empresários (Stories 11.3–11.5), não usar I/O ou relógio no core e não importar entre pastas de telas (`screens/contratos/` e `screens/elenco/` isoladas).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Contrato ativo com cláusulas | Atleta com `Money(salário)`, `fim: Date`, multa, bônus e aumento anual | Dados persistidos em `Contract` e exibidos em `contratos/` e `elenco/` | N/A |
| Alerta de 12 e 6 meses | `Market` detecta `months_remaining == 12` ou `6` sem alerta prévio | Emite `GameEvent` e `InboxItem` único para clube de `Usuario` | N/A |
| Filtro por vencimento e bônus | Filtro UI por prazo, multa ou tipo de bônus | `views/market.rs` retorna subconjunto paginado e ordenado | Estado vazio via chave i18n |
| Contrato com valor negativo | Comando inválido com `salário <= 0` ou `fim <= inicio` | Comando rejeitado sem alterar `World` nem entrar em pânico | `CoreError::InvalidContract` |

</frozen-after-approval>

## Code Map

- `crates/core/src/entities/contract.rs` -- `PlayerContract`, `BonusClause` (gol, jogo, título) e `AnnualRaise`
- `crates/core/src/market/contracts.rs` -- sistema `ContractExpiryAlertSystem` (`System: Sync`) e cálculo de gatilhos 12m/6m
- `crates/core/src/apply.rs` -- aplicação de alertas e atualização do marcador de alerta emitido
- `crates/save/src/format.rs` -- incremento de `format_version` e compatibilidade em `tests/golden_save.rs`
- `crates/engine/src/views/{market.rs, squad.rs}` -- `ContractsCenterView` filtrável e colunas `Contrato`/`Salário`
- `app/ui/src/screens/contratos/index.tsx` -- nova tela da Central de contratos usando `DataTable.tsx`
- `app/ui/src/screens/elenco/index.tsx` -- adição das colunas `Contrato` e `Salário` na tabela

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/entities/contract.rs` -- definir `PlayerContract` com salário, duração, multa, bônus (gol, jogo, título) e cláusula de aumento -- base contratual do mercado
- [ ] `crates/core/src/market/contracts.rs` -- implementar verificação diária em `Market` emitindo `GameEvent` e `InboxItem` aos 12 e 6 meses para clubes do usuário -- prevenir perda de atletas sem aviso
- [ ] `crates/engine/src/views/{market.rs, squad.rs}` -- expor DTOs paginados com filtros de vencimento, multa e bônus, além das colunas `Contrato` e `Salário` no Elenco -- alimentar UI via `specta`
- [ ] `app/ui/src/screens/contratos/` e `app/ui/src/screens/elenco/` -- criar Central de contratos filtrável e atualizar tabela do Elenco com chaves `pt-BR` -- atender UX-DR47 e até 2 cliques
- [ ] `crates/core/src/market/contracts.rs` e `tests/golden_save.rs` -- testar alertas 12m/6m sem duplicação, filtros e migração de save -- garantir determinismo e regressão zero

**Acceptance Criteria:**
- Given contratos de jogador com salário, duração, multa, bônus (gol, jogo, título) e cláusula de aumento, when faltam 12 e 6 meses para o fim, then saem alertas (`GameEvent` e `InboxItem` na Caixa do clube do usuário) exatamente uma vez por marco.
- Given a Central de contratos e a tela Elenco na UI, when o usuário acessa ambas, then a Central lista vencimentos, multas e bônus com filtros e o Elenco exibe as colunas `Contrato` e `Salário`.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Modelar bônus e aumentos em inteiros (`Money(i64)` e pontos-base `0..10_000`) com flags `alerted_12m` e `alerted_6m` evita reemissão diária de `InboxItem` em `Market` e mantém `politica_padrao` livre de duplicatas.

```rust
pub struct PlayerContract {
    pub id: ContractId,
    pub player_id: PlayerId,
    pub club_id: ClubId,
    pub weekly_wage: Money,
    pub expires_on: Date,
    pub release_clause: Option<Money>,
    pub bonuses: Vec<BonusClause>,
    pub annual_raise_bps: u16,
    pub alerted_12m: bool,
    pub alerted_6m: bool,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core market::contracts` -- expected: todos os testes de contrato e alertas 12m/6m passam
- `cargo test --test golden_save` -- expected: serialização `SimState` com `format_version` atualizado passa sem erro
- `pnpm --dir app/ui test` -- expected: testes de `contratos/` e colunas de `elenco/` passam
