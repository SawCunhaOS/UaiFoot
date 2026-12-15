# Auditoria do feito e do pendente — 15/12/2026

Base: `feat/ui-bevy` em `7d3a6a0` (épico 11 juntado, save na versão 48).

Compara o planejado (`epics.md`, PRDs 2026-11-29 e v1.1.0, SPINEs AD-1 a AD-29, protótipo `Docs/prototipo-final-uaifoot.html`, `Docs/comparacao-referencias.md`) com o código em `crates/` e `game/`, os testes e o `git log`.

## Critério

- **Feito:** existe no código e, se é jogável, está ligado na UI do `game/` (host Bevy, AD-29). O `app/` (React/Tauri) não conta: será removido.
- **Parcial:** existe uma parte; a coluna "Falta" diz o quê.
- **Não feito:** nada no código além de tipos soltos.
- **Em andamento:** sendo feito agora em outros worktrees (épico 18 e FR-51; 15.1 a 15.5; FR-54, FR-55, FR-58, FR-59, FR-60 e FR-62). Não foi auditado.

No `sprint-status.yaml`: feito = `done`; parcial e em andamento = `in-progress`; não feito = `ready-for-dev` (ou `backlog`, se adiado).

Caminhos curtos: `s.rs` = `game/src/screens.rs`; `m.rs` = `game/src/main.rs`; `c.rs` = `game/src/career.rs`; `b.rs` = `game/src/screens/browse.rs`; `g.rs` = `game/src/screens/gestao.rs`; `mk.rs` = `game/src/screens/mercado.rs`.

## Resumo por épico

| Épico | Stories | Feito | Parcial | Não feito | Em andamento |
|---|---|---|---|---|---|
| 1 Mundo reproduzível | 9 | 9 | 0 | 0 | 0 |
| 2 Partidas | 10 | 10 | 0 | 0 | 0 |
| 3 Calendário nacional | 9 | 9 | 0 | 0 | 0 |
| 4 Carreira do técnico | 10 | 10 | 0 | 0 | 0 |
| 5 Seleções | 6 | 6 | 0 | 0 | 0 |
| 6 Jogar a carreira | 18 | 12 | 6 | 0 | 0 |
| 7 Dia de jogo | 10 | 9 | 1 | 0 | 0 |
| 8 Explorar o mundo | 11 | 3 | 7 | 1 | 0 |
| 9 Pack real e release | 7 | 0 | 1 | 6 | 0 |
| 10 Mundo vivo | 10 | 8 | 2 | 0 | 0 |
| 11 Mercado | 11 | 10 | 1 | 0 | 0 |
| 12 Meu clube | 6 | 6 | 0 | 0 | 0 |
| 13 Continentais | 5 | 5 | 0 | 0 | 0 |
| 14 Carreira de décadas | 4 | 4 | 0 | 0 | 0 |
| 15 Editor e 1.0.0 | 6 | 0 | 0 | 1 | 5 |
| 16 Tela inicial e saves | 3 | 0 | 2 | 1 | 0 |
| 17 Editor avançado e importador | 5 | 1 | 3 | 1 | 0 |
| 18 Ligas estrangeiras | 4 | 0 | 0 | 0 | 4 |
| 19 Leilão e peneiras | 3 | 0 | 0 | 3 | 0 |
| 20 Continentais globais e outros | 5 | 4 | 0 | 1 | 0 |
| 21 Comparador, recordes, táticas, idioma | 4 | 2 | 0 | 2 | 0 |
| **Total** | **156** | **108** | **23** | **16** | **9** |

FRs (64) e NFRs (11): ver as tabelas no fim.

## Divergências principais

