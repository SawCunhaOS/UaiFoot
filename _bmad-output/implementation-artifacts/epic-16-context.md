# Epic 16 Context: Tela inicial e gestão de saves (0.6)

<!-- Compiled from planning artifacts. Edit freely. Regenerate with compile-epic-context if planning docs change. -->

## Goal

O Épico 16 entrega o marco **0.6** do UaiFoot: uma tela inicial unificada que permite continuar o último save em 1 clique, gerenciar e carregar múltiplos saves (`.uaifoot`) com importação/exportação segura, e iniciar um novo jogo escolhendo qualquer `.uaipack` disponível — mantendo paridade total entre desktop (Tauri) e navegador (Web Worker + IndexedDB), além de reservar o ponto de entrada para o Editor do marco `0.7`.

## Stories

- Story 16.1: Tela inicial unificada (Continuar, Carregar e Novo jogo)
- Story 16.2: Gerenciador de saves dedicado (Carregar, importar e exportar)
- Story 16.3: Seletor de packs no Novo jogo e fechamento do marco 0.6

## Requirements & Constraints

- **Continuar em 1 clique:** Ao abrir o app sem carreira carregada, a tela inicial destaca o card **Continuar** com o save/autosave válido mais recente (clube com escudo, técnico, temporada, data do jogo e `pack_id`). Quando não há saves locais, **Continuar** fica desabilitado com texto claro e **Novo jogo** recebe foco primário.
- **Gestão segura de saves:** A tela **Carregar jogo** lista todos os slots e autosaves com busca/filtro, importação/exportação `.uaifoot` tratada como entrada não confiável (teto de tamanho, `blake3`, `format_version`) e exclusão com `ConfirmDialog`.
- **Seleção de packs:** O fluxo **Novo jogo** lista todos os `.uaipack` instalados e importados localmente (nome, data-base, clubes/competições, `pack_id`) com opção de importar novo `.uaipack` do disco.
- **Paridade, offline e acessibilidade:** Mesma experiência no desktop (`.msi`/`.AppImage`/`.deb`) e no navegador offline (sem rede/telemetria), `1366×768` sem scroll horizontal, teclado completo (`shortcuts.ts`, foco verde, `Esc`), alvos ≥ 36 px (44 px primários) e contraste AA nos temas escuro e claro.

## Technical Decisions

- **Camadas e protocolos:** Toda leitura/escrita de saves e packs passa exclusivamente por `GameClient` (`app/ui/src/client/GameClient.ts`) — nunca importando `@tauri-apps/*`, Worker ou IndexedDB nas telas. `TauriClient` opera sobre a pasta de saves/packs via `app/src-tauri/src/{commands.rs, io_thread.rs}`; `WorkerClient` usa IndexedDB + Web Locks no Worker (`app/ui/src/client/{worker.ts, idbStorage.ts}`).
- **Metadados sem carregar o `SimState` inteiro:** `crates/save/src/format.rs` lê apenas `SaveHeader` para listar slots e determinar o último save válido com latência < 50 ms.
- **Determinismo e segurança:** Zero `unwrap`/`expect`/`panic`/`unsafe`/`HashMap` nas crates Rust; escrita atômica (`sync_all` + `rename` no desktop; transação única IndexedDB na web).

## UX & Interaction Patterns

- **Rotas dedicadas:** `app/ui/src/screens/tela-inicial/` (rota raiz `/`), `app/ui/src/screens/saves/` (`/saves`) e etapa de pack em `app/ui/src/screens/novo-jogo/` (`/novo-jogo`).
- **Componentes reutilizados:** `ClubCrest.tsx`, `ConfirmDialog.tsx`, `ProgressModal.tsx`, `ToastBanner.tsx`, `DataTable.tsx`, `theme/tokens.ts`, fontes locais `Inter`/`Space Grotesk` e catálogo `app/ui/src/i18n/pt-BR/`.

## Cross-Story Dependencies

- **Ordem interna (`16.1..16.3`):** `16.1` cria a tela inicial e o fluxo **Continuar**; `16.2` expande a tela dedicada **Carregar jogo** com busca, filtros e validação de importação; `16.3` integra o seletor de packs em **Novo jogo** e fecha o marco `0.6` com testes e2e.
- **Interfaces externas:** Depende da infraestrutura de saves e hosts do Épico 6 (`6.1`, `6.6`, `6.12`, `6.13`) e prepara o ponto de entrada na tela inicial consumido pelo Épico 17 (marco `0.7`).
