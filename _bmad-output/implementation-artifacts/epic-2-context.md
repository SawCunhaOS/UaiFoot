# Epic 2 Context: Partidas que valem

<!-- Compiled from planning artifacts. Edit freely. Regenerate with compile-epic-context if planning docs change. -->

## Goal

O Épico 2 entrega o motor determinístico de partidas minuto a minuto do UaiFoot: jogadores, árbitros, Leis da IFAB 2026/27 e VAR em dados, tática em grade, prorrogação e pênaltis, notas em meias estrelas e recuperação diária. Ele forma o núcleo esportivo do marco `0.1`, provando pela CLI antes da UI que a força pondera probabilidades sem roteiro e sustenta zebras calibradas.

## Stories

- Story 2.1: Jogadores com atributos, posições e estado
- Story 2.2: Árbitros e Leis do Jogo como dados
- Story 2.3: Motor de partida minuto a minuto
- Story 2.4: Cartões, lesões, substituições e W.O.
- Story 2.5: Árbitro que erra e protocolo do VAR
- Story 2.6: Prorrogação e pênaltis
- Story 2.7: Tática aplicada no motor
- Story 2.8: Notas em estrelas e efeitos na moral
- Story 2.9: Recuperação diária, moral e forma
- Story 2.10: Calibragem com 10 mil partidas

## Requirements & Constraints

- **Jogadores e familiaridade:** Atributos `u8` (`1–99`) técnicos (finalização, passe, drible, cruzamento, desarme, cabeceio), físicos (velocidade, resistência, força), mentais (posicionamento, decisão, liderança, temperamento) e goleiro (reflexo, posicionamento, saída do gol), potencial oculto, até 2 características dentre 10 do pack e estado (moral, condição, forma, lesão, suspensão). Posições: `GOL`, `ZAG`, `LD`, `LE`, `ALA`, `VOL`, `MC`, `MEI`, `PD`, `PE`, `SA`, `CA`, com perda `0%` (natural), `~10%` (adaptado) ou `~25%` (improvisado). Juniores exibem na View só potencial qualitativo (médio/alto/muito alto).
- **Leis IFAB 2026/27 e VAR em dados:** Substituições configuráveis (5 em 3 paradas; intervalo isento; `+1/+1` na prorrogação; 8 ou 11 em amistosos de seleção; quem sai não volta; lesão sem trocas segue "no sacrifício" a `-40%` ou time com menos um), vermelho por 2 amarelos, suspensão por vermelho ou 3 amarelos, W.O. `< 7` em campo, contagens de 5s/8s/10s, 1 min fora pós-atendimento, vantagem sem cartão se sair gol e cartões à comissão (auxiliar assume na expulsão). Árbitros têm precisão, rigor e condicionamento, podendo divergir de `Truth`. VAR efetivo = `opcao_do_save.unwrap_or(pack)` onde disponível (impedimento semiautomático, 2º amarelo errado, identidade errada e escanteio opcional): erro factual corrige direto; subjetivo vai ao monitor e soma nos acréscimos.
- **Motor, tática, notas e recuperação:** Jogos rodam 90 min + acréscimos (`1–6`/tempo), prorrogação (`2×15`) e pênaltis (5 alternadas + sucessivas) em mata-mata, ponderados por força efetiva (atributos × encaixe × moral × condição × mando), fatores do dia (`±10%`), dia do goleiro, trave, desvio e "jogo da vida", sem roteiro artificial. Tática usa grade (`5×6`) definindo posição real, formação, postura, estilo, funções, instruções, capitão, cobradores, numeração única, autoescalação e rodízio (`< 70%`), barrando inelegíveis. Notas `0,5–10` em meias estrelas (base `5,5` ante `72` + tabela do pack; `"s/n"` se `< 15` min sem lance) guardam extrato e média (mín. 10 jogos), alterando moral (`≥ 8` sobe e seleção da rodada; craque sobe e marca bicho dobrado; `≤ 4` cai). Dias sem jogo recuperam condição por resistência/idade, decrescem lesão/suspensão e atualizam moral/forma.
- **Limites do `0.1` e portões:** Idades, atributos base e contratos estáticos no `0.1`; bicho no caixa entra no `0.2` e insatisfação por camisa no `0.3`. Em 10 mil jogos favorito × azarão (`≥ 10` pontos acima, neutro): `55–60%` vitórias, `~20%` empates, `20–25%` derrotas, `2,8–3,3` gols/jogo e `~45%` vitórias do mandante (com mando). Meta: `~200` jogos `≤ 100 ms` desktop (8T) / `≤ 500 ms` web (1T) e hash idêntico em Linux `1T`/`NT`, Windows e `wasm32`.

