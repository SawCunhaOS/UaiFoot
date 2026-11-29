---
title: "Story 12.3: Gramado, manutenção, exigências e aluguel"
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

**Problem:** Sem desgaste de gramado, custos recorrentes de manutenção e exigências regulatórias de competição, o estádio se comporta como ativo estático sem risco esportivo, lesões ou perda de mando.

**Approach:** Integrar qualidade de gramado, manutenção mensal proporcional ao porte, verificação de capacidade mínima/iluminação para estádio emprestado e aluguel em datas livres ao ciclo diário/mensal de `uaifoot-core`.

## Boundaries & Constraints

**Always:**
- Degradar gramado em `PostMatch` e por eventos extras (aluguel), aplicando efeitos no `MatchInput` (rendimento técnico/variância), `injuries.rs` (risco de lesão) e demanda de público.
- Cobrar manutenção mensal em `MonthStart` via `finance.rs` proporcional ao porte, nível de estrutura e qualidade escolhida.
- Respeitar calendário (`calendar.rs`) antes de aprovar aluguel do estádio em data livre, sem conflito com jogo próprio.
- Manter cálculo determinístico com inteiros (`0..=100` para qualidade de gramado) e `SystemTag` dedicada para clima/desgaste.

**Never:**
- Permitir aluguel em dia de partida agendada do clube ou liberar competição de Série A/mata-mata sem aplicar penalidade de estádio emprestado quando reprovado.
- Usar `float` ou `std::time` para calcular desgaste, probabilidade de lesão ou receita de aluguel.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Sequência de jogos e chuva | 3 jogos seguidos + clima chuvoso + corte de manutenção | Qualidade do gramado cai; risco de lesão sobe; rendimento técnico cai e público reduz | Clamp em `0..=100` |
| Estádio fora da exigência | Série A ou mata-mata sem capacidade mínima ou iluminação | Partida transferida para estádio emprestado com retenção percentual de bilheteria | Aviso na `inbox.rs` |
| Aluguel em data livre | Clube aceita/agenda aluguel sem jogo na data | Receita extra entra no caixa e gramado sofre desgaste compatível | N/A |
| Conflito de calendário | Tentativa de alugar em data com partida marcada | Operação recusada sem alterar caixa nem gramado | Erro tipado `StadiumBusyOnDate` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/club_rules.rs` -- custos de manutenção por porte, tabela de desgaste por jogo/chuva/aluguel, exigências mínimas por competição e taxa de estádio emprestado
- `crates/core/src/entities/stadium.rs` -- `pitch_quality (0..=100)`, `maintenance_tier`, `rental_bookings`
- `crates/core/src/club_mgmt/stadium.rs` -- desgaste pós-jogo, recuperação por manutenção, checagem de exigências e aluguel em datas livres
- `crates/core/src/match_sim/state.rs` -- campo `pitch_quality` em `MatchInput` afetando `minute.rs`
- `crates/core/src/living_world/injuries.rs` -- fator de risco adicional por gramado ruim (`pitch_quality`)
- `crates/core/src/living_world/finance.rs` -- débito mensal de manutenção em `MonthStart` e crédito de aluguel
- `crates/core/src/competitions/calendar.rs` -- verificação de datas livres para aluguel e marcação de mando emprestado
- `crates/core/src/inbox.rs` -- notificação de não conformidade e mando emprestado

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/club_rules.rs` -- definir parâmetros de manutenção proporcional, desgaste por chuva/sequência e requisitos de capacidade/iluminação -- parametrizar equilíbrio por divisão
- [ ] `crates/core/src/club_mgmt/stadium.rs` -- implementar degradação e recuperação de gramado, verificação de exigências e agendamento de aluguel -- unificar regras do estádio
- [ ] `crates/core/src/match_sim/minute.rs` -- aplicar penalidade técnica e aumento de variância em gramado degradado via `MatchInput` -- gerar mais zebras realistas
- [ ] `crates/core/src/living_world/injuries.rs` -- incorporar `pitch_quality` no cálculo diário/pós-jogo de lesões -- conectar conservação do campo à saúde do elenco
- [ ] `crates/core/src/living_world/finance.rs` -- cobrar manutenção mensal em `MonthStart` e registrar retenção de renda em estádio emprestado -- manter balanço financeiro fiel
- [ ] `crates/core/src/club_mgmt/stadium.rs` -- testar sequência chuvosa, queda de público, estádio emprestado e conflito de aluguel -- cobrir bordas da matriz

**Acceptance Criteria:**
- Given o estado do gramado e a manutenção mensal proporcional ao tamanho do clube, when ocorrem jogos seguidos, chuva ou falta de manutenção, then a qualidade do gramado cai, elevando lesões em `injuries.rs`, reduzindo rendimento técnico em `match_sim` e diminuindo o público do estádio.
- Given um clube sem capacidade mínima ou iluminação exigidas por Série A ou mata-mata, when a partida é preparada, then o clube atua em estádio emprestado perdendo parte da renda; e, em datas livres sem conflito em `calendar.rs`, o estádio pode ser alugado gerando receita extra e desgaste compatível.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

A checagem de exigências ocorre antes da definição de mando no `MatchDay`: se `active_capacity < req.min_capacity` ou `!has_floodlights && req.requires_floodlights`, o `MatchInput` usa o estádio emprestado neutro (sem bônus pleno de casa) e aplica `borrowed_stadium_fee_bp` sobre a bilheteria bruta.

```rust
pub struct CompetitionStadiumReq {
    pub min_capacity: u32,
    pub requires_floodlights: bool,
    pub borrowed_revenue_retention_bp: i32,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core club_mgmt::stadium match_sim living_world::injuries` -- expected: desgaste, lesões, zebras, estádio emprestado e aluguel aprovados
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero warnings e conformidade com `clippy.toml`
