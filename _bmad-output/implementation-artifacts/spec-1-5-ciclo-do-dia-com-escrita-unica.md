---
title: "Story 1.5: Ciclo do dia com escrita única"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
baseline_revision: '99f9fa604489ca7ee9fb9931e581246df4bc18ae'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-1-context.md'
deferred:
  - summary: >-
      A tabela de donos é documental: `apply_stage_batch` não recusa escrita fora da etapa dona e os campos do `World` são públicos.
    evidence: |-
      Um sistema em qualquer etapa pode escrever moral ou capacidade; só AdvanceDate é barrado.
    location: >-
      crates/core/src/apply.rs
    severity: low
  - summary: >-
      Saves anteriores não abrem e não há versão de formato nem validação de contadores, fila e virada no load.
    evidence: |-
      O layout do SimState mudou; versão e checagens entram na Story 1.6.
    location: >-
      crates/save/src/format.rs
    severity: medium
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
- [x] `crates/core/src/events.rs` -- criar `GameEvent`, `GameEventKind` e `EventPriority` com `seq` pós-barreira -- estruturar eventos do dia sem texto.
- [x] `crates/core/src/command.rs` -- definir `Stage`, `OrderKey`, `Command`, `UserCommand` e `System: Sync` -- fixar contrato de leitura imutável.
- [x] `crates/core/src/world.rs` -- registrar dono único de cada campo mutável (doc + função de teste) -- cumprir AD-2.
- [x] `crates/core/src/apply.rs` -- implementar `apply` e `apply_stage_batch` com `TmpRef` monotônico e deltas saturantes -- concentrar toda escrita.
- [x] `crates/core/src/parallel.rs` -- implementar `par_map_sorted` atrás da feature `parallel` -- isolar `rayon` mantendo paridade com `wasm32`.
- [x] `crates/core/src/cycle.rs` -- implementar as 10 etapas-barreira com sort estável e `debug_assert!` de `OrderKey` única -- fechar ciclo atômico.
- [x] `crates/engine/src/session.rs` -- implementar `send`, `advance` e `run_until` com progresso e cancelamento -- fachada síncrona AD-4.
- [x] `crates/cli/src/cmd_sim.rs` -- expor `uaifoot sim` com `--days`, `--until` e `--threads` -- validar pela CLI.
- [x] `tests/determinism.rs` -- testar `1` vs `8` threads em 60 dias, `TmpRef`, tabela de donos e `proptest` de saturação -- blindar AD-2 e AD-10.

**Acceptance Criteria:**
- Given a trait `System: Sync` que lê `&World` e devolve `Vec<Command>`, e `apply(&mut World, Command)` como único ponto de escrita, when uma etapa termina, then os comandos de todos os sistemas da etapa (lidos do snapshot do início dela) são ordenados com sort estável por `order_key = (etapa, tipo, id_entidade, SystemTag, idx_emissao_local)` e aplicados antes da próxima etapa, chave duplicada dispara `debug_assert`, e nenhum `seq` vem de contador compartilhado.
- Given o ciclo fixo `ComandosDoUsuario -> MatchDay -> PostMatch -> Market -> Club -> Career -> Aggregate -> DayReport -> MonthStart (dia 1) -> Virada (data do pack)`, when `engine.advance()` é chamado, then simula no máximo um dia e devolve `DiaFechado { eventos, autosave_devido }`, e `engine::run_until(modo, progresso)` atua como único laço multi-dia aceitando "até a data X", emitindo progresso e aceitando cancelamento entre dias.
- Given que só `apply` aloca IDs via `Command::Create { tmp: TmpRef(n) }`, when um lote cria entidades e as referencia na mesma etapa, then os `TmpRef` são resolvidos em ordem de `order_key` e IDs nunca são reutilizados.
- Given o helper `par_map_sorted` atrás da feature `parallel` (`rayon`, só nativo), when `uaifoot sim --days 60 --threads 1` e `--threads 8` rodam sobre o mesmo save, then os hashes finais são idênticos, um documento e teste listam o dono de cada campo mutável, e `proptest` confirma que comandos delta de acumuladores saturam em vez de estourar.

