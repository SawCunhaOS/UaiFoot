---
title: "Story 16.3: Seletor de packs no Novo jogo e fechamento do marco 0.6"
type: 'feature'
created: '2026-12-01'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-16-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Para que packs comunitários ou importados sejam realmente fáceis de jogar, o assistente de **Novo jogo** precisa listar e importar `.uaipack` locais com clareza, e toda a jornada da tela inicial precisa ser validada ponta a ponta para fechar o marco `0.6`.

**Approach:** Enriquecer a etapa de escolha de pack em `screens/novo-jogo/` com listagem de packs instalados e importados (mostrando nome, data-base, clubes/competições e `pack_id`), botão para importar `.uaipack` do disco com validação imediata, e adicionar testes e2e cobrindo **Novo jogo → salvar → Tela inicial → Continuar → Carregar outro save** no desktop e no navegador.

## Boundaries & Constraints

**Always:** Validar todo `.uaipack` importado via `uaifoot-pack::load_bytes` antes de gravar no repositório local de packs; exibir `pack_id`, nome, data-base e contagens (clubes/competições) de cada pack; manter criação de novo jogo ≤ 3 s no desktop; executar testes e2e em janela `1366×768` com auditoria `axe` de acessibilidade.

**Never:** Permitir iniciar um novo jogo com pack não validado; duplicar o mesmo `pack_id` no repositório local; quebrar qualquer critério dos marcos `0.1` a `0.5`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Selecionar pack instalado | Pack padrão + packs importados | Lista cards selecionáveis com metadados e avança para ficha do técnico | N/A |
| Importar `.uaipack` válido | Arquivo `.uaipack` no disco | Valida com `uaifoot-pack`, salva localmente, seleciona automaticamente e exibe toast | Se `pack_id` já existe, seleciona o existente sem duplicar |
| Importar `.uaipack` inválido | Arquivo corrompido ou schema antigo | Rejeita sem gravar; mantém seleção anterior e mostra erro detalhado em `pt-BR` | `PackError` mapeado via i18n |
| Jornada e2e completa do 0.6 | Playwright + `tauri-driver` | Novo jogo → salvar → voltar à tela inicial → Continuar → Carregar outro slot passam sem erro | Falha no CI se quebrar |

</frozen-after-approval>

## Code Map

- `crates/pack/src/loader.rs` -- resumo de metadados de `.uaipack` (`manifest`, contagens de clubes/competições/assets)
- `app/src-tauri/src/` e `app/ui/src/client/` -- `packs.{list, import, delete}` em Tauri e Worker Web
- `app/ui/src/screens/novo-jogo/` -- etapa de seleção e importação de `.uaipack`
- `app/ui/e2e/` -- suíte Playwright e `tauri-driver` do marco `0.6`

## Tasks & Acceptance

**Execution:**
- [ ] `app/src-tauri/src/` e `app/ui/src/client/` -- expor listagem e importação validada de `.uaipack` no repositório local de packs -- permitir escolher qualquer pack no Novo jogo
- [ ] `app/ui/src/screens/novo-jogo/` -- exibir lista de packs com metadados (`name`, `date`, `pack_id`, clubes, competições) e botão "Importar `.uaipack`" -- tornar a escolha transparente
- [ ] `app/ui/e2e/` -- implementar testes e2e cobrindo tela inicial, Continuar, Carregar jogo, importar/exportar save e Novo jogo com pack selecionado + auditoria `axe` -- fechamento formal do marco `0.6`

**Acceptance Criteria:**
- Given um ou mais `.uaipack` no host, when o usuário inicia **Novo jogo** pela tela inicial, then escolhe qualquer pack listado ou importa um novo `.uaipack` validado e cria a carreira sem erro.
- Given a suíte de fechamento do marco `0.6`, when roda em Playwright e `tauri-driver` (`1366×768`), then todos os fluxos de tela inicial, Continuar, Carregar e Novo jogo passam junto com todos os portões dos marcos `0.1` a `0.5`.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Packs importados são indexados por `pack_id` no diretório local de packs do Tauri e numa object store dedicada do IndexedDB no Worker web, permitindo que tanto **Novo jogo** quanto o **Editor** (marco `0.7`) compartilhem o mesmo catálogo local.

## Verification

**Commands:**
- `cargo test --workspace` -- expected: todos os testes Rust e portões de arquitetura passam
- `pnpm --filter @uaifoot/ui test:e2e` -- expected: jornadas do marco `0.6` e auditoria `axe` passam no navegador e no desktop
