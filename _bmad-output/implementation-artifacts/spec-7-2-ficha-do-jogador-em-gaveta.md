---
title: "Story 7.2: Ficha do jogador em gaveta"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
deferred:
  - summary: >-
      Ligar os nomes de atleta de Tática, Pré-jogo e Pós-jogo à ficha em gaveta com `PlayerNameButton`.
    evidence: |-
      A matriz do spec cita essas telas, que ainda não existem (stories 7.3 a 7.9).
    location: >-
      app/ui/src/components/PlayerDrawer.tsx
    severity: low
baseline_revision: 'faf8c63483de87688c763ec5fece1529f4d020a3'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-7-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O usuário precisa consultar atributos técnicos, físicos, mentais e de goleiro, além de estado atual e média de atuações de qualquer atleta sem perder a tela corrente de elenco, tática, pré-jogo ou pós-jogo.

**Approach:** Criar `PlayerDrawerView` em `crates/engine/src/views/player.rs` e o componente global `app/ui/src/components/PlayerDrawer.tsx` controlado por deep link em `router.tsx` e foco acessível via `uiStore.ts`.

## Boundaries & Constraints

**Always:** Abrir a gaveta a partir de qualquer nome de atleta clicável ou acionável via teclado (`Enter`/`Space`); implementar focus trap completo e fechamento por `Esc` devolvendo foco ao elemento disparador; suportar deep link via query/param em `router.tsx`; entregar atributos inteiros `1–99` e média de estrelas apenas pelo engine (AD-5).

**Never:** Exibir salário, duração de contrato, valor de mercado ou satisfação no marco 0.1; calcular estrelas ou agrupamentos de atributos no cliente; usar strings literais fora de `app/ui/src/i18n/pt-BR/*.json`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Abertura por clique ou teclado | Nome do atleta em Elenco, Tática, Pré-jogo ou Pós-jogo | Abre `PlayerDrawer` com camisa/número, bandeira, posição, idade, traços, força, clube/divisão, média ★ (jogos), 4 grupos e estado | N/A |
| Abertura por deep link | URL com parâmetro de atleta válido na rota atual | Monta gaveta automaticamente após carregar `PlayerDrawerView` | N/A |
| Navegação e retorno de foco | Usuário pressiona `Tab` dentro da gaveta e depois `Esc` | Foco permanece preso na gaveta e `Esc` devolve foco ao gatilho original | N/A |
| Atleta sem jogos na temporada | `matches_played == 0` | Exibe traço/rótulo `s/n` e contagem `0 jogos` no cabeçalho | N/A |
| `PlayerId` inexistente no `World` | Deep link manipulado ou inválido | Engine retorna erro tipado; UI fecha gaveta e mostra banner i18n | `EngineError::NotFound` |

</frozen-after-approval>

## Code Map

- `crates/engine/src/views/player.rs` -- projeção de `PlayerDrawerView` com grupos Técnicos, Físicos, Mentais e Goleiro
- `crates/engine/src/dto.rs` -- structs `PlayerDrawerView` e `AttributeGroupDto` exportadas via `specta`
- `app/ui/src/api/usePlayerDrawer.ts` -- query `GameClient` sob demanda pelo `playerId` ativo
- `app/ui/src/store/uiStore.ts` -- referência do elemento disparador para restauração de foco
- `app/ui/src/router.tsx` -- parâmetro de search/deep link (`?player=<id>`) sincronizado com a gaveta
- `app/ui/src/components/PlayerDrawer.tsx` -- gaveta reutilizável com `KitSvg`, `CountryFlag`, `StarRating`, `MeterBar` e `AttributeTooltip`
- `app/ui/src/i18n/pt-BR/player.json` -- rótulos dos 4 grupos de atributos, características e estados

## Tasks & Acceptance

**Execution:**
- [x] `crates/engine/src/{dto.rs, views/player.rs}` -- expor `PlayerDrawerView` com clube/divisão, camisa, nacionalidade, características (até 2), força, média ★ + jogos, 4 grupos `1–99` e estado -- manter fonte única de verdade
- [x] `app/ui/src/{router.tsx, store/uiStore.ts, api/usePlayerDrawer.ts}` -- conectar abertura por deep link e rastreio do gatilho de foco -- preservar contexto da rota ativa
- [x] `app/ui/src/components/PlayerDrawer.tsx` -- implementar header com `KitSvg`/`CountryFlag`, barra de atributos por grupo, focus trap e fechamento por `Esc` -- cumprir UX-DR19 e acessibilidade AA
- [x] `crates/engine/tests/` e `app/ui/src/__tests__/PlayerDrawer.test.tsx` -- testar abertura, grupos `1–99`, deep link, `Esc` com retorno de foco e ausência de salário/satisfação -- cobrir matriz I/O

