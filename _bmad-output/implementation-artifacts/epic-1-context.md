# Epic 1 Context: Mundo reproduzível pela seed

<!-- Compiled from planning artifacts. Edit freely. Regenerate with compile-epic-context if planning docs change. -->

## Goal

Entregar a fundação determinística do UaiFoot: workspace Rust com portões de CI, tipos base e RNG sem estado por árvore de seeds, leitura/validação `.uaipack` sobre `data/sample/`, criação de mundo autossuficiente pela CLI, ciclo diário com escrita única em etapas-barreira, persistência atômica `.uaifoot`, opções do save com autosave do motor, log de replay e execução `wasm32` em navegadores headless. Sustenta todos os épicos seguintes garantindo hash idêntico entre 1 e N threads e entre Linux, Windows e navegador.

## Stories

- Story 1.1: Workspace UaiFoot com portões de CI
- Story 1.2: Tipos base e RNG determinístico
- Story 1.3: Pack fictício e formato `.uaipack`
- Story 1.4: Novo jogo a partir de pack e seed
- Story 1.5: Ciclo do dia com escrita única
- Story 1.6: Salvar e carregar `.uaifoot`
- Story 1.7: Opções ajustáveis do save e autosave
- Story 1.8: Log de replay e reprodução de bugs
- Story 1.9: Determinismo também no navegador

## Requirements & Constraints

- **Determinismo bit a bit:** mesma seed, pack e entradas produzem `content_hash` idêntico em 1 ou N threads, Linux, Windows e WebAssembly (Chrome/Firefox headless), simulando direto ou salvando, carregando e continuando. Vence qualquer otimização.
- **Mundo autossuficiente e tempo:** `new_game` embute no `World` regras, competições (todas as faixas de validade), calendário, cores/uniformes e `origem: Option<Slug>`; nenhum código lê pack depois. Seed omitida vem de `getrandom` (`u64`) e é impressa. Criar jogo do pack fictício leva ≤ 3 s em release no desktop.
- **Pack fictício e entrada não confiável:** só `data/sample/` entra no Git (nomes inventados, ≥ 1 país, ≥ 8 clubes com ≥ 23 profissionais — 3 GOL, 8 DEF, 7 MEI, 5 ATA — + 7 juniores, técnicos, árbitros, cores, `RuleSet` mínimo e calendário vazio); `data/generated/` é ignorado. Packs e saves validam limite descomprimido, versão de formato/schema e integridade/unicidade de IDs, falhando sem pânico.
- **Persistência atômica e versionamento `0.x`:** escrita nativa usa temporário + `sync_all` + `rename` preservando o save anterior. Nos `0.x`, `format_version` divergente é recusado com erro claro (migrações entram no `1.0.0`).
- **Configurações e autosave:** opções fixas (pack, seed, modo, seleção-alvo) são imutáveis; ajustáveis (VAR por competição, caos inteiro, interrupções, frequência de autosave em dias) mudam só por `UserCommand::DefinirOpcao`; globais ficam no host (nunca lidas pelo core). O motor sinaliza `autosave_devido` quando `dias_desde_autosave >= N`; a CLI mantém os 2 últimos autosaves.
- **Replay, offline e nomenclatura:** saves guardam fora do `SimState` o log mutante desde o último autosave para `uaifoot replay` reproduzir o hash exato. Jogo 100% offline, CLI `uaifoot` só ferramental e identificador "prancheta" banido.

## Technical Decisions

