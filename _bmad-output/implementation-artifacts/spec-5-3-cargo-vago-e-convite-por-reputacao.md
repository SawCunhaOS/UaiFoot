---
title: "Story 5.3: Cargo vago e convite por reputação"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-5-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O técnico humano precisa de um caminho meritocrático e transparente para ser convidado por seleções vagas conforme sua reputação cresce, tornando alcançável a seleção-alvo da jornada UJ-4.

**Approach:** Detectar vacância de seleções na barreira `Career`, avaliar candidatos do ranking por reputação mínima proporcional à força da nação com bônus de nacionalidade, emitir `InboxItem` interruptor ao usuário qualificado e aplicar resfriamento pós-recusa definido em `career_rules.rs`.

## Boundaries & Constraints

**Always:** `Career` é dona exclusiva do emprego em seleções e emite comandos `Command` ordenados na barreira; o convite usa `InboxItem` + `GameEvent` com `EventPriority::Interrompe`; toda aleatoriedade no desempate ou redução de chance usa `SeedTree` inteiro sem floats.

**Never:** Permitir seleção vaga indefinidamente sem técnico; ignorar o período de resfriamento após recusa; usar `HashMap` ou aritmética de ponto flutuante nos pesos de preferência ou resfriamento.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Vacância com usuário qualificado | Seleção vaga após demissão/saída/fim de Copa; usuário atinge reputação mínima e sem resfriamento | Envia `InboxItem` interruptor com proposta da seleção ao usuário | N/A |
| Preferência por técnico do país | Técnico da IA compatriota e estrangeiro com reputação próxima | Peso de nacionalidade prioriza técnico do próprio país, ainda admitindo estrangeiros qualificados | N/A |
| Usuário abaixo da reputação mínima | Reputação do usuário inferior ao limiar proporcional à força da seleção | Convite não é enviado ao usuário; melhor candidato da IA assume o cargo | N/A |
| Recusa dentro do resfriamento | Usuário recusa convite e a mesma seleção vaga novamente antes de expirar o cooldown | Chance de novo convite daquela seleção é reduzida conforme `career_rules.rs`; aceita `UserCommand` inválido sem pânico | `CommandError::InvalidOfferResponse` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/career_rules.rs` -- parâmetros de reputação mínima por força da seleção, bônus de mesma nacionalidade e período/penalidade de resfriamento
- `crates/core/src/entities/nation.rs` -- estado do cargo (`CoachId` atual, motivo da vacância, histórico de recusa/resfriamento)
- `crates/core/src/national/appointment.rs` -- detecção de vacância, ranking de elegíveis, envio de convite interruptor e contratação da IA
- `crates/core/src/inbox.rs` e `crates/core/src/events.rs` -- payload de convite de seleção (`InboxItemKind::NationalOffer`, `EventPriority::Interrompe`) e resposta via `politica_padrao` se vencer
- `crates/core/src/career/ranking.rs` -- consulta ao ranking mensal de técnicos para seleção de candidatos

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/career_rules.rs` -- definir fórmula inteira de reputação exigida por força da seleção, bônus de nacionalidade e tabela de resfriamento pós-recusa -- parametrizar equilíbrio no `RuleSet`
- [ ] `crates/core/src/national/appointment.rs` -- implementar abertura de vaga (demissão, saída, fim de ciclo de Copa), seleção de candidatos e despacho de convite ou nomeação de técnico da IA -- centralizar lógica em `Career`
- [ ] `crates/core/src/inbox.rs` e `crates/core/src/command.rs` -- registrar `UserCommand` de aceite/recusa do convite de seleção e gravar timestamp de resfriamento na recusa -- garantir ciclo de resposta completo
- [ ] `crates/core/src/national/appointment.rs` -- implementar testes de unidade para reputação insuficiente, preferência nacional, resfriamento e fim de ciclo de Copa -- cobrir matriz I/O

**Acceptance Criteria:**
- Given uma seleção cujo cargo vaga por demissão, fim de ciclo de Copa ou saída, when ela procura técnico, then avalia o ranking exigindo reputação mínima proporcional à sua força, com preferência por técnicos do próprio país (admitindo estrangeiros).
- Given que o usuário se qualifica na avaliação, when o convite é gerado, then ele recebe um `InboxItem` com prioridade interruptora; caso contrário, a vaga é preenchida por um técnico da IA.
- Given que o usuário recusa um convite de uma seleção, when essa mesma seleção vagar novamente dentro do período de resfriamento do `RuleSet`, then a chance de envio de novo convite por ela é reduzida.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Na barreira `Career`, cada nação sem técnico avalia os técnicos ordenados pelo ranking mensal aplicando `required_reputation(nation.strength)` e `nation_affinity_bonus` (em pontos inteiros). Se o usuário for elegível e passar pelo fator de resfriamento (`cooldown_until > date`), emite-se `InboxItem` interruptor; em recusa ou expiração, a vaga passa imediatamente ao próximo técnico da IA elegível.

```rust
pub struct NationalCooldown {
    pub nation: NationId,
    pub until: Date,
    pub penalty_bps: u16,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core national::appointment` -- expected: testes de vacância, reputação mínima, nacionalidade e cooldown passam
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero warnings de clippy ou `disallowed_types`
