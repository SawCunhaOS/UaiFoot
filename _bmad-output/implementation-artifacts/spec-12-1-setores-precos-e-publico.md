---
title: "Story 12.1: Setores, preços e público"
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

**Problem:** Sem precificação por setor e modelo de público, o estádio não gera variação econômica realista nem conecta preço de ingresso, presença da torcida e força do mandante dentro das partidas.

**Approach:** Modelar setores do estádio, preços por competição, plano de sócio-torcedor e cálculo determinístico de público, bilheteria líquida, fator casa e impacto na confiança da torcida sobre `uaifoot-rules` e `uaifoot-core`.

## Boundaries & Constraints

**Always:**
- Representar valores monetários em `Money(i64)` (centavos), capacidades em inteiros e razões em pontos-base inteiros (zero float, zero `HashMap`).
- Mutar preços, sócio-torcedor, caixa e torcida apenas via `UserCommand` e `Command` ordenado por `OrderKey` em `apply.rs`.
- Pular ajustes automáticos de preço de IA quando `Coach.controle == Usuario`.
- Subir `format_version` em `crates/save/src/format.rs` se `SimState` ganhar campos novos de `Stadium`.

**Never:**
- Alterar capacidade por obras, qualidade de gramado ou exigências de iluminação nesta story (pertencem às Stories 12.2 e 12.3).
- Usar RNG sem `SeedTree::stream` com `SystemTag` própria ou expor cálculos de público na UI.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Ajuste de preço válido | `SetSectorPrice` em `arquibancada` na Série A | Preço atualizado em `Stadium`; projeção recalculada | N/A |
| Dia de jogo em casa | Fase boa, clássico, preço acessível, sócios ativos | Público garantido de sócios com desconto + avulsos; fator casa no `MatchInput`; bilheteria líquida no caixa | N/A |
| Preço abusivo com crise | Preço acima do teto da divisão e torcida `< 30` | Queda severa de ocupação por protesto e redução adicional na confiança da torcida | Clamp em `0..=100` |
| Preço fora dos limites | Valor negativo ou acima do máximo em `club_rules.rs` | Comando rejeitado sem alterar `World` nem emitir `Command` | Erro tipado `InvalidTicketPrice` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/club_rules.rs` -- parâmetros serde de setores, faixas de preço por divisão, sócio-torcedor e pesos de público/fator casa
- `crates/core/src/entities/stadium.rs` -- `Stadium`, `SectorKind` (`Arquibancada`, `Cadeiras`, `Camarotes`, `Visitante`), `SectorConfig`, `SocioProgram`
- `crates/core/src/club_mgmt/stadium.rs` -- projeção de público, arrecadação líquida, desconto/mínimo de sócios, fator casa e impacto na torcida
- `crates/core/src/match_sim/state.rs` -- inclusão de `home_factor_bp` no `MatchInput`
- `crates/core/src/career/confidence.rs` -- delta na confiança da torcida por preço de ingresso
- `crates/core/src/command.rs` -- `UserCommand::SetSectorPrice` e variantes de `Command` em `apply.rs`
- `crates/core/src/cycle.rs` -- execução em `ComandosDoUsuario`, `MatchDay` e `PostMatch`
- `crates/pack/src/loader.rs` -- carga e validação de `data/sample/estadios.json` no `new_game`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/club_rules.rs` -- definir `StadiumRules`, limites de preço e tabela de elasticidade inteira -- evitar constantes mágicas no core
- [ ] `crates/core/src/entities/stadium.rs` -- criar entidades de setor, preços por competição e sócio-torcedor -- estruturar estado serializável em `postcard`
- [ ] `crates/core/src/club_mgmt/stadium.rs` -- implementar projeção de público, bilheteria líquida e fator casa -- conectar preço, fase, rival, torcida e sócios
- [ ] `crates/core/src/cycle.rs` -- integrar `ComandosDoUsuario`, `MatchDay` e `PostMatch` com `MatchInput` e `confidence.rs` -- manter ciclo de escrita única e determinismo
- [ ] `crates/core/src/club_mgmt/stadium.rs` -- escrever testes unitários cobrindo elasticidade, sócio-torcedor, protesto (`< 30`) e limites -- validar matriz I/O

**Acceptance Criteria:**
- Given um estádio com setores (`arquibancada`, `cadeiras`, `camarotes`, `visitante`) e capacidade definida, when o usuário ajusta o preço de um setor para uma competição, then o público projetado responde a preço, fase do time, rival, competição, protestos e capacidade ativa, enquanto sócio-torcedor aplica desconto e garante público mínimo.
- Given uma partida em casa processada em `MatchDay`/`PostMatch`, when o público e a lotação são apurados, then a bilheteria líquida entra em `Money(i64)` no caixa, o fator casa cresce conforme público e lotação em `MatchInput`, e preços altos reduzem a confiança da torcida.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Toda a matemática de demanda usa aritmética inteira com pontos-base (`bp`, `10_000 = 100%`) e `saturating_*`/`checked_*`, evitando qualquer `float` no cálculo de elasticidade ou ocupação por setor.

```rust
pub enum SectorKind { Arquibancada, Cadeiras, Camarotes, Visitante }

pub struct AttendanceProjection {
    pub guaranteed_members: u32,
    pub total_attendance: u32,
    pub net_revenue: Money,
    pub home_factor_bp: i32,
    pub crowd_mood_delta: i16,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core club_mgmt::stadium` -- expected: todos os cenários de setores, preços, sócios e fator casa passam
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero warnings, zero usos de float ou `HashMap`
