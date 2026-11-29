---
title: "Story 3.1: Liga em pontos corridos com desempates do pack"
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

**Problem:** O simulador precisa de um motor de pontos corridos inteiramente dirigido por dados para rodar ligas como Série A, Série B e fases estaduais sem regras fixas em Rust. Sem desempates configuráveis, zonas textuais e artilharia integrada, tabelas divergem dos regulamentos anuais do pack.

**Approach:** Definir `CompetitionDef` e `StageDef::League` em `crates/rules/src/competition.rs` e implementar o motor puro em `crates/core/src/competitions/league.rs`, gerando fixtures em ordem determinística e emitindo `Command` para `apply`, além de expor tabela e artilharia em `crates/engine/src/views/competitions.rs`.

## Boundaries & Constraints

**Always:** Manter determinismo absoluto sem floats (`float_arithmetic`/`float_cmp = deny`), `HashMap` ou I/O no core; ordenar emissões por `(etapa, tipo, id_entidade, SystemTag, idx_emissão_local)`; usar `SeedTree::stream(..., SystemTag::Sorteio, ...)` no desempate por sorteio; gerar `Fixture` e `MatchId` (`TmpRef`) juntos em `(competição, fase, chave)`.

**Never:** Codificar regras nominais de Série A/B/estaduais em Rust; usar `unwrap`/`expect`/`panic`; reler arquivos do pack durante a temporada; alterar dados fora de `apply(&mut World, Command)`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Liga turno e returno | `CompetitionDef` com `StageDef::League`, `Fixed(20)` e `Tiebreaker` | Gera 38 rodadas, soma 3/1/0 por jogo, aplica desempates e zonas | N/A |
| Empate total até sorteio | Dois clubes empatados em pontos, vitórias, saldo, gols, confronto e cartões | Resolve por `SeedTree` determinístico idêntico em 1×N threads e plataformas | N/A |
| Lista de `Tiebreaker` inválida ou vazia | `CompetitionDef` sem critérios ou com `Fixed` ímpar sem folga prevista | Recusa na validação/carregamento antes de mutar o `World` | `PackError::InvalidCompetition` / `competitions.invalid_def` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/competition.rs` -- tipos `CompetitionDef`, `StageDef`, `EntrySource::Fixed`, `Tiebreaker`, `ZoneDef`, `PrizeRule`
- `crates/core/src/competitions/league.rs` -- geração de tabela Bergen, cálculo de classificação 3/1/0, desempates e artilharia por competição
- `crates/core/src/competitions/mod.rs` -- registro de sistemas da etapa `MatchDay`/`PostMatch` emitindo `Command`
- `crates/core/src/world.rs` -- armazenamento das `CompetitionDef` vigentes (`valid_from`/`valid_until`), classificações e artilharia
- `crates/engine/src/views/competitions.rs` -- DTOs de tabela com `ZoneDef` (rótulo textual) e artilharia da competição

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/competition.rs` -- modelar `CompetitionDef`, `StageDef::League`, `Tiebreaker` e `ZoneDef` em `serde` -- viabilizar ligas declarativas no pack
- [ ] `crates/core/src/competitions/league.rs` -- implementar pareamento determinístico, pontuação 3/1/0, cadeia de desempates e artilharia por competição -- atender FR-9 e AD-7
- [ ] `crates/engine/src/views/competitions.rs` -- mapear posições, zonas textuais e goleadores para DTOs da View -- expor tabela e artilharia sem lógica na UI
- [ ] `crates/core/src/competitions/league.rs` -- adicionar testes unitários e `proptest` de invariantes de tabela (soma de pontos, vitórias, saldo e determinismo de sorteio) -- validar matriz I/O e zero pânico

**Acceptance Criteria:**
- Given uma `CompetitionDef` com `StageDef::League` (turno único ou turno e returno), `EntrySource::Fixed`, `Tiebreaker` ordenados, `ZoneDef` e `valid_from`/`valid_until`, when a temporada começa, then `Fixture` e `MatchId` nascem juntos em `(competição, fase, chave)` com cada rodada alocada numa única data.
- Given rodadas finalizadas, when a classificação é apurada, then a tabela soma 3/1/0 (validado via `proptest`), aplica desempates na ordem do pack (vitórias, saldo, gols pró, confronto direto, menos vermelhos, menos amarelos, sorteio determinístico) e expõe zonas com rótulo textual e artilharia por competição na View.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O algoritmo de turno e returno usa rotação fixa sobre `BTreeMap` ordenado de `ClubId` antes do sorteio de mandos via `SeedTree`. O confronto direto considera apenas os jogos entre o subgrupo empatado, recorrendo ao restante da lista até o sorteio determinístico.

```rust
pub enum Tiebreaker {
    Points, Wins, GoalDiff, GoalsFor, HeadToHead, FewestRedCards, FewestYellowCards, DrawLot,
}
pub struct ZoneDef { pub from_pos: u16, pub to_pos: u16, pub label: String, pub kind: ZoneKind }
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core competitions::league` -- expected: todos os testes unitários e `proptest` de pontos corridos passam sem falhas
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero avisos ou violações de lints de determinismo