**Acceptance Criteria:**
- Given qualquer nome de jogador na UI, when acionado por clique ou teclado, then abre `PlayerDrawer` exibindo camisa e número, bandeira, nome, posição, idade, características, força, clube/divisão, média ★ (jogos), atributos por grupo e estado.
- Given a gaveta aberta, when o usuário pressiona `Esc`, then a gaveta fecha, limpa o parâmetro de deep link e devolve o foco ao botão ou link que a abriu.
- Given o marco 0.1, when a gaveta é inspecionada no DOM e no DTO, then não há nenhum campo ou texto de salário nem satisfação.

## Implementation Notes

- A gaveta le o motor por `GameClient.jogo.player(id)` (`player_json` em WASM e Tauri), no molde de `calendar`; `ViewKey` nao leva parametro.
- A URL (`?player=<id>`, abrir/fechar com `replace`) e a unica fonte do atleta aberto; o `uiStore` guarda so o gatilho e o aviso de recusa. `PlayerDrawerState` e o retorno de `usePlayerDrawerState`.
- Rotulos de posicao, caracteristica, situacao e potencial vem de `squad.json`; `player.json` tem o resto.
- Nomes ligados: Elenco e premios do Fim de temporada. Tatica, Pre-jogo e Pos-jogo ainda nao existem (7.3-7.9): usar `PlayerNameButton`.

## Spec Change Log

## Review Triage Log

