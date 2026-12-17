---
title: "Story 16.1: Tela inicial unificada (Continuar, Carregar e Novo jogo)"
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

**Problem:** Sem uma tela inicial dedicada que destaque o último save e organize as entradas do jogo, o usuário precisa passar por menus intermediários para retomar uma carreira ou começar outra.

**Approach:** Criar a rota inicial `screens/tela-inicial/` com **Continuar** (1 clique para o save/autosave mais recente válido), **Carregar jogo**, **Novo jogo** e o ponto de entrada reservado para **Editor** (ativado no marco `0.7`), usando metadados rápidos de `GameClient.saves.list()`.

## Boundaries & Constraints

**Always:** Ler apenas `SaveHeader`/metadados para montar o card **Continuar** sem carregar o `SimState` completo; exibir clube (com `ClubCrest`), técnico, temporada, data do jogo e `pack_id`; manter navegação completa por teclado, foco visível, alvos ≥ 44 px nos botões principais e layout limpo em `1366×768` sem scroll horizontal; usar exclusivamente `GameClient` e textos em `app/ui/src/i18n/pt-BR/`.

**Never:** Importar APIs do Tauri, IndexedDB ou Worker diretamente na tela; travar a renderização ao inspecionar saves corrompidos; exibir o botão **Editor** ativo antes do marco `0.7` estar habilitado.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Há saves locais válidos | 1 ou mais slots/autosaves válidos | Card **Continuar** mostra o mais recente (por `updatedAt`) e abre direto o Início em 1 clique | N/A |
| Nenhum save local | Repositório vazio | **Continuar** desabilitado com texto explicativo; **Novo jogo** recebe destaque e foco inicial | N/A |
| Último save corrompido ou incompatível | Header inválido ou `format_version` incompatível | Ignora ou marca aviso discreto, seleciona próximo save válido ou redireciona para **Carregar jogo** | `ToastBanner` com chave i18n clara |
| Voltar ao menu durante a carreira | Usuário clica em "Menu inicial" no shell | Retorna à tela inicial após confirmar se há alterações pendentes; autosave recente aparece em **Continuar** | `ConfirmDialog` se partida aberta |

</frozen-after-approval>

## Code Map

- `crates/save/src/format.rs` -- leitura rápida de `SaveHeader` para listagem de metadados
- `crates/engine/src/dto.rs` -- `SaveSlotSummary` (clube, escudo, técnico, temporada, data, `pack_id`, `is_autosave`, `updated_at`)
- `app/ui/src/client/{GameClient.ts, TauriClient.ts, WorkerClient.ts}` -- `saves.list()` e `saves.load(slotId)`
- `app/ui/src/screens/tela-inicial/` -- tela inicial unificada com card **Continuar** e ações principais
- `app/ui/src/api/` -- hook TanStack Query para listagem de slots e invalidação ao salvar/excluir

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/dto.rs` e hosts (`app/src-tauri`, `app/ui/src/client/`) -- garantir que `saves.list()` devolva `SaveSlotSummary` ordenado por data de modificação sem desserializar o `SimState` -- abertura instantânea da tela inicial
- [ ] `app/ui/src/screens/tela-inicial/` -- implementar tela inicial com card **Continuar**, **Carregar jogo**, **Novo jogo**, **Configurações** e slot de feature flag para **Editor** (marco `0.7`) -- fluxo de entrada em 1 clique
- [ ] `app/ui/src/i18n/pt-BR/` -- adicionar todas as chaves de texto, estados vazios e avisos de save incompatível -- conformidade i18n
- [ ] `app/ui/src/__tests__/` -- cobrir estados com save válido, sem save e com último save corrompido + acessibilidade por teclado -- garantir robustez

**Acceptance Criteria:**
- Given o app aberto com ao menos um save válido no host (desktop ou navegador), when a tela inicial carrega, then o card **Continuar** exibe clube, escudo, técnico, temporada, data e `pack_id` do save mais recente e um clique abre diretamente o Início da carreira.
- Given nenhum save existente, when a tela inicial carrega, then **Continuar** aparece desabilitado com explicação clara e **Novo jogo** é a ação primária focável por teclado.

## Implementation Notes

- O `app/` (React/Tauri) saiu em 16/12/2026; a tela inicial é `game/src/screens/titulo.rs` (Bevy, AD-29) e os metadados vêm do `.meta` ao lado do save (`career::list_saves`), sem decodificar o `SimState`.
- Já feito antes (frentes O e FU2): cartão Continuar com escudo (PNG gravado ao lado do `.meta`), técnico, clube, temporada, data e marca de autosave; Carregar jogo, Novo jogo e Editor de packs; atalhos Enter/N/L/E.
- Fechamento (frente FE, 17/12/2026): o cartão mostra o `pack_id` (sem o hash); Continuar abre o save mais recente **compatível** (`career::continuar`, formato igual ao `FORMAT_VERSION`), pulando o mais novo de outro formato ou estragado, com aviso discreto; sem save que abra, "Continuar carreira" fica à vista desabilitado com o motivo (`ui::button_off`) e o Novo jogo vira a ação primária com Enter. Teste: `career::tests::continuar_pula_o_save_incompativel`.

## Spec Change Log

## Review Triage Log

## Design Notes

```ts
export interface SaveSlotSummary {
  slotId: string;
  name: string;
  clubName: string;
  clubSlug: string | null;
  coachName: string;
  seasonYear: number;
  gameDate: string;
  packId: string;
  formatVersion: number;
  isAutosave: boolean;
  updatedAtIso: string;
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-save -p uaifoot-engine` -- expected: leitura rápida de headers e ordenação determinística passam
- `pnpm --filter @uaifoot/ui test` -- expected: testes da tela inicial (com/sem save e teclado) passam 100%
