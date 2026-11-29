---
title: "Story 3.3: Grupos, fases encadeadas e entradas por origem"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-3-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Formatos como Série C (2 grupos de 14 e quadrangulares), Série D (16 grupos regionalizados de 6 com teto por estado e repescagem) e Copa do Brasil dependem de fases encadeadas e vagas vindas de outras competições, estaduais ou Ranking CBF.

**Approach:** Implementar `StageDef::Groups` e o resolvedor de `EntrySource` (`FromOutcome`, `StateQualifiers`, `CbfRanking`) em `crates/core/src/competitions/groups.rs`, acoplando a validação de DAG e cobertura de vagas em `crates/pack/src/validate.rs`.

## Boundaries & Constraints

**Always:** Resolver dependências entre fases e competições em ordem topológica determinística; zerar pontos entre fases quando configurado no pack; respeitar restrições regionais e teto de clubes por UF na alocação de grupos; validar aciclicidade e origem completa no `pack validate`.

**Never:** Permitir ciclos de dependência ou vagas órfãs em produção; usar `HashMap` ou aleatoriedade não semeada na distribuição regional; hardcodar regras de Série C, Série D ou Copa Verde no código Rust.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Fase encadeada e grupos regionalizados | Série D com 96 clubes, 16 grupos de 6 e `max_per_state: 3`; quadrangular zerado | Aloca grupos cumprindo limite por UF, zera pontos na nova fase e promove classificados na data prevista | N/A |
| Jogos cruzados entre grupos/conferências | `CrossGroup` ou `Conference` com `EntrySource::FromOutcome` | Monta confrontos entre grupo A × grupo B na data de abertura da fase | N/A |
| Ciclo ou vaga sem origem no pack | `CompetitionDef` referenciando a si mesma em ciclo ou `FromOutcome` inexistente | `pack validate` aborta apontando competição, fase e vaga inválidas | `PackError::CycleDetected` / `PackError::UnresolvedSlot` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/competition.rs` -- `EntrySource::{Fixed, FromOutcome, StateQualifiers, CbfRanking}`, `StageDef::Groups`, `GroupConstraint`
- `crates/core/src/competitions/groups.rs` -- formação de grupos com restrição por UF/região, jogos cruzados, zeragem de pontos e resolução de `EntrySource`
- `crates/pack/src/validate.rs` -- detecção de ciclos em grafo de dependências e verificação de cardinalidade das vagas
- `crates/cli/src/cmd_validate.rs` -- exibição legível de erros apontando competição e vaga faltante
- `crates/engine/src/views/competitions.rs` -- DTO de tabelas por grupo e chaveamento entre fases

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/competition.rs` -- adicionar `EntrySource` dinâmico, `GroupConstraint` (UF/região) e modos de pareamento intragrupo/cruzado -- expressar Série C, D e regionais
- [ ] `crates/core/src/competitions/groups.rs` -- implementar algoritmo determinístico de distribuição com backtracking/restrição por UF, transição entre fases e zeragem de pontuação -- resolver entradas encadeadas na data certa
- [ ] `crates/pack/src/validate.rs` -- construir grafo dirigido de `CompetitionDef`/`StageDef` e validar DAG e soma exata de vagas -- impedir ciclos ou lacunas antes do jogo iniciar
- [ ] `crates/core/src/competitions/groups.rs` -- criar testes de 96 clubes com `max_per_state: 3`, jogos cruzados e testes negativos no `pack validate` -- cobrir bordas e erros

**Acceptance Criteria:**
- Given `entrants` do tipo `FromOutcome`, `StateQualifiers` ou `CbfRanking` e fases de grupos (incluindo jogos cruzados, conferências e pontuação zerada por fase), when uma fase ou competição depende de outra, then os classificados são inseridos na fase seguinte na data correta e os grupos obedecem restrições do pack (ex.: máximo 3 clubes do mesmo estado por grupo na Série D).
- Given `pack validate` executado sobre um pack, when houver ciclo de dependência ou vaga sem origem, then a validação falha explicitamente indicando a competição e a vaga problemática.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O distribuidor regional ordena clubes por `(regiao, estado, rank_cbf, ClubId)` e usa `SystemTag::Sorteio` com busca determinística restrita por `max_per_state` para garantir preenchimento sem deadlocks em 16×6. O validador executa Kahn/DFS sobre `BTreeMap` para reportar o caminho exato do ciclo.

```rust
pub enum EntrySource {
    Fixed(Vec<u32>),
    FromOutcome { comp_id: String, stage_idx: u8, from_rank: u16, to_rank: u16 },
    StateQualifiers { state: String, slots: u16 },
    CbfRanking { from_rank: u16, count: u16, exclude_comp: Option<String> },
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core competitions::groups` -- expected: testes de grupos regionalizados, cruzamentos e `EntrySource` passam
- `cargo test -p uaifoot-pack validate` -- expected: packs com ciclos ou vagas órfãs falham indicando competição e vaga
