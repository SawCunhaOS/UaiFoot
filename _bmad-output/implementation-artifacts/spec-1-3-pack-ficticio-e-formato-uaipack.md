---
title: "Story 1.3: Pack fictício e formato .uaipack"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
baseline_revision: 'a0e11232b2772cb01b849b0fff2038481e90720e'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-1-context.md'
deferred:
  - summary: >-
      Packs vazios ou incompletos passam na validação (sem países ou clubes, nomes vazios, capacidade 0, sem uniformes, datas de nascimento incoerentes).
    evidence: |-
      Confirmado por leitura do validador; a intenção só fixa cotas e referências. A Story 1.4 consome o pack.
    location: >-
      crates/pack/src/validate.rs
    severity: low
  - summary: >-
      Escudos em `assets/escudos/*.png` são rejeitados como arquivo desconhecido.
    evidence: |-
      O AD-8 os coloca dentro do pack; a story de escudos precisa aceitá-los e avaliar `schema_version`.
    location: >-
      crates/pack/src/validate.rs
    severity: low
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
- [x] `crates/rules/src/lib.rs` -- criar `RuleSet` serde puro e submódulos `laws.rs`, `competition.rs`, `player_rules.rs`, `career_rules.rs` e `club_rules.rs` -- fornecer contratos de configuração para `.ron` sem lógica de simulação
- [x] `crates/pack/src/error.rs` -- definir `PackError` (`thiserror`) detalhando arquivo, registro e motivo da falha -- garantir diagnóstico claro sem `unwrap` ou pânico
- [x] `crates/pack/src/manifest.rs` -- implementar `PackManifest` (`schema_version`, cálculo determinístico `pack_id = <nome>@<data>+<blake3>`) e `crates/pack/src/schema.rs` para entidades `.ron`/`.json` -- padronizar metadados e contratos de entrada
- [x] `crates/pack/src/archive.rs` -- implementar escrita tar sem compressão em ordem lexicográfica e leitura limitada por teto descomprimido gerando `BTreeMap<String, Vec<u8>>` -- blindar contra tar bombs e variações de filesystem
- [x] `crates/pack/src/validate.rs` -- validar `schema_version`, casamento `arquivo == id`, unicidade de IDs, integridade referencial e cotas `23` profissionais (`3/8/7/5`) + `7` juniores -- rejeitar packs inválidos antes da carga
- [x] `crates/pack/src/loader.rs` -- converter o `BTreeMap` validado em estruturas indexadas alocando IDs numéricos em ordem lexicográfica do `id` textual, junto a `crates/pack/src/writer.rs` e `crates/pack/src/lib.rs` -- garantir reprodutibilidade da carga
- [x] `crates/engine/src/pack_editor.rs` -- expor `build_pack` e `validate_pack` em `uaifoot-engine` e conectar `crates/cli/src/cmd_validate.rs` + `crates/cli/src/main.rs` (`uaifoot pack build` e `uaifoot pack validate`) -- entregar CLI respeitando AD-1
- [x] `data/sample/manifest.ron` -- popular `data/sample/` fictício (1 país, 8 clubes com 23 profissionais `3/8/7/5` + 7 juniores, cores/uniformes, técnicos, árbitros, estádios, `RuleSet` e calendário vazio), adicionar testes de casos inválidos em `crates/pack` e incluir `pack validate` em `.github/workflows/ci.yml` -- assegurar dataset canônico testado em todo PR

