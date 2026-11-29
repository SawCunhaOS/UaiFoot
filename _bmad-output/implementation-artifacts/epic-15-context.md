# Epic 15 Context: Editor de packs e formato 1.0.0

<!-- Compiled from planning artifacts. Edit freely. Regenerate with compile-epic-context if planning docs change. -->

## Goal

O Épico 15 entrega o editor integrado de packs de dados (`.uaipack`), a cadeia de migração automática de saves (`.uaifoot`) com backup e o congelamento de formatos que encerra o marco estável `1.0.0` do UaiFoot. Ele concretiza o pilar editável do jogo — permitindo personalizar clubes, elencos e competições no app (desktop e navegador) e iniciar carreiras jogáveis com essas edições — enquanto garante longevidade às carreiras salvas entre atualizações futuras e promove o projeto dos pré-lançamentos `0.x` para versão estável.

## Stories

- Story 15.1: Abrir um pack no editor
- Story 15.2: Editar clubes e jogadores
- Story 15.3: Editar competições
- Story 15.4: Exportar pack e criar save a partir dele
- Story 15.5: Migração de saves
- Story 15.6: Fechamento do 1.0.0

## Requirements & Constraints

- **Edição completa em formato aberto:** O usuário abre qualquer `.uaipack` instalado ou importado para buscar e editar clubes (nome, UF, cores, padrão de uniforme, estádio), jogadores (nome, idade, posições com familiaridade, atributos `1–99`, até 2 de 10 características, clube) e competições (participantes, fases, desempates, zonas e vagas). Exportar gera `.uaipack` com novo `pack_id`, ofertado no assistente de novo jogo. Edição de saves é proibida; packs editados valem só para saves novos.
- **Validação em tempo real:** Cada alteração valida faixas numéricas, referências, elenco mínimo por clube (23 profissionais com mínimo de 3 `GOL`, 8 `DEF`, 7 `MEI`, 5 `ATA`, mais 7 juniores) e regras de competição (sem ciclos nem vagas sem origem, iguais ao `pack validate`).
- **Identidade estável e entrada não confiável:** IDs textuais existentes nunca mudam; novas entidades geram slugs determinísticos estáveis (nunca por posição em lista). Packs e saves importados são entrada não confiável: schema validado, teto de tamanho descomprimido e erro estruturado sem pânico.
- **Migração automática de saves:** A partir do `1.0.0`, carregar `format_version` anterior executa a cadeia `vN → vN+1` após gravar backup do original; falhas abortam a escrita, preservam o original intacto e exibem mensagem clara.
- **Desempenho, offline e paridade:** Mesma funcionalidade em Windows (`.msi`), Linux (`.AppImage`/`.deb`) e navegador estático offline, sem rede nem telemetria, mantendo criação de jogo ≤ 3 s (desktop) e memória ≤ 1 GB desktop / ≤ 512 MB Worker web sem travar a UI.
- **Fechamento do 1.0.0:** Todos os portões de `0.1` a `0.5` seguem verdes (10 e 20 temporadas estáveis sem quebradeira da IA, calibragem de 10 mil partidas, determinismo bit a bit em Linux 1/N threads, Windows e WASM, continentais sem conflito e save de 30 temporadas ≤ 50 MB). Teste automatizado cria save de pack editado e simula uma temporada sem erro; save dourado congela o formato `1.0.0`; tela Sobre mostra versão e `pack_id`; release sai estável (não pre-release).

## Technical Decisions