### 2026-12-03 — Review pass
- verdicts: 37 findings — high 0, medium 7, low 24, false 6, maybe-false 0
- findings:
  - `[low]` `[patch]` Qualquer falha da consulta aparecia como "atleta não encontrado" — texto do aviso tornado genérico.
  - `[low]` `[patch]` `NotFound` tipado vira erro de serialização na fronteira — o dano ao usuário era o texto enganoso, corrigido pelo texto genérico.
  - `[low]` `[reject]` Sem sessão vira ficha recusada — só por deep link manual sem jogo ativo; exigiria condicionar a query à sessão.
  - `[low]` `[reject]` Sem estado de carregamento enquanto a query está pendente — motor local responde em milissegundos; exigiria nova casca de gaveta.
  - `[false]` `[reject]` Payload ausente no worker abriria o id 0 — o único chamador é `WorkerClient.player`, que sempre envia `String(id)` já validado como inteiro `u32`.
  - `[low]` `[reject]` `MeterBar` tem máximo 100 e o rótulo diz "de 99" — o `aria-valuetext` prevalece; corrigir exige nova prop.
  - `[low]` `[reject]` Nações fictícias do pack caem na bandeira neutra — não há bandeira para elas; exigiria novos dados.
  - `[low]` `[reject]` `playerTrigger` não é limpo — só se nota ao reabrir por URL/histórico; limpar no cleanup quebraria o retorno de foco no StrictMode.
  - `[low]` `[reject]` Aviso de falha pode ficar velho — exige abrir ficha válida por URL manual após uma falha; o aviso é dispensável.
  - `[false]` `[reject]` Padrão de camisa constante — o modelo do mundo não tem padrão; `home.rs` faz o mesmo e `KitSvg` exige o campo.
  - `[low]` `[reject]` Regras/arredondamentos repetidos entre `squad.rs` e `player.rs` — hoje idênticos; exigiria novos helpers.
  - `[low]` `[patch]` Nome do atleta sem indicação visual fora da tabela — sublinhado no hover.
  - `[medium]` `[patch]` Teste removido sem substituto completo — casos do botão "Ficha", nomes do fim de temporada e atalhos suspensos adicionados.
  - `[medium]` `[patch]` Ramos do motor sem teste — testes de valores projetados e de atleta sem clube adicionados.
  - `[low]` `[defer]` Nomes em Tática, Pré-jogo e Pós-jogo não ligados — as telas ainda não existem (stories 7.3-7.9).
  - `[low]` `[patch]` Falha não-`NotFound` rotulada como atleta inexistente — texto genérico.
  - `[low]` `[reject]` Query pendente suspende atalhos sem diálogo — janela de milissegundos no motor local; exigiria estado de carregamento.
  - `[low]` `[reject]` Gatilho antigo recebe o foco após reabertura por URL — raro; ver linha equivalente acima.
  - `[low]` `[reject]` Escala 1..99 em `MeterBar` 0..100 — o `aria-valuetext` prevalece; exige nova prop.
  - `[low]` `[reject]` Testes do motor estão inline e não em `crates/engine/tests/` — a correção seria editar o spec.
  - `[medium]` `[patch]` Valores da projeção sem asserção — testes inline em `views/player.rs`.
  - `[medium]` `[patch]` Transporte `player_json` sem teste — `contract.test.ts`, `worker.test.ts` e `engine_thread.rs`.
  - `[medium]` `[patch]` Botão "Ficha" e nomes do fim de temporada nunca exercitados — casos adicionados.
  - `[low]` `[patch]` `replace` no histórico não fixado — asserção de `history.length`.
  - `[low]` `[patch]` `NotFound` perdido na fronteira (outros achados) — texto genérico.
  - `[low]` `[defer]` Três das quatro telas citadas não têm nomes de atleta — stories 7.3-7.9.
  - `[false]` `[reject]` `Enter`/`Space` só testados por clique — o gatilho é um `<button>` nativo.
  - `[medium]` `[patch]` Gatilhos da linha e dos prêmios sem teste — casos adicionados.
  - `[low]` `[reject]` Deep link não guarda gatilho próprio e o antigo persiste — sem "disparador" numa abertura por URL; caso raro.
  - `[low]` `[reject]` Rota que redireciona perde `?player` — o parâmetro vale "na rota atual"; preservar exigiria código em cada redirect.
  - `[low]` `[patch]` UI trata qualquer erro como não encontrado — texto genérico.
  - `[medium]` `[patch]` Transporte entre hosts sem teste — testes adicionados.
  - `[low]` `[patch]` Campos do cabeçalho e do estado sem asserção — asserções no caso de deep link.
  - `[false]` `[reject]` `s/n` com jogos abaixo do mínimo — mesma regra do motor usada no Elenco.
  - `[false]` `[reject]` Faixa `1–99` sem clamp — `crates/pack/src/validate.rs` já rejeita atributos fora de `1..=99`.
  - `[low]` `[reject]` Escala do desenho da barra não conferida — barra vai a 100; diferença de 1% é cosmética.
  - `[false]` `[reject]` Lógica de foco/deep link fora dos arquivos citados — reaproveita `useFocusTrap`; sem dano observável.

## Design Notes

`PlayerDrawerView` agrupa os atributos nas quatro categorias canônicas do domínio e omite campos de contrato até os épicos de finanças/mercado, enquanto `PlayerDrawer.tsx` armazena `lastFocusedElement` antes de mover o foco para o botão de fechar.

```ts
export interface PlayerDrawerState {
  playerId: number | null;
  open: (playerId: number, triggerEl?: HTMLElement | null) => void;
  close: () => void;
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-engine player_drawer` -- expected: `PlayerDrawerView` serializa grupos e trata `PlayerId` ausente
- `pnpm --filter @uaifoot/ui test PlayerDrawer` -- expected: testes de focus trap, retorno de foco no `Esc` e deep link passam

## Auto Run Result

Status: done

**Resumo:** ficha do jogador em gaveta (`PlayerDrawerView` no engine, `player_json` em desktop e web, `PlayerDrawer` global controlado por `?player=<id>`), ligada aos nomes do Elenco e dos prêmios do Fim de temporada.

**Arquivos:**
- `crates/engine/src/{dto.rs, views/player.rs, views/squad.rs, views/mod.rs, error.rs, lib.rs}` — projeção, DTOs, `EngineError::NotFound` e testes.
- `crates/web/src/lib.rs`, `app/src-tauri/src/{commands.rs, engine_thread.rs, lib.rs}` — `player_json` nos dois hosts.
- `app/ui/src/client/*`, `bindings.ts` — `GameClient.jogo.player`.
- `app/ui/src/{components/PlayerDrawer.tsx, components/StatusBadge.tsx, api/usePlayerDrawer.ts, store/uiStore.ts, router.tsx, layouts/AppShell.tsx}` — gaveta, deep link, foco e atalhos suspensos.
- `app/ui/src/screens/{elenco,fim-temporada}`, `i18n`, `theme/global.css` — gatilhos, textos e estilo.
- `app/ui/src/__tests__/*` — testes novos e mocks.

