# Epic 3 Context: Calendário nacional completo

<!-- Compiled from planning artifacts. Edit freely. Regenerate with compile-epic-context if planning docs change. -->

## Goal

O Épico 3 entrega o motor genérico orientado a dados que executa todo o calendário brasileiro (Séries A–D, Copa do Brasil, copas regionais, Supercopa Rei e 27 estaduais), resolvendo datas sem conflitos, evolução anual de formatos, Ranking CBF, virada determinística de temporada e compactação histórica. Essa base sustenta décadas de simulação autônoma sem regulamentos fixos em Rust, garantindo determinismo multiplataforma e metas rígidas de desempenho e save.

## Stories

- Story 3.1: Liga em pontos corridos com desempates do pack
- Story 3.2: Mata-mata, playoffs e finais
- Story 3.3: Grupos, fases encadeadas e entradas por origem
- Story 3.4: Calendário integrado e datas
- Story 3.5: Virada de temporada, acesso e rebaixamento
- Story 3.6: Ranking CBF
- Story 3.7: Pack fictício com o calendário nacional
- Story 3.8: Histórico compacto e tamanho do save
- Story 3.9: Dez temporadas e metas de desempenho

## Requirements & Constraints

- **Competições declarativas:** Regulamentos, fases, entradas, restrições regionais e premiações vêm do pack, nunca de código por torneio. Escopo 2027+: Série A (20 clubes, 38 rodadas), Série B (20 clubes, acesso 1º–2º e playoff ida/volta 3º–6º), Série C (24 clubes em 2027 → 28 em 2 grupos de 14 e 6 rebaixados em 2028+, quadrangulares e final), Série D (96 clubes em 16 grupos regionalizados de 6 com máx. 3 do mesmo estado, mata-mata, permanência dos 32 da 3ª fase e repescagem nas quartas), Copa do Brasil (126 → 128 clubes com campeão da Sul-Sudeste, 9 fases, jogo único até a 4ª e final neutra, ida/volta da 5ª à semi), Copa do Nordeste, Copa Verde, Copa Sul-Sudeste, Supercopa Rei (campeão brasileiro × campeão da Copa do Brasil, ou vice da Série A em dobradinha) e 27 estaduais. Após o último formato vigente, repete-se o último formato válido.
- **Tabelas, eliminatórias e artilharia:** Ligas somam 3/1/0 (zeráveis por fase), aplicam desempates do pack (vitórias, saldo, gols pró, confronto direto, menos vermelhos, menos amarelos, sorteio determinístico) e expõem zonas textuais na View. Eliminatórias suportam jogo único ou ida/volta, mando por sorteio, campanha ou sede neutra, e pênaltis diretos no empate único ou agregado (sem gol fora). Artilharia apurada por competição a cada rodada.
- **Datas e marco 0.1:** Cada rodada inteira ocorre numa única data, competições usam datas distintas (estaduais jan–mar até 11 datas, 12 no Paulista; Série A 28/01; Série B 21/03; C/D 05/04; regionais 25/03–07/06; Copa do Brasil no meio de semana até dezembro) e nenhum clube atua duas vezes no mesmo dia. Na Copa do Mundo, Série A pausa e Série B segue via flag do pack. Vagas Conmebol aplicam repasse pela tabela (finalistas no G5; rebaixado perde vaga), mas até o 0.5 apenas excluem das regionais, esvaziam datas continentais e afetam reputação. Elencos, idades, contratos e orçamentos são estáticos no 0.1.
- **Ranking CBF e validação:** Recalculado na virada a partir do ano-base via fórmula em dados (provisória documentada em `data/sample`), abastecendo Copa do Brasil e Série D. `pack validate` recusa ciclos, vagas sem origem e clubes abaixo de 23 profissionais (3 GOL, 8 DEF, 7 MEI, 5 ATA) + 7 juniores. Dados reais fora do Git.
- **Save, determinismo e desempenho:** Histórico completo só nas 2 últimas temporadas; anteriores viram resumos (campeões, tabelas, artilheiros, agregados), mantendo save de 30 temporadas ≤ 50 MB. Hash idêntico em 1×N threads e Linux/Windows/WASM; 10 temporadas sem erro/pânico. Metas: desktop (8 threads) dia cheio (~200 jogos) ≤ 100 ms, temporada ≤ 30 s, novo jogo ≤ 3 s, carregar ≤ 2 s, RAM ≤ 1 GB; WASM dia cheio ≤ 500 ms, temporada ≤ 2 min, Worker ≤ 512 MB.

