# Epic 8 Context: Explorar o mundo

<!-- Compiled from planning artifacts. Edit freely. Regenerate with compile-epic-context if planning docs change. -->

## Goal

Entregar a navegação e leitura completas do mundo vivo no navegador e no desktop: tabelas virtualizadas com filtros salvos, observados e comparação de atletas; telas de Competições, Clubes, Técnicos, Carreira e Seleção; busca global (`Ctrl+K`) e feed com ticker. O épico expõe todo o ecossistema simulado pelo motor, realiza na tela a jornada de convite, convocação e dupla função clube+seleção (`UJ-4`) e valida ponta a ponta a regra de até 2 cliques no marco `0.1`.

## Stories

- Story 8.0: Adequação e modernização da UI/UX (primeira; as demais herdam AD-28)
- Story 8.1: Tabela de dados avançada
- Story 8.2: Competições: tabelas, zonas e artilharia
- Story 8.3: Competições: grupos, chaves e seleção da rodada
- Story 8.4: Clubes e ficha do clube
- Story 8.5: Técnicos e ranking
- Story 8.6: Carreira
- Story 8.7: Seleção: progresso e convocação
- Story 8.8: Busca global
- Story 8.9: Feed e ticker
- Story 8.10: Jornada UJ-4 e regra dos 2 cliques

## Requirements & Constraints

- **Competições e estaduais**: Abas para Séries A–D, Copa do Brasil, Copa do Nordeste, Sul-Sudeste, Verde, Supercopa Rei e 27 Estaduais por UF, com resumo do regulamento vindo de dados. Exibir tabela (`#`, Clube, P, J, V, E, D, GP, SG, Zona), grupos, mata-mata (ida/volta, pênaltis, campeão/vice), artilharia, última rodada e seleção da rodada (nota ≥ 8,0) e do campeonato (média em meias estrelas, mín. 10 jogos). Vagas continentais aparecem nas zonas, com datas vazias até o `0.5`.
- **Clubes, técnicos e carreira**: Listagem de clubes por divisão + Todas com busca e ficha (técnico, estádio/capacidade, posição, últimos jogos e elenco com Observar). Ranking mensal de técnicos recalculado no dia 1º (vitórias ponderadas, títulos, acessos, peso nas 2 últimas temporadas) e ficha com histórico. Carreira exibe os 6 atributos (1–20), contratos ativos (clube/seleção, salário, duração, multa bilateral, bônus, cláusulas), nota da temporada × esperado, ranking e ações de renovação/aumento ou demissão a ≤ 2 cliques com confirmação do efeito.
- **Seleção e dupla função**: Sem cargo, mostrar seleção-alvo, reputação atual × exigida, situação do cargo e seleções observadoras. Empregado, convocar em data FIFA via tabela filtrável de elegíveis (incluindo estrangeiros gerados em `new_game`), desfalcando clubes em D+1 e afetando confiança ao convocar do próprio clube; em conflito, a seleção tem prioridade e o auxiliar assume o clube, salvo escolha explícita da partida.
- **Tabelas, busca e feed**: Colunas escolhíveis, ordenação, filtros nomeados persistidos entre sessões, observados do save e comparação de 2–3 atletas. Busca global paginada agrupada por tipo e feed (temporada atual e anterior) filtrável por clube, competição e tipo, com prioridade `Interrompe | Feed | Silencioso` valendo no dia seguinte (`Silencioso` fora do ticker).
- **Limites do `0.1` e garantias**: Ocultar caixa, folha, salário/valor/satisfação de atleta, propostas de mercado e treinos. Determinismo bit a bit, zero rede em jogo, textos 100% `pt-BR` coloquial (sem regionalismos nem "Prancheta"/"sucessor") e web a partir de 360×640 e desktop a partir de 1366×768 (AD-28), sem travar a UI. Contrato de interface: `_bmad-output/planning-artifacts/ux-designs/ux-UaiFoot-2026-12-03/`.

## Technical Decisions