## Implementation Notes

- `IdCounters` saiu de `SimState` para `World.ids` (so assim `apply(&mut World, ..)` aloca IDs) e `World` ganhou `comandos_do_usuario`; saves da Story 1.4 nao abrem mais (sem `format_version` ate a 1.6).
- `Calendario.virada: Option<DiaDoAno>` e a "data do pack"; `data/sample` usa 31/12, o que muda o `pack_id` do sample.
- `UserCommand` so tem `Registrar { codigo }` ate a `DefinirOpcao` (1.7); `autosave_devido` e sempre `false` ate la.
- `sim` exige `--save` (como no Code Map; os comandos de Verification o omitem) e nao regrava o save.
- `advance` copia o `World` para o dia ser atomico em caso de erro.
- A tabela de donos e documental e testada; `apply_stage_batch` nao recusa comando emitido fora da etapa dona.

## Spec Change Log

## Review Triage Log

### 2026-11-29 — Review pass
- verdicts: 40 findings — high 0, medium 12, low 21, false 7, maybe-false 0
- findings:
  - `[medium]` `[patch]` Comparação 1 x 8 threads usa só sistemas triviais — O teste paralelo compara mundo, eventos e hash.
  - `[medium]` `[patch]` Ramo sequencial de par_map_sorted nunca compilado — Passos de CI e teste de ordem.
  - `[low]` `[reject]` Nada impede parallel no wasm — O build wasm do web não liga a feature; exige novo guard.
  - `[low]` `[reject]` Unicidade de OrderKey só em debug e tags não verificadas — A intenção pede debug_assert.
  - `[medium]` `[patch]` Sistema pode emitir AdvanceDate — Rejeitado em lotes de etapa.
  - `[medium]` `[patch]` Sem teste de salvar e continuar no meio — Teste adicionado.
  - `[medium]` `[patch]` Validação de virada sem teste — Casos adicionados.
  - `[low]` `[reject]` sim sem limite de dias nem progresso — Uso ferramental; exige novo comportamento.
  - `[low]` `[reject]` Erro no meio do sim sem data — Improvável; exige contexto novo.
  - `[low]` `[patch]` --until aceita formatos errados — Formato exato e casos.
  - `[low]` `[reject]` RAYON_NUM_THREADS contorna o teto — Configuração deliberada do usuário.
  - `[low]` `[reject]` Nome MAX_SAVE_BYTES — Sem efeito observável.
  - `[low]` `[defer]` Save antigo falha com erro opaco — Story 1.6.
  - `[medium]` `[defer]` Load não valida contadores nem virada — Story 1.6.
  - `[low]` `[patch]` Mensagem de TmpRef enganosa — Reescrita.
  - `[false]` `[reject]` calendario.ron e Cargo.lock fora do diff — Omitidos do diff de revisão de propósito; ambos entram no commit.
  - `[medium]` `[patch]` AdvanceDate por sistema — Rejeitado.
  - `[low]` `[defer]` Dono de campo não verificado — A intenção pede documento e teste.
  - `[low]` `[reject]` Mesma tag compartilha TmpRef — Não há sistemas com tag repetida na mesma etapa hoje; exige nova checagem.
  - `[false]` `[reject]` Chave duplicada em release segue a ordem de registro — A intenção define debug_assert para o caso.
  - `[low]` `[patch]` Create(Player) com moral fora da faixa — Moral limitada na criação.
  - `[low]` `[reject]` Teto de leitura menor que save incompressível — Inalcançável na prática.
  - `[low]` `[patch]` Datas malformadas aceitas — Formato exato.
  - `[low]` `[defer]` Layout mudou sem marcador de versão — Story 1.6.
  - `[medium]` `[patch]` Ramo sequencial sem teste — CI e teste.
  - `[medium]` `[patch]` Visibilidade entre etapas sem teste — Teste adicionado.
  - `[medium]` `[patch]` Criação de jogador e TmpRef nunca exercidos — Teste adicionado.
  - `[medium]` `[patch]` virada None e inválida sem teste — Casos adicionados.
  - `[low]` `[patch]` Prioridades de eventos não verificadas — Asserções adicionadas.
  - `[low]` `[patch]` Argumentos do sim sem teste — Casos adicionados.
  - `[low]` `[defer]` Dono de campo declarativo — Mesmo item adiado.
  - `[false]` `[reject]` calendario.ron ausente do patch — Está no commit.
  - `[medium]` `[patch]` Determinismo na CLI trivial e ramo sequencial sem CI — Testes e CI reforçados.
  - `[false]` `[reject]` Create ordenado antes das referências — É a ordem por OrderKey que a intenção define.
  - `[low]` `[reject]` debug_assert só em collect — A intenção pede apenas o debug_assert.
  - `[false]` `[reject]` Sem acumulador i64 — Não há acumulador i64 ainda; deltas extremos testados.
  - `[low]` `[defer]` Escrita só em apply por convenção — Mesmo item de donos.
  - `[false]` `[reject]` Cancelamento e avanço diário — Conforme a intenção.
  - `[false]` `[reject]` Comportamentos além do trecho citado — Previstos na arquitetura e no Code Map.
  - `[low]` `[reject]` Mistura de inglês e português — Segue os nomes de etapa do AD-2.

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