1. **Story 4.10** está `ready-for-dev` no `sprint-status.yaml`, mas o spec diz `done`, o commit `afda746` a entrega e `tests/uj_core.rs` cobre as jornadas no core.
2. **Épicos 10 a 14** estavam `backlog`/`ready-for-dev` no yaml e quase tudo está no código (commits das stories 10.3 a 14.4). O yaml foi corrigido.
3. **Assistente de Novo jogo fixa metade da ficha** (`m.rs:280-292`): posição do passado sempre `Mc`, formação preferida sempre 4-3-3, pretensões zeradas, apresentação vazia e **seleção-alvo sempre `None`**. Com isso a tela Seleção (`s.rs:5998`) nunca mostra o caminho até a seleção-alvo, e a UJ-4 não começa pela UI. A 6.6 e a 8.7 estavam como feitas.
4. **Comandos do motor sem botão no `game/`:** negociar ou recusar proposta de clube (`NegociarProposta`, `RecusarProposta` em `crates/engine/src/dto.rs:289-296`), pedir renovação ou aumento e pedir demissão do técnico (`crates/core/src/command.rs:63-66`), convocar uma lista própria (`Convocar`, `command.rs:72`), escolher a partida no choque de agenda (`EscolherPartida`, `command.rs:69`) e trocar o número de camisa (`DefinirNumero`). O motor faz; a UI não deixa o usuário fazer.
5. **Feed sem filtros:** o motor tem `feed_view` com filtros (`crates/engine/src/views/feed.rs:28`), mas a UI lê `world.feed` direto (`s.rs:1263`) e não filtra por clube, competição nem tipo (story 8.9).
6. **Story 20.5** (campo 2D ao vivo) está coberta pelo FR-64 e pelo FR-49: `game/src/pitch.rs:128` com testes em `pitch.rs:874-1008`. Fica `done`.
7. **Story 17.2** está `ready-for-dev` no yaml, mas o `data-builder patch`, `export-csv`, `import-csv` e `uaifoot pack unpack` existem (`crates/data-builder/src/main.rs:47-50`). Fica `done` (a parte do editor vai com o épico 15).
8. **Pack só pelo repositório no desktop:** `c.rs:378-386` monta o pack de `data/sample` pelo caminho de compilação. Um binário distribuído não acha o pack. Não há seletor nem importação de `.uaipack` no `game/` (16.3), e o AD-29 conta com o usuário importando o próprio pack na web.
9. **Teste de determinismo no navegador** (1.9, AD-15) vive em `crates/web` (`crates/web/src/lib.rs:932`), que a seção 6 manda apagar. Precisa mudar de lugar antes.
10. **Itens das stories do React que o Bevy ainda não tem:** tela Sobre (versão e `pack_id`, AD-18), relatório de erro em zip (AD-14), CSP e aviso de versão nova na web (AD-13), testes e2e das jornadas (6.18, 7.10, 8.10) e catálogo de textos (NFR-7: os textos estão fixos no código do `game/`).
11. **Amistosos:** a UI só oferece 3 sugestões fixas, sempre em casa (`g.rs:225-245`); a 10.6 pede data, mando e adversário livres.
12. **Pendências antigas que mudaram:** o "mercado da IA parado" melhorou com a 11.7 e hoje é conferido por `mercado_plausivel` (`tests/financas_vinte_temporadas.rs:174`); a IA ainda quase não contrata livres (comentário em `:206`).

---

## Stories

### Épico 1 — Mundo reproduzível pela seed

| Story | Status | Evidência | Falta |
|---|---|---|---|
| 1.1 Workspace e portões de CI | feito | `.github/workflows/ci.yml`, `scripts/gates.sh` | — |
| 1.2 Tipos base e RNG | feito | `crates/core/src/rng.rs:63` | — |
| 1.3 Pack fictício e `.uaipack` | feito | `crates/pack/src/loader.rs:67`, `data/sample/` | — |
| 1.4 Novo jogo por pack e seed | feito | `crates/engine/src/session.rs:827` | — |
| 1.5 Ciclo do dia com escrita única | feito | `crates/core/src/cycle.rs:46` | — |
| 1.6 Salvar e carregar | feito | `crates/engine/src/session.rs:528`, `crates/save/src/format.rs:20` | — |
| 1.7 Opções do save e autosave | feito | `crates/core/src/world.rs:131`, `crates/engine/tests/options_autosave.rs` | — |
| 1.8 Log de replay | feito | `crates/save/src/replay.rs:35`, `crates/cli/src/cmd_replay.rs:12` | — |
| 1.9 Determinismo no navegador | feito | `crates/web/src/lib.rs:932`, job wasm em `ci.yml:60-90` | mover o teste para fora de `crates/web` antes da limpeza |

### Épico 2 — Partidas que valem

| Story | Status | Evidência | Falta |
|---|---|---|---|
| 2.1 Jogadores e atributos | feito | `crates/core/src/entities/player.rs:194` | — |
| 2.2 Árbitros e Leis como dados | feito | `crates/core/src/entities/referee.rs:10`, `crates/core/src/match_sim/laws.rs:46` | — |
| 2.3 Motor minuto a minuto | feito | `crates/core/src/match_sim/minute.rs:61` | — |
| 2.4 Cartões, lesões, trocas e W.O. | feito | `crates/core/src/match_sim/state.rs:366` | — |
| 2.5 Árbitro que erra e VAR | feito | `crates/core/src/match_sim/var.rs:75` | — |
| 2.6 Prorrogação e pênaltis | feito | `crates/core/src/match_sim/shootout.rs:77` | — |
| 2.7 Tática no motor | feito | `crates/core/src/tactics.rs:26` | — |
| 2.8 Notas e moral | feito | `crates/core/src/match_sim/ratings.rs:96` | — |
| 2.9 Recuperação, moral e forma | feito | `crates/core/src/living_world/recovery.rs` | — |
| 2.10 Calibragem 10 mil partidas | feito | `crates/cli/src/cmd_calibrate.rs:91`, `ci.yml:143` | — |

