---
title: "Story 15.1: Abrir um pack no editor"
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

**Problem:** Sem uma sessão de edição isolada e um canal unificado para abrir `.uaipack` com segurança, o usuário não consegue inspecionar clubes, elencos e competições no desktop nem no navegador sem arriscar travamentos ou pânicos com arquivos malformados.

**Approach:** Implementar o grupo `GameClient.pack` (`open`, `edit`, `view`, `export`) nos transportes Tauri e Web Worker, carregando o pack em `PackEditorSession` no engine com validação de entrada não confiável e Views paginadas/filtradas na rota `screens/editor-pack/`.

## Boundaries & Constraints

**Always:** Tratar todo `.uaipack` aberto como entrada não confiável com schema validado, teto de tamanho descomprimido e erro tipado sem `unwrap`/`expect`/`panic`; usar `BTreeMap`/`IndexMap`, `thiserror` nas crates, `anyhow` nos hosts; serializar DTOs com `camelCase`, enums adjacentes `type`/`data`, `u64` em string e `Money(i64)`; garantir navegação por teclado, alvos ≥ 36 px (44 px primários) e `1366×768` sem scroll horizontal em `pt-BR`.

**Never:** Alterar saves `.uaifoot` ou `crates/core` em tempo de edição; importar outra tela em `screens/editor-pack/`; usar `HashMap`/`HashSet`, `unsafe`, rede ou telemetria; executar parsing pesado na thread principal da UI.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Pack instalado válido | `pack.open({ source: 'installed', packId })` | Sessão aberta; Views paginadas listam clubes, jogadores e competições com busca | N/A |
| Pack importado por arquivo | Bytes `.uaipack` dentro do teto de tamanho | `archive.rs` extrai `BTreeMap<Caminho, Vec<u8>>`, valida schema e abre sessão | `PackError::TamanhoExcedido` ou `SchemaInvalido` + `ToastBanner` |
| Busca e paginação | `offset`, `limit`, `filtro`, `ordem` | Engine retorna fatia determinística ordenada lexicograficamente/por critério | `offset` fora do total retorna lista vazia |
| Arquivo corrompido ou truncado | Tar inválido, RON/JSON malformado ou PNG ausente | Sessão não é substituída; engine retorna erro estruturado sem pânico | `PackEditorError::ArquivoInvalido` mapeado via `i18n/pt-BR` |

</frozen-after-approval>

## Code Map

- `crates/pack/src/{archive.rs, schema.rs, loader.rs, error.rs}` -- leitura segura de `.uaipack`, teto de descompressão e erros tipados
- `crates/engine/src/{pack_editor.rs, dto.rs}` -- `PackEditorSession`, comandos e respostas JSON compatíveis com `specta`
- `crates/engine/src/views/pack_editor.rs` -- Views paginadas/filtradas de clubes, jogadores e competições
- `app/src-tauri/src/{commands.rs, engine_thread.rs, io_thread.rs}` -- roteamento desktop do protocolo `pack`
- `crates/web/src/lib.rs` e `app/ui/src/client/{GameClient.ts, TauriClient.ts, WorkerClient.ts, worker.ts, idbStorage.ts}` -- paridade Tauri e Worker Web
- `app/ui/src/screens/editor-pack/` e `app/ui/src/api/` -- casca com `PillTabs.tsx`, busca, `DataTable.tsx` e `bindings.ts`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/pack_editor.rs` e `crates/engine/src/views/pack_editor.rs` -- criar `PackEditorSession` e Views de busca paginada -- centralizar estado e consultas fora da UI
- [ ] `app/src-tauri/src/` e `app/ui/src/client/` -- implementar `GameClient.pack` (`open`, `edit`, `view`, `export`) em Tauri e Worker -- assegurar paridade de protocolo entre hosts
- [ ] `app/ui/src/screens/editor-pack/` -- montar tela de abertura, seleção de pack e abas com `DataTable.tsx` e `ClubCrest.tsx` -- permitir inspeção acessível em `1366×768`
- [ ] `crates/engine/tests/` e `app/ui/src/__tests__/` -- testar abertura válida, pack malformado, teto de tamanho e paginação/busca -- validar contrato e robustez sem pânico

**Acceptance Criteria:**
- Given o grupo `pack` do `GameClient` (`open`, `edit`, `view`, `export`) disponível em Tauri e Web Worker, when o usuário abre um `.uaipack` instalado ou importado, then o arquivo é validado como entrada não confiável e o editor exibe clubes, jogadores e competições com busca por Views calculadas no engine.
- Given um `.uaipack` inválido ou acima do limite descomprimido, when o usuário tenta abri-lo, then o sistema recusa sem pânico e exibe mensagem clara em português mantendo o estado anterior íntegro.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O engine mantém uma única `PackEditorSession` em memória contendo o mapa mutável de entradas do pack e um índice determinístico derivado para consultas rápidas sem copiar tudo para o frontend.

```rust
pub struct PackEditorSession {
    pub pack_id: String,
    pub entries: BTreeMap<String, Vec<u8>>,
    pub dirty: bool,
}

pub enum PackOpenSource {
    Installed { pack_id: String },
    Bytes { filename: String, data: Vec<u8> },
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-pack -p uaifoot-engine` -- expected: abertura, busca paginada e rejeição de entradas inválidas passam 100%
- `pnpm --filter @uaifoot/ui test` -- expected: testes de `WorkerClient`/`TauriClient` e tela `editor-pack` passam sem erros