- **Camadas e módulos:** `crates/core` segue puro e sem I/O, lendo o pack só em `new_game` (embutindo regras, `CompetitionDef`, calendário, cores e `origem` no `World`; escudos ficam fora do save como `Escudo::Pack { pack_id, slug } | Gerado { cores, padrao }`). Operações sobre `BTreeMap<Caminho, Vec<u8>>` vivem em `crates/pack/src/{manifest.rs, archive.rs, schema.rs, validate.rs, loader.rs, writer.rs}`. Sessão e Views ficam em `crates/engine/src/pack_editor.rs` e `crates/engine/src/views/pack_editor.rs`, com DTOs em `crates/engine/src/dto.rs` e tipos `specta` em `app/ui/src/bindings.ts`.
- **Protocolo `GameClient.pack`:** `app/ui/src/client/GameClient.ts` expõe `pack` (`open`, `edit`, `view`, `export`) em `TauriClient.ts` (`app/src-tauri/src/{commands.rs, engine_thread.rs, io_thread.rs}`) e `WorkerClient.ts` (`crates/web/src/lib.rs`, `app/ui/src/client/{worker.ts, idbStorage.ts}`), trafegando JSON idêntico (`camelCase`, enums adjacentes `type`/`data`, `u64` string, `Money(i64)` em centavos `< 2^53`).
- **Formato `.uaipack` e invariantes:** Tar sem compressão em ordem lexicográfica (`.ron` com `ron = "=0.12.3"` para `manifest.ron`, regras, competições e calendário; `.json` para clubes, estádios e seleções; PNG em `assets/escudos/<slug>.png`), recalculando `pack_id = <nome>@<data>+<blake3>`. Competições editam `CompetitionDef`, `StageDef`, `EntrySource`, `Tiebreaker`, `ZoneDef` e `PrizeRule` (`crates/rules/src/competition.rs`) via `crates/pack/src/validate.rs`. Banidos `HashMap`/`HashSet`, `unsafe`, `unwrap`, `expect` e `panic` (`BTreeMap`/`IndexMap`, `thiserror` nas crates, `anyhow` nos hosts).
- **Save `.uaifoot` e migrações:** Em `crates/save/src/{format.rs, migration.rs}`, `SaveHeader { format_version, app_version, pack_id, seed, content_hash }` + `SimState` + log de replay usam `postcard = "=1.2.0"` (sem `tag`/`untagged`/`flatten`/`skip_serializing_if`) e `lz4_flex = "=0.14.0"`, com `content_hash = blake3(postcard(SimState))`. `migration.rs` encadeia funções puras testadas sobre `tests/golden_save.rs` (`data/sample/`); hosts fazem backup e escrita atômica (`sync_all` + `rename` no desktop; transação IndexedDB + Web Locks no Worker). `.github/workflows/release.yml` publica instaladores e `/v1.0.0/` estável do mesmo commit e `.uaipack`.

## UX & Interaction Patterns

- **Rota e Views:** `app/ui/src/screens/editor-pack/` (isolada de outras telas) consome Views paginadas/filtradas no engine (`offset`, `limit`, `filtro`, `ordem`) via TanStack Query (`app/ui/src/api/`) e `uiStore.ts`, integrando-se a `screens/novo-jogo/`, `screens/saves/` e `screens/sobre/`.
- **Componentes e acessibilidade:** Aplica `theme/tokens.ts` (temas escuro esverdeado e claro AA, fontes locais Inter e Space Grotesk) com `PillTabs.tsx`, `DataTable.tsx` (TanStack Table + Virtual), `KitSvg.tsx`, `ClubCrest.tsx`, `ConfirmDialog.tsx`, `ProgressModal.tsx` e `ToastBanner.tsx`, exibindo `fonte` quando disponível. Erros inline trazem texto e ícone além da cor e bloqueiam exportação inválida; suporta teclado completo (`shortcuts.ts`, foco verde, `Esc`), alvos ≥ 36 px (44 px primários), `1366×768` sem scroll horizontal e textos em `app/ui/src/i18n/pt-BR/`.

## Cross-Story Dependencies

- **Ordem interna (`15.1..15.6`):** `15.1` entrega abertura do pack, Views de busca, `GameClient.pack` e casca de `screens/editor-pack/`, liberando em paralelo `15.2` (edição/validação de clubes e jogadores e slugs) e `15.3` (edição/validação de `CompetitionDef`). `15.4` depende de `15.1..15.3` para exportar `.uaipack`, listá-lo em `screens/novo-jogo/` e testar uma temporada simulada. `15.5` evolui `crates/save` e hosts de forma independente do editor. `15.6` exige `15.4` e `15.5` concluídas.
- **Interfaces externas:** Depende de `crates/pack` e `crates/save` (Épicos 1 e 7), competições declarativas (Épicos 3 e 13), fluxos de novo jogo/saves/Sobre (Épico 6) e da conclusão do Épico 14 (`14.1..14.4`) e marcos `0.1..0.5` para congelar o `SimState` `1.0.0` em `15.6`.
