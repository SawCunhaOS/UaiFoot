# Epic 7 Context: Dia de jogo na tela

<!-- Compiled from planning artifacts. Edit freely. Regenerate with compile-epic-context if planning docs change. -->

## Goal

Entregar no navegador e no desktop a jornada completa da semana e do dia de jogo: elenco e numeração, ficha de atleta em gaveta lateral, escalação em grade tática e painéis táticos, partida ao vivo passo a passo no engine com intervenções determinísticas, pré-jogo, narração em texto com VAR e placares paralelos, pausas de substituição/intervalo/preleção e pós-jogo com notas em estrelas e memória de cálculo. Este épico fecha o loop central de decisão tática no marco 0.1, garantindo resultado idêntico entre assistir e pular jogos nas duas plataformas.

## Stories

- Story 7.1: Elenco
- Story 7.2: Ficha do jogador em gaveta
- Story 7.3: Campo tático em grade
- Story 7.4: Painéis de tática
- Story 7.5: Partida ao vivo no engine
- Story 7.6: Pré-jogo
- Story 7.7: Tela da rodada ao vivo
- Story 7.8: Substituições, intervalo e preleção
- Story 7.9: Pós-jogo com notas e cálculo
- Story 7.10: Jornada UJ-2 de ponta a ponta

## Requirements & Constraints

- **Elenco e atletas:** Atributos inteiros 1–99 (Técnicos, Físicos, Mentais, Goleiro), até 2 características dentre 10 configuradas em regras, condição, moral, média de estrelas e situação textual (suspenso, lesionado N dias, dúvida, pendurado). Juniores mostram só faixa qualitativa de potencial. Trocar camisa permuta números em uso.
- **Grade tática e escalação:** A célula (dimensão do pack) define a posição real (GOL, ZAG, LD, LE, ALA, VOL, MC, MEI, PD, PE, SA, CA) e a perda de familiaridade: natural (0%), adaptado (~10%) ou improvisado (~25%). Suspensos e lesionados são bloqueados com motivo. Cobre formações, postura, marcação, concentração de ataques, capitão, cobradores (pênalti ordenado, falta, escanteio), funções/instruções individuais, escalação automática pela condição e sugestão de rodízio (< 70%). Posicionamento com/sem bola fica fora do escopo.
- **Rodada ao vivo, Leis e intervenções:** A partida avança minuto a minuto com todos os jogos da data concentrada, velocidades 1×/2×/4×, pausa manual e salto ao fim. Pausa sozinho no intervalo e em lesão que exija troca. Aplica limites configuráveis de trocas/paradas (padrão: 5 trocas em 3 paradas, intervalo livre, +1/+1 na prorrogação, sem retorno e W.O. < 7 atletas). Lesionado sem trocas permite "seguir no sacrifício" (−40%) ou ficar com 10. O VAR destaca análise, tempo de checagem e decisão. Preleção no intervalo (elogiar, cobrar intensidade, pedir calma) gera efeito e reação individual vindos do motor.
- **Pós-jogo e estrelas:** Notas 0,5–10 em meias estrelas (`s/n` se < 15 min sem lance), com cálculo item a item expansível. Nota ≥ 8 sobe moral e marca seleção da rodada; ≤ 4 reduz moral; maior nota define o craque do jogo.
- **Limites do 0.1 e determinismo:** Sem contrato, salário, valor, satisfação, mercado, insatisfação por camisa ou bicho no caixa. Sem intervenção, avançar minuto a minuto ou pular produz o mesmo hash em Linux, Windows (1 ou N threads) e WebAssembly, offline, sem travar a UI e em `pt-BR` externalizado.

## Technical Decisions

