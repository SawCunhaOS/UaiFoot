---
title: "Story 3.7: Pack fictício com o calendário nacional"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
deferred:
  - summary: >-
      Patrocinadores não são gerados, apesar de estarem no intent.
    evidence: |-
      O formato do pack não tem schema para patrocinadores e o validador recusa arquivos desconhecidos; o schema chega com a Story 12.4.
    location: >-
      crates/data-builder/src/generate.rs
    severity: medium
  - summary: >-
      Regras do calendário nacional assumidas sem fonte precisam de confirmação.
    evidence: |-
      Copa do Brasil muda para 128 em 2028 (um trecho do PRD diz 2027 para o campeão Sul-Sudeste) e a divisão de 34 clubes na fase 1; rebaixados da Série C em 2027; formato da Copa Verde; cotas por UF; Paulista com 11 datas em vez de 12; datas ilustrativas.
    location: >-
      crates/data-builder/src/build.rs
    severity: medium
  - summary: >-
      Vagas por UF podem se esgotar em saves longos e recusar a virada.
    evidence: |-
      Se todos os clubes de uma UF já estiverem listados ou barrados, a origem fica curta; não observado até 2035.
    location: >-
      crates/data-builder/src/build.rs
    severity: medium
  - summary: >-
      Desempenho e temporadas longas ainda não verificados.
    evidence: |-
      Tempo por temporada sobe de cerca de 2s para 9s em release entre 2027 e 2035; uma execução até 2056 não terminou. Tratar na Story 3.9.
    location: >-
      crates/engine/tests/national.rs
    severity: medium
baseline_revision: '0d459db3e5f5b60c4b8dcf491008a0a82e94b564'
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
- [x] `crates/data-builder/src/main.rs` -- expor subcomando `sample` com seed padrão fixa e destino configurável -- permitir regeneração determinística no CI e localmente
- [x] `crates/data-builder/src/generate.rs` -- gerar clubes inventados suficientes para Séries A (20), B (20), C (24), D (96), copas regionais, Supercopa e 27 estaduais com 23 profissionais (3 GOL, 8 DEF, 7 MEI, 5 ATA) + 7 juniores -- atender distribuição estadual e pisos do validador
- [x] `crates/data-builder/src/build.rs` -- gravar `CompetitionDef` reais de 2027+ (incluindo evolução 2028 da Série C e Copa do Brasil) e `calendario-2027.ron` em `data/sample/` -- eliminar regras hardcoded e exercitar formatos declarativos
- [x] `crates/pack/src/validate.rs` e `tests/` -- validar `data/sample/` completo e testar igualdade de hash entre execuções -- assegurar integridade contínua do pack fictício

**Acceptance Criteria:**
- Given o gerador determinístico de pack fictício (`data-builder sample`, seed fixa), when ele roda, then produz `data/sample/` com clubes inventados suficientes para Séries A (20), B (20), C (24), D (96), copas regionais, Supercopa e 27 estaduais em formato genérico até o levantamento real, cada um com 23 profissionais e 7 juniores.
- Given os arquivos gerados em `data/sample/`, when `pack validate` executa, then cada competição real 2027 está modelada como `CompetitionDef` conforme as regras vigentes e a validação passa sem erros.

## Implementation Notes

- `data/sample` held the small hand-written fixture that tests, golden save, WASM hash and calibration depend on; it moved to `data/mini`. `uaifoot calibrate` defaults to `data/mini`; `uaifoot match` keeps defaulting to `data/sample`.
- Engine changes needed to express the rules as data: `EntrySource::Participants { from_pos, to_pos }` (a slice of the participants) and single-round `Playoff` phases with any even number of clubs (power of two still required for `Knockout` and seeded draws). `SCHEMA_VERSION` 13, `FORMAT_VERSION` 20, new golden save.
- `pack` re-exports `SeedTree`, `SystemTag`, `Sampling`, `Date`, `CoreError`, so `data-builder` keeps the AD-1 graph.
- Data devices: regional cups carry a pseudo-state code in `estado` so the Copa do Brasil can take their champion with fallback; Serie D (2028+) lists the 68 clubs of Series A-C in `participantes` only so its `renovacao` does not repeat them.
- Assumptions until the real survey: the 128-club Copa do Brasil has 34 clubs in phase 1; one generic state format; illustrative dates; no prizes.
- Not done: sponsors (the pack format has no schema for them) and a `rankings/` folder (the CBF ranking lives in `calendario.ron`).

## Spec Change Log

## Review Triage Log

