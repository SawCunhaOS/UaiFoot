---
title: "Story 1.4: Novo jogo a partir de pack e seed"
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
- [ ] `crates/core/src/entities/mod.rs` -- criar entidades iniciais (`player.rs`, `club.rs`, `coach.rs`, `referee.rs`, `nation.rs`, `stadium.rs`) contendo `origem: Option<Slug>`, cores/uniformes e dados inteiros serializáveis -- estruturar estado de domínio sem referências cruzadas
- [ ] `crates/core/src/world.rs` -- definir `IdCounters`, `World` (regras, competições com todas as faixas de validade, calendário, arenas e `NameTable`) e `SimState` -- concentrar todo estado persistente do save
- [ ] `crates/pack/src/loader.rs` -- implementar montagem de `SimState` a partir do pack validado e `seed`, sorteando variações iniciais com `SeedTree` (`SystemTag::GeracaoInicial`) e ajustando `IdCounters` -- tornar o mundo autossuficiente e sensível à seed
- [ ] `crates/save/src/format.rs` -- implementar `compute_content_hash(&SimState)` com `postcard` + `blake3` e serialização/leitura comprimida com `lz4_flex` em `crates/save/src/{lib.rs, error.rs}` -- viabilizar persistência determinística e inspeção de hash
- [ ] `crates/engine/src/session.rs` -- implementar `GameSession` e fachada `new_game(pack_bytes, seed, opcoes_fixas)`, `load` e `save` em `crates/engine/src/{lib.rs, error.rs}` -- expor API síncrona única aos hosts
- [ ] `crates/cli/src/cmd_sim.rs` -- implementar `uaifoot new --pack <arquivo> [--seed <n>] --out <save>` usando `getrandom` quando `--seed` for omitida e imprimindo seed e `content_hash`, registrando em `crates/cli/src/main.rs` -- disponibilizar criação reproduzível na CLI
- [ ] `crates/engine/src/lib.rs` -- adicionar testes cobrindo igualdade/diferença de `content_hash` por seed, carga após exclusão do `.uaipack` e tempo de execução -- comprovar autossuficiência e determinismo

**Acceptance Criteria:**
- Given um `.uaipack` válido e uma seed `u64`, when `uaifoot new --pack <arquivo> --seed <n> --out <save>` (via `engine::new_game(pack_bytes, seed, opcoes_fixas)`) roda, then o `World` embute regras, competições com todas as faixas de validade, calendário, cores e `origem: Option<Slug>` de cada entidade, `SimState` guarda os contadores de ID por tipo, duas criações com mesmo pack e seed têm o mesmo `content_hash` e seeds diferentes têm hashes diferentes.
- Given um save recém-criado, when o pack original é removido do disco e o save é carregado, then o mundo carrega normalmente com o mesmo `content_hash` sem que nenhum código leia o pack depois de `new_game`.
- Given a seed omitida no comando, when a CLI cria o jogo, then a seed `u64` vem do host (`getrandom`) e é impressa na saída para reprodução, e criar um save a partir do pack fictício leva `<= 3 s` em build release no desktop.

## Implementation Notes

## Spec Change Log

## Review Triage Log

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
