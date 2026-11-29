---
title: "Story 13.3: Sul-Americana e Recopa"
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

**Problem:** Sem a Copa Sul-Americana e a Recopa Sul-Americana, clubes da metade intermediária da Série A ficam sem calendário internacional e os campeões continentais não disputam a supercopa do ano seguinte.

**Approach:** Declarar ambas as competições no pack sobre o motor único, ligar os 8 clubes seguintes da Série A e transferências de terceiros da Libertadores à Sul-Americana, usar os campeões anteriores na Recopa e expor suas abas em Competições.

## Boundaries & Constraints

**Always:** Usar detentores iniciais do pack no ano 1 para a Recopa e campeões reais registrados em `history.rs` nos anos seguintes; repetir o último formato vigente após o último ano datado; respeitar `LawsDef`, premiações `Money(i64)` e `GameClient` JSON.

**Never:** Inventar participantes fora das regras do pack, simular disputas em UI, usar `unwrap`/`panic` quando um campeão acumula os dois títulos, ou quebrar compatibilidade sem incrementar `format_version`/`schema_version`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Sul-Americana completa | 8 brasileiros após vaga Libertadores + estrangeiros + repescados | Grupos, playoff, mata-mata e final executados no motor único | N/A |
| Recopa ano 1 e seguintes | Ano 1 lê pack; anos 2+ leem campeões de Libertadores e Sul-Americana | Confronto ida/volta ou sede conforme `CompetitionDef` | N/A |
| Campeão duplo continental | Mesmo clube vence Libertadores e Sul-Americana no ano anterior | Regra de fallback do pack seleciona vice da Libertadores | N/A |
| Detentor inicial ausente no pack | Pack omite campeão inicial da Recopa | Validação recusa pack antes da inicialização | Erro tipado em `pack/validate.rs` |

</frozen-after-approval>

## Code Map

- `data/sample/competicoes/` -- definições RON da Copa Sul-Americana e Recopa Sul-Americana com detentores iniciais
- `crates/rules/src/competition.rs` -- `EntrySource` para 8 vagas da Série A pós-Libertadores, 3ºs de grupo e campeões anteriores
- `crates/core/src/competitions/{continental.rs, groups.rs, knockout.rs, history.rs}` -- transferência da Libertadores e seleção dos campeões da Recopa
- `crates/engine/src/views/competitions.rs` -- inclusão de Sul-Americana e Recopa no catálogo de `CompetitionView`
- `app/ui/src/screens/competicoes/` -- abas Sul-Americana e Recopa com grupos, chaves, artilharia e premiação
- `crates/save/src/format.rs` -- incremento de `format_version` e atualização de save dourado se `SimState` mudar

## Tasks & Acceptance

**Execution:**
- [ ] `data/sample/competicoes/` e `crates/pack/src/validate.rs` -- declarar `CompetitionDef` de Sul-Americana e Recopa (com detentores do ano 1) e validar entradas -- completar o pacote continental declarativo
- [ ] `crates/core/src/competitions/{continental.rs, history.rs, season_rollover.rs}` -- preencher vagas da Sul-Americana (8 clubes da Série A, estrangeiros, transferidos) e montar Recopa pelos campeões anteriores -- fechar cadeia competitiva entre anos
- [ ] `crates/engine/src/views/competitions.rs` e `app/ui/src/screens/competicoes/` -- expor Sul-Americana e Recopa nas abas de Competições e no Feed -- permitir acompanhamento completo pela UI
- [ ] `tests/golden_save.rs` e `tests/ten_seasons.rs` -- testar transições anuais da Recopa e fallback em campeão duplo -- garantir estabilidade sem erros em 10 temporadas

**Acceptance Criteria:**
- Given as `CompetitionDef` da Sul-Americana e da Recopa no pack, when a temporada roda, then ambas executam com entradas brasileiras e estrangeiras no motor único, e a Recopa usa os campeões do ano anterior (ou detentores do pack no ano 1).
- Given as competições ativas na temporada, when o usuário acessa Competições, then as abas Sul-Americana e Recopa aparecem com tabelas, chaves, artilharia e premiações corretas.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

A Sul-Americana recebe na `Virada` os 8 clubes brasileiros imediatamente abaixo da zona de Libertadores, evitando sobreposição e respeitando o filtro de rebaixamento, além dos terceiros colocados dos grupos da Libertadores via transferência entre fases (`EntrySource::StageRank`). A Recopa consulta `History` ao final do ano para parear os campeões anteriores (ou usa o detentor inicial do pack no ano 1).

```rust
pub struct RecopaSeed {
    pub libertadores_holder: ClubId,
    pub sudamericana_holder: ClubId,
}

pub fn resolve_recopa_pair(world: &World, season: u32) -> (ClubId, ClubId);
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core sudamericana recopa` -- expected: fases da Sul-Americana e Recopa com campeões anteriores passam
- `cargo test --test golden_save` -- expected: serialização e leitura do save seguem íntegras
- `pnpm --filter uaifoot-ui test` -- expected: abas Sul-Americana e Recopa renderizam sem erros