### Épico 3 — Calendário nacional completo

| Story | Status | Evidência | Falta |
|---|---|---|---|
| 3.1 Liga com desempates | feito | `crates/core/src/competitions/league.rs:409` | — |
| 3.2 Mata-mata e finais | feito | `crates/core/src/competitions/knockout.rs:45` | — |
| 3.3 Grupos e fases encadeadas | feito | `crates/core/src/competitions/groups.rs:40` | — |
| 3.4 Calendário integrado | feito | `crates/core/src/competitions/calendar.rs:68` | — |
| 3.5 Virada, acesso e rebaixamento | feito | `crates/core/src/competitions/season_rollover.rs:83` | — |
| 3.6 Ranking CBF | feito | `crates/core/src/competitions/cbf_ranking.rs:19` | tela própria do ranking (a View `cbf_ranking_view` existe e não tem tela) |
| 3.7 Pack com o calendário nacional | feito | `data/sample/calendario.ron`, `data/sample/competicoes/` | — |
| 3.8 Histórico compacto | feito | `crates/core/src/competitions/history.rs:21`, `tests/twenty_seasons.rs:24` | — |
| 3.9 Dez temporadas | feito | `tests/ten_seasons.rs:13` | — |

### Épico 4 — Carreira do técnico

| Story | Status | Evidência | Falta |
|---|---|---|---|
| 4.1 Técnico e ficha | feito | `crates/core/src/career/profile.rs:15` | — |
| 4.2 Caixa e política padrão | feito | `crates/core/src/inbox.rs:338`, `s.rs:2522` | — |
| 4.3 Eventos, prioridade e feed | feito | `crates/core/src/events.rs:12` | — |
| 4.4 Propostas iniciais | feito | `crates/core/src/career/offers.rs:41`, `s.rs:1877` | — |
| 4.5 Confiança, ultimato e demissão | feito | `crates/core/src/career/confidence.rs:284` | — |
| 4.6 Avaliação de fim de temporada | feito | `crates/core/src/career/season_eval.rs:12`, `s.rs:5779` | — |
| 4.7 Contrato e troca de clube | feito | `crates/core/src/entities/contract.rs:17` | UI de renovação e demissão (ver 8.6) |
| 4.8 Dança das cadeiras | feito | `crates/core/src/career/ai_coaches.rs:36` | — |
| 4.9 Ranking de técnicos | feito | `crates/core/src/career/ranking.rs:18`, `s.rs:5916` | — |
| 4.10 Jornadas UJ-1 e UJ-3 no core | feito | `tests/uj_core.rs`, commit `afda746` | — (yaml dizia `ready-for-dev`) |

### Épico 5 — Seleções nacionais

| Story | Status | Evidência | Falta |
|---|---|---|---|
| 5.1 Seleções e estrangeiros gerados | feito | `crates/core/src/national/generation.rs:71` | — |
| 5.2 Competições de seleções | feito | `crates/core/src/national/competitions.rs:33`, `data/sample/competicoes/copa-do-mundo-*.ron` | — |
| 5.3 Cargo vago e convite | feito | `crates/core/src/national/appointment.rs:27` | — |
| 5.4 Clube e seleção juntos | feito | `crates/core/src/world.rs:155` (`delegacoes`) | escolher a partida na UI (ver 8.7) |
| 5.5 Convocação | feito | `crates/core/src/national/callup.rs:29` | lista própria na UI (ver 8.7) |
| 5.6 Seleção-alvo e UJ-4 no core | feito | `crates/engine/src/views/national.rs:12` | o assistente não grava a seleção-alvo (ver 6.6) |

### Épico 6 — Jogar a carreira (avaliado no host Bevy)

