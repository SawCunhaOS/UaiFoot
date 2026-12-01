---
title: "Story 20.1: Competições continentais da Europa e demais confederações"
type: 'feature'
created: '2026-12-01'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-20-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Com ligas europeias e de outros continentes jogáveis na `v1.1.0`, jogar na Europa sem Champions League ou Europa League reduz o objetivo esportivo da temporada.

**Approach:** Estender `continental.rs` para suportar múltiplas confederações declarativas (`Uefa`, `Conmebol`, `Concacaf`, `Afc`, `Caf`) consumindo vagas reais dos países ativos daquela confederação e completando vagas restantes com clubes do pack ou gerados deterministicamente.

## Boundaries & Constraints

**Always:** Declarar formatos, fases, prêmios e datas inteiramente em `CompetitionDef` (`.ron`); usar classificados reais de cada liga ativa da confederação antes de recorrer a clubes de países inativos; zero conflito com jogos domésticos e Data FIFA; determinismo integral via `SeedTree`.

**Never:** Hardcodar regras da Champions ou Europa League em Rust; gerar choque de agenda no calendário europeu (ago–mai).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Ligas europeias ativas (`ING`, `ESP`, `POR`) | `CompetitionDef` da Champions/Europa League no pack | Campeões e G4 reais dessas ligas entram na competição continental; demais vagas vêm de clubes europeus do pack/gerados | N/A |
| Nenhum país europeu ativo | Apenas `BRA` ativo | Champions não sobrecarrega o calendário; apenas continentais relevantes (Conmebol + Mundial) rodam | N/A |

</frozen-after-approval>

## Code Map

- `crates/core/src/competitions/continental.rs` -- resolução de vagas mistas (países ativos + inativos) por confederação
- `crates/data-builder/src/convert.rs` -- geração opcional de `CompetitionDef` continentais quando países daquela confederação estão no pack
- `app/ui/src/screens/competicoes/` -- filtro de confederação e abas continentais

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/competitions/continental.rs` -- generalizar resolução de entradas continentais para qualquer confederação declarada no pack -- reutilizar motor único
- [ ] `crates/core/tests/` -- simular 3 temporadas com `BRA` + `ING` + `ESP` rodando Libertadores + Champions + Mundial sem conflito de datas -- validar integridade multi-confederação

**Acceptance Criteria:**
- Given países europeus ativos e `CompetitionDef` continentais no pack, when a temporada roda, then Champions/Europa League usam os classificados reais das ligas ativas e executam sem conflito de datas.

## Verification

**Commands:**
- `cargo test -p uaifoot-core -- multi_confederation_continental` -- expected: 3 temporadas passam sem conflito e com determinismo
