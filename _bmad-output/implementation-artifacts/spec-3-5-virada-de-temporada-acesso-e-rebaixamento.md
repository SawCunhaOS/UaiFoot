---
title: "Story 3.5: Virada de temporada, acesso e rebaixamento"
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

**Problem:** Depois de 3.1–3.4 o motor joga uma temporada inteira, mas não há passagem para o ano seguinte: acessos, rebaixamentos, vagas continentais, Supercopa e mudanças de formato (Série C 24 → 28, Copa do Brasil 126 → 128) exigiriam intervenção manual.

**Approach:** Criar a etapa `Virada` em `season_rollover.rs` como sequência fixa de sub-etapas nomeadas; implementar agora acesso/rebaixamento, vagas Conmebol com repasse, Supercopa Rei e seleção da `CompetitionDef` válida para o novo ano, deixando as demais sub-etapas como slots vazios que 3.6, 3.8, 4.6 e 10.2 preenchem sem reordenar.

## Boundaries & Constraints

**Always:** Ordem fixa `AcessoRebaixamento → RankingCbf → RelatoriosMetas → AposentadoriaRegens → NovasCompetitionDef → CompactacaoHistorico`, codificada em um único `const` ordenado; cada sub-etapa lê `&World` e emite `Vec<Command>` aplicados por `apply`, com `OrderKey` determinístico; seleção de formato por `valid_from`/`valid_until` sobre `CompetitionDef` já embutidas no `World` (sem reler o pack); após o último formato conhecido repete-se o último válido; zero float, `HashMap`, `unwrap`/`panic` no core; desempates de repasse usam a classificação final de 3.1; hash idêntico em 1×N threads.

**Never:** Simular Libertadores, Sul-Americana ou Recopa (0.5); mover elencos, contratos ou orçamentos (estáticos no 0.1); implementar Ranking CBF, compactação, avaliação ou regens nesta story; regras por torneio em Rust (tudo vem de `EntrySource`/`ZoneDef` do pack); placeholders pendentes nos slots vazios além de sub-etapa no-op documentada.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Virada nominal 2027 → 2028 | Data de virada do pack atingida, todas as competições encerradas | Sub-etapas executadas na ordem; 4 sobem/4 caem A↔B; Série C 2028 com 28 clubes e 6 rebaixados | N/A |
| Copa do Brasil 2028 | `CompetitionDef` 2028 com 128 vagas e campeão da Sul-Sudeste | Entradas resolvidas para 128 clubes | N/A |
| Ano além do último formato | Virada para 2035 sem def com `valid_from` ≥ 2029 | Reutiliza a última `CompetitionDef` válida | N/A |
| Finalistas da Copa no G5 | Campeão e vice da Copa em 2º e 5º da Série A | Vagas Libertadores repassadas ao 6º e 7º; Sul-Americana desloca igualmente | N/A |
| Classificado rebaixado | Campeão da Copa termina em 18º | Perde a vaga, repassada pela tabela | N/A |
| Dobradinha | Mesmo clube campeão da Série A e da Copa | Supercopa Rei: campeão × vice da Série A | N/A |
| Competição não encerrada | Virada disparada com fixture pendente | Virada recusada, `World` intacto | `RolloverError::CompetitionNotFinished` |
| Vaga sem origem resolvível | Entrada aponta para fase inexistente | Virada recusada sem pânico | `RolloverError::UnresolvedEntry` |

</frozen-after-approval>

## Code Map