| Story | Status | Evidência | Falta |
|---|---|---|---|
| 6.1 App com `GameClient` | feito | substituído pelo host Bevy (AD-29), `game/src/main.rs` | — |
| 6.2 Tokens, temas e tipografia | feito | `game/src/ui.rs:59-71` | — |
| 6.3 Layout, navegação e atalhos | feito | `s.rs:399` (shell), `s.rs:657` (barra lateral), `s.rs:1970` (`?`) | — |
| 6.4 Identidade visual | feito | `game/src/ui.rs:356` (escudos) | — |
| 6.5 Interação e retorno | feito | toast em `m.rs:1243`, confirmações | — |
| 6.6 Assistente e ficha | parcial | `s.rs:1452-1810` | posição do passado, formação preferida, pretensões, apresentação e seleção-alvo (fixos em `m.rs:280-292`) |
| 6.7 Início | feito | `s.rs:2090` | — |
| 6.8 Propostas e escolha | parcial | `s.rs:1877` | negociar e recusar (só "Aceitar" em `s.rs:1956`) |
| 6.9 Caixa de entrada | feito | `s.rs:2522` | — |
| 6.10 Avançar sem travar | feito | `s.rs:1183`, `c.rs:988` | — |
| 6.11 Calendário | feito | `s.rs:2680` | — |
| 6.12 Salvar e carregar no desktop | feito | `c.rs:488`, `crates/engine/src/storage.rs` | — |
| 6.13 Salvar e carregar no navegador | feito | `game/src/web.rs:180` (IndexedDB) | — |
| 6.14 Configurações e Sobre | parcial | `s.rs:6075` | tela Sobre com versão e `pack_id` (AD-18) |
| 6.15 Fim de temporada e demissão | feito | `s.rs:5779`, `s.rs:5841` | — |
| 6.16 Erros e relatório de bug | parcial | erros viram toast | relatório zip (autosave + replay + log) e `tracing` no `game/` (AD-14) |
| 6.17 Site offline, seguro e versionado | parcial | `game/web/sw.js`, `game/web/manifest.webmanifest` | CSP por `<meta>`, aviso de versão nova com recarga confirmada, versões em `/vX.Y.Z/` (AD-13) |
| 6.18 Jornadas UJ-1, UJ-3, UJ-5 | parcial | e2e só no `app/ui/e2e/` | jornadas automatizadas no host Bevy |

### Épico 7 — Dia de jogo na tela

| Story | Status | Evidência | Falta |
|---|---|---|---|
| 7.1 Elenco | feito | `s.rs:3245` | — |
| 7.2 Ficha do jogador | feito | `s.rs:2984` | — |
| 7.3 Campo tático em grade | feito | `game/src/screens/lineup.rs:100` | — |
| 7.4 Painéis de tática | feito | `s.rs:3491`, `s.rs:3788` (ordem dos pênaltis) | força do reserva nas sugestões do auxiliar (`s.rs:3540`) |
| 7.5 Partida ao vivo no engine | feito | `crates/engine/src/session_live_tests.rs:157` | — |
| 7.6 Pré-jogo | feito | `s.rs:4285` | histórico de confrontos (FR-54, em andamento) |
| 7.7 Rodada ao vivo | feito | `s.rs:4909`, `s.rs:5269` | — |
| 7.8 Substituições, intervalo e preleção | feito | `s.rs:5406` | — |
| 7.9 Pós-jogo com notas | feito | `s.rs:5519`, `s.rs:5665` | — |
| 7.10 Jornada UJ-2 | parcial | igualdade pular × assistir em `session_live_tests.rs:157` | e2e da semana de jogo no host Bevy |

### Épico 8 — Explorar o mundo

| Story | Status | Evidência | Falta |
|---|---|---|---|
| 8.0 Adequação da UI/UX | parcial | arranjo de celular (`s.rs:440`), escala (AD-29) | itens do FR-50 na seção 1 das pendências; desktop sem pack embutido; medição automática de corte |
| 8.1 Tabela de dados avançada | parcial | ordenar e filtrar (`s.rs:322-358`), Observar (`b.rs:781`), comparar (`s.rs:3118`) | escolher colunas e salvar filtros com nome |
| 8.2 Competições, zonas e artilharia | parcial | `s.rs:3849` | só as competições do clube; resumo do regulamento e última rodada |
| 8.3 Grupos, chaves e seleção da rodada | parcial | `b.rs:683-760`, seleção da rodada `b.rs:849` | cartões de campeão e vice; aba Estaduais com as 27 UFs; assistências (FR-54, em andamento) |
| 8.4 Clubes e ficha | feito | `b.rs:159`, `b.rs:325` | — |
| 8.5 Técnicos e ranking | feito | `s.rs:5916`, `b.rs:547` | — |
| 8.6 Carreira | parcial | `s.rs:3935-4285` | pedir renovação ou aumento e pedir demissão na UI |
| 8.7 Seleção, progresso e convocação | parcial | `s.rs:5998`; convocação pela Caixa (`s.rs:2477`) | seleção-alvo no assistente; tabela de elegíveis para convocar; jogos da data e escolha da partida no conflito |
| 8.8 Busca global | feito | `b.rs:456`, `crates/engine/src/views/clubs.rs:220` | — |
| 8.9 Feed e ticker | parcial | ticker `s.rs:1014`, feed `s.rs:1263`, prioridades `s.rs:6061` | página de feed com filtros por clube, competição e tipo (usar `feed_view`); feed como rede social (P1) |
| 8.10 UJ-4 e regra dos 2 cliques | não feito | — | e2e da UJ-4 e teste dos 2 cliques no Bevy |

### Épico 9 — Pack real e release