- **Views puras e transporte único**: Leituras calculadas em `crates/engine/src/views/{competitions.rs,clubs.rs,coaches.rs,national.rs,career.rs,search.rs,feed.rs,player.rs}` sobre `(&World, ViewRequest)`, expostas em `crates/engine/src/{session.rs,dto.rs}` e geradas via `specta` em `app/ui/src/bindings.ts`. A UI nunca calcula zonas, notas, desempates, ranking ou elegibilidade nem importa `@tauri-apps/*`, Worker, `localStorage` ou IndexedDB; usa `app/ui/src/client/GameClient.ts` (`TauriClient`/`WorkerClient`) e hooks TanStack Query em `app/ui/src/api/`.
- **Escrita única e estado**: Observados, pedido de renovação/demissão, convocação, `EscolherPartida` e `DefinirOpcao` entram via `UserCommand` em `crates/core/src/{command.rs,apply.rs}` na etapa `ComandosDoUsuario` (`crates/core/src/cycle.rs`). Filtros visuais salvos ficam em `GameClient.settings` por save (fora do `SimState`). Contratos (`Clube | Selecao`), ranking (`MonthStart`) e `Delegacao { clube, motivo }` vivem em `crates/core/src/career/` e `crates/core/src/national/{appointment.rs,callup.rs}`; tabelas, chaves e histórico em `crates/core/src/competitions/`.
- **Paginação, DTOs, eventos e save**: Tabelas longas e `Ctrl+K` paginam/filtram no engine (`offset`, `limit`, `filtro`, `ordem`). Sem `HashMap`/`HashSet` (`BTreeMap`/`IndexMap`/`Vec`) nem float no `core`. DTOs em `camelCase`, enums `#[serde(tag = "type", content = "data")]`, `u64` como `string` e `Money(i64)` em centavos como `number`. `GameEvent` (`crates/core/src/events.rs`) traz variante no passado, IDs e inteiros; `app/ui/src/i18n/` monta frases com `textRng.ts`. Escudos usam `Escudo::Pack | Gerado`. Mudar `SimState` exige subir `format_version` (`crates/save/src/format.rs`) e atualizar `tests/golden_save.rs`.

## UX & Interaction Patterns

- **Telas e componentes**: Uma pasta isolada por rota em `app/ui/src/screens/{competicoes,clubes,tecnicos,selecao,carreira}/` sob `AppShell.tsx`, mais feed em `screens/inicio/`. Reusar `DataTable.tsx` (TanStack Table 9 + Virtual 3), `PlayerCompareModal.tsx`, `PlayerDrawer.tsx`, `ZoneBadge.tsx`, `StarRating.tsx`, `MeterBar.tsx`, `PillTabs.tsx`, `KitSvg.tsx`, `ClubCrest.tsx`, `CountryFlag.tsx`, `AttributeTooltip.tsx`, `ConfirmDialog.tsx`, `GlobalSearchDialog.tsx` e `FeedTicker.tsx`, com estado efêmero em `uiStore.ts` (Zustand).
- **Navegação, teclado e visual**: Deep links e histórico em `router.tsx`; todo nome citado abre ficha ou `PlayerDrawer` (`Esc` fecha). Atalhos únicos em `shortcuts.ts` (`Ctrl+K` com setas/`Enter`/`Esc` e retorno de foco; `1–0`; `Espaço`; `?`). Ações irreversíveis abrem `ConfirmDialog` com multa e efeito. Tokens em `theme/tokens.ts` (escuro `#0F1512`/`#17201B`, acento `#4ADE80`, e claro AA), fontes locais `Inter`/`Space Grotesk`, alvos ≥ 36 px (44 px primários), vazios explicativos e cor sempre acompanhada de texto + ícone.

## Cross-Story Dependencies

- **Ordem interna (`8.1..8.10`)**: `8.1` sustenta `8.4` e `8.7`. `8.2` cria a base de competições estendida por `8.3`. `8.5` e `8.6` rodam em paralelo após `8.1`. `8.8` depende das rotas/fichas de `8.2..8.5` e `PlayerDrawer`; `8.9` liga essas entidades ao feed e `FeedTicker`. `8.10` valida `UJ-4` e os 2 cliques em `app/ui/e2e/` sobre `8.1..8.9`.
- **Entre épicos e marcos**: Consome os motores dos Épicos 1–5, shell/`GameClient`/Caixa/configurações do Épico 6 e `PlayerDrawer`/Elenco/Tática do Épico 7; habilita o fechamento do `0.1` (Épico 9) e estende-se no `0.3` (Observados no mercado), `0.5` (continentais) e `1.0.0` (cursos, prêmios e troféus).
