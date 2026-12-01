# Epic 20 Context: Continentais globais, Live Table, Modo Overhaul e Rivalidades (1.1.0)

<!-- Compiled from planning artifacts. Edit freely. Regenerate with compile-epic-context if planning docs change. -->

## Goal

O Épico 20 eleva a imersão da **v1.1.0** em quatro frentes de alto impacto direto sobre o jogo multi-país: ativa competições continentais europeias e de outras confederações (Champions, Europa League, etc.) ligadas às ligas ativas, adiciona **Classificação ao vivo (Live Table)** durante a rodada simultânea, introduz **Presets de dificuldade / Modo Overhaul** no Novo Jogo e traz **Rivalidades e clássicos** declarados no pack.

## Stories

- Story 20.1: Competições continentais da Europa e demais confederações
- Story 20.2: Classificação ao vivo (Live Table) na rodada simultânea
- Story 20.3: Presets de dificuldade / Modo Overhaul no Novo Jogo
- Story 20.4: Rivalidades e clássicos no pack e nas partidas
- Story 20.5: Campo 2D leve na tela ao vivo (guiado por GameEvent)

## Requirements & Constraints

- **Continentais declarativas:** Champions, Europa League e torneios de outras confederações rodam via `CompetitionDef` (`.ron`) consumindo classificados reais dos países ativos e completando vagas com clubes gerados/do pack.
- **Live Table pura:** Calculada em `crates/engine/src/views/match_live.rs` somando placares parciais sobre a tabela vigente, sem mutar `World` antes de `PostMatch`.
- **Dificuldade e Rivalidades determinísticas:** Multiplicadores inteiros em pontos-base (sem floats), `Club.rivais` opcional com `#[serde(default)]` preservando compatibilidade com packs `1.0.0`.

## Cross-Story Dependencies

- Depende do Épico 18 (`active_nations` e virada por competição) para `20.1`; `20.2`, `20.3` e `20.4` são independentes entre si e alimentam `19.3` (fechamento da `v1.1.0`).
