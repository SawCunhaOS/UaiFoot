---
title: "Story 3.7: Pack fictício com o calendário nacional"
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

**Problem:** Testes automatizados e CI precisam exercitar todo o calendário brasileiro sem depender de dados reais protegidos fora do Git.

**Approach:** Implementar o subcomando determinístico `data-builder sample` com seed fixa para gerar `data/sample/` contendo clubes fictícios, elencos completos e todas as `CompetitionDef` nacionais de 2027+ aprovadas pelo `pack validate`.

## Boundaries & Constraints

**Always:**
- Gerar nomes, atletas, clubes, estádios, árbitros e patrocinadores via `SeedTree`/`ChaCha8` (`SystemTag::GeracaoInicial`) em `BTreeMap`.
- Garantir elenco mínimo por clube de 23 profissionais (3 GOL, 8 DEF, 7 MEI, 5 ATA) e 7 juniores, distribuídos em todas as UFs.
- Modelar todas as competições 2027+ declarativamente em `CompetitionDef`, usando formato genérico consistente nos 27 estaduais até o levantamento real.
- Aprovar `data/sample/` integralmente em `uaifoot pack validate`.

**Never:**
- Versionar nomes, escudos ou dados reais de clubes/atletas no repositório Git.
- Codificar regras de torneio em Rust fora do pack ou usar `HashMap`/floats no gerador determinístico.
- Deixar vagas sem origem, ciclos no grafo de fases ou datas conflitantes no calendário gerado.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Geração padrão | `data-builder sample` com seed fixa | Cria `data/sample/` completo com Séries A/B/C/D, Copa do Brasil, regionais, Supercopa e 27 estaduais | N/A |
| Transição 2027→2028+ | Série C (24→28) e Copa do Brasil (126→128) | Emite `CompetitionDef` distintas com `valid_from`/`valid_until` contínuos | N/A |
| Reprodutibilidade | Duas execuções com mesma seed em Linux/Windows | Arquivos e `blake3` resultantes idênticos byte a byte | N/A |
| Vaga ou elenco inválido | Pack com clube < 23+7 ou ciclo de `EntrySource` | `pack validate` recusa o diretório gerado antes do uso | `BuilderError` / `ValidationError` |

</frozen-after-approval>

## Code Map

- `crates/data-builder/src/main.rs` -- subcomando CLI `sample` com flags `--seed` e `--out`
- `crates/data-builder/src/generate.rs` -- gerador determinístico de clubes fictícios, elencos (23+7), estádios, árbitros, patrocinadores e `rankings/`
- `crates/data-builder/src/build.rs` -- montagem de `manifest.ron`, `regras/`, `competicoes/`, `calendario-2027.ron`, `clubes/` e `selecoes/`
- `crates/pack/src/validate.rs` -- validação de DAG de fases, origens, datas e pisos de elenco
- `data/sample/` -- diretório versionado no Git com o pack fictício nacional completo

## Tasks & Acceptance

**Execution:**
- [ ] `crates/data-builder/src/main.rs` -- expor subcomando `sample` com seed padrão fixa e destino configurável -- permitir regeneração determinística no CI e localmente
- [ ] `crates/data-builder/src/generate.rs` -- gerar clubes inventados suficientes para Séries A (20), B (20), C (24), D (96), copas regionais, Supercopa e 27 estaduais com 23 profissionais (3 GOL, 8 DEF, 7 MEI, 5 ATA) + 7 juniores -- atender distribuição estadual e pisos do validador
- [ ] `crates/data-builder/src/build.rs` -- gravar `CompetitionDef` reais de 2027+ (incluindo evolução 2028 da Série C e Copa do Brasil) e `calendario-2027.ron` em `data/sample/` -- eliminar regras hardcoded e exercitar formatos declarativos
- [ ] `crates/pack/src/validate.rs` e `tests/` -- validar `data/sample/` completo e testar igualdade de hash entre execuções -- assegurar integridade contínua do pack fictício

**Acceptance Criteria:**
- Given o gerador determinístico de pack fictício (`data-builder sample`, seed fixa), when ele roda, then produz `data/sample/` com clubes inventados suficientes para Séries A (20), B (20), C (24), D (96), copas regionais, Supercopa e 27 estaduais em formato genérico até o levantamento real, cada um com 23 profissionais e 7 juniores.
- Given os arquivos gerados em `data/sample/`, when `pack validate` executa, then cada competição real 2027 está modelada como `CompetitionDef` conforme as regras vigentes e a validação passa sem erros.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O subcomando `sample` centraliza a criação de clubes por UF em `BTreeMap` para atender simultaneamente às vagas da Série D (96 clubes com teto de 3 por estado), às três copas regionais e aos 27 estaduais sem reutilizar identidades reais.

```rust
pub struct SampleConfig {
    pub seed: u64,
    pub base_year: i32,
    pub output_dir: PathBuf,
}

pub fn generate_sample_pack(cfg: &SampleConfig) -> Result<SampleReport, BuilderError>;
```

## Verification

**Commands:**
- `cargo run -p data-builder -- sample --out data/sample` -- expected: geração concluída com exit code 0 e arquivos determinísticos
- `cargo run -p uaifoot-cli -- pack validate data/sample` -- expected: validação aprovada sem erros ou ciclos
- `cargo test -p data-builder` -- expected: 100% dos testes unitários e de reprodutibilidade passando
