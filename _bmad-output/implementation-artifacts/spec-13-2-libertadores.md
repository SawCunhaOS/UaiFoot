---
title: "Story 13.2: Libertadores"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-13-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** A principal competição sul-americana ainda não existe no ciclo da temporada, deixando as vagas continentais da Série A e Copa do Brasil sem disputa real, premiação ou impacto esportivo.

**Approach:** Declarar a Copa Libertadores no pack (`CompetitionDef` com fase prévia, grupos, mata-mata e final), conectar vagas brasileiras e estrangeiros gerados no motor único e expor a aba Libertadores na tela Competições.

## Boundaries & Constraints

**Always:** Rodar todas as fases no motor declarativo (`groups.rs`, `knockout.rs`) com `LawsDef` e `VarConfig`; aplicar vagas da Série A (1º–4º grupos, 5º prévia) e Copa do Brasil (campeão grupos, vice prévia) com repasse no G5 e perda por rebaixamento; manter UI pura via `GameClient` JSON e i18n em `pt-BR`.

**Never:** Codificar regras da Libertadores fora do pack, calcular desempates ou chaves no frontend, usar float ou `HashMap` no core, ou duplicar lógica de grupos e mata-mata existente.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Temporada completa | Clubes BR do G5/CdB e estrangeiros sorteados | Prévia, grupos, mata-mata e final definem campeão e prêmios | N/A |
| Vaga duplicada ou rebaixado | Campeão da CdB também está no G4 ou caiu para Série B | Repasse automático pelo G5 e exclusão do rebaixado | N/A |
| Empate em fase eliminatória | Placar agregado empatado após ida e volta ou final única | Prorrogação/pênaltis conforme `StageDef` e `LawsDef` | N/A |
| Pack com fases inconsistentes | Quantidade de classificados não fecha chave de grupos/oitavas | `pack/validate.rs` bloqueia carregamento antes da simulação | Erro tipado `PackValidationError` |

</frozen-after-approval>

## Code Map

- `data/sample/competicoes/` -- definição RON da Libertadores (`CompetitionDef`, fases, premiações, limite de 8 estrangeiros, VAR)
- `crates/rules/src/competition.rs` -- `EntrySource` para G4, 5º lugar, campeão/vice Copa do Brasil e detentor do título
- `crates/core/src/competitions/{continental.rs, groups.rs, knockout.rs, season_rollover.rs}` -- montagem de chaves, repasse de vagas e progressão entre fases
- `crates/pack/src/validate.rs` -- validação estrutural das fases encadeadas e `EntrySource`
- `crates/engine/src/views/competitions.rs` -- DTO `CompetitionView` expondo grupos, zonas textuais, chave e artilharia
- `app/ui/src/screens/competicoes/` e `app/ui/src/bindings.ts` -- aba Libertadores consumindo `GameClient` sem regras locais

## Tasks & Acceptance

**Execution:**
- [ ] `data/sample/competicoes/` e `crates/pack/src/validate.rs` -- adicionar `CompetitionDef` da Libertadores (prévia, grupos, mata-mata, final) e validar encadeamento -- garantir regulamento 100% declarativo
- [ ] `crates/core/src/competitions/{continental.rs, season_rollover.rs}` -- resolver entradas brasileiras com repasse no G5, perda em rebaixamento e junção com estrangeiros da 13.1 -- conectar vagas domésticas ao torneio
- [ ] `crates/engine/src/views/competitions.rs` e `app/ui/src/screens/competicoes/` -- expor Libertadores nas Views e renderizar aba dedicada com grupos, chaves e artilharia -- disponibilizar consulta ao jogador em ≤ 2 cliques
- [ ] `crates/cli/src/cmd_sim.rs` e `tests/ten_seasons.rs` -- validar execução completa da Libertadores ao longo de múltiplas temporadas -- confirmar ausência de travamentos em transições de fase

**Acceptance Criteria:**
- Given a `CompetitionDef` da Libertadores (fase prévia, grupos, mata-mata e final) e as vagas calculadas no Épico 3, when a temporada roda, then os clubes brasileiros classificados e os estrangeiros gerados disputam todas as fases no motor único de competições.
- Given uma temporada ativa com Libertadores, when o usuário abre a tela Competições, then a aba Libertadores exibe classificação por grupos, chaves eliminatórias, artilharia e seleção da competição sem lógica de regra na UI.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

A Libertadores reutiliza o encadeamento nativo de `StageDef` em `groups.rs` e `knockout.rs`: a prévia alimenta vagas remanescentes da fase de grupos, cujos 1º e 2º colocados seguem para oitavas até a final. O repasse de vagas brasileiras ocorre na `Virada` em ordem determinística sobre `BTreeMap`, evitando duplicidade quando o campeão ou vice da Copa do Brasil coincide com o G5 ou sofre rebaixamento.

```rust
pub enum ContinentalEntryRule {
    LeagueRange { comp: CompetitionId, from: u8, to: u8, exclude_relegated: bool },
    CupFinalist { comp: CompetitionId, winner: bool, fallback_league: CompetitionId },
    DefendingChampion { comp: CompetitionId },
    ForeignDraw { country: NationId, slots: u8 },
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-pack validate` -- expected: `CompetitionDef` da Libertadores valida sem erros
- `cargo test -p uaifoot-core libertadores` -- expected: prévia, grupos, mata-mata, final e repasse de vagas passam
- `pnpm --filter uaifoot-ui test` -- expected: renderização da aba Libertadores passa com `bindings.ts` atualizado
