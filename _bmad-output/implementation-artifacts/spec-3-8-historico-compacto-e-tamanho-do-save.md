---
title: "Story 3.8: Histórico compacto e tamanho do save"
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

**Problem:** Armazenar partidas, eventos minuto a minuto e detalhes completos de todas as temporadas faz o save crescer linearmente por décadas e violar o teto de 50 MB (NFR-4).

**Approach:** Compactar na última etapa da `Virada` as temporadas com mais de 2 anos em resumos estruturados (`SeasonSummary`), preservando detalhes brutos apenas nas 2 últimas temporadas e validando o teto de 50 MB em 30 temporadas no job semanal.

## Boundaries & Constraints

**Always:**
- Executar a compactação estritamente como última etapa da `Virada`, via `Command` ordenado e `apply(&mut World, Command)`.
- Preservar integralmente partidas e eventos das 2 últimas temporadas concluídas além da temporada corrente.
- Manter nos resumos antigos: campeões, tabelas finais, artilheiros e estatísticas agregadas por competição/clube.
- Serializar `SimState` em `postcard = "=1.2.0"` + `lz4_flex = "=0.14.0"` + `blake3`, garantindo save de 30 temporadas ≤ 50 MB sem `HashMap` ou floats.

**Never:**
- Usar `#[serde(tag)]`, `#[serde(untagged)]`, `#[serde(flatten)]` ou `#[serde(skip_serializing_if)]` nos tipos persistidos.
- Descartar títulos, classificações finais, artilharia histórica ou o histórico permanente de premiações (`World.historico_premios` com ano e vencedores da Story 14.3) ao compactar temporadas antigas.
- Alterar a ordem fixa da `Virada` ou executar compactação fora do ciclo determinístico.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Temporada > 2 anos | `Virada` ao fim do ano N (N ≥ 3) | Partidas/eventos de N−2 viram `SeasonSummary` e registros brutos são podados | N/A |
| Primeiras 2 temporadas | Anos 1 e 2 no arquivo histórico | Nenhuma temporada compactada; detalhes completos preservados | N/A |
| Save de 30 temporadas | `data/sample` simulado por 30 anos e salvo | Arquivo `.uaifoot` comprimido ≤ 50 MB com hash determinístico | N/A |
| Regressão de tamanho | Save de 30 temporadas > 50 MB no CI semanal | Job semanal falha explicitamente indicando tamanho medido | `SaveSizeBudgetExceeded` |

</frozen-after-approval>

## Code Map

- `crates/core/src/competitions/history.rs` -- tipos `SeasonArchive`, `SeasonSummary`, `CompetitionSummary` e `plan_compaction`
- `crates/core/src/competitions/season_rollover.rs` -- disparo da compactação como etapa final da `Virada`
- `crates/core/src/command.rs` e `crates/core/src/apply.rs` -- comando de compactação histórica e atualização atômica do `World`
- `crates/save/src/format.rs` -- serialização `postcard` + `lz4_flex`, hash `blake3` e verificação de tamanho
- `crates/engine/src/views/competitions.rs` -- exposição transparente de temporadas completas e resumos antigos
- `tests/twenty_seasons.rs` e `.github/workflows/ci.yml` -- teste e job semanal de 30 temporadas ≤ 50 MB

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/competitions/history.rs` -- modelar `SeasonSummary` (campeões, tabelas finais, artilheiros, agregados) e função pura `plan_compaction(&World, current_year)` -- isolar regra de retenção de 2 temporadas completas
- [ ] `crates/core/src/competitions/season_rollover.rs`, `command.rs`, `apply.rs` -- emitir e aplicar comandos de compactação na última etapa da `Virada` -- respeitar escrita única AD-2 e determinismo AD-3
- [ ] `crates/engine/src/views/competitions.rs` -- unificar leitura de `DetailedSeason` e `SeasonSummary` para DTOs da UI -- evitar quebra ao consultar anos antigos
- [ ] `tests/` e `.github/workflows/ci.yml` -- adicionar verificação de 30 temporadas em `data/sample/` com asserção rígida `<= 50 * 1024 * 1024` bytes no job semanal -- garantir cumprimento contínuo do NFR-4

**Acceptance Criteria:**
- Given a última etapa da `Virada`, when a compactação roda, then partidas e eventos de temporadas com mais de 2 anos viram resumos com campeões, tabelas finais, artilheiros e estatísticas agregadas, mantendo completas apenas as 2 últimas temporadas.
- Given o pack fictício simulado por 30 temporadas, when o job semanal gera e mede o save `.uaifoot`, then o arquivo permanece ≤ 50 MB e o job falha caso ultrapasse 50 MB.

## Implementation Notes

## Spec Change Log

- **2026-12-01 (renegociação aprovada pelo usuário):** Garantida na restrição `Never` a preservação permanente do histórico de premiações por ano (`World.historico_premios`, Story 14.3) durante a compactação de temporadas com mais de 2 anos.

## Review Triage Log

## Design Notes

O arquivo histórico separa `recent_seasons: BTreeMap<i32, FullSeasonHistory>` (máximo 2 temporadas encerradas) de `archived_seasons: BTreeMap<i32, SeasonSummary>`, evitando referências pendentes a `MatchId` podados.

```rust
pub struct SeasonSummary {
    pub year: i32,
    pub competitions: BTreeMap<CompetitionId, CompetitionSummary>,
}

pub fn plan_compaction(history: &HistoryStore, completed_year: i32) -> Vec<Command>;
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core history` -- expected: retenção de 2 temporadas completas e geração de resumos válidas
- `cargo run -p uaifoot-cli -- sim --pack data/sample --seasons 30 --save-out /tmp/save30.uaifoot` -- expected: exit code 0 e tamanho do arquivo ≤ 50 MB