## Technical Decisions

- **Crates e módulos:** `crates/rules/src/{competition.rs, career_rules.rs}` trazem tipos `serde` (`CompetitionDef`, `StageDef`, `EntrySource`, `Tiebreaker`, `ZoneDef`, `PrizeRule`). Simulação em `crates/core/src/competitions/{mod.rs, league.rs, knockout.rs, groups.rs, calendar.rs, season_rollover.rs, cbf_ranking.rs, history.rs}`, ligada a `cycle.rs`, `command.rs`, `apply.rs` e `world.rs`. `crates/pack/src/{loader.rs, validate.rs}` lê em `BTreeMap` e embute `CompetitionDef` (`valid_from`/`valid_until`) no `World` em `new_game`, sem releitura posterior. Views em `crates/engine/src/views/{competitions.rs, calendar.rs}`; CLI em `crates/cli/src/{cmd_validate.rs, cmd_sim.rs, cmd_bench.rs}`; `data/sample/` gerado por `crates/data-builder/src/{generate.rs, build.rs}`; testes em `tests/{determinism.rs, golden_save.rs, ten_seasons.rs}` (`proptest`, `criterion`).
- **Escrita única e `Virada`:** Sistemas (`System: Sync`) leem `&World` e emitem `Vec<Command>` ordenados por `(etapa, tipo, id_entidade, SystemTag, idx_emissão_local)` para `apply(&mut World, Command)`. `Fixture` e `MatchId` (`TmpRef`) nascem juntos em `(competição, fase, chave)`. `Virada` roda na ordem fixa: `acesso/rebaixamento → Ranking CBF → relatórios e metas → aposentadoria/regens → novas CompetitionDef → compactação do histórico`.
- **Determinismo e save:** Core sem float (`float_arithmetic`/`float_cmp = deny`), `HashMap`/`HashSet`, I/O, relógio, `unsafe_code` ou `unwrap_used`/`expect_used`/`panic`; usa inteiros/pontos-base, `BTreeMap`/`IndexMap`/`Vec` ordenado, `Arena<Id, T>` (`u32`) e `NameTable`. Sorteios usam `ChaCha8` efêmero via `SeedTree::stream(seed, SystemTag::Sorteio, competição, fase, ...)` (SplitMix64). `SimState` usa `postcard = "=1.2.0"` + `lz4_flex = "=0.14.0"` + `blake3` (sem `tag`/`untagged`/`flatten`/`skip_serializing_if`, caches `#[serde(skip)]`). Paralelismo nativo apenas via `par_map_sorted` (`parallel`).

## Cross-Story Dependencies

- **Internas (`3.1..3.9`):** `3.1` e `3.2` criam liga e mata-mata sobre `CompetitionDef`/`Fixture`. `3.3` depende delas para grupos, fases encadeadas, `EntrySource` (`Fixed`, `FromOutcome`, `StateQualifiers`, `CbfRanking`) e validação acíclica. `3.4` depende de `3.1..3.3` para alocar datas sem conflitos. `3.5` depende de `3.3..3.4` para `Virada`, acessos/rebaixamentos, vagas continentais, Supercopa e troca de formatos. `3.6` preenche o Ranking CBF de `3.5` e abastece `3.3`. `3.7` consolida `3.1..3.6` em `data/sample/`. `3.8` preenche a compactação de `3.5`. `3.9` exige `3.5..3.8` para 10 temporadas, determinismo com virada e benchmarks.
- **Externas:** Usa base determinística, ciclo, pack e save do Épico 1 e partida/pênaltis do Épico 2. Expõe slots da `Virada` para Épico 4 (`4.6`: avaliação/metas) e Épico 10 (`10.2`: aposentadorias/regens, 0.2). Alimenta seleções no Épico 5, Views nos Épicos 6–8, validação real no Épico 9 e continentais no Épico 13 (0.5).
