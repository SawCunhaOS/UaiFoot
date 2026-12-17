---
title: "Story 16.2: Gerenciador de saves dedicado (Carregar, importar e exportar)"
type: 'feature'
created: '2026-12-01'
status: 'done'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-16-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Jogadores que mantêm várias carreiras (clubes diferentes, packs diferentes ou backups de temporadas) precisam de uma tela dedicada para encontrar, carregar, importar, exportar e limpar saves com segurança.

**Approach:** Consolidar a tela `screens/saves/` acessível pela tela inicial (**Carregar jogo**) e pelo menu de gestão, com busca/filtro, visualização de metadados, importação/exportação `.uaifoot` validada como entrada não confiável e exclusão protegida por confirmação.

## Boundaries & Constraints

**Always:** Tratar todo `.uaifoot` importado como entrada não confiável (teto de tamanho, checksum `blake3`, `format_version`, sem `unwrap`/`panic`); exigir `ConfirmDialog` com nome, clube e data do save antes de excluir; usar escrita atômica (desktop: temporário + `sync_all` + `rename`; web: transação única IndexedDB com Web Lock); garantir paridade entre Tauri e Web Worker e acessibilidade AA em `1366×768`.

**Never:** Sobrescrever um save existente silenciosamente ao importar um arquivo com mesmo nome; expor caminhos absolutos sensíveis fora da pasta autorizada do host; bloquear a thread da UI durante compressão/descompressão LZ4.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Filtrar e carregar save | Texto de busca (clube/técnico/pack) + clique em Carregar | Filtra lista em tempo real e carrega o save selecionado no engine | `ToastBanner` se arquivo ausente |
| Importar `.uaifoot` válido | Arquivo selecionado no diálogo/upload | Valida header/hash, copia para o repositório local (renomeando se colidir) e destaca na lista | `ToastBanner` de sucesso |
| Importar `.uaifoot` inválido/corrompido | Bytes truncados, hash inválido ou versão incompatível | Rejeita antes de gravar no repositório local; lista permanece intacta | Erro estruturado traduzido em `pt-BR` |
| Exportar e excluir save | Clique em Exportar / Excluir | Exporta `.uaifoot` intacto; Excluir exige `ConfirmDialog` e remove do storage | Cancela sem efeito no `Esc` |

</frozen-after-approval>

## Code Map

- `crates/save/src/format.rs` -- validação de `SaveHeader`, teto de tamanho e `content_hash` (`blake3`)
- `app/src-tauri/src/{commands.rs, io_thread.rs}` -- listagem, importação, exportação e remoção atômica na pasta de saves
- `app/ui/src/client/{GameClient.ts, TauriClient.ts, WorkerClient.ts, idbStorage.ts}` -- operações `saves.{list, load, import, export, delete}`
- `app/ui/src/screens/saves/` -- tabela/lista pesquisável com `ClubCrest.tsx`, badges de autosave, `ConfirmDialog.tsx` e `ToastBanner.tsx`

## Tasks & Acceptance

**Execution:**
- [ ] `app/src-tauri/src/` e `app/ui/src/client/` -- completar e padronizar `saves.{list, load, import, export, delete}` com prevenção de colisão de nome na importação -- paridade desktop e web
- [ ] `app/ui/src/screens/saves/` -- implementar busca, filtros (todos / manuais / autosaves), ações por linha (Carregar, Exportar, Excluir) e botão Importar `.uaifoot` -- experiência completa de gestão de saves
- [ ] `crates/save/tests/` e `app/ui/src/__tests__/` -- testar importação válida, corrompida, versão incompatível e exclusão confirmada -- garantir segurança contra arquivos malformados

**Acceptance Criteria:**
- Given vários saves e autosaves armazenados, when o usuário abre **Carregar jogo**, then consegue filtrar por nome, clube, técnico ou pack, ver todos os metadados e carregar qualquer save compatível.
- Given um arquivo `.uaifoot` importado do disco, when é válido, then passa pela validação completa e fica disponível na lista; when é corrompido ou incompatível, then é rejeitado sem alterar os saves existentes e exibe mensagem clara em português.

## Implementation Notes

- O `app/` saiu em 16/12/2026; a tela é `game/src/screens/browse.rs::saves` (Bevy), com o mesmo arquivo no desktop (pasta) e na web (IndexedDB, `game/src/web.rs`).
- Já feito antes (frentes O, FU2 e FU3): busca por técnico, clube ou pack; escudo, temporada, data, pack, versão do formato e marca de autosave em cada linha; Carregar, Exportar (diálogo nativo no desktop, download na web), Importar validando como entrada não confiável (`save_files_are_untrusted`) e renomeando na colisão (`free_slot`: `-2`, `-3`...); Excluir com diálogo de nome, clube e data (Esc cancela).
- Fechamento (frente FE, 17/12/2026): filtro Todos / Manuais / Autosaves (`career::passa_filtro`); o save de outro formato aparece com a etiqueta "Outro formato" e o Carregar desabilitado com o motivo. Testes: `career::tests::filtro_dos_saves_separa_manuais_e_autosaves` e a jornada `jornadas::fe::saves_filtram_e_o_de_outro_formato_nao_abre` (pelos botões).

## Spec Change Log

## Review Triage Log

## Design Notes

O fluxo de importação no host valida os bytes via `uaifoot-save` antes de persistir no disco/IndexedDB; em caso de colisão de `slotId`, gera sufixo determinístico (`-2`, `-3`, ...) para nunca sobrescrever saves existentes sem consentimento explícito.

## Verification

**Commands:**
- `cargo test -p uaifoot-save` -- expected: validação de header, checksum e rejeição de arquivos corrompidos passam
- `pnpm --filter @uaifoot/ui test` -- expected: testes da tela `screens/saves/` (filtro, importação, exclusão) passam
