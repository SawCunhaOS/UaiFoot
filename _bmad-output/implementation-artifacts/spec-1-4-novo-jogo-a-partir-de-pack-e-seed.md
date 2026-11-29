---
title: "Story 1.4: Novo jogo a partir de pack e seed"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
baseline_revision: 'e444a735e377d37c94a8dde6ca927d9422cdee09'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-1-context.md'
deferred:
  - summary: >-
      O load do save não valida integridade referencial (IDs, NameId, contadores, moral, chaves repetidas).
    evidence: |-
      Um save adulterado carrega com referências penduradas; o AD-8 exige validar saves não confiáveis. A lista de checagens da Story 1.6 não cita referências: incluir lá.
    location: >-
      crates/save/src/format.rs
    severity: medium
  - summary: >-
      A escrita do save não é atômica, sobrescreve arquivo existente e aloca até 256 MiB a partir do tamanho declarado.
    evidence: |-
      Cabeçalho, versão, hash e escrita atômica são da Story 1.6.
    location: >-
      crates/cli/src/cmd_sim.rs
    severity: low
  - summary: >-
      O engine não reexporta SimState, World, NationId e SaveError para os hosts.
    evidence: |-
      Hosts só dependem do engine; será necessário na Story 6.1.
    location: >-
      crates/engine/src/lib.rs
    severity: low
  - summary: >-
      `Competition` duplica o id textual e referencia clubes e regras por texto.
    evidence: |-
      Clubes gerados (origem None) não podem participar; decidir antes de congelar o formato.
    location: >-
      crates/core/src/world.rs
    severity: low
  - summary: >-
      Não há hash dourado do save nem guarda contra atributos serde proibidos.
    evidence: |-
      A Story 1.6 prevê o teste de save dourado.
    location: >-
      crates/save
    severity: low
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Mesmo com o leitor `.uaipack` pronto, ainda não existe a instanciação determinística do estado de simulação (`World` e `SimState`) nem o fluxo `uaifoot new` capaz de materializar um save autossuficiente independente do pack em disco.

**Approach:** Definir as entidades base, `World` e `SimState` (com contadores monotônicos de ID) em `uaifoot-core`, instanciar o mundo completo a partir de `(pack_bytes, seed, FixedSaveOptions)` usando `SeedTree` (`SystemTag::GeracaoInicial`), serializar `SimState` com `content_hash = blake3(postcard(SimState))` em `uaifoot-save` e expor `engine::new_game` no comando `uaifoot new`.

## Boundaries & Constraints

**Always:** Embutir no `World` tudo que a simulação consome (regras, competições com todas as faixas de validade de temporada, calendário, cores/uniformes e `origem: Option<Slug>` de cada entidade); manter em `SimState` os contadores monotônicos de próximo ID por tipo inicializados após a carga do pack; derivar toda variação inicial via `SeedTree::stream(seed, SystemTag::GeracaoInicial, ...)` garantindo mesmo `content_hash` para mesmo `(pack, seed)` e hashes distintos para seeds distintas; gerar seed via `getrandom` apenas no host CLI quando `--seed` for omitida e imprimi-la para reprodução; concluir `uaifoot new` sobre o pack fictício em `<= 3 s` em release no desktop.

**Never:** Ler arquivos `.uaipack` ou diretórios de pack após o retorno de `engine::new_game`; chamar `getrandom` dentro de `uaifoot-core`, `uaifoot-pack`, `uaifoot-save` ou `uaifoot-engine`; incluir a ficha do técnico humano nesta story (parâmetro previsto para a Story 4.1) ou atributos serde proibidos (`tag`, `untagged`, `flatten`, `skip_serializing_if`) em `SimState`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Criação repetida com mesma seed vs seed distinta | Mesmo `.uaipack` com `seed = 42` duas vezes, e depois com `seed = 43` | As duas execuções com `42` geram `content_hash` idêntico; `seed = 43` produz `content_hash` diferente | N/A |
| Carregamento do save após apagar o `.uaipack` | Save criado por `uaifoot new`, arquivo `.uaipack` removido do disco e save carregado via `engine::load` | `GameSession` reconstrói `SimState` íntegro com o mesmo `content_hash`, sem consultar o pack original | N/A |
| Omissão de `--seed` ou pack inválido na CLI | `uaifoot new --pack sample.uaipack --out jogo.uaifoot` sem `--seed`, ou pack corrompido | Sem `--seed`, host obtém `u64` via `getrandom`, cria save e imprime a seed; pack inválido aborta antes de gravar saída | `EngineError` / `anyhow` claro no stderr sem pânico |

