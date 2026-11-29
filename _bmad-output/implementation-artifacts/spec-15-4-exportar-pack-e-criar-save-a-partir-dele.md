---
title: "Story 15.4: Exportar pack e criar save a partir dele"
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

**Problem:** Editar um pack sem conseguir empacotá-lo no formato aberto oficial e iniciá-lo no assistente de novo jogo impede que as personalizações do usuário se transformem em carreiras jogáveis e verificáveis.

**Approach:** Implementar `crates/pack/src/writer.rs` para serializar o pack válido em tar não comprimido ordenado lexicograficamente com novo `pack_id = <nome>@<data>+<blake3>`, integrá-lo ao `GameClient.pack.export` e listá-lo na tela `screens/novo-jogo/`.

## Boundaries & Constraints

**Always:** Bloquear exportação se houver qualquer erro de `validate.rs`; gravar entradas em ordem lexicográfica (`.ron` via `ron = "=0.12.3"`, `.json`, PNG em `assets/escudos/<slug>.png`) em tar sem compressão; calcular novo `pack_id = <nome>@<data>+<blake3>` determinístico; salvar pack exportado no repositório local de packs do host (pasta do usuário no Tauri, IndexedDB no Web Worker) com escrita atômica; manter criação de novo jogo ≤ 3 s no desktop e uso de memória dentro dos limites.

**Never:** Permitir edição de saves `.uaifoot` existentes; aplicar alterações de um pack editado retroativamente em carreiras antigas; usar rede para registrar packs; usar `unwrap`, `HashMap` ou escrita não atômica.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Exportar pack válido | Sessão sem erros de validação | Grava `.uaipack` determinístico com novo `pack_id` e registra para novo jogo | N/A |
| Exportar pack inválido | Sessão com erro de elenco ou competição | Exportação recusada antes da escrita; UI foca lista de erros | `PackEditorError::ValidacaoPendente` |
| Novo jogo com pack editado | Usuário escolhe pack exportado em `screens/novo-jogo/` | `new_game` lê o pack, embute `World` com `pack_id` novo e cria save jogável | `ToastBanner` se arquivo ausente/corrompido |
| Simular 1 temporada | Teste de integração com pack editado | Cria save a partir do pack editado e simula 1 temporada completa sem erro | Falha no teste caso ocorra erro de calendário/regras |

</frozen-after-approval>

## Code Map

- `crates/pack/src/{writer.rs, manifest.rs, archive.rs}` -- serialização determinística de `.uaipack` e cálculo de `pack_id` via `blake3`
- `crates/engine/src/pack_editor.rs` -- comando `export` com validação completa antes de gerar bytes finais
- `app/src-tauri/src/io_thread.rs` e `app/ui/src/client/idbStorage.ts` -- gravação local e listagem de packs exportados para download/uso imediato
- `app/ui/src/screens/editor-pack/` e `app/ui/src/screens/novo-jogo/` -- botão exportar com `ConfirmDialog.tsx`/`ProgressModal.tsx` e seletor de packs disponíveis
- `tests/` -- teste de integração criando save de pack editado e simulando uma temporada completa sem erro

## Tasks & Acceptance

**Execution:**
- [ ] `crates/pack/src/writer.rs` -- implementar escrita tar determinística em ordem lexicográfica e recálculo de `pack_id` com `blake3` -- garantir saída aberta reproduzível
- [ ] `crates/engine/src/pack_editor.rs`, `app/src-tauri/src/` e `app/ui/src/client/` -- conectar `pack.export`, salvar localmente e oferecer download opcional do `.uaipack` -- manter paridade desktop e web
- [ ] `app/ui/src/screens/novo-jogo/` -- listar packs instalados + editados mostrando `pack_id` e `fonte` -- disponibilizar o pack exportado no assistente de novo jogo
- [ ] `tests/` -- adicionar teste que edita `data/sample`, exporta `.uaipack`, cria save via engine e simula 1 temporada completa -- provar jogabilidade ponta a ponta

**Acceptance Criteria:**
- Given um pack editado válido no editor, when o usuário aciona exportar, then um `.uaipack` no formato aberto é gerado com novo `pack_id` e passa a aparecer como opção no assistente de novo jogo (`screens/novo-jogo/`).
- Given um save criado a partir de um pack editado por teste automatizado, when uma temporada completa é simulada, then todo o ciclo anual executa sem erro e com determinismo preservado.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O `writer.rs` ordena todas as chaves no `BTreeMap` antes de emitir o cabeçalho tar e calcula o hash `blake3` sobre o conteúdo canônico sem o campo `pack_id` antes de gravar `manifest.ron`, tornando o `pack_id` e os bytes finais 100% determinísticos.

```rust
pub struct ExportResult {
    pub pack_id: String,
    pub byte_len: u64,
    pub bytes: Vec<u8>,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-pack -- writer` -- expected: exportação tar determinística e validação `pack validate` no arquivo gerado passam
- `cargo test --test edited_pack_season` -- expected: save criado de pack editado simula 1 temporada completa sem erro