## Auto Run Result

Status: done

**Resumo:** escrita única em etapas-barreira (`System`, `Command`, `OrderKey`, `apply`), ciclo diário fixo, `par_map_sorted`, `engine::run_until` e o comando `uaifoot sim`.

**Arquivos:**
- `crates/core/src/{apply,command,cycle,events,parallel}.rs`, `world.rs` — ciclo e escrita
- `crates/engine/src/session.rs` — `send`, `advance`, `run_until`
- `crates/cli/src/cmd_sim.rs` — comando `sim`
- `crates/rules`, `crates/pack`, `data/sample/calendario.ron` — data de virada
- `tests/determinism.rs`, `.github/workflows/ci.yml`, manifestos

**Revisão:** 9 correções enviadas (nenhuma high); itens adiados na lista `deferred`. Rejeitados:
  - Nada impede parallel no wasm — O build wasm do web não liga a feature; exige novo guard.
  - Unicidade de OrderKey só em debug e tags não verificadas — A intenção pede debug_assert.
  - sim sem limite de dias nem progresso — Uso ferramental; exige novo comportamento.
  - Erro no meio do sim sem data — Improvável; exige contexto novo.
  - RAYON_NUM_THREADS contorna o teto — Configuração deliberada do usuário.
  - Nome MAX_SAVE_BYTES — Sem efeito observável.
  - calendario.ron e Cargo.lock fora do diff — Omitidos do diff de revisão de propósito; ambos entram no commit.
  - Mesma tag compartilha TmpRef — Não há sistemas com tag repetida na mesma etapa hoje; exige nova checagem.
  - Chave duplicada em release segue a ordem de registro — A intenção define debug_assert para o caso.
  - Teto de leitura menor que save incompressível — Inalcançável na prática.
  - calendario.ron ausente do patch — Está no commit.
  - Create ordenado antes das referências — É a ordem por OrderKey que a intenção define.
  - debug_assert só em collect — A intenção pede apenas o debug_assert.
  - Sem acumulador i64 — Não há acumulador i64 ainda; deltas extremos testados.
  - Cancelamento e avanço diário — Conforme a intenção.
  - Comportamentos além do trecho citado — Previstos na arquitetura e no Code Map.
  - Mistura de inglês e português — Segue os nomes de etapa do AD-2.

**Revisão de acompanhamento recomendada: sim.** A rejeição de `AdvanceDate` e a limitação de moral na criação não passaram por revisão independente.

**Verificação:** fmt, clippy (com e sem features), testes do workspace e do core sem `parallel`, `cargo deny`, build wasm, e `sim --save ... --days 60` com 1 e 8 threads (mesmo `content_hash`). O comando de Verification do spec omite `--save`, que é obrigatório; foi executado com ele.

**Riscos residuais:** saves da Story 1.4 não abrem; `advance` clona o mundo por dia; Windows e CI não executados.
