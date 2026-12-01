---
title: "Story 14.4: Histórico de carreira por décadas"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-14-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Carreiras longas acumulam dados brutos de jogos e temporadas, inflando o tamanho do arquivo de save e dificultando a visualização de décadas de títulos, passagens por clubes e seleções, ranking e recordes (FR-34, UX-DR49).

**Approach:** Consolidar na `Virada` as temporadas além das 2 mais recentes em resumos compactados no `SimState`, preservando títulos, clubes, trocas de seleção, dupla função, aproveitamento, nota média, ranking e recordes dentro do limite de 50 MB em 30 temporadas.

## Boundaries & Constraints

**Always:** Manter exatamente as 2 últimas temporadas completas e compactar as anteriores na última etapa da `Virada`; suportar `postcard = "=1.2.0"` + `lz4_flex = "=0.14.0"` sem `tag`/`untagged`/`flatten`/`skip_serializing_if` (`#[serde(skip)]` apenas em índices); atualizar `format_version`, `tests/golden_save.rs` e `crates/save/src/migration.rs`; usar inteiros sem float para aproveitamento e nota média; garantir save de 30 temporadas `<= 50 MB`, dia cheio `<= 100 ms` e temporada `<= 30 s` no desktop.

**Never:** Descartar títulos, histórico permanente de premiações (`World.historico_premios` com ano, prêmio e vencedor), passagens por clubes/seleções (incluindo dupla função e trocas), histórico de ranking ou recordes durante a compactação; quebrar compatibilidade determinística `1×N` threads ou Linux/Windows/WASM.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Compactação na `Virada` | Save entra na 3ª temporada completa | Temporada mais antiga vira `SeasonCareerSummary`; 2 recentes seguem completas; `World.historico_premios` permanece intacto | N/A |
| Dupla função e seleções | Técnico dirige clube e seleção e troca de seleção na carreira | Histórico lista cada passagem separada com período, jogos, aproveitamento e nota média | N/A |
| Consulta por décadas | Usuário abre aba Histórico na tela Carreira | Exibe décadas, títulos, histórico de premiações por ano e por entidade (técnico, clube, país, jogador), ranking ao longo do tempo e recordes via `DataTable.tsx` | N/A |
| Carreira de 30 temporadas | Simulação CLI de 30 temporadas salva em `.uaifoot` | Arquivo final `<= 50 MB`, determinístico bit a bit entre execuções | N/A |
| Save versão anterior | Carregamento de `.uaifoot` pré-migração | `crates/save/src/migration.rs` converte com fallback seguro | `SaveError::UnsupportedVersion` |

</frozen-after-approval>

## Code Map

- `crates/core/src/world.rs` -- ajusta `SimState` com histórico compactado por temporada e série temporal de ranking
- `crates/core/src/career/progression.rs` -- agrega passagens em clubes/seleções, dupla função, aproveitamento, nota média e recordes
- `crates/core/src/competitions/history.rs` -- garante compactação coordenada das temporadas antigas mantendo 2 completas
- `crates/core/src/competitions/season_rollover.rs` -- aciona compactação ao final da `Virada`
- `crates/save/src/{format.rs, migration.rs}` -- incrementa `format_version` e migra saves anteriores
- `tests/golden_save.rs` -- regenera e valida save dourado pós-mudança de `SimState`
- `crates/engine/src/views/career.rs` -- projeta visão por décadas, ranking e recordes para `app/ui/src/screens/carreira/`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/career/progression.rs` -- implementar `CareerDecadeHistory`, registro de clubes/seleções/dupla função e recordes -- manter compactação inteira
- [ ] `crates/core/src/competitions/season_rollover.rs` -- executar compactação na etapa final da `Virada` preservando 2 temporadas -- limitar crescimento do `SimState`
- [ ] `crates/save/src/{format.rs, migration.rs}` -- atualizar `format_version`, migração e `tests/golden_save.rs` -- garantir leitura segura em `postcard`
- [ ] `crates/engine/src/views/career.rs` -- expor histórico consolidado por décadas e atualizar `bindings.ts` -- suportar tabela virtualizada
- [ ] `app/ui/src/screens/carreira/` -- renderizar histórico por décadas, ranking, trocas de seleção e recordes -- usar `DataTable.tsx` e `PillTabs.tsx` sem scroll horizontal
- [ ] `crates/cli/src/cmd_sim.rs` e `tests/` -- simular 30 temporadas validando tamanho `<= 50 MB`, tempo e determinismo -- verificar meta de lançamento `1.0.0`

**Acceptance Criteria:**
- Given resumos compactados no `SimState` além das 2 temporadas completas, when o usuário abre o histórico na Carreira, then visualiza títulos, clubes e seleções (inclusive trocas de seleção e dupla função), aproveitamento, nota média, evolução no ranking e recordes.
- Given uma simulação contínua de 30 temporadas salva em `.uaifoot`, when o arquivo é gravado e recarregado, then seu tamanho é `<= 50 MB` e a simulação permanece determinística bit a bit.

## Implementation Notes

## Spec Change Log

- **2026-12-01 (renegociação aprovada pelo usuário):** Explicitada a preservação integral de `World.historico_premios` (com ano, prêmio e vencedor) durante a compactação de temporadas > 2 anos e sua exposição na consulta histórica por décadas (por ano e por entidade).

## Review Triage Log

## Design Notes

Cada passagem por clube ou seleção gera um `CareerStint` com `EntityRef` (`ClubId` ou `NationId`), datas de início/fim, partidas, vitórias/empates/derrotas, nota média inteira em décimos e títulos, permitindo dupla função simultânea sem sobrescrever vínculos. Na `Virada`, apenas registros detalhados com mais de 2 temporadas são reduzidos a `SeasonCareerSummary`.

```rust
pub struct CareerStint {
    pub role: StintEmployer, // Club(ClubId) | Nation(NationId)
    pub from: Date, pub to: Option<Date>,
    pub matches: u16, pub wins: u16, pub draws: u16,
    pub avg_rating_tenths: u8,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-save -- golden_save` -- expected: serialização `postcard` + `lz4_flex` e migração passam sem regressão
- `cargo run -p uaifoot-cli -- sim --seasons 30 --seed 1 --out save30.uaifoot` -- expected: arquivo `<= 50 MB` gerado dentro dos alvos de tempo
- `cargo test --test determinism` -- expected: hashes `blake3` idênticos em `1×N` threads