**Revisão:** patches aplicados (entradas): 3 `medium` (testes do motor, do transporte e dos pontos de entrada), 3 `low` (texto do aviso, hover do nome, asserções de histórico/atalhos/cabeçalho); 0 `high`. 1 item adiado (nomes em Tática, Pré-jogo e Pós-jogo). Rejeitados:
  - (low) Sem sessão vira ficha recusada — só por deep link manual sem jogo ativo; exigiria condicionar a query à sessão.
  - (low) Sem estado de carregamento enquanto a query está pendente — motor local responde em milissegundos; exigiria nova casca de gaveta.
  - (false) Payload ausente no worker abriria o id 0 — o único chamador é `WorkerClient.player`, que sempre envia `String(id)` já validado como inteiro `u32`.
  - (low) `MeterBar` tem máximo 100 e o rótulo diz "de 99" — o `aria-valuetext` prevalece; corrigir exige nova prop.
  - (low) Nações fictícias do pack caem na bandeira neutra — não há bandeira para elas; exigiria novos dados.
  - (low) `playerTrigger` não é limpo — só se nota ao reabrir por URL/histórico; limpar no cleanup quebraria o retorno de foco no StrictMode.
  - (low) Aviso de falha pode ficar velho — exige abrir ficha válida por URL manual após uma falha; o aviso é dispensável.
  - (false) Padrão de camisa constante — o modelo do mundo não tem padrão; `home.rs` faz o mesmo e `KitSvg` exige o campo.
  - (low) Regras/arredondamentos repetidos entre `squad.rs` e `player.rs` — hoje idênticos; exigiria novos helpers.
  - (low) Query pendente suspende atalhos sem diálogo — janela de milissegundos no motor local; exigiria estado de carregamento.
  - (low) Gatilho antigo recebe o foco após reabertura por URL — raro; ver linha equivalente acima.
  - (low) Escala 1..99 em `MeterBar` 0..100 — o `aria-valuetext` prevalece; exige nova prop.
  - (low) Testes do motor estão inline e não em `crates/engine/tests/` — a correção seria editar o spec.
  - (false) `Enter`/`Space` só testados por clique — o gatilho é um `<button>` nativo.
  - (low) Deep link não guarda gatilho próprio e o antigo persiste — sem "disparador" numa abertura por URL; caso raro.
  - (low) Rota que redireciona perde `?player` — o parâmetro vale "na rota atual"; preservar exigiria código em cada redirect.
  - (false) `s/n` com jogos abaixo do mínimo — mesma regra do motor usada no Elenco.
  - (false) Faixa `1–99` sem clamp — `crates/pack/src/validate.rs` já rejeita atributos fora de `1..=99`.
  - (low) Escala do desenho da barra não conferida — barra vai a 100; diferença de 1% é cosmética.
  - (false) Lógica de foco/deep link fora dos arquivos citados — reaproveita `useFocusTrap`; sem dano observável.

**Revisão de acompanhamento recomendada:** sim — a suíte e2e e uma janela Tauri real não foram executadas, e o smoke test em navegador é anterior aos ajustes finais; o caminho `player_json` no app empacotado segue sem verificação ponta a ponta.

**Verificação (após os patches):** `cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace` (614 passaram, 3 ignorados), `cargo deny check`, `cargo test -p uaifoot-engine player_drawer` (4), testes do `app/src-tauri` (29), `tsc`, `eslint` e `vitest` (245) — todos passaram. O comando `pnpm --filter @uaifoot/ui` do spec não corresponde ao nome do pacote; foi usado o `vitest` em `app/ui`.

**Riscos residuais:** "Jogos" conta só partidas avaliadas; uniforme sempre liso. Na finalização havia arquivos não rastreados alheios a esta story (`_bmad-output/planning-artifacts/ux-designs/`, `spec-8-0-adequacao-e-modernizacao-da-ui-ux.md`), deixados fora do commit.

