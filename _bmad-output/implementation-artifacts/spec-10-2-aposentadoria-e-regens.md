---
title: "Story 10.2: Aposentadoria e regens"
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

**Problem:** Sem renovação geracional na virada de temporada, os elencos envelhecem indefinidamente até esvaziar clubes e seleções em simulações plurianuais.

**Approach:** Executar aposentadoria probabilística determinística e criação de regens por qualidade da base na `Virada` (`retirement.rs`), gerando nomes via `NameTable`, IDs monotônicos via `Command::Create { tmp }` e transição opcional de aposentados para `ai_coaches.rs`.

## Boundaries & Constraints

**Always:** Rodar na `Virada` após relatórios/metas e antes de `CompetitionDef` e compactação; usar `Command::Create { tmp: TmpRef(n), .. }` sem jamais reutilizar `PlayerId` ou `CoachId`; usar `NameTable` por `NationId` e `SeedTree::stream` com `SystemTag::Retirement`; gerar apenas aritmética inteira e coleções ordenadas; atualizar `format_version` em `crates/save/src/format.rs` se `SimState` mudar.

**Never:** Reutilizar IDs de atletas ou técnicos removidos/aposentados; gerar nomes fora da `NameTable` da nacionalidade; aplicar mutação direta no `World` fora de `apply.rs`; incluir negociação de contrato de base (escopo do `0.3`).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Veterano na virada | Idade `>= 33` ou `>= 30` com queda acentuada de rendimento | Probabilidade crescente dispara aposentadoria, libera vaga no elenco e emite evento no histórico/inbox | N/A |
| Transição para técnico | Atleta aposentado elegível segundo `RetirementRules` | Cria novo `CoachId` via `Command::Create` mantendo vínculo de histórico e integrando pool de `ai_coaches` | N/A |
| Geração de regens | Clube com nível de base `1..=20` e nacionalidade definida | Gera lote proporcional de sub-19/sub-21 com potencial e atributos escalados pela base e nomes da `NationId`; regens raros com potencial `Generational` têm chance determinística (escalada pelo nível da base via `RuleSet`) de já nascerem com o título de **Craque** (`craque = true`, `craque_desde_ano = Some(ano)`) | Fallback determinístico se lista de nomes curta |
| Contagem de IDs | Múltiplas viradas consecutivas | `next_player_id` e `next_coach_id` avançam monotonicamente sem colisão ou reuso | Rejeição/erro tipado se `TmpRef` inválido |

</frozen-after-approval>

## Code Map

- `crates/rules/src/player_rules.rs` e `crates/rules/src/club_rules.rs` -- probabilidades inteiras de aposentadoria por idade/declínio, conversão em técnico e faixa de regens por nível da base
- `crates/core/src/living_world/retirement.rs` -- avaliação de aposentadoria e emissão de `Command::Create` para regens e novos técnicos
- `crates/core/src/career/ai_coaches.rs` -- inclusão de ex-atletas aposentados no pool disponível de técnicos IA
- `crates/core/src/competitions/season_rollover.rs` -- orquestração do passo na `Virada` antes de `CompetitionDef` e compactação
- `crates/core/src/names.rs` e `crates/core/src/rng.rs` -- seleção de nomes por nacionalidade e `SystemTag::Retirement`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/player_rules.rs` e `crates/rules/src/club_rules.rs` -- parametrizar curva de aposentadoria (≥33 e queda precoce), chance de virar técnico e tabela de quantidade/potencial de regens por nível da base -- eliminar constantes mágicas
- [ ] `crates/core/src/living_world/retirement.rs` -- implementar aposentadoria determinística, emissão de `Command::Create { tmp: TmpRef(n), .. }` para regens (sub-21) e ex-atletas técnicos -- preservar unicidade monotônica de IDs
- [ ] `crates/core/src/competitions/season_rollover.rs` e `crates/core/src/career/ai_coaches.rs` -- plugar passo na ordem fixa da `Virada` e registrar novos técnicos no pool IA -- manter integridade antes da criação das competições
- [ ] `crates/core/tests/retirement_tests.rs` -- verificar envelhecimento, não reuso de `PlayerId`/`CoachId`, nomes por nacionalidade e criação de regens em múltiplas viradas -- garantir estabilidade populacional

**Acceptance Criteria:**
- Given a `Virada` após relatórios e metas, when o passo aposentadoria/regens executa, then jogadores ≥ ~33 anos (e mais jovens com queda acentuada de rendimento) aposentam-se com probabilidade crescente sem reutilização de `PlayerId`.
- Given cada clube com seu nível de base e nacionalidade, when os regens são gerados, then quantidade e qualidade são proporcionais à base, com nomes da `NameTable` da nacionalidade e inserção via `Command::Create { tmp }`.
- Given atletas aposentados elegíveis, when convertem-se em técnicos, then novos registros são criados com `CoachId` inédito no pool de `ai_coaches.rs`.

## Implementation Notes

## Spec Change Log

- **2026-12-01 (renegociação aprovada pelo usuário):** Adicionada na geração de regens a chance rara e determinística (escalada pelo nível da base `1..=20` para regens de potencial `Generational`) de o júnior já nascer com o título permanente de **Craque** (`craque = true`, `craque_desde_ano = Some(ano)`).

## Review Triage Log

## Design Notes

Para preservar determinismo com `par_map_sorted`, a geração de `TmpRef(n)` atribui índices locais determinísticos ordenados por `(ClubId, slot_regen)` antes de `apply.rs` materializar os IDs monotônicos globais na `Arena`.

```rust
pub struct YouthIntakeRule {
    pub academy_level: u8,
    pub min_regens: u8,
    pub max_regens: u8,
    pub potential_floor: u8,
    pub potential_ceiling: u8,
}
pub fn run_season_retirement_and_regens(world: &World) -> Vec<Command>;
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core retirement` -- expected: aposentadoria, geração de regens, transição de técnicos e invariante de IDs únicos passam
- `cargo test --test determinism` -- expected: execução paralela e sequencial produz `SimState` bit a bit idêntico após virada