- **Núcleo puro e escrita única:** `uaifoot-core` bane I/O, `HashMap` e float (pontos-base inteiros; RNG stateless via `SeedTree::stream` com `ChaCha8` / SplitMix64). Numeração, `DefinirEscalacao`, tática, trocas, postura, preleção e sacrifício entram via `engine.send(UserCommand)`, aplicados em `crates/core/src/{command.rs, apply.rs}` por etapas-barreira com `order_key` estável; omissões usam `politica_padrao` (`crates/core/src/inbox.rs`).
- **Partida ao vivo no Engine:** No dia de jogo do usuário, `advance()` (`crates/engine/src/session.rs`) retorna `PreMatch(match_id)` antes de `MatchDay`, instanciando `MatchState` no `World` (`crates/core/src/match_sim/{mod.rs, state.rs, minute.rs, laws.rs, var.rs, shootout.rs, ratings.rs}`). `match_step(until: Minuto | Fim)` avança todas as partidas do dia juntas; `PostMatch..DayReport` rodam ao fim de todas. `save()` falha com partida aberta. `Send`, `Advance` e `MatchStep` entram no log de replay com `(data, etapa, minuto)`, e `tests/determinism.rs` inclui partida ao vivo com intervenção. O relógio 1×/2×/4× pertence ao host/UI.
- **Views, protocolo e i18n:** Força do time, familiaridade, escalação rival, estatísticas, placares da rodada e cálculo das estrelas saem apenas de `crates/engine/src/views/{squad.rs, player.rs, tactics.rs, match_live.rs, home.rs, competitions.rs}` como JSON (`crates/engine/src/dto.rs`, `camelCase`, `{ type, data }`) sobre `GameClient` (`TauriClient` / `WorkerClient`), gerando `app/ui/src/bindings.ts` via `specta`. `GameEvent` (`crates/core/src/events.rs`) traz só variante no passado, IDs e números; a UI monta frases com `app/ui/src/i18n/pt-BR/*.json` e `app/ui/src/i18n/textRng.ts`.
- **Módulos canônicos:** Regras em `crates/rules/src/{laws.rs, player_rules.rs}` e tática em `crates/core/src/tactics.rs`. UI (`app/ui/src/`): `layouts/{AppShell.tsx, MatchShell.tsx}`, `screens/{elenco/, tatica/, partida/, inicio/}` (sem importação entre telas), `components/{PlayerDrawer.tsx, TacticalGrid.tsx, StarRating.tsx, KitSvg.tsx, ClubCrest.tsx, CountryFlag.tsx, MeterBar.tsx, PillTabs.tsx, ConfirmDialog.tsx, DataTable.tsx}`, `api/` e `store/uiStore.ts`.

## UX & Interaction Patterns

- **Shells e navegação:** Elenco e Tática usam `AppShell.tsx`; partida usa `MatchShell.tsx` em tela cheia com saída para gestão. O card "Próximo jogo" no Início expõe "Ajustar tática" e "Rodada ao vivo" (≤ 2 cliques), e Avançar no dia do jogo abre o Pré-jogo.
- **Teclado e acessibilidade:** Mínimo `1366×768` sem scroll horizontal, contraste AA (temas escuro esverdeado e claro), fontes locais `Inter` e `Space Grotesk` e alvos ≥ `36 px` (`44 px` nos controles principais). `TacticalGrid.tsx` e trocas aceitam drag-and-drop e clique origem→destino ou setas + `Enter`. Barras, situações, zonas e badges combinam texto, número e ícone.
- **Overlays:** Qualquer nome de atleta abre `PlayerDrawer.tsx` com deep link (`router.tsx`), focus trap e `Esc` devolvendo foco. Escalação automática e rodízio exigem `ConfirmDialog.tsx`.

## Cross-Story Dependencies

- **Internas (`7.1..7.10`):** `7.2` (`PlayerDrawer`) atende `7.1`, `7.4`, `7.6` e `7.9`. `7.3` (`TacticalGrid`) precede `7.4` e serve `7.8`. `7.5` (`PreMatch` / `match_step` / intervenções) bloqueia `7.6`–`7.9`. `7.6` aciona `7.3–7.4`; `7.8`–`7.9` rodam sobre `MatchShell` de `7.7`; `7.10` testa a jornada em Playwright + `tauri-driver` (`app/ui/e2e/`).
- **Externas:** Usa partida/Leis/notas/tática (Épico 2), competições (Épico 3), Caixa/urgentes e `politica_padrao` (Épico 4) e `GameClient`/hosts/shell/i18n (Épico 6). Compartilha `PlayerDrawer`, `StarRating` e mini-tabela com o Épico 8; finanças e mercado entram nos Épicos 10–11.