</frozen-after-approval>

## Code Map

- `crates/core/src/entities/{mod.rs, player.rs, club.rs, coach.rs, referee.rs, nation.rs, stadium.rs}` -- structs de entidades do núcleo com `origem: Option<Slug>`, cores/uniformes e atributos inteiros em `Arena<Id, T>`
- `crates/core/src/world.rs` -- `World` autossuficiente (arenas, `NameTable`, `RuleSet`, competições com faixas de validade, calendário, `Date`) e `SimState` (`World`, `FixedSaveOptions`, `SaveOptions`, `IdCounters`)
- `crates/pack/src/loader.rs` -- função de instanciação convertendo `.uaipack` + `seed` + `FixedSaveOptions` em `SimState` inicial com `SystemTag::GeracaoInicial`
- `crates/save/src/{lib.rs, error.rs, format.rs}` -- codificação binária determinística (`postcard` + `lz4_flex`) de `SimState` e cálculo `content_hash = blake3(postcard(SimState))`
- `crates/engine/src/{lib.rs, error.rs, session.rs}` -- `GameSession`, `engine::new_game(pack_bytes, seed, opcoes_fixas)`, `load`, `save` e leitura de `content_hash`
- `crates/cli/src/{main.rs, cmd_sim.rs}` -- subcomando `uaifoot new --pack <arquivo> [--seed <n>] --out <save>` com sorteio opcional via `getrandom` no host

## Tasks & Acceptance

**Execution:**
- [x] `crates/core/src/entities/mod.rs` -- criar entidades iniciais (`player.rs`, `club.rs`, `coach.rs`, `referee.rs`, `nation.rs`, `stadium.rs`) contendo `origem: Option<Slug>`, cores/uniformes e dados inteiros serializáveis -- estruturar estado de domínio sem referências cruzadas
- [x] `crates/core/src/world.rs` -- definir `IdCounters`, `World` (regras, competições com todas as faixas de validade, calendário, arenas e `NameTable`) e `SimState` -- concentrar todo estado persistente do save
- [x] `crates/pack/src/loader.rs` -- implementar montagem de `SimState` a partir do pack validado e `seed`, sorteando variações iniciais com `SeedTree` (`SystemTag::GeracaoInicial`) e ajustando `IdCounters` -- tornar o mundo autossuficiente e sensível à seed
- [x] `crates/save/src/format.rs` -- implementar `compute_content_hash(&SimState)` com `postcard` + `blake3` e serialização/leitura comprimida com `lz4_flex` em `crates/save/src/{lib.rs, error.rs}` -- viabilizar persistência determinística e inspeção de hash
- [x] `crates/engine/src/session.rs` -- implementar `GameSession` e fachada `new_game(pack_bytes, seed, opcoes_fixas)`, `load` e `save` em `crates/engine/src/{lib.rs, error.rs}` -- expor API síncrona única aos hosts
- [x] `crates/cli/src/cmd_sim.rs` -- implementar `uaifoot new --pack <arquivo> [--seed <n>] --out <save>` usando `getrandom` quando `--seed` for omitida e imprimindo seed e `content_hash`, registrando em `crates/cli/src/main.rs` -- disponibilizar criação reproduzível na CLI
- [x] `crates/engine/src/lib.rs` -- adicionar testes cobrindo igualdade/diferença de `content_hash` por seed, carga após exclusão do `.uaipack` e tempo de execução -- comprovar autossuficiência e determinismo

**Acceptance Criteria:**
- Given um `.uaipack` válido e uma seed `u64`, when `uaifoot new --pack <arquivo> --seed <n> --out <save>` (via `engine::new_game(pack_bytes, seed, opcoes_fixas)`) roda, then o `World` embute regras, competições com todas as faixas de validade, calendário, cores e `origem: Option<Slug>` de cada entidade, `SimState` guarda os contadores de ID por tipo, duas criações com mesmo pack e seed têm o mesmo `content_hash` e seeds diferentes têm hashes diferentes.
- Given um save recém-criado, when o pack original é removido do disco e o save é carregado, then o mundo carrega normalmente com o mesmo `content_hash` sem que nenhum código leia o pack depois de `new_game`.
- Given a seed omitida no comando, when a CLI cria o jogo, then a seed `u64` vem do host (`getrandom`) e é impressa na saída para reprodução, e criar um save a partir do pack fictício leva `<= 3 s` em build release no desktop.

