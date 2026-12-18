---
title: "Story 21.4: Suporte multi-idioma (pt-BR, en, es)"
type: 'feature'
created: '2026-12-01'
status: 'done'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-21-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Com ligas estrangeiras jogáveis na `v1.1.0` e base multi-país, manter a interface apenas em `pt-BR` limita a adoção internacional do projeto open-source.

**Approach:** Adicionar os catálogos completos `app/ui/src/i18n/en/` (Inglês) e `app/ui/src/i18n/es/` (Espanhol) — incluindo narração de partidas (`match.json`), menus, erros e tooltips — com seletor em Configurações globais que troca o idioma instantaneamente sem afetar o determinismo do save.

## Boundaries & Constraints

**Always:** Garantir 100% de paridade de chaves entre `pt-BR`, `en` e `es` via teste automatizado no CI (falha se faltar ou sobrar qualquer chave); manter todo o núcleo Rust 100% agnóstico a idioma (zero strings traduzidas em `crates/core`); persistir o idioma escolhido em `GameClient.settings`; verificar ausência de overflow/scroll horizontal em `1366×768` nos três idiomas.

**Never:** Alterar o hash do save ou do replay ao trocar o idioma; buscar arquivos de tradução por rede externa (todos embutidos localmente para funcionamento offline).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Trocar idioma em Configurações | `pt-BR` → `en` ou `es` com save aberto | Toda a interface e narração atualizam imediatamente sem recarregar o save; hash do `SimState` inalterado | N/A |
| Chave ausente em `en` ou `es` | Alteração futura esquece uma tradução | Teste automatizado no CI falha apontando a chave e o arquivo faltante | Falha no CI |

</frozen-after-approval>

## Code Map

- `app/ui/src/i18n/en/` -- catálogo completo em Inglês (incluindo `match.json` e `common.json`)
- `app/ui/src/i18n/es/` -- catálogo completo em Espanhol (incluindo `match.json` e `common.json`)
- `app/ui/src/screens/configuracoes/` -- seletor de idioma (`Português (Brasil)`, `English`, `Español`)
- `app/ui/src/__tests__/i18n-parity.test.ts` -- verificação automática de paridade de chaves e placeholders entre `pt-BR`, `en` e `es`

## Tasks & Acceptance

**Execution:**
- [ ] `app/ui/src/i18n/{en,es}/` -- criar traduções completas de todas as telas, erros, badges e narração de partida -- cobertura 100% nos 3 idiomas
- [ ] `app/ui/src/screens/configuracoes/` -- habilitar troca imediata de idioma salva em `GameClient.settings` -- experiência fluida offline
- [ ] `app/ui/src/__tests__/i18n-parity.test.ts` -- validar paridade exata de chaves e interpolações (`{{var}}`) entre `pt-BR`, `en` e `es` -- prevenir regressões

**Acceptance Criteria:**
- Given o jogo aberto em qualquer tela, when o usuário alterna o idioma entre `pt-BR`, `en` e `es` em Configurações, then todos os textos e narrações mudam imediatamente sem afetar o save e sem scroll horizontal em `1366×768`.
- Given o teste de paridade i18n no CI, when roda, then confirma 100% de cobertura de chaves e placeholders nos três idiomas.

## Implementation Notes

- O `app/` saiu em 16/12/2026; o catálogo é `game/i18n/*.tsv` (uma linha por texto: pt-BR, en, es), lido por `game/src/i18n.rs` (`tr!`/`trf!`), embutido no binário (offline). Emenda no AD-26.
- Já feito antes (frente Q e seguintes): pt-BR, inglês e espanhol em todas as telas e na narração (a narração é da UI, AD-6); seletor em Configurações gravado nas preferências do aparelho, troca na hora sem tocar no save; teste de paridade `i18n::tests::chaves_do_codigo_existem_em_todos_os_idiomas` (toda chave usada existe nos três idiomas, com os mesmos `{}`; linha sem uso falha); erros do motor traduzidos (`erros::tests::todo_erro_do_motor_tem_mensagem_clara_nos_tres_idiomas`); varredura das telas nos três idiomas na jornada de idiomas.
- Fechamento (frente FE, 17/12/2026): os erros do IndexedDB (web) que chegam ao jogador (banco que não abre, gravação recusada por espaço, arquivo grande demais, saves ainda abrindo) saíam em português sem acento, fora do catálogo; agora passam pelo `tr!`/`trf!` e ficam cobertos pelo teste de paridade. Conferido com `cargo clippy --target wasm32-unknown-unknown -D warnings`.
- Fica como decidido em 16/12/2026: datas (dd/mm/aaaa) e moeda (R$) no formato brasileiro nos três idiomas, e sem revisão por falante nativo.

## Verification

**Commands:**
- `pnpm --filter @uaifoot/ui test i18n-parity` -- expected: 100% de paridade entre `pt-BR`, `en` e `es`
