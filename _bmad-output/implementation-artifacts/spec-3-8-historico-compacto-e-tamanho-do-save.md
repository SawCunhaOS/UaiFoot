---
title: "Story 3.8: Histórico compacto e tamanho do save"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
deferred:
  - summary: >-
      O campeão é uma heurística e pode errar em fases decisivas atípicas.
    evidence: |-
      É o vencedor da última fase com um único vencedor; um mata-mata de confronto único que não decide o título (descenso) ou grupos na última fase dariam o campeão errado. O pack não marca a fase decisiva.
    location: >-
      crates/core/src/competitions/history.rs
    severity: medium
  - summary: >-
      Artilheiros do mata-mata dependem do elenco atual e das notas.
    evidence: |-
      Os gols saem dos itens de nota e o clube vem do elenco corrente; correto só com elencos estáticos (0.1). Com transferências, gravar o clube na nota; jogadores fora de todo elenco são descartados.
    location: >-
      crates/core/src/competitions/history.rs
    severity: medium
  - summary: >-
      A preservação do histórico de premiações ainda não tem guarda.
    evidence: |-
      World.historico_premios (Story 14.3) não existe; a cláusula só vale quando o campo existir e a compactação deverá ignorá-lo, com teste.
    location: >-
      crates/core/src/apply.rs
    severity: medium
baseline_revision: '9d63339a5a29351e88c95d6faa55724a6f8ad42d'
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
- [x] `crates/core/src/competitions/history.rs` -- modelar `SeasonSummary` (campeões, tabelas finais, artilheiros, agregados) e função pura `plan_compaction(&World, current_year)` -- isolar regra de retenção de 2 temporadas completas
- [x] `crates/core/src/competitions/season_rollover.rs`, `command.rs`, `apply.rs` -- emitir e aplicar comandos de compactação na última etapa da `Virada` -- respeitar escrita única AD-2 e determinismo AD-3
- [x] `crates/engine/src/views/competitions.rs` -- unificar leitura de `DetailedSeason` e `SeasonSummary` para DTOs da UI -- evitar quebra ao consultar anos antigos
- [x] `tests/` e `.github/workflows/ci.yml` -- adicionar verificação de 30 temporadas em `data/sample/` com asserção rígida `<= 50 * 1024 * 1024` bytes no job semanal -- garantir cumprimento contínuo do NFR-4

**Acceptance Criteria:**
- Given a última etapa da `Virada`, when a compactação roda, then partidas e eventos de temporadas com mais de 2 anos viram resumos com campeões, tabelas finais, artilheiros e estatísticas agregadas, mantendo completas apenas as 2 últimas temporadas.
- Given o pack fictício simulado por 30 temporadas, when o job semanal gera e mede o save `.uaifoot`, then o arquivo permanece ≤ 50 MB e o job falha caso ultrapasse 50 MB.

## Implementation Notes

- `World.historico: SeasonArchive` com `recent_seasons` (`FullSeasonHistory`: resumo, ligas e chaves do ano) e `archived_seasons` (`SeasonSummary`); anos em `u16`, como `World.season`. `FORMAT_VERSION` 21.
- O resumo é apurado no encerramento (a única hora em que as tabelas do ano estão no mundo); a compactação só o move e poda partidas, ligas e chaves até o ano. `plan_compaction(&SeasonArchive, completed_year)`.
- Artilharia de mata-mata vem do extrato das notas (não há outro registro de gols), com o clube do elenco atual.
- `World.historico_premios` (Story 14.3) ainda não existe; a compactação não toca em nada além de partidas, ligas e chaves.
- Medido em `data/sample`, seed 42, 30 temporadas: 3.285.542 bytes, cerca de 2 min em release.

## Spec Change Log

- **2026-12-01 (renegociação aprovada pelo usuário):** Garantida na restrição `Never` a preservação permanente do histórico de premiações por ano (`World.historico_premios`, Story 14.3) durante a compactação de temporadas com mais de 2 anos.

## Review Triage Log