## Technical Decisions

- **Crates e módulos canônicos:** Tipos serde puros em `crates/rules/src/{laws.rs, player_rules.rs}` (`LawsDef`, `VarConfig`, `TraitId`, notas, familiaridade, grade). Simulação pura em `crates/core` (depende só de `uaifoot-rules`): `src/entities/{player.rs, referee.rs, club.rs, coach.rs}`, `src/tactics.rs`, `src/match_sim/{mod.rs, state.rs, minute.rs, laws.rs, var.rs, shootout.rs, ratings.rs}` (`MatchInput`, `MatchState`, `MatchPhase`, `MatchResult`) e `src/living_world/{recovery.rs, injuries.rs}`. Carga/validação de `data/sample/` (`regras/*.ron`, `arbitros.json`, `clubes/*.json`, `calendario-2027.ron`) em `crates/pack/src/{schema.rs, validate.rs, loader.rs}`. Fachada síncrona e Views em `crates/engine/src/{session.rs, dto.rs, views/{player.rs, squad.rs, tactics.rs, match_live.rs}}`, CLI `match`/`calibrate` em `crates/cli/src/{cmd_sim.rs, cmd_calibrate.rs}` e portão em `.github/workflows/ci.yml`.
- **Determinismo e inteiros:** `uaifoot-core` bane I/O, relógio, threads, `unsafe`, `unwrap`/`expect`/`panic`, `HashMap`/`HashSet` e floats (`float_arithmetic`/`float_cmp = deny`). Usam-se `Arena<Id, T>` (`PlayerId`, `MatchId`, `RefereeId`, `ClubId`, `CoachId`), `NameTable`/`NameId`, `BTreeMap`/`Vec` ordenado e pontos-base (`0..10_000`), convertendo float só em `engine::views`. Sorteios derivam `ChaCha8` sem estado via SplitMix64 em `SeedTree::stream(seed, SystemTag::Partida, proposito, data, match_id, minuto)` sem `gen_range`. `MatchDay` usa `par_map_sorted` (`crates/core/src/parallel.rs`, feature nativa `parallel`, sequencial no `wasm32`).
- **Escrita única e eventos:** Sistemas `&World -> Vec<Command>` ordenam por `order_key` e aplicam só em `apply(&mut World, Command)` nas barreiras `ComandosDoUsuario → MatchDay → PostMatch → Market → Club → Career → Aggregate → DayReport`. Omissões e IA usam `politica_padrao(&World, decisao)` (`crates/core/src/inbox.rs`), mantendo paridade entre passo a passo e `match_step(Fim)`. Lesões/suspensões em `PostMatch` entram em `desde = D+1`, moral muda por delta saturado e `GameEvent` traz só enum no passado + IDs + inteiros.

## Cross-Story Dependencies

- **Sequência `2.1 → 2.10`:** `2.1` e `2.2` avançam em paralelo como base de entidades/regras. `2.3` depende de `2.1` e `2.2` para criar o motor minuto a minuto, `MatchDay` paralelo e `uaifoot match`. Sobre `2.3` apoiam-se `2.4` (cartões, lesões, trocas via `politica_padrao`, W.O., `PostMatch`), `2.6` (prorrogação/pênaltis) e `2.7` (grade tática, encaixe, autoescalação, rodízio). `2.5` depende de `2.2`, `2.3` e `2.4` para `Truth` × árbitro e VAR. `2.8` depende de `2.3` e `2.4` para notas/moral; `2.9` depende de `2.1`, `2.4` e `2.8` para recuperação diária; `2.10` integra `2.1..2.9` calibrando 10 mil jogos e travando o CI.
- **Interfaces externas:** Consome `Arena`, `SeedTree`, barreiras, `pack`/`save` e CLI do Épico 1, entregando `MatchState`, `MatchResult`, `PostMatch`, `UserCommand` táticos e Views para competições, carreira, seleções e rodada ao vivo no `0.1`, além de ganchos para `0.2` (caixa/evolução) e `0.3` (satisfação).