## Implementation Notes

- Variação inicial desta story: `Player::moral` em `50..=70` via `SeedTree` (`GeracaoInicial`, propósito 1, `PlayerId`).
- `Date` inicial do mundo = `date` do manifesto do pack.
- `new_game` sobrescreve `pack_id` e `seed` de `opcoes_fixas`; `selecao_alvo` inexistente é erro.
- Padrões de `SaveOptions`: sem override de VAR, `caos = 0`, `autosave_dias = 7`.
- Novo `StadiumId`; `Setor`, `Cores` e `Uniforme` passaram para o core (reexportados pelo schema do pack).
- Save desta story: só `postcard(SimState)` + LZ4 com tamanho prefixado e limite de 256 MiB; cabeçalho, versão, conferência de hash e escrita atômica ficam na Story 1.6.
- CLI usa `Box<dyn Error>` (padrão existente) em vez de `anyhow`.

## Spec Change Log

## Review Triage Log

### 2026-11-29 — Review pass
- verdicts: 42 findings — high 0, medium 17, low 22, false 3, maybe-false 0
- findings:
  - `[medium]` `[defer]` decode sem integridade referencial — Story 1.6.
  - `[low]` `[defer]` Alocação de 256 MiB a partir de 4 bytes — Story 1.6.
  - `[medium]` `[patch]` --out igual a --pack — Recusado.
  - `[low]` `[reject]` Save existente sobrescrito sem aviso — Comportamento usual de --out; recusar exige nova flag.
  - `[low]` `[reject]` Valor de flag começando com -- — Improvável; exige nova validação.
  - `[low]` `[reject]` Seleção-alvo inválida reportada como erro de pack — A CLI nunca define seleção-alvo.
  - `[low]` `[defer]` Reexportações do engine — Story 6.1.
  - `[low]` `[patch]` Sobrescrita de seed e pack_id sem teste — Teste adicionado.
  - `[medium]` `[patch]` Teste de exclusão do pack vazio — Substituído por teste de ponta a ponta na CLI.
  - `[medium]` `[patch]` world_embeds_the_pack só conta — Valores literais comparados.
  - `[medium]` `[patch]` Valores não padrão sem ida e volta — Teste de opções.
  - `[low]` `[patch]` Faixa de moral frouxa — 50..=70 e valores distintos.
  - `[low]` `[reject]` Teste de tempo em debug pode oscilar — Folga grande; mover exige passo de CI.
  - `[low]` `[patch]` Erro de seleção sem correspondência específica — Teste exige NotFound 999.
  - `[medium]` `[patch]` Ramos de decode sem teste — Casos adicionados.
  - `[low]` `[patch]` Argumentos inválidos da CLI sem teste — Casos adicionados.
  - `[low]` `[defer]` Competition duplica o id textual — Decisão de formato.
  - `[low]` `[reject]` Numeração de estádios fora de index e ramo inalcançável — Sem efeito observável.
  - `[medium]` `[patch]` --out igual a --pack — Recusado.
  - `[low]` `[defer]` Save existente destruído — Story 1.6.
  - `[low]` `[defer]` Escrita parcial — Story 1.6.
  - `[low]` `[reject]` Flag como valor — Improvável.
  - `[medium]` `[defer]` Referências penduradas no load — Story 1.6.
  - `[low]` `[defer]` Chaves repetidas em mapas do save — Story 1.6.
  - `[medium]` `[patch]` Arquivo escrito pela CLI nunca aberto — Teste carrega o save.
  - `[medium]` `[patch]` Seed omitida não verificada como aleatória — Duas execuções diferem.
  - `[medium]` `[patch]` Mapeamento pack para World sem valores — Valores literais comparados.
  - `[medium]` `[patch]` modo, seleção e opções padrão sem teste — Teste adicionado.
  - `[low]` `[patch]` Moral não fixada — Asserção apertada.
  - `[medium]` `[patch]` Ramos de decode sem teste — Casos adicionados.
  - `[low]` `[defer]` Sem content_hash dourado — Story 1.6.
  - `[medium]` `[patch]` --out igual a --pack — Recusado.
  - `[low]` `[patch]` Seeds distintas não testadas na CLI — Coberto pelo teste de duas execuções.
  - `[medium]` `[patch]` Exclusão do pack não testada pela CLI — Teste adicionado.
  - `[false]` `[reject]` CLI usa Box<dyn Error> em vez de anyhow — A matriz aceita EngineError ou erro claro; o comportamento é atendido.
  - `[low]` `[reject]` Erro de seleção pelo tipo de pack — A CLI não o alcança.
  - `[low]` `[reject]` Limite de 3 s só no engine em debug — Verificado em release nesta execução; exige passo de CI.
  - `[medium]` `[patch]` Testes de incorporação fracos — Valores literais comparados.
  - `[false]` `[reject]` getrandom transitivo não verificado — Nenhuma dependência transitiva hoje; a regra é sobre chamar getrandom.
  - `[low]` `[defer]` Sem guarda para atributos serde proibidos — Story 1.6.
  - `[false]` `[reject]` new_game sobrescreve seed e pack_id — A assinatura é fixada pela intenção e o comportamento está documentado e testado.
  - `[medium]` `[patch]` --out igual a --pack sobrescreve — Recusado.

