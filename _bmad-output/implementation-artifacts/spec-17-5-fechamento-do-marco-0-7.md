---
title: "Story 17.5: Fechamento do marco 0.7 (Editor e Importador prontos para 1.0.0)"
type: 'feature'
created: '2026-12-01'
status: 'done'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-17-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O marco `0.7` reúne o núcleo do Editor (`15.1–15.4`), os assets PNG (`17.1`), patches/CSV (`17.2`) e o importador do Brasfoot no PC (`17.3–17.4`); sem uma validação integrada na tela inicial e nos dois hosts, regressões podem escapar antes do congelamento da `1.0.0`.

**Approach:** Ativar o botão **Editor** na tela inicial (`screens/tela-inicial/`), integrar todas as abas do editor (Clubes, Jogadores/Mercado, Escudos & Camisas, Competições, Regras, Patches e Importar do Brasfoot no PC) e executar uma suíte de fechamento cobrindo todos os fluxos ponta a ponta + portões dos marcos `0.1` a `0.6`.

## Boundaries & Constraints

**Always:** Manter todos os portões de `0.1` a `0.6` verdes (determinismo bit a bit em Linux 1×N threads, Windows e WASM, calibragem, continentais, tela inicial e saves); validar acessibilidade (`axe`) e navegação por teclado em `1366×768` sem scroll horizontal; garantir que o build web não exponha APIs locais de PC e continue 100% offline.

**Never:** Congelar `format_version` antes das Stories `15.5` e `15.6` (o congelamento pertence ao fechamento da `1.0.0`); aceitar qualquer warning de `clippy -D warnings` ou falha em `architecture_lints`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Fluxo completo Editor → Novo jogo | Abrir pack pela tela inicial → editar clube/escudo/camisa/regra → exportar → Novo jogo | Novo `.uaipack` salvo, listado em Novo jogo e simula 1 temporada completa sem erro | Falha no teste de integração |
| Fluxo completo Patch de mercado | Aplicar patch de transferências sobre pack base → criar save | Jogadores aparecem nos clubes de destino com `pack_id` atualizado | Falha no teste de integração |
| Fluxo completo Importação Brasfoot (PC) | Selecionar pasta Brasfoot (base + save fixture) no Tauri | Base gera `.uaipack` válido; save gera `.uaifoot` carregável em **Carregar jogo** | Falha no teste desktop |
| Paridade Web | Abrir build web offline | Tela inicial mostra Continuar/Carregar/Novo jogo/Editor (sem pasta local Brasfoot); importar `.uaipack`/`.uaipatch` funciona no Worker | Falha no e2e Playwright |

</frozen-after-approval>

## Code Map

- `app/ui/src/screens/tela-inicial/` -- habilitação do botão **Editor** integrado às ações principais
- `app/ui/src/screens/editor-pack/` -- consolidação de todas as abas (`15.1–15.4`, `17.1–17.4`)
- `tests/` e `app/ui/e2e/` -- suíte de fechamento do marco `0.7` (CLI, engine, Playwright e `tauri-driver`)

## Tasks & Acceptance

**Execution:**
- [ ] `app/ui/src/screens/tela-inicial/` -- habilitar entrada **Editor** ao lado de **Continuar**, **Carregar jogo** e **Novo jogo** -- concluir integração visual do marco `0.7`
- [ ] `tests/` -- adicionar testes de integração para (1) pack editado com PNGs simulando 1 temporada, (2) patch de mercado/regras e (3) importação Brasfoot (base e save) -- validação determinística no CI
- [ ] `app/ui/e2e/` -- rodar jornadas e2e do Editor e do Importador (desktop e web) + auditoria `axe` -- provar prontidão antes do congelamento `1.0.0`

**Acceptance Criteria:**
- Given o candidato do marco `0.7`, when a suíte de fechamento roda, then todos os portões dos marcos `0.1` a `0.6`, o editor integrado na tela inicial, patches/CSV e importação de base e save do Brasfoot no PC passam 100%.
- Given o marco `0.7` fechado, then o projeto está pronto para executar as Stories `15.5` (migração de saves) e `15.6` (fechamento e congelamento do `1.0.0`).

## Implementation Notes

- O `app/` (React/Tauri, Playwright, `tauri-driver`) saiu em 16/12/2026; a UI é o `game/` (Bevy) e as jornadas e2e rodam sem janela, pelos botões da tela (`game/src/jornadas*.rs`).
- Já coberto antes: botão "Editor de packs" (E) na tela de título; pack editado simula uma temporada inteira (`crates/engine/tests/edited_pack_season.rs`); patch e CSV pelo `data-builder` (`importa_valida_e_aplica_patch`, `patch_pelo_data_builder`); base do Brasfoot importada (com Cancelar e pasta só lida), editada e jogada até a 1a partida (`career::tests::brasfoot_importado_e_editado_vira_jogo`); as rotas com packs reais em testes `#[ignore]` (`importacao_real_pelos_botoes`).
- Fechamento (frente FE, 17/12/2026): a jornada `jornadas::fe::editor_troca_escudo_exporta_e_vira_jogo`, sem `#[ignore]`, faz o fluxo Editor → Novo jogo inteiro pelos botões: abre o pack pela tela de título, troca e tira o escudo PNG (o arquivo que não é PNG e o diálogo cancelado não mudam nada), renomeia o clube, exporta, escolhe o pack exportado no assistente, começa a carreira e joga a 1a partida com o nome e o PNG novos no mundo.
- Fora: a importação de *save* do Brasfoot (a 17.4 foi reescrita) e a auditoria `axe` (era do `app/`).

## Spec Change Log

## Review Triage Log

## Design Notes

Ordem recomendada de fechamento rumo ao `1.0.0`:
1. Fechar **0.6** (Épico 16: Tela inicial + Gestão de saves + Seletor de packs).
2. Fechar **0.7** (Stories `15.1–15.4` + Épico 17: Editor integrado + PNGs + Patches/CSV + Importador Brasfoot PC).
3. Fechar **1.0.0** (Épico 14 + Stories `15.5–15.6`: Carreira de décadas + Migração de saves + Congelamento de formatos).

## Verification

**Commands:**
- `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` -- expected: todos os crates e portões verdes
- `pnpm --filter @uaifoot/ui test:e2e` -- expected: jornadas `0.6` e `0.7` passam em desktop e web
