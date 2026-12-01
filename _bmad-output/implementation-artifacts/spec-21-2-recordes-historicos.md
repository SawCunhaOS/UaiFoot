---
title: "Story 21.2: Recordes históricos do clube e da liga"
type: 'feature'
created: '2026-12-01'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-21-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Em carreiras de décadas, a compactação anual resume temporadas antigas, mas faltam marcos históricos memoráveis do clube e das ligas (maior goleada, maior artilheiro de todos os tempos, maior sequência invicta, maior venda/compra).

**Approach:** Adicionar `RecordsBook` compacto em `World.recordes`, atualizado incrementalmente em `PostMatch`, `Market` e `Virada` (nunca podado na compactação), e expô-lo na aba **Recordes** nas fichas de clube e de competição.

## Boundaries & Constraints

**Always:** Manter `RecordsBook` com tamanho O(clubes + competições) usando `NameId`/IDs e inteiros (nunca listas infinitas de partidas); preservar todos os recordes sem poda na compactação anual; emitir evento de feed quando um recorde relevante do clube ou da liga for quebrado; zero `HashMap`/floats no core.

**Never:** Inflar o tamanho do save de 30 temporadas acima da meta (`≤ 65 MB` multi-país / `≤ 50 MB` Brasil).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Maior goleada ou sequência invicta quebrada | `PostMatch` supera recorde atual | Atualiza `RecordsBook` com placar/data/adversário e emite evento no feed | N/A |
| Maior venda/compra do clube | Transferência concluída supera valor anterior | Atualiza recorde financeiro do clube com atleta, valor e temporada | N/A |
| Compactação após 30 temporadas | `Virada` compacta temporadas antigas | `World.recordes` permanece íntegro e consultável | N/A |

</frozen-after-approval>

## Code Map

- `crates/core/src/competitions/records.rs` -- `RecordsBook`, `ClubRecords`, `CompetitionRecords` e atualização incremental
- `crates/core/src/world.rs` -- `World.recordes` (vazio na migração `1.0.0 → 1.1.0`)
- `crates/engine/src/views/{clubs.rs, competitions.rs}` e `app/ui/src/screens/{clubes, competicoes}/` -- aba **Recordes**

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/competitions/records.rs` -- implementar `RecordsBook` (maior artilheiro, maior goleada, maior sequência invicta/vitórias, maior compra/venda, mais títulos) atualizado em `PostMatch`/`Market`/`Virada` -- memória O(1) por entidade
- [ ] `crates/engine/src/views/` e `app/ui/src/screens/` -- expor aba **Recordes** nas fichas de clube e competição -- valorizar carreiras de décadas
- [ ] `crates/core/tests/` -- testar quebra de recordes e preservação após 30 temporadas compactadas -- garantir integridade

**Acceptance Criteria:**
- Given partidas, transferências e viradas de temporada, when um recorde de clube ou liga é superado, then `World.recordes` é atualizado deterministicamente, um evento aparece no feed e o registro sobrevive à compactação anual.

## Verification

**Commands:**
- `cargo test -p uaifoot-core -- competitions::records` -- expected: atualização incremental e preservação pós-compactação passam
