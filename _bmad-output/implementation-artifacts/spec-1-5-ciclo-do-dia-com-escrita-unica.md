---
title: "Story 1.5: Ciclo do dia com escrita única"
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

**Problem:** Após a criação do `World` na Story 1.4, o motor ainda não consegue avançar o calendário nem executar sistemas em paralelo sem risco de corrida de escrita ou divergência de ordem de aplicação entre 1 e N threads.

**Approach:** Implementar a arquitetura de escrita única em etapas-barreira (`System: Sync` emitindo `Vec<Command>` sobre `&World`, ordenação determinística por `OrderKey` e mutação exclusiva em `apply(&mut World, Command)`), o ciclo diário fixo, o helper `par_map_sorted` atrás da feature `parallel` e o subcomando `uaifoot sim` sobre `engine::run_until`.

## Boundaries & Constraints

**Always:** Manter determinismo bit a bit entre 1 e N threads; sistemas leem somente o snapshot imutável `&World` do início da etapa; toda escrita e alocação monotônica de IDs (`Command::Create { tmp: TmpRef(n) }`, nunca reutilizados) ocorre exclusivamente em `apply`; ordenação estável por `OrderKey = (Stage, tipo_comando, id_entidade, SystemTag, idx_emissao_local)` com `debug_assert!` em chave duplicada; acumuladores numéricos operam apenas por deltas com `checked_*` e saturação; domínio em português sem acento e zero `float`, `HashMap`, `unwrap` ou `unsafe`.

**Never:** Usar contadores atômicos para `seq` ou IDs na leitura paralela; mutar `World` fora de `apply`; ligar `rayon` sem a feature `parallel`; implementar lógica de partida, mercado, carreira ou virada além da estrutura desta story.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Avanço diário nominal (`1T` vs `8T`) | Save válido de `data/sample`, `uaifoot sim --days 60 --threads 1` e `--threads 8` | Ciclo executa estágios aplicáveis do dia, avança `Date` em 1 dia por passo e produz `content_hash` idêntico nos dois casos | N/A |
| Resolução de `TmpRef` em lote | Dois sistemas na mesma etapa emitem `Command::Create { tmp: TmpRef(0), .. }` seguidos de comandos referenciando `TmpRef(0)` | `apply` resolve cada `TmpRef` no escopo de `(SystemTag)` em ordem de `OrderKey`, alocando IDs monotônicos distintos sem colisão | `CoreError::TmpRefNaoResolvido` se referenciado antes da criação |
| Acumulador delta nos extremos | Comando de delta positivo ou negativo próximo a `i64::MAX` / `i64::MIN` ou `u32::MAX` | Valor satura nos limites representáveis sem overflow nem inversão de sinal | N/A (saturação determinística testada via `proptest`) |
| Cancelamento em `run_until` | `engine::run_until(ModoAvanco::AteData(alvo), cb)` recebe `ControlFlow::Break` no callback ao fim do dia K | Laço interrompe exatamente na fronteira atômica pós-dia K, preservando `World` íntegro e consistente | N/A |
| `OrderKey` duplicada na etapa | Dois comandos gerados com mesma tupla `(Stage, tipo, id_entidade, SystemTag, idx_local)` | Dispara `debug_assert!` em builds de teste/debug impedindo ambiguidade de ordenação | Falha imediata de asserção em debug/CI |

</frozen-after-approval>

## Code Map