- **Camadas e grafo fechado:** *functional core / imperative shell* em Rust `1.100.1` (`edition = "2024"`, alvos Linux/Windows/`wasm32-unknown-unknown`). Crates: `uaifoot-rules` (`crates/rules`, serde puro), `uaifoot-core` (`crates/core` → `rules`), `uaifoot-pack` (`crates/pack` → `core`, `rules`), `uaifoot-save` (`crates/save` → `core`), `uaifoot-engine` (`crates/engine` → `core`, `pack`, `save`), `uaifoot-cli` (`crates/cli`, binário `uaifoot` → `engine`), `uaifoot-web` (`crates/web` → `engine`) e `data-builder` (`crates/data-builder` → `pack`).
- **Lints e versões exatas:** `unsafe_code = "forbid"` e `deny` para `unwrap_used`, `expect_used`, `panic`, `todo`, `dbg_macro`, `print_stdout` em libs. `clippy.toml` + `tests/architecture_lints.rs` negam em `core` floats (`float_arithmetic`, `float_cmp`), `std::{fs,net,time,thread}`, `Rc`, `RefCell`, `Mutex`, `RwLock`, `Instant`, `SystemTime`, `rand::{thread_rng,rng}`, e banem `HashMap`, `HashSet`, `hashbrown`, `ahash` em `core/pack/save/engine` (usar `BTreeMap`, `IndexMap`, `Vec`). Pins `=`: `postcard = "=1.2.0"`, `lz4_flex = "=0.14.0"`, `ron = "=0.12.3"`, `wasm-bindgen = "=0.2.130"`, `rand_chacha`, `blake3`. `thiserror` nas libs; `anyhow` e `tracing` rotativo nos hosts.
- **Base e RNG (`crates/core/src/{ids,arena,names,types,rng}.rs`):** newtypes `u32` (`PlayerId`, `ClubId`, `CoachId`, `CompetitionId`, `MatchId`, `NationId`, `RefereeId`, `ContractId`, `InboxItemId`, `TmpRef`), `Arena<Id, T>` sem referências cruzadas, `NameTable`/`NameId`, `Money(i64)` em centavos (`checked_*`/saturação), `Date`, `FixedSaveOptions` e `SaveOptions`. `SeedTree::stream(seed, SystemTag, proposito, data, id[, minuto]) -> ChaCha8` usa SplitMix64 encadeado + `from_seed`, amostragem inteira (`below(n)`, pontos-base) sem `gen_range`, `SystemTag` sem renumeração e vetor dourado. Domínio em português sem acento; infraestrutura em inglês.
- **Escrita única e ciclo (`crates/core/src/{world,command,apply,cycle,events,parallel}.rs`, `crates/engine/src/session.rs`):** `System: Sync` lê `&World` da etapa e emite `Vec<Command>`. Só `apply(&mut World, Command)` muta estado e aloca IDs monotônicos nunca reutilizados (`Command::Create { tmp: TmpRef(n) }`), após sort estável por `OrderKey = (Stage, tipo, id_entidade, SystemTag, idx_local)` (`debug_assert` em duplicata). Ciclo fixo: `ComandosDoUsuario → MatchDay → PostMatch → Market → Club → Career → Aggregate → DayReport → MonthStart (dia 1) → Virada (data do pack)`, dono único por campo e deltas saturantes (`proptest`). Paralelismo nativo via `par_map_sorted` (`rayon`, feature `parallel`). `engine` síncrono: `new_game`, `load`, `send`, `advance`, `run_until`, `save`.
- **Formatos e Web (`crates/pack`, `crates/save`, `crates/web`):** `pack` (`manifest,archive,schema,validate,loader,writer`) gera `.uaipack` (tar sem compressão ordenado lexicograficamente, `.ron`/`.json` nomeados por `id`, `manifest.ron` com `schema_version` e `pack_id = <nome>@<data>+<blake3>`) alocando IDs em ordem do `id` textual via `BTreeMap`. `save` (`format,replay,migration`) grava `SaveHeader` + `SimState` + log (`Send(UserCommand) | Advance`, carimbados `(data, etapa, minuto)`) em `postcard` + `lz4_flex`, `content_hash = blake3(postcard(SimState))`, sem `tag`/`untagged`/`flatten`/`skip_serializing_if`, reconstruindo índices no `load` (`tests/golden_save.rs`). CI `wasm` compila `-p uaifoot-web` (`crates/web/src/{lib,panic_guard,log_buffer}.rs`, sem `--workspace` nem `parallel`) e roda `tests/determinism.rs` / `wasm-bindgen-test`.

## Cross-Story Dependencies

- **Ordem interna (`1.1` → `1.9`):** `1.1` funda workspace, lints e CI. `1.2` entrega primitivos e `SeedTree` para `1.3` e `1.5`. `1.3` cria `data/sample/` e `.uaipack` (`cmd_validate.rs`), destravando `1.4` (`new_game`). Sobre `1.4`, `1.5` constrói `Command`/`apply`, ciclo, `run_until` e `par_map_sorted` (`cmd_sim.rs`), e `1.6` entrega `.uaifoot` e save dourado. `1.7` usa `1.5`+`1.6` para `DefinirOpcao` e autosave; `1.8` estende `1.6`+`1.7` com log e `cmd_replay.rs`; `1.9` integra `1.1..1.8` em `uaifoot-web` validando hash idêntico em Linux (1×N), Windows e WASM.
- **Interfaces externas:** `new_game` receberá a ficha do técnico em Story 4.1; ciclo diário e log (`MatchStep(until)` em Story 7.5) acoplarão competições, partida ao vivo, UI (`GameClient` JSON/`specta`), mundo vivo (`0.2`), mercado (`0.3`), clube (`0.4`) e continentais (`0.5`).
