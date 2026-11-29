---
title: "Story 8.1: Tabela de dados avançada"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-8-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Listagens extensas de atletas em telas de busca, elenco, clubes e seleção precisam de filtragem rápida, personalização visual, marcação de observados e comparação sem travar a interface nem duplicar regras na UI.

**Approach:** Implementar paginação, filtragem e ordenação determinísticas no `engine` com `DataTable.tsx` virtualizada na UI, persistindo filtros nomeados em `GameClient.settings` por save, gravando observados via `UserCommand` no `SimState` e abrindo comparação lado a lado de 2–3 atletas em `PlayerCompareModal.tsx`.

## Boundaries & Constraints

**Always:**
- Paginação (`offset`, `limit`), filtragem e ordenação ocorrem em `crates/engine/src/views/player.rs`; a UI consome DTOs via `GameClient` e TanStack Query.
- Marcação/desmarcação de observados entra exclusivamente por `UserCommand` na etapa `ComandosDoUsuario`, usando `BTreeSet`/`BTreeMap` no `core` (AD-2/AD-3).
- Alteração de `SimState` incrementa `format_version` em `crates/save/src/format.rs` e atualiza `tests/golden_save.rs`.
- Estados vazios explicam o motivo em `pt-BR` coloquial e alvos interativos respeitam ≥ 36 px em 1366×768 HiDPI.

**Never:**
- Importar `@tauri-apps/*`, Worker, `localStorage` ou IndexedDB direto nos componentes React.
- Exibir campos bloqueados no `0.1` (salário, valor de mercado, satisfação, propostas ou treinos) nas colunas ou no modal de comparação.
- Usar `float` ou `HashMap`/`HashSet` no `core`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Filtro salvo e colunas | Usuário escolhe colunas, ordena e salva filtro `"Sub-23"` | Filtro persiste em `GameClient.settings` do save e recarrega nas próximas sessões | N/A |
| Lista longa virtualizada | Tabela com > 500 atletas paginados (`limit: 50`) | `DataTable.tsx` (TanStack Table 9 + Virtual 3) rola fluido sem bloquear thread | N/A |
| Lista sem resultados | Filtro restritivo sem correspondência | Exibe estado vazio explicativo com botão de limpar filtros | N/A |
| Observar e comparar | Marca `Observar` e seleciona 2 ou 3 atletas | `UserCommand::AlternarObservado` atualiza `SimState`; `PlayerCompareModal` compara atributos e estado | Seleção < 2 ou > 3 desabilita botão com dica em `pt-BR` |
| Comando ou filtro inválido | `PlayerId` inexistente ou nome de filtro vazio | `core` rejeita comando; UI impede salvar filtro sem nome | Erro tipado `CoreError::NotFound` / validação `i18n` |

</frozen-after-approval>

## Code Map

- `crates/core/src/world.rs` -- campo `observados: BTreeSet<PlayerId>` no `SimState` e tabela de dono
- `crates/core/src/command.rs` -- `UserCommand::AlternarObservado { player_id: PlayerId }`
- `crates/core/src/apply.rs` -- aplicação determinística na etapa `ComandosDoUsuario`
- `crates/save/src/format.rs` -- incremento de `format_version` para persistir observados
- `crates/engine/src/views/player.rs` -- `PlayerTableRequest`, paginação, filtros e `PlayerCompareDto`
- `crates/engine/src/dto.rs` -- DTOs `camelCase` e geração `specta` em `app/ui/src/bindings.ts`
- `app/ui/src/client/GameClient.ts` -- leitura/gravação de filtros nomeados por `saveId` em `settings`
- `app/ui/src/components/DataTable.tsx` -- tabela virtualizada com seletor de colunas, ordenação e seleção múltipla
- `app/ui/src/components/PlayerCompareModal.tsx` -- comparação lado a lado de 2–3 atletas (atributos e estado `0.1`)

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/command.rs`, `apply.rs`, `world.rs`, `crates/save/src/format.rs` -- adicionar `observados` ao `SimState`, `UserCommand::AlternarObservado` e atualizar `format_version` -- garantir escrita única e save compatível
- [ ] `crates/engine/src/views/player.rs`, `dto.rs`, `session.rs` -- implementar consulta paginada/filtrada e DTO de comparação de 2–3 atletas e regenerar `bindings.ts` -- manter filtros e ordenação determinísticos fora da UI
- [ ] `app/ui/src/components/DataTable.tsx`, `PlayerCompareModal.tsx`, `app/ui/src/api/` -- ligar TanStack Table 9 + Virtual 3, persistência de filtros em `GameClient.settings`, ação `Observar` e modal de comparação -- entregar tabela reutilizável pelas telas do épico
- [ ] `tests/golden_save.rs`, `crates/engine/tests/`, `app/ui/src/__tests__/DataTable.test.tsx` -- testar paginação, `AlternarObservado`, regressão de save e seleção de 2–3 atletas -- validar matriz I/O e critérios de aceite

**Acceptance Criteria:**
- Given uma tabela de jogadores (`DataTable.tsx`) com dados paginados e filtrados no `engine`, when o usuário escolhe colunas, ordena e salva um filtro com nome, then o filtro salvo reaparece nas próximas sessões vinculado ao save, listas longas rolam sem travar e estados vazios explicam o motivo.
- Given a ação `Observar`, when o usuário marca um jogador, then ele entra na lista de observados do save via `UserCommand`, e selecionar 2–3 jogadores abre `PlayerCompareModal.tsx` comparando atributos e estado sem campos bloqueados do `0.1`.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Filtros salvos guardam apenas preferências de visualização (`colunas`, `ordem`, `criterios`) em `GameClient.settings`, fora do `SimState`, preservando determinismo da simulação mesmo quando o usuário ajusta a tabela.

```rust
pub struct PlayerTableRequest {
    pub offset: u32,
    pub limit: u32,
    pub sort_by: PlayerSortKey,
    pub descending: bool,
    pub only_observed: bool,
    pub min_age: Option<u8>,
    pub max_age: Option<u8>,
    pub position: Option<PositionGroup>,
    pub query: Option<String>,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core -p uaifoot-engine --test golden_save` -- expected: todos os testes de comando, paginação e save passam sem erros
- `cargo run -p uaifoot-cli -- bindings --check` -- expected: `app/ui/src/bindings.ts` sincronizado sem diff
- `pnpm --dir app/ui test -- DataTable` -- expected: testes Vitest de colunas, filtros salvos, estado vazio e modal de comparação passam