| Story | Status | Evidência | Falta |
|---|---|---|---|
| 9.1 Levantamento dos dados | não feito | — | tudo |
| 9.2 `data-builder fetch` | não feito | subcomandos em `crates/data-builder/src/main.rs:44-50` não têm `fetch` | tudo |
| 9.3 `data-builder build` | não feito | — | tudo |
| 9.4 Escudos reais com fallback | parcial | `crates/data-builder/src/fallback_png.rs`, `crates/pack/src/loader.rs:45` | fonte dos escudos reais; o `game/` não exibe PNG do pack |
| 9.5 Lista de exclusão | não feito | — | tudo |
| 9.6 Pipeline de release | não feito | só `web.yml` publica o site | tag, instaladores desktop, pack no artefato |
| 9.7 Fechamento do 0.1 | não feito | — | depende de 9.1 a 9.6 |

### Épico 10 — Mundo vivo (0.2)

| Story | Status | Evidência | Falta |
|---|---|---|---|
| 10.1 Evolução por idade | feito | `crates/core/src/living_world/aging.rs:31` | — |
| 10.2 Aposentadoria e regens | feito | `aging.rs` | — |
| 10.3 Lesões por condição e sequência | feito | `crates/core/src/living_world/injuries.rs:7` | — |
| 10.4 Treinos | feito | `crates/core/src/gestao/treino.rs:20`, `g.rs:45` | — |
| 10.5 Base sub-21 | feito | `g.rs:184` (promover júnior) | — |
| 10.6 Amistosos e torneios | parcial | `crates/core/src/gestao/amistosos.rs:18`, `g.rs:195-245` | escolher data, mando e adversário (hoje 3 sugestões fixas, só em casa); torneios de pré-temporada (FR-60, em andamento) |
| 10.7 Finanças do clube | feito | `crates/core/src/gestao/financas.rs:22`, `g.rs:296` | — |
| 10.8 Orçamento, crise e empréstimo | feito | `crates/core/src/gestao/mod.rs:91-93`, `g.rs:333-348` | — |
| 10.9 Finanças na confiança e na nota | feito | commit `bae48b7` | — |
| 10.10 Fechamento do 0.2 | parcial | `tests/financas_vinte_temporadas.rs:49` (ignorado, roda à mão ou no job semanal) | nível médio de cada liga por temporada; rodar com o pack real (épico 9) |

### Épico 11 — Mercado (0.3)

| Story | Status | Evidência | Falta |
|---|---|---|---|
| 11.1 Contratos e central | feito | `crates/core/src/mercado/mod.rs:34`, aba Contratos em `mk.rs:860` | — |
| 11.2 Janelas e limites | feito | commit `cfe9b6b` | — |
| 11.3 Proposta ao clube | feito | `crates/core/src/mercado/ofertas.rs:12`, `mk.rs:227` | — |
| 11.4 Negociação com jogador | feito | `PedidoMercado::OferecerContrato` em `mk.rs:251` | — |
| 11.5 Livres, pré-contrato e juniores | feito | commit `8310fff` | — |
| 11.6 Tela Contratações | feito | `mk.rs:860`, `mk.rs:261` | — |
| 11.7 IA de mercado | feito | `crates/core/src/mercado/ia.rs` | a IA quase não contrata livres |
| 11.8 Rumores | feito | `crates/core/src/mercado/ia.rs:26` | — |
| 11.9 Satisfação e pedidos | feito | `crates/core/src/mercado/satisfacao.rs:14` | — |
| 11.10 Promessas, líderes e camisa | parcial | `satisfacao.rs:89`, `satisfacao.rs:236` | trocar o número de camisa na UI (`DefinirNumero` existe no engine) |
| 11.11 Fechamento do 0.3 | feito | `tests/financas_vinte_temporadas.rs:174` | — |

### Épico 12 — Meu clube (0.4)

| Story | Status | Evidência | Falta |
|---|---|---|---|
| 12.1 Setores, preços e público | feito | `crates/core/src/gestao/estadio.rs:27`, `g.rs:583` | — |
| 12.2 Obras | feito | `g.rs:675` | a IA não faz obras |
| 12.3 Gramado, clima, altitude, aluguel | feito | `estadio.rs:347` | clima com seed fixa |
| 12.4 Patrocínio | feito | `crates/core/src/gestao/patrocinio.rs:23`, `g.rs:693` | — |
| 12.5 Tela Meu clube | feito | `g.rs:456` | — |
| 12.6 Fechamento do 0.4 | feito | `tests/financas_vinte_temporadas.rs:236` | — |

### Épico 13 — Competições continentais (0.5)

