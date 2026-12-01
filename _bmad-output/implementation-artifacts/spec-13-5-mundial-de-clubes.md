---
title: "Story 13.5: Mundial e Super Mundial de Clubes"
type: 'feature'
created: '2026-12-01'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-13-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Mesmo com Libertadores, Sul-Americana e Recopa no marco `0.5`, o campeão sul-americano não tem o clímax internacional contra campeões de outros continentes (Mundial anual / Super Mundial quadrienal).

**Approach:** Declarar o Mundial de Clubes (anual) e o Super Mundial de Clubes (quadrienal, opcional por `valid_from`/ciclo no pack) como `CompetitionDef` sobre o motor existente, consumindo o campeão da Libertadores (e classificados sul-americanos) contra clubes estrangeiros gerados de Europa, África, Ásia, Concacaf e Oceania sem simular ligas estrangeiras.

## Boundaries & Constraints

**Always:** Definir formato, premiações, sede neutra, fases e entradas inteiramente em `CompetitionDef` (`.ron` do pack); usar `SeedTree` determinístico para gerar/selecionar clubes campeões de outras confederações (`Escudo::Gerado` quando não houver PNG no pack); alocar datas no calendário sem conflito com a reta final do Brasileirão ou Data FIFA; zero floats, zero `HashMap`, zero I/O no core.

**Never:** Simular ligas europeias ou de outras confederações no `0.5` (ligas estrangeiras jogáveis ficam para a `v1.1.0`); causar choque de data com jogos oficiais domésticos.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Campeão da Libertadores se classifica | Término da Libertadores | Entra automaticamente no Mundial de Clubes da temporada seguinte (ou dezembro) conforme `CompetitionDef` | N/A |
| Ano de Super Mundial (a cada 4 anos) | Ano múltiplo do ciclo configurado no pack | Ativa fase de grupos + mata-mata com representantes de todas as confederações | N/A |
| Título do Mundial | Clube vence a final | Registra troféu, premiação no caixa, bônus de reputação/ranking de técnico e evento no feed | N/A |

</frozen-after-approval>

## Code Map

- `crates/core/src/competitions/continental.rs` -- geração/seleção determinística de clubes campeões das demais confederações (`Uefa`, `Caf`, `Afc`, `Concacaf`, `Ofc`)
- `data/sample/competicoes/` -- `mundial-de-clubes.ron` (e opcional `super-mundial.ron`)
- `crates/engine/src/views/competitions.rs` e `app/ui/src/screens/competicoes/` -- aba Mundial de Clubes com chaveamento/grupos e premiação

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/competitions/continental.rs` -- estender geração determinística de clubes estrangeiros para cobrir campeões das demais confederações -- fornecer adversários do Mundial sem simular ligas externas
- [ ] `data/sample/competicoes/` -- modelar `mundial-de-clubes.ron` (e ciclo quadrienal opcional) com entradas `FromOutcome` do campeão da Libertadores -- manter formato 100% declarativo
- [ ] `crates/core/tests/` -- validar 10 temporadas com Libertadores + Sul-Americana + Recopa + Mundial sem conflito de datas e com hash determinístico -- garantir integridade do marco `0.5`

**Acceptance Criteria:**
- Given o campeão da Libertadores definido na temporada, when a janela do Mundial de Clubes chega, then o torneio roda no motor único contra campeões gerados das demais confederações, sem conflito de datas, creditando premiação, troféu e pontos no ranking de técnicos.
- Given um ano de ciclo do Super Mundial configurado no pack, when a temporada é montada, then o formato expandido (grupos + mata-mata) executa integralmente sem erro.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Reutiliza o mesmo mecanismo de `EntrySource::FromOutcome` + sorteio ponderado por confederação já usado pela Libertadores (`Story 13.1`), adicionando apenas pesos de confederações externas no pack.

## Verification

**Commands:**
- `cargo test -p uaifoot-core -- continental` -- expected: Mundial e Super Mundial rodam sem conflito e com determinismo preservado
