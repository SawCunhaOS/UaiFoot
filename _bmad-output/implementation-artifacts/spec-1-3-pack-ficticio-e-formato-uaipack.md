---
title: "Story 1.3: Pack fictício e formato .uaipack"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-1-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Os testes e o motor precisam de um pacote de dados determinístico, versionável no Git e resiliente a entradas malformadas, mas ainda não existem schemas de regras, formato `.uaipack`, validador estrutural nem o dataset fictício mínimo.

**Approach:** Definir o `RuleSet` mínimo em `uaifoot-rules`, implementar em `uaifoot-pack` o empacotador/leitor `.uaipack` (tar sem compressão ordenado lexicograficamente com `manifest.ron` e hash `blake3`) e o validador completo sobre `BTreeMap`, expor `pack build` e `pack validate` via `uaifoot-engine` na CLI `uaifoot` e versionar `data/sample/` validado no CI.

## Boundaries & Constraints

**Always:** Empacotar `.uaipack` como `tar` sem compressão com entradas ordenadas lexicograficamente por caminho UTF-8 e `manifest.ron` contendo `schema_version` e `pack_id = <nome>@<data>+<blake3>`; exigir convenção `.ron` para regras, competições e calendário e `.json` para clubes, estádios, árbitros e seleções, com nome de arquivo igual ao `id` quando individual; receber `BTreeMap<String, Vec<u8>>` no leitor e alocar IDs numéricos (`NationId`, `ClubId`, `PlayerId`, `CoachId`, `RefereeId`) na ordem estrita do `id` textual; validar mínimo de 23 profissionais (`>= 3` GOL, `>= 8` DEF, `>= 7` MEI, `>= 5` ATA) + `>= 7` juniores por clube e teto de tamanho descomprimido; manter o fluxo `uaifoot-cli -> uaifoot-engine -> uaifoot-pack` conforme AD-1.

**Never:** Incluir nomes reais de clubes, atletas ou competições em `data/sample/`; depender da ordem de listagem de diretórios do sistema operacional; usar `HashMap`/`HashSet`; entrar em pânico diante de arquivos corrompidos, `schema_version` desconhecida ou tar acima do limite descomprimido.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Build e releitura determinística de `data/sample` | Diretório `data/sample/` lido em ordens distintas de disco | `.uaipack` idêntico byte a byte e estruturas em memória com os mesmos IDs numéricos e `pack_id` | N/A |
| Clube com elenco insuficiente ou desbalanceado | Clube com 22 profissionais ou apenas 2 goleiros em `uaifoot pack validate` | Validação rejeita o pack indicando o `id` do clube e a cota faltante por setor | `PackError::InvalidSquadComposition` exibido sem pânico (exit != 0) |
| Referência órfã, `id` duplicado, versão inválida ou excesso de bytes | `id` repetido, país inexistente, `schema_version` desconhecida ou `.uaipack` acima do teto descomprimido | Leitura interrompida imediatamente antes de esgotar memória ou alocar estado inconsistente | `PackError` específico apontando caminho/registro inválido |

</frozen-after-approval>

## Code Map

