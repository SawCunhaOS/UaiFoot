---
title: "Story 6.12: Salvar e carregar no desktop"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-6-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O jogador desktop precisa gerenciar slots de carreira, autosaves e exportação/importação `.uaifoot` com escrita atômica e sem travar a simulação.

**Approach:** Executar compressão e gravação em `app/src-tauri/src/io_thread.rs` (temporário + `sync_all` + `rename`) fora de `engine_thread.rs`, com capabilities restritas e tela `app/ui/src/screens/saves/`.

## Boundaries & Constraints

**Always:**
- `io_thread.rs` grava em arquivo temporário, chama `sync_all` e aplica `rename` na pasta padrão de `directories` ou na pasta configurada em `settings.rs`.
- Manter rotação dos 2 últimos autosaves sem pausar o jogo (`≤ 2 s` carga no desktop).
- Validar qualquer `.uaifoot` importado como entrada não confiável em `uaifoot-save` (magic, limites, checksum `blake3`, `format_version`).
- `capabilities/default.json` libera apenas comandos do jogo, diálogo de arquivo e pasta de saves/config.

**Never:**
- Realizar I/O de disco dentro de `uaifoot-core`, `uaifoot-engine` ou `engine_thread.rs`.
- Excluir slot sem `ConfirmDialog.tsx` explícito.
- Entrar em pânico ou travar ao abrir save corrompido ou com `format_version` incompatível.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Salvar e rotacionar autosave | Slot nomeado ou gatilho de autosave no desktop | `engine_thread` clona/serializa estado; `io_thread` comprime e grava atômico mantendo 2 autosaves | Erro de disco retorna toast i18n sem perder sessão |
| Listar e excluir slot | Pasta com saves válidos e metadados | Lista mostra nome, clube, data do jogo, versão e pack; exclusão exige `ConfirmDialog` | Slot ilegível exibe item sinalizado sem quebrar lista |
| Versão incompatível | Arquivo `.uaifoot` com `format_version` diferente | Recusa abertura mantendo sessão atual intacta | Mensagem i18n clara de versão incompatível |
| Importar `.uaifoot` adulterado | Arquivo selecionado no diálogo com checksum inválido ou truncado | Validação rejeita bytes antes de instanciar `Session` | Erro tipado `SaveError` exibido em banner/toast |

</frozen-after-approval>

## Code Map

- `app/src-tauri/src/io_thread.rs` -- fila de escrita/leitura assíncrona, gravação atômica (`temp` + `sync_all` + `rename`), listagem de metadados e rotação de 2 autosaves
- `app/src-tauri/src/commands.rs` -- comandos Tauri `list_saves`, `save_slot`, `load_slot`, `delete_slot`, `export_save`, `import_save`
- `app/src-tauri/capabilities/default.json` -- permissões mínimas para comandos do jogo, `dialog` e escopo `fs` restrito à pasta de saves/config
- `app/ui/src/client/TauriClient.ts` -- implementação de `GameClient.saves` via `invoke`
- `app/ui/src/screens/saves/SavesScreen.tsx` -- lista de slots (nome, clube, data do jogo, versão, pack), salvar, carregar, exportar/importar e exclusão com `ConfirmDialog`

## Tasks & Acceptance

**Execution:**
- [ ] `app/src-tauri/src/io_thread.rs` -- implementar gravação atômica (temporário + `sync_all` + `rename`), leitura de cabeçalho para listagem rápida e retenção dos 2 últimos autosaves -- isolar disco da thread do motor
- [ ] `app/src-tauri/src/commands.rs` & `app/src-tauri/capabilities/default.json` -- expor comandos de save/export/import com diálogo nativo e restringir capabilities -- atender segurança desktop
- [ ] `app/ui/src/client/TauriClient.ts` & `app/ui/src/screens/saves/SavesScreen.tsx` -- conectar `GameClient.saves`, exibir metadados obrigatórios, confirmação ao excluir e erro claro para `format_version` diferente -- atender FR-20 e UX-DR40
- [ ] `app/src-tauri/src/io_thread.rs` (tests) & `app/ui/src/__tests__/saves.test.tsx` -- testar rotação de 2 autosaves, rejeição de `format_version` diferente, save corrompido e confirmação de exclusão -- validar resiliência

**Acceptance Criteria:**
- Given o host Tauri, when o usuário salva num slot, then a compressão e a gravação rodam fora da thread do engine (temporário + `sync_all` + `rename`) na pasta de `directories` ou na configurada, mantendo os 2 últimos autosaves.
- Given a lista de slots, when é exibida, then mostra nome, clube, data do jogo, versão e pack, e excluir pede confirmação.
- Given um save de `format_version` diferente, when o usuário tenta carregar, then vê mensagem clara de versão incompatível, sem travar.
- Given exportar e importar via diálogo de arquivo, when executados, then o `.uaifoot` é validado como entrada não confiável e `capabilities/default.json` libera só comandos do jogo, diálogo de arquivo e a pasta de saves/config.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O cabeçalho `SaveHeader` é lido isoladamente para popular a lista sem descomprimir todo o `SimState`, enquanto a validação completa com `blake3` ocorre na importação e carga.

```rust
pub struct SaveSlotMeta {
    pub id: String, pub name: String, pub club_name: String,
    pub game_date: Date, pub app_version: String, pub pack_id: String,
    pub format_version: u32, pub is_autosave: bool,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-desktop io_thread` -- expected: gravação atômica, rotação de 2 autosaves e recusa de `format_version` incompatível passam
- `pnpm --filter @uaifoot/ui test saves` -- expected: listagem, confirmação de exclusão e tratamento de erro passam