- `crates/core/src/competitions/season_rollover.rs` -- novo: `RolloverStep`, `ROLLOVER_ORDER`, `run_virada`, acesso/rebaixamento, vagas Conmebol, Supercopa, seleção de formato
- `crates/core/src/competitions/groups.rs` -- reutilizar resolução de `EntrySource` (`FromOutcome`, `Fixed`) de 3.3 para montar participantes do ano seguinte
- `crates/core/src/competitions/league.rs` -- reutilizar classificação final e `ZoneDef` de 3.1 para zonas de acesso/queda e repasse
- `crates/core/src/competitions/calendar.rs` -- reutilizar alocação de 3.4 para gerar fixtures da nova temporada e esvaziar datas continentais
- `crates/core/src/cycle.rs` -- disparar `Virada` na data de virada do pack
- `crates/core/src/command.rs`, `crates/core/src/apply.rs` -- comandos `SetSeasonParticipants`, `SetContinentalSlots`, `ActivateCompetitionDef`, `AdvanceSeason`
- `crates/core/src/world.rs` -- `season: u16`, vagas continentais e reputação afetada
- `crates/rules/src/competition.rs` -- `ContinentalSlotRule` e `valid_from`/`valid_until` em `CompetitionDef`
- `crates/core/src/error.rs` -- `RolloverError` (`thiserror`)

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/competition.rs` -- adicionar `ContinentalSlotRule` (faixas Libertadores grupos/prévia, Sul-Americana, repasse) e garantir `valid_from`/`valid_until` -- dados antes da lógica
- [ ] `crates/core/src/error.rs` -- criar `RolloverError` com variantes da matriz -- erros tipados sem pânico
- [ ] `crates/core/src/command.rs` -- criar comandos da virada e `Stage::Virada` com sub-ordem por `RolloverStep` -- escrita única
- [ ] `crates/core/src/apply.rs` -- aplicar os novos comandos sobre `World` -- único ponto de mutação
- [ ] `crates/core/src/competitions/season_rollover.rs` -- implementar `ROLLOVER_ORDER`, `run_virada`, acesso/rebaixamento por zonas, repasse de vagas, Supercopa e `select_def(year)` com repetição do último formato -- núcleo da story
- [ ] `crates/core/src/cycle.rs` -- acionar `Virada` na data configurada e recusar com competição pendente -- integração no ciclo
- [ ] `crates/core/src/competitions/calendar.rs` -- gerar calendário do novo ano e esvaziar datas regionais de clubes com vaga Conmebol -- efeito até o 0.5
- [ ] `crates/core/src/competitions/season_rollover.rs` (módulo `tests`) e `tests/determinism.rs` -- testes de ordem, transições 2027→2028→2029, repasse, dobradinha, erros e hash 1×N -- regressão zero

**Acceptance Criteria:**
- Given a data de virada do pack, when `Virada` roda, then as sub-etapas executam na ordem acesso/rebaixamento → Ranking CBF → relatórios e metas → aposentadoria/regens → novas `CompetitionDef` → compactação do histórico, como etapas nomeadas, e só acesso/rebaixamento e novas `CompetitionDef` produzem comandos.
- Given os slots vazios, when 3.6, 3.8, 4.6 e 10.2 os preencherem, then a ordem de `ROLLOVER_ORDER` não muda e um teste trava essa sequência.
- Given a temporada 2027 encerrada, when a virada para 2028 roda, then a Série C passa de 24 para 28 clubes com 6 rebaixados e a Copa do Brasil de 126 para 128 com o campeão da Sul-Sudeste, vindos da `CompetitionDef` válida para o ano.
- Given um ano posterior ao último formato conhecido, when a virada roda, then o último formato válido se repete.
- Given a Série A e a Copa do Brasil encerradas, when as vagas de Libertadores e Sul-Americana são calculadas, then finalistas já no G5 e classificados rebaixados liberam vagas repassadas pela tabela, e as vagas afetam só calendário (datas regionais vazias) e reputação.
- Given campeões distintos da Série A e da Copa, when a Supercopa Rei é montada, then confronta os dois; given o mesmo campeão, then o adversário é o vice do Brasileirão.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Sub-etapas vazias são funções no-op que retornam `Vec::new()`, preservando o slot e o `OrderKey`. O repasse percorre a classificação final em ordem, pulando clubes já qualificados ou rebaixados, sem alocação dinâmica além de `Vec`.

```rust
pub enum RolloverStep { AcessoRebaixamento, RankingCbf, RelatoriosMetas,
    AposentadoriaRegens, NovasCompetitionDef, CompactacaoHistorico }
pub const ROLLOVER_ORDER: [RolloverStep; 6] = [/* ordem acima */];
pub fn run_virada(world: &World) -> Result<Vec<Command>, RolloverError>;
pub fn select_def<'a>(defs: &'a [CompetitionDef], year: u16) -> Option<&'a CompetitionDef>;
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core season_rollover` -- expected: testes de ordem, transição de formatos, repasse e Supercopa passam
- `cargo test --test determinism` -- expected: hash idêntico com virada em 1 e N threads
- `cargo clippy --workspace -- -D warnings` -- expected: zero avisos (sem float/HashMap/unwrap no core)