| Story | Status | Evidência | Falta |
|---|---|---|---|
| 13.1 Clubes estrangeiros | feito | `crates/core/src/competitions/continental.rs:19` | — |
| 13.2 Libertadores | feito | `data/sample/competicoes/libertadores.ron` | — |
| 13.3 Sul-Americana e Recopa | feito | `data/sample/competicoes/recopa.ron` | — |
| 13.4 Calendário sem conflito | feito | `crates/core/src/competitions/calendar.rs:159` | — |
| 13.5 Mundial e Super Mundial | feito | `data/sample/competicoes/mundial-de-clubes.ron` | — |

### Épico 14 — Carreira de décadas (1.0.0)

| Story | Status | Evidência | Falta |
|---|---|---|---|
| 14.1 Atributos do técnico evoluem | feito | `crates/core/src/career/experiencia.rs:11`, `s.rs:4176` | — |
| 14.2 Cursos de licença | feito | `command.rs:78`, `s.rs:4201` | — |
| 14.3 Prêmios | feito | `crates/core/src/career/premios.rs:21`, `s.rs:4121` | — |
| 14.4 Histórico por décadas | feito | `crates/core/src/career/historico.rs:12`, `s.rs:3998` | — |

### Épico 15 — Editor de packs e formato 1.0.0

| Story | Status | Evidência | Falta |
|---|---|---|---|
| 15.1 a 15.5 | em andamento | `crates/engine/src/pack_editor.rs` (só fachada), `crates/save/src/migration.rs` (só confere a versão) | — |
| 15.6 Fechamento do 1.0.0 | não feito | — | depende de 15.1 a 15.5, épico 9, tela Sobre |

### Épico 16 — Tela inicial e gestão de saves (0.6)

| Story | Status | Evidência | Falta |
|---|---|---|---|
| 16.1 Tela inicial unificada | parcial | `s.rs:1292` | cartão Continuar com clube, técnico, temporada e data; entrada do Editor |
| 16.2 Gerenciador de saves | parcial | `b.rs:11`, `.bak` em `c.rs` | busca e filtro; escudo, versão do formato e marca de autosave na linha |
| 16.3 Seletor de packs | não feito | `c.rs:378` (só o pack de exemplo) | listar e importar `.uaipack`; e2e do ciclo da tela inicial |

### Épico 17 — Editor avançado, patches e importador

| Story | Status | Evidência | Falta |
|---|---|---|---|
| 17.1 Assets PNG no pack | parcial | `crates/pack/src/loader.rs:45-59` | o `game/` mostrar os PNGs; editar no editor (épico 15) |
| 17.2 Patches e CSV | feito | `crates/data-builder/src/patch.rs`, `crates/data-builder/src/csv.rs` | aplicar pelo editor (épico 15) |
| 17.3 Importador da base | parcial | `crates/data-builder/src/brasfoot.rs`, `crates/data-builder/tests/brasfoot_fixtures.rs:592` | "Importar do Brasfoot" no `game/` desktop, com progresso |
| 17.4 Importador de saves | não feito | — | experimental, depois do 1.0.0 |
| 17.5 Fechamento do 0.7 | parcial | `brasfoot_fixtures.rs:560-592` | teste do editor (épico 15); abrir no `game/` o jogo importado |

### Épico 18 — Ligas estrangeiras jogáveis

| Story | Status | Evidência | Falta |
|---|---|---|---|
| 18.1 a 18.4 | em andamento | — | — |

### Épico 19 — Leilão e peneiras

| Story | Status | Evidência | Falta |
|---|---|---|---|
| 19.1 Leilão | não feito | — | tudo |
| 19.2 Peneiras | não feito | — | tudo |
| 19.3 Fechamento da v1.1.0 | não feito | — | tudo |

### Épico 20 — Continentais globais, Live Table, Overhaul e rivalidades

| Story | Status | Evidência | Falta |
|---|---|---|---|
| 20.1 Continentais de outras confederações | não feito | — | depende do épico 18 |
| 20.2 Live Table | feito | `crates/engine/src/views/competitions.rs:517`, `s.rs:5343` | acesso no arranjo compacto e no celular |
| 20.3 Presets de dificuldade | feito | `crates/rules/src/difficulty.rs:12`, `s.rs:1697` | — |
| 20.4 Rivalidades e clássicos | feito | `crates/core/src/world.rs:261`, selo em `s.rs:4311` e `s.rs:5041` | — |
| 20.5 Campo 2D leve | feito | coberta pelo FR-64: `game/src/pitch.rs:128`, testes `pitch.rs:874-1008` | linha tracejada do passe (P3) |

### Épico 21 — Comparador, recordes, táticas e idioma

| Story | Status | Evidência | Falta |
|---|---|---|---|
| 21.1 Comparador | feito | `s.rs:3118` | comparar 3 (hoje 2) |
| 21.2 Recordes | feito | `crates/core/src/records.rs:13`, `crates/engine/src/views/records.rs:60` | — |
| 21.3 Exportar e importar táticas | não feito | — | tudo |
| 21.4 Multi-idioma | não feito | textos fixos no `game/` | catálogo de textos e `en`/`es` |