### 2026-12-01 — Review pass
- verdicts: 43 findings — high 0, medium 18, low 21, false 4, maybe-false 0
- findings:
  - `[medium]` `[patch]` Blind: sample --out data/mini apaga o fixture — pack renomeado para mini; teste.
  - `[medium]` `[patch]` Blind: quick start do README quebrado — corrigido.
  - `[low]` `[patch]` Blind: geração interrompida irrecuperável — manifest.ron gravado primeiro.
  - `[low]` `[reject]` Blind: Participants sem disjunção entre fases — dado do autor; regra de cobertura nova.
  - `[low]` `[patch]` Blind: Fixed com Participants repete clubes — recusado.
  - `[low]` `[reject]` Blind: guarda de chave no core mais fraca — o validate cobre o único caminho.
  - `[medium]` `[patch]` Blind: teste nacional não cobre datas e acesso — asserções adicionadas.
  - `[medium]` `[patch]` Blind: comportamento de Participants pouco testado — casos adicionados.
  - `[medium]` `[defer]` Blind: patrocinadores exigidos e não gerados.
  - `[low]` `[reject]` Blind: base_year só parcialmente suportado — sem uso fora de 2027.
  - `[low]` `[reject]` Blind: pack nacional com menos cobertura de CI — calibração e hashes seguem no mini por custo.
  - `[low]` `[reject]` Blind: nomes herdados do move — cosmético.
  - `[medium]` `[patch]` Edge: sample --out data/mini — corrigido.
  - `[low]` `[patch]` Edge: escrita interrompida — manifest primeiro.
  - `[low]` `[patch]` Edge: teto por UF ignora Participants — contado.
  - `[low]` `[patch]` Edge: Combined(Fixed, Participants) — recusado.
  - `[low]` `[reject]` Edge: exclude_comp no alocador ignora Participants — só conflito espúrio.
  - `[medium]` `[defer]` Edge: UF esgotada recusa a virada.
  - `[medium]` `[patch]` Gap: reserva de datas por Participants sem teste.
  - `[medium]` `[patch]` Gap: renovação curta sem teste.
  - `[low]` `[patch]` Gap: exclude_continental com Participants sem teste.
  - `[medium]` `[patch]` Gap: acesso e rebaixamento não conferidos.
  - `[medium]` `[patch]` Gap: guarda de sobrescrita sem teste de outro pack.
  - `[low]` `[patch]` Gap: default do calibrate não fixado — asserção.
  - `[medium]` `[patch]` Gap: mini com nome sample — corrigido.
  - `[medium]` `[patch]` Gap: README desatualizado — corrigido.
  - `[medium]` `[defer]` Intent: patrocinadores ausentes.
  - `[low]` `[reject]` Intent: sem pasta rankings/ — o ranking vive no calendário.
  - `[low]` `[reject]` Intent: constantes sem seed — determinísticas.
  - `[false]` `[reject]` Intent: texto sobre BTreeMap — ordem determinística, sem HashMap.
  - `[false]` `[reject]` Intent: regras escritas no build.rs — em execução as regras vêm do pack.
  - `[false]` `[reject]` Intent: nomes reais — clubes e atletas são sílabas geradas; só competições e UFs são reais.
  - `[medium]` `[defer]` Intent: divisão de 128 da Copa assumida.
  - `[medium]` `[defer]` Intent: Copa Verde e cotas assumidas.
  - `[low]` `[reject]` Intent: limites de inscrição da Série A — Epic 11.
  - `[low]` `[reject]` Intent: campos com significado de apoio — documentado nas notas.
  - `[false]` `[reject]` Intent: sem comparação entre plataformas — ambas comparam com os mesmos arquivos versionados.
  - `[low]` `[reject]` Intent: subcomando CLI sem teste — usa as mesmas funções testadas.
  - `[low]` `[reject]` Intent: cotas posicionais não exercitadas no pack nacional — cobertas pelo validador.
  - `[medium]` `[patch]` Intent: promoções não afirmadas — coberto.
  - `[low]` `[reject]` Intent: guarda de chave relaxada — mesmo caso do core.
  - `[low]` `[reject]` Intent: efeitos colaterais da mudança do fixture — documentados.
  - `[medium]` `[patch]` Intent: risco de sobrescrever o mini — corrigido.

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

## Auto Run Result

Status: done

**Resumo:** `data-builder sample` determinístico gera o pack fictício nacional em `data/sample` (216 clubes, 6480 jogadores, 40 competições); o fixture de 8 clubes passou para `data/mini`.

**Arquivos principais:**
- `crates/data-builder/src/{main,generate,build}.rs` (+ testes) — subcomando e geração.
- `data/sample/`, `data/mini/` — packs versionados.
- `crates/rules`, `crates/core/src/competitions/*`, `crates/pack/src/validate*` — `EntrySource::Participants` e playoff de rodada única com número par.
- `crates/engine/tests/national.rs` — três temporadas.
- `.github/workflows/ci.yml`, `.gitattributes`, `README.md`, caminhos de teste, `SCHEMA_VERSION` 13 e `FORMAT_VERSION` 20.

**Revisão:** patches medium (guarda de sobrescrita, README, testes de datas, acesso e renovação) e low. Adiados: 4 itens (ver `deferred`). Rejeitados: ver Review Triage Log.

**Revisão de acompanhamento recomendada:** sim. Risco não verificado: o renome do pack `mini` e as recusas novas do validador entraram como patch.

**Verificação:** `cargo fmt --check` ok; clippy `-D warnings` sem avisos; `cargo test --workspace` 381 passaram; `cargo test -p data-builder` 4 passaram; `pack validate` ok em `data/sample` e `data/mini`; `cargo deny check` ok.

**Riscos residuais:** Windows e WASM no navegador não executados localmente; calibração não roda sobre o pack nacional.