## Design Notes

`content_hash` é calculado exclusivamente sobre os bytes `postcard` de `SimState` (sem metadados voláteis de arquivo), garantindo que criar, salvar e recarregar o mundo preserve exatamente o mesmo resumo criptográfico de 32 bytes.

```rust
pub fn new_game(
    pack_bytes: &[u8],
    seed: u64,
    opcoes_fixas: FixedSaveOptions,
) -> Result<GameSession, EngineError> {
    let sim_state = uaifoot_pack::instantiate_sim_state(pack_bytes, seed, opcoes_fixas)?;
    Ok(GameSession::from_sim_state(sim_state))
}
```

## Verification

**Commands:**
- `cargo test --workspace` -- expected: testes de `new_game`, igualdade/divergência de `content_hash` e recarga sem `.uaipack` passam (exit 0)
- `cargo build --release -p uaifoot-cli && ./target/release/uaifoot new --pack target/sample.uaipack --out target/test.uaifoot` -- expected: imprime a seed gerada, grava `target/test.uaifoot` e conclui em `<= 3 s` (exit 0)

## Auto Run Result

Status: done

**Resumo:** entidades, `World` e `SimState` no core, criação determinística do mundo a partir de pack e seed, serialização com `content_hash` e o comando `uaifoot new`.

**Arquivos:**
- `crates/core/src/entities/*`, `world.rs` — estado de domínio
- `crates/pack/src/loader.rs` — instanciação do `SimState`
- `crates/save/src/*` — codificação e hash
- `crates/engine/src/*` — `GameSession`, `new_game`, `load`, `save`
- `crates/cli/src/cmd_sim.rs`, `main.rs`, testes — comando `new`
- `Cargo.toml`, `Cargo.lock`, `tests/architecture_lints.rs` — getrandom só no host

**Revisão:** 10 correções enviadas (nenhuma high); itens adiados na lista `deferred`. Rejeitados:
  - Save existente sobrescrito sem aviso — Comportamento usual de --out; recusar exige nova flag.
  - Valor de flag começando com -- — Improvável; exige nova validação.
  - Seleção-alvo inválida reportada como erro de pack — A CLI nunca define seleção-alvo.
  - Teste de tempo em debug pode oscilar — Folga grande; mover exige passo de CI.
  - Numeração de estádios fora de index e ramo inalcançável — Sem efeito observável.
  - Flag como valor — Improvável.
  - CLI usa Box<dyn Error> em vez de anyhow — A matriz aceita EngineError ou erro claro; o comportamento é atendido.
  - Erro de seleção pelo tipo de pack — A CLI não o alcança.
  - Limite de 3 s só no engine em debug — Verificado em release nesta execução; exige passo de CI.
  - getrandom transitivo não verificado — Nenhuma dependência transitiva hoje; a regra é sobre chamar getrandom.
  - new_game sobrescreve seed e pack_id — A assinatura é fixada pela intenção e o comportamento está documentado e testado.

**Revisão de acompanhamento recomendada: sim.** A recusa de `--out` igual a `--pack` não detecta hard link e não passou por revisão independente.

**Verificação:** fmt, clippy, `cargo test --locked --workspace`, `cargo deny check`, build release e `uaifoot new` saíram com exit 0, no Linux.

**Riscos residuais:** o load não valida referências até a Story 1.6; Windows e CI não executados.
