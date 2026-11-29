---
title: "Story 15.5: Migração de saves"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-15-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Evoluir o formato `.uaifoot` no marco `1.0.0` e em versões futuras sem uma cadeia segura de migração faria jogadores perderem carreiras antigas ou corromperem o arquivo original em caso de falha.

**Approach:** Implementar cadeia pura e determinística de migrações passo a passo (`vN → vN+1`) em `crates/save/src/migration.rs`, acoplada à gravação prévia de backup e escrita atômica nos hosts desktop (Tauri) e Web Worker (IndexedDB).

## Boundaries & Constraints

**Always:** Ler `SaveHeader` (`format_version`, `app_version`, `pack_id`, `seed`, `content_hash`) com `postcard = "=1.2.0"` (sem `tag`/`untagged`/`flatten`/`skip_serializing_if`) e `lz4_flex = "=0.14.0"`; executar cadeia sequencial `vN → vN+1` até a versão atual recalculando `content_hash = blake3(postcard(SimState))`; criar backup do arquivo original antes de gravar o migrado atomicamente (`sync_all` + `rename` no desktop; transação IndexedDB + Web Locks no Worker); abortar escrita e preservar original intacto em qualquer erro; testar cada degrau `vN → vN+1` e cobrir com `tests/golden_save.rs`.

**Never:** Pular versões na migração; sobrescrever o save original antes de concluir backup e validação do novo payload; usar `unwrap`, `expect`, `panic` ou `HashMap`; aceitar saves com `format_version` futuro desconhecido sem erro claro.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Save na versão atual | `format_version == CURRENT_FORMAT_VERSION` | Carrega diretamente validando `content_hash` sem migrar nem duplicar backup | `SaveError::HashInvalido` se corrompido |
| Save de versão anterior | `format_version < CURRENT_FORMAT_VERSION` | Host salva backup (`.bak`), cadeia executa `vN → vN+1`, valida e grava save migrado | N/A |
| Falha no meio da migração | Payload truncado ou erro no passo `vK → vK+1` | Aborta antes da escrita atômica; arquivo original permanece intacto | `SaveError::MigracaoFalhou { from, to }` + mensagem clara |
| Versão futura não suportada | `format_version > CURRENT_FORMAT_VERSION` | Recusa carregamento sem tentar migrar nem alterar o arquivo | `SaveError::VersaoFutura { found, max }` |

</frozen-after-approval>

## Code Map

- `crates/save/src/{format.rs, migration.rs, error.rs}` -- `SaveHeader`, `CURRENT_FORMAT_VERSION`, cadeia `migrate_to_current` e passos puros `vN → vN+1`
- `crates/engine/src/session.rs` -- detecção de migração no `load` retornando `MigrationOutcome` (save migrado + aviso para backup)
- `app/src-tauri/src/io_thread.rs` -- backup atômico do `.uaifoot` original e persistência com `sync_all` + `rename`
- `app/ui/src/client/idbStorage.ts` -- backup em store/chave dedicada e escrita sob transação IndexedDB + Web Locks
- `app/ui/src/screens/saves/` -- feedback via `ToastBanner.tsx` informando migração realizada ou falha preservando original
- `tests/golden_save.rs` -- fixtures versionadas cobrindo cada degrau `vN → vN+1` e verificação de integridade

## Tasks & Acceptance

**Execution:**
- [ ] `crates/save/src/migration.rs` -- implementar registro sequencial de migrações puras `vN → vN+1` e recálculo de `content_hash` -- garantir evolução determinística e auditável
- [ ] `app/src-tauri/src/io_thread.rs` e `app/ui/src/client/idbStorage.ts` -- gravar backup do save original antes da escrita atômica do save migrado -- proteger o arquivo do usuário em falhas
- [ ] `app/ui/src/screens/saves/` e `app/ui/src/i18n/pt-BR/` -- exibir confirmação de backup/migração ou erro amigável mantendo original intacto -- dar transparência ao usuário
- [ ] `crates/save/tests/` e `tests/golden_save.rs` -- testar cada passo `vN → vN+1`, falha simulada preservando original e rejeição de versão futura -- assegurar cobertura total da cadeia

**Acceptance Criteria:**
- Given um save `.uaifoot` com `format_version` anterior carregado a partir do `1.0.0`, when o usuário abre o save, then o sistema grava backup do original e executa todas as migrações `vN → vN+1` (cada degrau coberto por teste automatizado) até a versão atual.
- Given uma falha durante qualquer etapa da migração ou versão incompatível, when o carregamento falha, then nenhuma escrita destrutiva ocorre, o arquivo original permanece intacto e uma mensagem clara em português é exibida.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Cada degrau `vN → vN+1` transforma DTOs versionados puros (`SimStateV1 -> SimStateV2`) sem tocar em I/O; o host recebe os bytes originais intactos até que `migrate_save` devolva o novo `Vec<u8>` já validado pelo `content_hash`.

```rust
pub fn migrate_bytes(raw: &[u8]) -> Result<MigratedSave, SaveError> {
    let mut header = read_header(raw)?;
    if header.format_version > CURRENT_FORMAT_VERSION {
        return Err(SaveError::UnsupportedFutureVersion(header.format_version));
    }
    // Executa passo a passo vN -> vN+1 até CURRENT_FORMAT_VERSION
    todo_step_loop(&mut header, raw)
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-save` -- expected: testes unitários de cada transição `vN → vN+1`, hash inválido e versão futura passam
- `cargo test --test golden_save` -- expected: fixture histórica migra até `1.0.0` e falha simulada preserva original byte a byte