**Acceptance Criteria:**
- Given `data/sample/` com nomes inventados (1 país, ao menos 8 clubes com elencos, técnicos, árbitros, cores/uniformes, `RuleSet` mínimo e calendário vazio de competições), when `uaifoot pack build data/sample` roda, then gera um `.uaipack` (tar sem compressão com entradas em ordem lexicográfica) contendo `manifest.ron` com `schema_version` e `pack_id = <nome>@<data>+<blake3>`, respeitando `.ron` (regras, competições, calendário) e `.json` (clubes, estádios, seleções) com nome de arquivo igual ao `id`.
- Given `uaifoot-pack` recebendo `BTreeMap<String, Vec<u8>>`, when lê o pack duas vezes independentemente da ordem de leitura dos arquivos no disco, then toda referência usa `id` textual estável, os IDs numéricos são alocados na ordem do `id` textual e as estruturas resultantes são idênticas.
- Given `uaifoot pack validate <pack>`, when o pack possui referência inexistente, `id` duplicado, `schema_version` desconhecida, clube com menos de 23 profissionais (3 GOL, 8 DEF, 7 MEI, 5 ATA) + 7 juniores ou excede o limite descomprimido, then o comando falha sem pânico apontando claramente o registro problemático, e o CI executa `pack validate` sobre `data/sample` em todo PR.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-11-29 — Review pass
- verdicts: 48 findings — high 0, medium 19, low 22, false 7, maybe-false 0
- findings:
  - `[medium]` `[patch]` Teste de ordem de leitura não pode falhar — Variante falsa removida; pack_id dourado fixado.
  - `[low]` `[patch]` Casos de aninhamento profundo não aninham — Aninhamento em campo desconhecido do manifesto.
  - `[medium]` `[patch]` Guardas do tar sem teste — Casos com checksum recalculado.
  - `[medium]` `[patch]` Rejeições do validador sem teste — Casos negativos adicionados.
  - `[low]` `[patch]` Walker de teste difere da CLI — Ignora arquivos ocultos.
  - `[medium]` `[patch]` Valores de regras não validados — confianca_inicial e intervalo de vigência validados.
  - `[low]` `[defer]` Pack sem mundo é válido — Fora das exigências da intenção; Story 1.4.
  - `[low]` `[reject]` JSON aceito como array posicional — Uso improvável; exige desserialização própria.
  - `[low]` `[defer]` Escudos do AD-8 rejeitados — Story de escudos.
  - `[low]` `[reject]` Mensagem confusa para arquivo aninhado — O erro já ocorre; melhorar exige novo ramo.
  - `[low]` `[patch]` .gitattributes corromperia binários — Limitado a ron e json.
  - `[low]` `[patch]` Caracteres de controle chegam ao terminal — check_path os rejeita.
  - `[false]` `[reject]` Leitor aceita bytes não canônicos — Pelas Design Notes o pack_id cobre conteúdo e ignora metadados do tar.
  - `[false]` `[reject]` pack_id não cobre os bytes do manifesto — O hash exclui a autorreferência sobre a forma canônica, por design.
  - `[low]` `[reject]` Memória limitada só por cópia — Múltiplo constante do teto de 256 MiB; correção adiciona limites novos.
  - `[medium]` `[patch]` Build pode envenenar ou sobrescrever os fontes — Saída dentro da origem é recusada.
  - `[low]` `[reject]` Erros do loader com local errado — Ramos inalcançáveis após a validação.
  - `[low]` `[reject]` Duplicado não mostra a primeira ocorrência — O erro aponta arquivo e id; exige novo mapa.
  - `[low]` `[patch]` Empréstimo mutável desnecessário — Assinatura usa &Records.
  - `[medium]` `[patch]` Saída dentro da pasta de origem — Recusada pela CLI.
  - `[medium]` `[patch]` -o sobrescreve arquivo fonte — Mesma recusa.
  - `[low]` `[reject]` Escrita interrompida deixa arquivo parcial — Artefato regenerável; exige arquivo temporário e rename.
  - `[low]` `[reject]` println! em pipe fechado — Improvável no uso normal; exige tratar a escrita.
  - `[false]` `[reject]` Bytes de tar não canônicos aceitos — Identidade cobre conteúdo por design.
  - `[false]` `[reject]` Manifesto não canônico aceito — Idem.
  - `[low]` `[patch]` Manifesto com nome de struct rejeitado — Struct de sondagem renomeada para o serde.
  - `[medium]` `[patch]` valid_until anterior a valid_from — Rejeitado.
  - `[medium]` `[patch]` confianca_inicial acima de 100 — Rejeitada.
  - `[low]` `[defer]` Nascimento futuro ou júnior acima da idade — Fora das exigências da intenção.
  - `[low]` `[defer]` Pack sem clubes ou competição vazia — Fora das exigências da intenção.
  - `[low]` `[defer]` Registros incompletos aceitos — Fora das exigências da intenção.
  - `[medium]` `[patch]` Referências resolvidas sem verificação — Teste de referências por clube e árbitro.
  - `[medium]` `[patch]` pack_id sem valor fixado — Vetor dourado.
  - `[medium]` `[patch]` Rejeições de tipo, prefixo e sobra no tar mascaradas — Casos adicionados.
  - `[medium]` `[patch]` Cotas DEF e MEI sem teste — Casos adicionados.
  - `[medium]` `[patch]` Rejeições do validador sem caso negativo — Casos adicionados.
  - `[medium]` `[patch]` Comportamentos da CLI sem teste — Testes de ponta a ponta adicionados.
  - `[medium]` `[patch]` Saída padrão dentro da origem — Recusada.
  - `[medium]` `[patch]` confianca_inicial 200 aceita — Rejeitada.
  - `[medium]` `[patch]` Teste de ordem de disco não pode falhar — Substituído por pack_id dourado.
  - `[low]` `[patch]` Matriz testada uma camada abaixo da CLI — Rejeição de elenco testada pelo binário.
  - `[low]` `[reject]` Ramos TooLarge de load e build sem teste — O teto de leitura já é testado; exige 256 MiB de fixture ou parâmetro novo.
  - `[low]` `[patch]` Erro de tamanho não aponta o arquivo — CLI prefixa o caminho.
  - `[medium]` `[patch]` Validador não checa valores documentados — Intervalos validados.
  - `[false]` `[reject]` Escopo do pack_id difere dos bytes — Por design, conforme as Design Notes.
  - `[false]` `[reject]` Amostra sem competição e com um país — A intenção exige calendário vazio e ao menos um país.
  - `[low]` `[patch]` Determinismo entre plataformas não comparado — pack_id dourado roda em Linux e Windows no CI.
  - `[false]` `[reject]` Adições além da intenção — Apoiam a intenção e não violam nenhum Never.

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

