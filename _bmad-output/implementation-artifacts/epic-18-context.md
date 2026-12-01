# Epic 18 Context: Ligas estrangeiras jogáveis e carreira internacional (1.1.0)

<!-- Compiled from planning artifacts. Edit freely. Regenerate with compile-epic-context if planning docs change. -->

## Goal

O Épico 18 entrega o pilar central da **v1.1.0**: transformar packs multi-país (incluindo os 224 países importados do Brasfoot) em ligas simultaneamente jogáveis. O usuário escolhe quais países ativar no Novo Jogo, joga calendários independentes (sul-americanos jan–dez e europeus ago–mai), negocia transferências internacionais reais entre ligas ativas e pode conduzir sua carreira de técnico trocando de país.

## Stories

- Story 18.1: Seleção de países ativos no Novo Jogo e `active_nations` no `World`
- Story 18.2: Virada de temporada por competição (calendário sul-americano e europeu)
- Story 18.3: Carreira internacional de técnico e mercado entre países ativos
- Story 18.4: Desempenho multi-país e migração automática `1.0.0 → 1.1.0`

## Requirements & Constraints

- **Seleção controlada de escopo:** Packs podem conter dezenas/centenas de países, mas o usuário escolhe quais ativar no Novo Jogo (com indicador de desempenho estimado: até 8 países no PC, até 4 na web).
- **Calendários heterogêneos:** Competições europeias (ago–mai) e sul-americanas (jan–dez) convivem no mesmo `World` sem conflito de virada nem de Data FIFA.
- **Migração `1.0.0 → 1.1.0`:** Saves da `1.0.0` migram automaticamente com `active_nations = [pais_principal]` e backup prévio.
- **Determinismo e desempenho:** Hash bit a bit idêntico em 1×N threads e entre plataformas; dia cheio ≤ 150 ms (8 países desktop) e save 30 temporadas ≤ 65 MB (4 países).

## Technical Decisions

- Segue **AD-19** e **AD-20** de `architecture-UaiFoot-v1.1.0/ARCHITECTURE-SPINE.md`.
- `CompetitionDef.virada: Option<DiaDoAno>` com fallback para `Calendario.virada`.
- `FixedSaveOptions.paises_ativos: Vec<NationId>` validado em `new_game`.

## Cross-Story Dependencies

- Depende da `1.0.0` congelada (incluindo `crates/save/src/migration.rs` da Story `15.5` e packs multi-país do `data-builder` da Story `17.3`).
- `18.1` → `18.2` → `18.3` → `18.4` em sequência; libera o fechamento da `v1.1.0` junto com o Épico 19.