### 2026-12-01 — Review pass
- verdicts: 35 findings — high 0, medium 18, low 14, false 3, maybe-false 0
- findings:
  - `[low]` `[patch]` Blind: ligas e chaves recentes sem leitura pelo engine — doc de completa corrigida.
  - `[medium]` `[patch]` Blind: artilheiros do mata-mata somem com gol=0 — notas.gol=0 recusado no pack.
  - `[low]` `[reject]` Blind: compactar aceita temporada não mais antiga — o único emissor ordena a compactação.
  - `[low]` `[reject]` Blind: arquivar não impõe invariantes do arquivo — emissor único e interno.
  - `[medium]` `[patch]` Blind: campeão contradiz a classificação — campeão em primeiro lugar.
  - `[low]` `[patch]` Blind: gatilho semanal rodava os outros jobs — save-size em workflow próprio.
  - `[medium]` `[patch]` Blind: sim --seasons sem teste em PR — casos adicionados.
  - `[medium]` `[patch]` Blind: hash determinístico não verificado — comparação 1×8 threads.
  - `[medium]` `[patch]` Blind: medição sem autosave — autosave no sim; save de 30 temporadas em 6,5 MB.
  - `[low]` `[reject]` Blind: nome twenty_seasons — o spec nomeia o arquivo.
  - `[low]` `[reject]` Blind: ajuda do --seasons — cosmético.
  - `[low]` `[reject]` Blind: spec e código divergem em nomes — correção seria editar o spec.
  - `[medium]` `[patch]` Edge: gol=0 perde artilheiros — corrigido.
  - `[medium]` `[defer]` Edge: artilheiro fora de elenco descartado.
  - `[medium]` `[patch]` Edge: classificação contradiz campeão — corrigido.
  - `[medium]` `[patch]` Edge: sem autosave a medição subestima — corrigido.
  - `[low]` `[patch]` Edge: saída dentro do pack sobrescreve arquivo — recusada.
  - `[low]` `[reject]` Edge: assinatura de plan_compaction difere do spec — registrada nas Implementation Notes.
  - `[medium]` `[patch]` Gap: artilharia de liga sem teste de valor — coberto.
  - `[medium]` `[patch]` Gap: estatísticas de clube sem teste de visitante e empate — coberto.
  - `[medium]` `[patch]` Gap: tabelas da View sem asserção — coberto.
  - `[medium]` `[patch]` Gap: poda de liga extinta sem teste — coberto.
  - `[medium]` `[patch]` Gap: sim --seasons sem teste — coberto.
  - `[medium]` `[patch]` Gap: gol=0 recusado só no pack — coberto.
  - `[low]` `[patch]` Gap: gatilho semanal em todos os jobs — separado.
  - `[false]` `[reject]` Intent: arquivamento do ano corrente — consistente com a matriz.
  - `[low]` `[reject]` Intent: retenção por ano civil — temporada igual ao ano.
  - `[false]` `[reject]` Intent: escopo da poda — partidas, ligas e chaves são o que cresce.
  - `[medium]` `[defer]` Intent: campeão heurístico e agregados limitados.
  - `[low]` `[reject]` Intent: premiações atendidas só de forma vazia — a Story 14.3 adicionará o campo; registrada como adiada.
  - `[medium]` `[patch]` Intent: tamanho medido sem replay realista — autosave incluído.
  - `[low]` `[reject]` Intent: falha de orçamento só testada na fronteira — o CLI usa a mesma função.
  - `[medium]` `[patch]` Intent: hash determinístico — coberto.
  - `[false]` `[reject]` Intent: superfícies além do intent — vêm do comando de verificação do spec.
  - `[low]` `[patch]` Intent: gatilho do workflow — separado.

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

## Auto Run Result

Status: done

**Resumo:** a última etapa da `Virada` arquiva a temporada que termina e compacta as com mais de 2 anos em `SeasonSummary` (campeão, classificação, tabelas, artilharia e estatísticas por clube), podando partidas, ligas e chaves; `uaifoot sim --seasons` mede o save e o job semanal confere o teto de 50 MB.

**Arquivos principais:**
- `crates/core/src/competitions/history.rs` (+ testes) — tipos, resumo e `plan_compaction`.
- `crates/core/src/{apply,command,world,arena}.rs`, `competitions/season_rollover.rs` — comandos e etapa final.
- `crates/save/src/{format,error}.rs` — `check_size_budget` e `SaveSizeBudgetExceeded`.
- `crates/engine/src/views/competitions.rs` — `season_history_view`.
- `crates/cli/src/cmd_sim.rs`, `tests/twenty_seasons.rs`, `.github/workflows/save-size.yml` — medição de 30 temporadas.
- `FORMAT_VERSION` 21 e `tests/golden/save-v21.*`.

**Revisão:** patches medium (autosave na medição, hash em 1 e 8 threads, `gol=0`, campeão na frente, testes) e low (workflow separado, saída dentro do pack). Adiados: 3 itens (ver `deferred`). Rejeitados: ver Review Triage Log.

**Revisão de acompanhamento recomendada:** sim. Risco não verificado: o autosave no `sim` e a reordenação da classificação entraram como patch.

**Verificação:** `cargo fmt --check` ok; clippy `-D warnings` sem avisos; `cargo test --workspace` 390 passaram (1 ignorado, o de 30 temporadas); `history` 5 passaram; `sim --seasons 30` gerou 6.511.760 bytes (cerca de 6,2 MiB, limite 50 MB) com hash idêntico em 1 e 8 threads; `cargo deny check` ok.

**Riscos residuais:** Windows e WASM não executados localmente; o job semanal ainda não rodou no CI; a medição cobre uma carreira sem comandos do usuário.