- `crates/rules/src/{lib.rs, laws.rs, competition.rs, player_rules.rs, career_rules.rs, club_rules.rs}` -- structs serde puros do `RuleSet` mínimo e definições de competições/calendário reutilizados por `pack` e `core`
- `crates/pack/src/{lib.rs, error.rs, manifest.rs, archive.rs, schema.rs, validate.rs, loader.rs, writer.rs}` -- leitura/escrita `.uaipack` (tar ordenado + `blake3`), schemas `.ron`/`.json`, validação estrutural/referencial e alocação determinística de IDs sobre `BTreeMap`
- `crates/engine/src/{lib.rs, error.rs, pack_editor.rs}` -- fachada síncrona expondo `build_pack` e `validate_pack` à CLI sem violar AD-1
- `crates/cli/src/{main.rs, cmd_validate.rs}` -- subcomandos `uaifoot pack build <dir>` e `uaifoot pack validate <pack>`
- `data/sample/` e `.github/workflows/ci.yml` -- pack fictício mínimo (1 país, `>= 8` clubes completos, técnicos, árbitros, estádios, cores, `RuleSet` e calendário vazio) validado em todo PR

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/lib.rs` -- criar `RuleSet` serde puro e submódulos `laws.rs`, `competition.rs`, `player_rules.rs`, `career_rules.rs` e `club_rules.rs` -- fornecer contratos de configuração para `.ron` sem lógica de simulação
- [ ] `crates/pack/src/error.rs` -- definir `PackError` (`thiserror`) detalhando arquivo, registro e motivo da falha -- garantir diagnóstico claro sem `unwrap` ou pânico
- [ ] `crates/pack/src/manifest.rs` -- implementar `PackManifest` (`schema_version`, cálculo determinístico `pack_id = <nome>@<data>+<blake3>`) e `crates/pack/src/schema.rs` para entidades `.ron`/`.json` -- padronizar metadados e contratos de entrada
- [ ] `crates/pack/src/archive.rs` -- implementar escrita tar sem compressão em ordem lexicográfica e leitura limitada por teto descomprimido gerando `BTreeMap<String, Vec<u8>>` -- blindar contra tar bombs e variações de filesystem
- [ ] `crates/pack/src/validate.rs` -- validar `schema_version`, casamento `arquivo == id`, unicidade de IDs, integridade referencial e cotas `23` profissionais (`3/8/7/5`) + `7` juniores -- rejeitar packs inválidos antes da carga
- [ ] `crates/pack/src/loader.rs` -- converter o `BTreeMap` validado em estruturas indexadas alocando IDs numéricos em ordem lexicográfica do `id` textual, junto a `crates/pack/src/writer.rs` e `crates/pack/src/lib.rs` -- garantir reprodutibilidade da carga
- [ ] `crates/engine/src/pack_editor.rs` -- expor `build_pack` e `validate_pack` em `uaifoot-engine` e conectar `crates/cli/src/cmd_validate.rs` + `crates/cli/src/main.rs` (`uaifoot pack build` e `uaifoot pack validate`) -- entregar CLI respeitando AD-1
- [ ] `data/sample/manifest.ron` -- popular `data/sample/` fictício (1 país, 8 clubes com 23 profissionais `3/8/7/5` + 7 juniores, cores/uniformes, técnicos, árbitros, estádios, `RuleSet` e calendário vazio), adicionar testes de casos inválidos em `crates/pack` e incluir `pack validate` em `.github/workflows/ci.yml` -- assegurar dataset canônico testado em todo PR

**Acceptance Criteria:**
- Given `data/sample/` com nomes inventados (1 país, ao menos 8 clubes com elencos, técnicos, árbitros, cores/uniformes, `RuleSet` mínimo e calendário vazio de competições), when `uaifoot pack build data/sample` roda, then gera um `.uaipack` (tar sem compressão com entradas em ordem lexicográfica) contendo `manifest.ron` com `schema_version` e `pack_id = <nome>@<data>+<blake3>`, respeitando `.ron` (regras, competições, calendário) e `.json` (clubes, estádios, seleções) com nome de arquivo igual ao `id`.
- Given `uaifoot-pack` recebendo `BTreeMap<String, Vec<u8>>`, when lê o pack duas vezes independentemente da ordem de leitura dos arquivos no disco, then toda referência usa `id` textual estável, os IDs numéricos são alocados na ordem do `id` textual e as estruturas resultantes são idênticas.
- Given `uaifoot pack validate <pack>`, when o pack possui referência inexistente, `id` duplicado, `schema_version` desconhecida, clube com menos de 23 profissionais (3 GOL, 8 DEF, 7 MEI, 5 ATA) + 7 juniores ou excede o limite descomprimido, then o comando falha sem pânico apontando claramente o registro problemático, e o CI executa `pack validate` sobre `data/sample` em todo PR.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Para que `pack_id` seja verificável e imune a metadados do sistema de arquivos, os cabeçalhos tar usam `mtime = 0`, `uid = 0`, `gid = 0` e permissões fixas `0o644`, calculando o `blake3` sobre cada par `(caminho_utf8, conteudo)` em ordem de `BTreeMap` exceto o campo `pack_id` em si.

```rust
pub struct PackManifest {
    pub schema_version: u32,
    pub name: String,
    pub date: String,
    pub pack_id: String, // "<name>@<date>+<blake3_hex>"
}
```

## Verification

**Commands:**
- `cargo test --workspace` -- expected: testes de determinismo de carga, tar ordenado e todos os casos de rejeição do validador passam (exit 0)
- `cargo run -p uaifoot-cli -- pack build data/sample -o target/sample.uaipack && cargo run -p uaifoot-cli -- pack validate target/sample.uaipack` -- expected: `.uaipack` gerado e validado com sucesso (exit 0)
