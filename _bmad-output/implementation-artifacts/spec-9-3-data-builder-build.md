---
title: "Story 9.3: data-builder build"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-9-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Os dados brutos no cache possuem formatos heterogêneos, vínculos expirados e colisões de nomes que inviabilizam o uso direto pelo motor. É preciso um gerador offline estritamente determinístico que transforme cache + curadoria em um `.uaipack` válido e completo.

**Approach:** Implementar `normalize.rs`, `generate.rs` e `build.rs` em `crates/data-builder` sobre `uaifoot-pack`, casando atletas em cascata, lendo `.csv.gz` com `csv` + `flate2`, completando lacunas com `ChaCha8Rng` (seed `2027`) e emitindo relatórios de cobertura e conflitos.

## Boundaries & Constraints

**Always:**
- Operar 100% offline usando apenas `.cache/` e `crates/data-builder/curated/`.
- Usar `BTreeMap` ordenado por ID textual (zero `HashMap`/`HashSet`) e `rand_chacha` (`ChaCha8`, seed fixa `2027` derivada por caminho) para garantir mesmo `.uaipack` e mesmo `pack_id` a cada execução.
- Casar atletas na ordem exata: (1) `P2446` = `player_id`, (2) nome `deunicode` minúsculo + data de nascimento, (3) nome único no clube; enviar colisões para `conflitos.csv` e deixá-las fora do pack.
- Obter divisão dos ~160 clubes nacionais e demais estaduais exclusivamente da curadoria 2027, jamais do Wikidata; gravar `source` em cada registro e usar slugs estáveis (`jog-<fonte>-<id>`; clubes legíveis).
- Garantir 23 profissionais (`3` goleiros / `8` defensores / `7` meio-campistas / `5` atacantes) + 7 juniores por clube, além de árbitros e patrocinadores sempre fictícios.

**Never:**
- Usar DuckDB, fazer requisições de rede ou ler Wikipédia/BID CBF no `build`.
- Incluir atletas ambíguos ou vínculos antigos já encerrados.
- Gerar jogadores estrangeiros do exterior no `data-builder` (responsabilidade exclusiva do `core` em `new_game`).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Build determinístico padrão | Cache + `curated/` completos | Gera `data/generated/brasil-2027.uaipack`, `cobertura.csv` e `conflitos.csv`; 2ª execução gera idêntico `pack_id` | N/A |
| Colisão de nome no clube | Dois atletas com mesmo nome sem `P2446` ou nascimento | Ambos excluídos do pack, registrados em `conflitos.csv`, e vagas preenchidas por geração determinística | N/A |
| Elenco real incompleto | Clube com < 23 profissionais ou distribuição diferente de `3/8/7/5` | Completa lacunas com seed `2027 + slug` até atingir 23 (`3/8/7/5`) + 7 juniores | N/A |
| Cache ausente ou corrompido | Arquivo `.csv.gz` ou SPARQL faltando | Aborta antes de escrever `.uaipack` parcial | Erro `anyhow` indicando arquivo faltante |

</frozen-after-approval>

## Code Map

- `crates/data-builder/src/normalize.rs` -- leitura de `.csv.gz` (`csv` + `flate2`), filtro de vínculos antigos, cascata de matching, slugs estáveis, registro de `source` e saída `conflitos.csv`
- `crates/data-builder/src/generate.rs` -- preenchimento determinístico com `ChaCha8Rng` (`seed = 2027`) para completar `3/8/7/5` profissionais + 7 juniores, árbitros e patrocinadores fictícios
- `crates/data-builder/src/build.rs` -- orquestração offline, composição com `curated/`, relatório de cobertura (% real por clube), chamada a `uaifoot_pack::writer` e `uaifoot_pack::validate`
- `crates/pack/src/{writer.rs, validate.rs}` -- empacotamento tar determinístico e validação estrutural do `.uaipack` gerado

## Tasks & Acceptance

**Execution:**
- [ ] `crates/data-builder/src/normalize.rs` -- implementar parser `.csv.gz` (`csv` + `flate2`), filtro de vínculos antigos, matching em 3 estágios, slugs `jog-<fonte>-<id>` e exportação de `conflitos.csv` -- consolidar dados reais sem ambiguidades
- [ ] `crates/data-builder/src/generate.rs` -- implementar gerador `ChaCha8Rng` (seed `2027`) completando 23 profissionais (`3/8/7/5`) + 7 juniores por clube, além de árbitros e patrocinadores fictícios -- garantir elencos jogáveis completos
- [ ] `crates/data-builder/src/build.rs` -- integrar curadoria (divisões 2027), ~160 clubes nacionais + estaduais, `source` por registro, relatório de cobertura e escrita de `brasil-2027.uaipack` via `uaifoot-pack` -- produzir pack determinístico validado
- [ ] `crates/data-builder/tests/build_determinism.rs` -- testar matching, colisões em `conflitos.csv`, proporção `3/8/7/5` + 7 juniores, `pack validate` e igualdade bit a bit de `pack_id` em duas execuções -- assegurar reprodutibilidade

**Acceptance Criteria:**
- Given o cache e os dados curados, when `data-builder build` roda, then casa jogadores na ordem especificada usando `.csv.gz`, filtra vínculos antigos, gera slugs estáveis (`jog-<fonte>-<id>`; clubes legíveis) e grava `source` em cada registro.
- Given lacunas de elenco ou entidades fictícias, when o build conclui, then cada clube (~160 nacionais + estaduais) possui exatamente 23 profissionais (`3/8/7/5`) + 7 juniores com seed fixa, e patrocinadores/árbitros são 100% fictícios.
- Given casos ambíguos, when o build termina, then eles ficam fora do pack, são gerados deterministicamente e constam em `conflitos.csv` junto ao relatório de cobertura (% real por clube).
- Given duas execuções consecutivas sobre o mesmo cache, when comparados os artefatos, then o `.uaipack` gerado possui exatamente o mesmo `pack_id` e hash `blake3`.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Toda coleção intermediária usa `BTreeMap<String, _>` ordenada pelo slug ou `jog-<fonte>-<id>` antes da geração de lacunas, garantindo que o stream do `ChaCha8Rng` derivado por `seed(2027, club_slug, slot)` seja imutável entre sistemas operacionais.

```rust
pub fn build_pack(
    cache_dir: &Path,
    curated_dir: &Path,
    out_pack: &Path,
    reports_dir: &Path,
) -> anyhow::Result<BuildSummary>;
```

## Verification

**Commands:**
- `cargo test -p data-builder build` -- expected: matching, exclusão de ambíguos, `3/8/7/5` + 7 juniores e igualdade de `pack_id` em 2 runs passam
- `cargo run -p uaifoot-cli -- validate data/generated/brasil-2027.uaipack` -- expected: validação do pack sem erros (quando executado sobre cache local)