---

## FRs

| FR | Status | Evidência | Falta |
|---|---|---|---|
| FR-1 Novo jogo | parcial | `s.rs:1452`, `crates/engine/src/session.rs:827` | escolher o pack (16.3) |
| FR-2 Ficha do técnico | parcial | `m.rs:273` | posição, formação preferida, pretensões, apresentação e seleção-alvo |
| FR-3 Propostas | parcial | `s.rs:1877` | negociar e recusar na UI; renovação e demissão na UI |
| FR-4 Confiança e demissão | feito | `crates/core/src/career/confidence.rs:284` | — |
| FR-5 Ranking de técnicos | feito | `crates/core/src/career/ranking.rs:18` | — |
| FR-6 Convite de seleção | parcial | `crates/core/src/national/appointment.rs:27` | seleção-alvo e escolha da partida na UI |
| FR-7 Convocação | parcial | `crates/core/src/national/callup.rs:29` | lista própria na UI |
| FR-8 Avanço | feito | `crates/engine/src/session.rs:887`, `c.rs:988` | — |
| FR-9 Competições nacionais | feito | `data/sample/competicoes/` | — |
| FR-10 Ranking CBF | feito | `crates/core/src/competitions/cbf_ranking.rs:19` | — |
| FR-11 Minuto a minuto | feito | `crates/core/src/match_sim/minute.rs:61` | — |
| FR-12 Leis da IFAB | feito | `crates/core/src/match_sim/laws.rs:46` | — |
| FR-13 Rodada ao vivo | feito | `s.rs:4909` | — |
| FR-14 Notas | feito | `crates/core/src/match_sim/ratings.rs:96`, `s.rs:5665` | — |
| FR-15 Atributos | feito | `crates/core/src/entities/player.rs:194` | — |
| FR-16 Tática | parcial | `s.rs:3491` | número de camisa na UI; força do reserva nas sugestões |
| FR-17 Mesma UI nos alvos | parcial | build web (`scripts/build-web.sh`, `.github/workflows/web.yml`) | desktop distribuível com o pack embutido |
| FR-18 Telas | parcial | `m.rs:32` (todas as telas do protótipo menos o Editor) | lacunas do épico 8 |
| FR-19 Feed | parcial | `s.rs:1014`, `s.rs:1263` | filtros por clube, competição e tipo; feed como rede social |
| FR-20 Saves | parcial | `c.rs:488`, `b.rs:11` | migração de versões (15.5, em andamento) |
| FR-21 Pack real no release | não feito | — | épico 9 |
| FR-22 data-builder de fontes públicas | não feito | — | épico 9 |
| FR-23 Lista de exclusão | não feito | — | épico 9 |
| FR-24 Evolução | feito | `crates/core/src/living_world/aging.rs:31` | — |
| FR-25 Treino | feito | `crates/core/src/gestao/treino.rs:20`, `g.rs:45` | — |
| FR-26 Finanças | feito | `crates/core/src/gestao/financas.rs:22` | prêmio por torneio (hoje valor único, `crates/rules/src/finance_rules.rs:62`) |
| FR-27 Transferências | feito | `crates/core/src/mercado/ofertas.rs:12` | — |
| FR-28 Negociação | feito | `mk.rs:227-251` | — |
| FR-29 IA de mercado e rumores | feito | `crates/core/src/mercado/ia.rs:26` | IA quase não contrata livres |
| FR-30 Satisfação | feito | `crates/core/src/mercado/satisfacao.rs:14` | — |
| FR-31 Estádio | feito | `crates/core/src/gestao/estadio.rs:27`, `g.rs:456` | IA sem obras |
| FR-32 Patrocínio | feito | `crates/core/src/gestao/patrocinio.rs:23` | — |
| FR-33 Continentais | feito | `crates/core/src/competitions/continental.rs:19` | — |
| FR-34 Cursos, prêmios, histórico | feito | `crates/core/src/career/premios.rs:21` | — |
| FR-35 Editor de packs | em andamento | — | — |
| FR-36 Configurações | feito | `s.rs:6075`, `c.rs:171` (`Prefs`) | idioma (FR-48) |
| FR-37 Países ativos | em andamento | — | — |
| FR-38 Carreira internacional | em andamento | — | — |
| FR-39 Leilão | não feito | — | 19.1 |
| FR-40 Peneiras | não feito | — | 19.2 |
| FR-41 Continentais globais | não feito | — | 20.1 |
| FR-42 Live Table | feito | `s.rs:5343` | acesso no arranjo compacto |
| FR-43 Presets de dificuldade | feito | `crates/rules/src/difficulty.rs:12` | — |
| FR-44 Rivalidades | feito | `crates/core/src/world.rs:261` | — |
| FR-45 Comparador | feito | `s.rs:3118` | — |
| FR-46 Recordes | feito | `crates/core/src/records.rs:13` | — |
| FR-47 Táticas portáveis | não feito | — | 21.3 |
| FR-48 Multi-idioma | não feito | — | 21.4 |
| FR-49 Campo 2D | feito | `game/src/pitch.rs:128` | — |
| FR-50 Interface adaptável | parcial | arranjos em `s.rs:399-555` | ao vivo no celular, ordenar no celular, dois monitores (seção 1 das pendências) |
| FR-51 Competições opcionais | em andamento | — | — |
| FR-52 Empréstimo bancário | feito | `crates/core/src/gestao/mod.rs:91`, `g.rs:348` | — |
| FR-53 Candidatar-se a vagas | feito | `crates/core/src/career/candidatura.rs:18`, `s.rs:4066` | — |
| FR-54 Confrontos e assistências | em andamento | — | — |
| FR-55 Áudio | em andamento | — | — |
| FR-56 Treino delegado e renovação automática | parcial | renovação automática em `crates/core/src/mercado/mod.rs:629`, `mk.rs:795` | delegar o treino ao auxiliar (só há o plano padrão, `treino.rs:64`) |
| FR-57 Patrimônio do técnico | feito | `crates/core/src/career/patrimonio.rs:16`, `s.rs:4237` | — |
| FR-58 Pênalti interativo | em andamento | — | — |
| FR-59 Ranking de seleções | em andamento | — | — |
| FR-60 Torneio amistoso do usuário | em andamento | — | — |
| FR-61 Multar jogador | feito | `crates/core/src/mercado/mod.rs:350`, `mk.rs:317` | — |
| FR-62 Aposentar com sucessor | em andamento | — | — |
| FR-63 Status de estrela | feito | `crates/core/src/mercado/mod.rs:200`, `mk.rs:198` | — |
| FR-64 Campo 2D fiel à escalação | feito | `game/src/pitch.rs:230`, testes `pitch.rs:874-1008` | número do reserva rival, gol contra e mudança tática da IA (P3) |

