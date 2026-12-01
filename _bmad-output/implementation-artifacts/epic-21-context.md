# Epic 21 Context: Comparador, Recordes históricos, Táticas portáveis e Multi-idioma (1.1.0)

<!-- Compiled from planning artifacts. Edit freely. Regenerate with compile-epic-context if planning docs change. -->

## Goal

O Épico 21 completa a **v1.1.0** com quatro recursos leves de altíssima utilidade para carreiras longas e comunidade global: **Comparador de jogadores lado a lado**, **Recordes históricos de clube e liga**, **Exportar/importar táticas** e **Multi-idioma (`pt-BR`, `en`, `es`)** — todos mantendo a regra dos ≤ 2 cliques, determinismo e funcionamento 100% offline.

## Stories

- Story 21.1: Comparador de jogadores lado a lado
- Story 21.2: Recordes históricos do clube e da liga
- Story 21.3: Exportar e importar táticas
- Story 21.4: Suporte multi-idioma (`pt-BR`, `en`, `es`)

## Requirements & Constraints

- **Comparador em 1 clique:** Comparação dos 16 atributos, posições, características, forma, idade e contrato lado a lado acessível de Elenco, Busca global, Contratações e Leilões.
- **Recordes compactos:** `RecordsBook` atualizado incrementalmente em `PostMatch` e `Virada`, nunca podado na compactação anual, sem inflar saves de 30 temporadas.
- **Táticas portáveis seguras:** `TacticPreset` em JSON validado como entrada não confiável, sem IDs de jogadores (mapeia formação + funções por slot da grade + instruções).
- **Paridade de idiomas:** `pt-BR`, `en` e `es` com 100% de paridade de chaves validada por teste no CI, alternável em Configurações sem reiniciar o save.

## Cross-Story Dependencies

- As 4 stories (`21.1..21.4`) são independentes entre si e alimentam o fechamento `19.3` da `v1.1.0`.
