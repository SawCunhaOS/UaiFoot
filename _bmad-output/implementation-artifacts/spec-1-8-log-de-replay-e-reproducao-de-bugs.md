---
title: "Story 1.8: Log de replay e reprodução de bugs"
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

**Problem:** Sem registro determinístico das entradas aplicadas após um autosave e um executor dedicado, falhas reportadas em campo não podem ser reproduzidas bit a bit para diagnóstico.

**Approach:** Gravar entradas mutantes carimbadas com `(data, etapa, minuto)` fora do `SimState` no `.uaifoot` e implementar `uaifoot replay <save>` na CLI com `tracing` rotativo e `anyhow`.

## Boundaries & Constraints

**Always:** O log registra somente entradas mutantes (`Send(UserCommand)`, `Advance`; `MatchStep(until)` será adicionado na Story 7.5) acumuladas desde o último autosave, fora do `SimState` para preservar `content_hash = blake3(postcard(SimState))` (`AD-3`, `AD-4`). Serialização usa `postcard` + `lz4_flex` sem `HashMap` ou atributos proibidos. Libs usam `thiserror`; apenas a CLI usa `anyhow` e `tracing` rotativo.

**Never:** Incluir o log dentro de `SimState`, registrar leituras de `view` no log de replay, usar `unwrap`/`expect`/`panic` em libs ou violar limites de grafo de dependências (`AD-1`).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Entradas mutantes após autosave | Chamadas `send` e `advance` na sessão | Entradas `Send(UserCommand)` e `Advance` anexadas ao log com `(data, etapa, minuto)` | N/A |
| Gravação do `.uaifoot` | Save gerado após interações | Log serializado fora do `SimState`; `content_hash` reflete apenas `SimState` | N/A |
| Execução de `uaifoot replay` | Autosave válido com `ReplayLog` anexado | Carrega estado base, reaplica entradas em ordem e imprime hash igual ao original | N/A |
| Arquivo ou log corrompido | Save truncado, `format_version` divergente ou entrada inválida | Falha sem pânico retornando erro claro via `thiserror`/`anyhow` | `SaveError` / exit != 0 |

</frozen-after-approval>

## Code Map

- `crates/save/src/replay.rs` -- `ReplayLog`, `ReplayEntry` (`Send(UserCommand)`, `Advance`) e carimbo `ReplayStamp { data, etapa, minuto }`
- `crates/save/src/format.rs` -- envelope `.uaifoot` serializando `SaveHeader`, `SimState` e `ReplayLog` separado via `postcard` + `lz4_flex`
- `crates/engine/src/session.rs` -- captura de entradas em `send`/`advance`, truncagem ao rodar autosave e método `replay_entries`
- `crates/cli/src/main.rs` -- inicialização de `tracing` com arquivo rotativo e roteamento do subcomando `replay`
- `crates/cli/src/cmd_replay.rs` -- implementação de `uaifoot replay <save>` com `anyhow::Result` e impressão do `content_hash`
- `tests/golden_save.rs` -- verificação de reprodução exata do `content_hash` após `load` e reaplicação do log

## Tasks & Acceptance

**Execution:**
- [ ] `crates/save/src/replay.rs` -- modelar `ReplayStamp` e `ReplayEntry` (`Send`, `Advance`) sem `tag`/`flatten` serde -- garantir compatibilidade `postcard`
- [ ] `crates/save/src/format.rs` -- persistir `ReplayLog` no `.uaifoot` fora de `SimState` -- manter `content_hash` independente do log
- [ ] `crates/engine/src/session.rs` -- registrar `Send`/`Advance` carimbados desde o último autosave e expor executor de replay -- reproduzir estado idêntico
- [ ] `crates/cli/src/cmd_replay.rs` -- implementar `uaifoot replay <save>` usando `anyhow` e `tracing` rotativo em `main.rs` -- habilitar reprodução em linha de comando
- [ ] `tests/golden_save.rs` -- comparar `content_hash` da execução direta contra carregamento de autosave + `replay` -- comprovar determinismo NFR-8

**Acceptance Criteria:**
- Given um save, when o engine recebe entradas mutantes (`Send(UserCommand)`, `Advance`), then cada entrada é carimbada com `(data, etapa, minuto)` desde o último autosave e serializada no `.uaifoot` fora do `SimState`.
- Given um autosave com log, when `uaifoot replay <save>` executa, then carrega o save, reaplica o log e imprime `content_hash` idêntico ao original, com `tracing` rotativo e `anyhow` restrito ao host.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Manter `ReplayLog` fora do `SimState` garante que duas sessões no mesmo estado lógico compartilhem exatamente o mesmo `content_hash` independentemente do histórico de replay embarcado. A entrada `MatchStep(until)` entrará no enum apenas na Story 7.5.

```rust
pub struct ReplayStamp { pub data: Date, pub etapa: Stage, pub minuto: u16 }
pub enum ReplayAction { Send(UserCommand), Advance }
pub struct ReplayEntry { pub stamp: ReplayStamp, pub action: ReplayAction }
pub struct ReplayLog { pub entries: Vec<ReplayEntry> }
```

## Verification

**Commands:**
- `cargo test -p uaifoot-save -p uaifoot-engine --test golden_save` -- expected: replay a partir do autosave produz `content_hash` bit a bit idêntico
- `cargo run -p uaifoot-cli -- replay <caminho_save>` -- expected: imprime o mesmo `content_hash` da sessão original e grava log `tracing` rotativo
