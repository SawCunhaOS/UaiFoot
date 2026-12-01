# Epic 19 Context: Mercado estendido — Leilão de jogadores e Peneiras internacionais (1.1.0)

<!-- Compiled from planning artifacts. Edit freely. Regenerate with compile-epic-context if planning docs change. -->

## Goal

O Épico 19 completa a **v1.1.0** adicionando dois recursos clássicos do Brasfoot que enriquecem a longevidade das carreiras sem quebrar a regra dos 2 cliques: o **Leilão de jogadores** (opcional por `RuleSet`/save) e as **Peneiras anuais da base** com captação de jovens talentos (incluindo estrangeiros), fechando o ciclo da `v1.1.0`.

## Stories

- Story 19.1: Leilão de jogadores (core + IA + aba em Contratações)
- Story 19.2: Peneiras anuais da base com jovens estrangeiros
- Story 19.3: Fechamento da v1.1.0

## Requirements & Constraints

- **Leilão opcional e determinístico:** Controlado por `AuctionRules` no `RuleSet` e flag nas opções do save; lances do usuário e da IA resolvidos de forma 100% determinística via `order_key` e `apply.rs`.
- **Peneiras sazonais:** Uma vez por temporada, gera 3–5 jovens (16–20 anos) com CPE (faixa qualitativa de potencial), incluindo percentual configurável de estrangeiros proporcional à estrutura de base/CT e reputação.
- **Fechamento `1.1.0`:** Todos os portões da `1.0.0` + multi-país (`Epic 18`) + leilão + peneiras + migração `1.0.0 → 1.1.0` verdes em Linux, Windows e WebAssembly.

## Technical Decisions

- Segue **AD-21** (`crates/core/src/market/auction.rs`) e **AD-22** (`crates/core/src/living_world/tryouts.rs`) de `architecture-UaiFoot-v1.1.0/ARCHITECTURE-SPINE.md`.
- Zero floats, `HashMap`, `unsafe`, `unwrap` ou I/O no core.

## Cross-Story Dependencies

- Depende do mercado (`Epic 11`), base sub-21 (`Epic 10`) e da `1.0.0` congelada.
- `19.1` e `19.2` podem rodar em paralelo; `19.3` depende de `18.4`, `19.1` e `19.2`.