## Auto Run Result

Status: done

**Resumo:** `RuleSet` mínimo, formato `.uaipack` (ustar ordenado com blake3), validador, comandos `uaifoot pack build|validate` e o pack fictício `data/sample/` validado no CI.

**Arquivos:**
- `crates/rules/src/*` — contratos serde das regras
- `crates/pack/src/*`, `crates/pack/tests/pack.rs` — formato, validação, carga e testes
- `crates/engine/src/*` — fachada `build_pack` e `validate_pack`
- `crates/cli/src/*`, `crates/cli/tests/pack_cli.rs` — subcomandos e testes
- `data/sample/` — 8 clubes fictícios
- `Cargo.toml`, `Cargo.lock`, `.gitattributes`, `.github/workflows/ci.yml`, `tests/architecture_lints.rs` — pins, fim de linha e CI

**Revisão:** 14 correções enviadas (várias medium, nenhuma high); 2 itens adiados (lista `deferred`). Rejeitados:
  - JSON aceito como array posicional — Uso improvável; exige desserialização própria.
  - Mensagem confusa para arquivo aninhado — O erro já ocorre; melhorar exige novo ramo.
  - Leitor aceita bytes não canônicos — Pelas Design Notes o pack_id cobre conteúdo e ignora metadados do tar.
  - pack_id não cobre os bytes do manifesto — O hash exclui a autorreferência sobre a forma canônica, por design.
  - Memória limitada só por cópia — Múltiplo constante do teto de 256 MiB; correção adiciona limites novos.
  - Erros do loader com local errado — Ramos inalcançáveis após a validação.
  - Duplicado não mostra a primeira ocorrência — O erro aponta arquivo e id; exige novo mapa.
  - Escrita interrompida deixa arquivo parcial — Artefato regenerável; exige arquivo temporário e rename.
  - println! em pipe fechado — Improvável no uso normal; exige tratar a escrita.
  - Bytes de tar não canônicos aceitos — Identidade cobre conteúdo por design.
  - Manifesto não canônico aceito — Idem.
  - Ramos TooLarge de load e build sem teste — O teto de leitura já é testado; exige 256 MiB de fixture ou parâmetro novo.
  - Escopo do pack_id difere dos bytes — Por design, conforme as Design Notes.
  - Amostra sem competição e com um país — A intenção exige calendário vazio e ao menos um país.
  - Adições além da intenção — Apoiam a intenção e não violam nenhum Never.

**Revisão de acompanhamento recomendada: sim.** A recusa de saída dentro da pasta de origem e as novas validações não passaram por revisão independente; um erro ali bloquearia builds legítimos.

**Verificação:** fmt, clippy, `cargo test --locked --workspace` (15 testes no pack, 5 na CLI, 18 no core, 8 de arquitetura), `cargo deny check`, `pack build` e `pack validate` saíram com exit 0, no Linux.

**Riscos residuais:** o `pack_id` dourado foi obtido da própria implementação, não de uma referência independente; Windows e CI não executados.