- `crates/core/src/command.rs` -- `Stage`, `CommandKindTag`, `OrderKey`, `Command` (`Create { tmp: TmpRef }`, deltas) e `System: Sync`.
- `crates/core/src/events.rs` -- `GameEvent { date, minute, seq, priority, kind }`, `GameEventKind` e `EventPriority`.
- `crates/core/src/world.rs` -- fila de `UserCommand`, contadores monotônicos e tabela inspecionável de dono por campo.
- `crates/core/src/apply.rs` -- `apply(&mut World, Command)`, resolução `TmpRef -> Id` e deltas saturantes.
- `crates/core/src/parallel.rs` -- `par_map_sorted` com `#[cfg(feature = "parallel")]` (`rayon`) e fallback sequencial.
- `crates/core/src/cycle.rs` -- barreira `ComandosDoUsuario -> MatchDay -> PostMatch -> Market -> Club -> Career -> Aggregate -> DayReport -> MonthStart -> Virada`.
- `crates/engine/src/session.rs` -- `advance` (≤ 1 dia, `DiaFechado`) e `run_until(modo, progresso)` cancelável.
- `crates/cli/src/cmd_sim.rs` -- `uaifoot sim --save <arq> --days <n>|--until <data> [--threads <k>]`.

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/events.rs` -- criar `GameEvent`, `GameEventKind` e `EventPriority` com `seq` pós-barreira -- estruturar eventos do dia sem texto.
- [ ] `crates/core/src/command.rs` -- definir `Stage`, `OrderKey`, `Command`, `UserCommand` e `System: Sync` -- fixar contrato de leitura imutável.
- [ ] `crates/core/src/world.rs` -- registrar dono único de cada campo mutável (doc + função de teste) -- cumprir AD-2.
- [ ] `crates/core/src/apply.rs` -- implementar `apply` e `apply_stage_batch` com `TmpRef` monotônico e deltas saturantes -- concentrar toda escrita.
- [ ] `crates/core/src/parallel.rs` -- implementar `par_map_sorted` atrás da feature `parallel` -- isolar `rayon` mantendo paridade com `wasm32`.
- [ ] `crates/core/src/cycle.rs` -- implementar as 10 etapas-barreira com sort estável e `debug_assert!` de `OrderKey` única -- fechar ciclo atômico.
- [ ] `crates/engine/src/session.rs` -- implementar `send`, `advance` e `run_until` com progresso e cancelamento -- fachada síncrona AD-4.
- [ ] `crates/cli/src/cmd_sim.rs` -- expor `uaifoot sim` com `--days`, `--until` e `--threads` -- validar pela CLI.
- [ ] `tests/determinism.rs` -- testar `1` vs `8` threads em 60 dias, `TmpRef`, tabela de donos e `proptest` de saturação -- blindar AD-2 e AD-10.

**Acceptance Criteria:**
- Given a trait `System: Sync` que lê `&World` e devolve `Vec<Command>`, e `apply(&mut World, Command)` como único ponto de escrita, when uma etapa termina, then os comandos de todos os sistemas da etapa (lidos do snapshot do início dela) são ordenados com sort estável por `order_key = (etapa, tipo, id_entidade, SystemTag, idx_emissao_local)` e aplicados antes da próxima etapa, chave duplicada dispara `debug_assert`, e nenhum `seq` vem de contador compartilhado.
- Given o ciclo fixo `ComandosDoUsuario -> MatchDay -> PostMatch -> Market -> Club -> Career -> Aggregate -> DayReport -> MonthStart (dia 1) -> Virada (data do pack)`, when `engine.advance()` é chamado, then simula no máximo um dia e devolve `DiaFechado { eventos, autosave_devido }`, e `engine::run_until(modo, progresso)` atua como único laço multi-dia aceitando "até a data X", emitindo progresso e aceitando cancelamento entre dias.
- Given que só `apply` aloca IDs via `Command::Create { tmp: TmpRef(n) }`, when um lote cria entidades e as referencia na mesma etapa, then os `TmpRef` são resolvidos em ordem de `order_key` e IDs nunca são reutilizados.
- Given o helper `par_map_sorted` atrás da feature `parallel` (`rayon`, só nativo), when `uaifoot sim --days 60 --threads 1` e `--threads 8` rodam sobre o mesmo save, then os hashes finais são idênticos, um documento e teste listam o dono de cada campo mutável, e `proptest` confirma que comandos delta de acumuladores saturam em vez de estourar.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Cada sistema numera suas emissões locais (`0..n`) sobre `&World`; a barreira ordena `OrderKey`, valida unicidade e chama `apply_stage_batch` com `BTreeMap<(SystemTag, TmpRef), AllocatedId>` efêmero.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct OrderKey {
    pub stage: Stage,
    pub kind: CommandKindTag,
    pub entity_raw_id: u32,
    pub emitter: SystemTag,
    pub local_idx: u32,
}
```

## Verification

**Commands:**
- `cargo test --workspace --all-features` -- expected: testes unitários, `proptest` de deltas, donos e `tests/determinism.rs` aprovados.
- `cargo clippy --workspace --all-targets --all-features -- -D warnings` -- expected: zero warnings.
- `cargo run --release -p uaifoot-cli -- sim --days 60 --threads 1` e `--threads 8` -- expected: exit 0 com o mesmo `content_hash`.