Contagem dos FRs: 34 feitos, 12 parciais, 8 não feitos, 10 em andamento (inclui FR-35, que vem do épico 15).

## NFRs

| NFR | Status | Evidência | Falta |
|---|---|---|---|
| NFR-1 Desempenho | parcial | `crates/engine/benches/engine.rs`, `.github/workflows/perf.yml` | medir no build web do Bevy |
| NFR-2 Determinismo | feito | `tests/determinism.rs`, `tests/golden_save.rs`, job wasm | manter o teste wasm depois de apagar `crates/web` |
| NFR-3 Offline | feito | `game/web/sw.js`, fontes em `game/assets/fonts/` | — |
| NFR-4 Tamanho do save | feito | `tests/twenty_seasons.rs:24`, `.github/workflows/save-size.yml` | — |
| NFR-5 Acessibilidade | parcial | `game/src/ui.rs:59-71`, `m.rs:1531` | foco preso no diálogo aberto |
| NFR-6 Tela | parcial | arranjos de 320×480 a HiDPI | ao vivo em 360×640 |
| NFR-7 Idioma | parcial | pt-BR em todo o `game/` | textos fora de catálogo (fixos no código) |
| NFR-8 Reproduzir bugs | parcial | `crates/cli/src/cmd_replay.rs:12` | relatório de erro no `game/` |
| NFR-9 Plataformas | parcial | site web pelo `web.yml` | instaladores desktop (épico 9.6) |
| NFR-10 Identidade | feito | nada de "Prancheta" ou "Brasfoot" em `game/src` | — |
| NFR-11 Qualidade de marco | parcial | fechamentos 11.11 e 12.6 | 9.7, 10.10, 15.6, 16.3, 17.5 |

## ADs com regra pendente

- **AD-12 e AD-18:** pack real só em release, release por tag, tela Sobre. Nada feito (épico 9).
- **AD-13:** CSP e versão nova com recarga confirmada no site do Bevy.
- **AD-14:** relatório de erro e `tracing` no `game/`.
- **AD-15:** teste wasm de determinismo em `crates/web` (a mover); e2e e medição de tela eram do `app/` e não existem para o Bevy (o AD-29 propõe o roteiro `UAIFOOT_SCRIPT` como verificação visual).
- **AD-19 a AD-22:** épicos 18 e 19 (18 em andamento).
- **AD-26:** táticas portáveis e i18n, não feitos.
- **AD-6:** a frase sai do `game/` a partir do evento estruturado, como manda a regra, mas sem catálogo i18n.
