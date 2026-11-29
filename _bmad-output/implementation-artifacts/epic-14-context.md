# Epic 14 Context: Carreira de décadas (1.0.0)

<!-- Compiled from planning artifacts. Edit freely. Regenerate with compile-epic-context if planning docs change. -->

## Goal

O Épico 14 entrega a progressão de longo prazo do técnico humano e dos técnicos da IA para sustentar carreiras por dezenas de temporadas no lançamento `1.0.0`. Implementa a evolução dos atributos por experiência em jogos e títulos, cursos sequenciais de licença com custo ao clube e ausências delegadas, premiações mensais e anuais de técnicos, atletas e artilharia, e o histórico consolidado por décadas sobre resumos compactados, mantendo o save leve e determinístico após 30 temporadas.

## Stories

- Story 14.1: Atributos do técnico evoluem com a experiência
- Story 14.2: Cursos de licença
- Story 14.3: Prêmios
- Story 14.4: Histórico de carreira por décadas

## Requirements & Constraints

- **Evolução por experiência:** Os 6 atributos do técnico (tática, leitura de jogo, motivação, gestão de elenco, desenvolvimento e negociação, escala `1–20`) sobem ao acumular partidas e títulos conforme curvas configuráveis em `RuleSet`, com teto `20`, valendo igualmente para o usuário e técnicos da IA (incluindo ex-atletas aposentados).
- **Cursos de licença (`C → B → A → Pro`):** Na tela Carreira, o técnico matricula-se no próximo nível com duração em meses. Empregado em clube, o custo entra como despesa no caixa do empregador; desempregado, não há custo de caixa. O curso não impede trabalhar, mas gera ausência em datas marcadas com delegação automática ao auxiliar. Concluir eleva a licença, soma pontos aos atributos (teto `20`), sobe a reputação e libera propostas/convites de clubes e seleções maiores.
- **Premiações mensais e anuais:** Em `MonthStart` sai o técnico do mês; na `Virada` saem técnico do ano, técnico revelação, Bola de Ouro e prêmio ao clube pelo artilheiro de cada competição (além de seleção/craque do campeonato por média em meias estrelas, mín. 10 jogos). Todos geram eventos no feed; prêmios do usuário entram no histórico e na galeria de troféus.
- **Histórico por décadas e limites do `1.0.0`:** Combina as 2 últimas temporadas completas com resumos compactados para exibir títulos, clubes e seleções (incluindo trocas de seleção e dupla função), aproveitamento, nota média, evolução no ranking e recordes. Core validado via CLI antes da UI; save de 30 temporadas ≤ 50 MB; dia cheio ≤ 100 ms e temporada ≤ 30 s no desktop (≤ 2 min e Worker ≤ 512 MB na web); zero rede em jogo e determinismo bit a bit (`1×N` threads e Linux/Windows/WASM).

## Technical Decisions

- **Camadas e módulos canônicos:** Regras serde puras (ganhos de experiência, cursos `C/B/A/Pro` com meses/custo/ausências/bônus, pesos de prêmios) em `crates/rules/src/career_rules.rs` (`uaifoot-rules`) e `data/sample/regras/`. Lógica pura em `crates/core/src/career/progression.rs`, integrada a `career/{profile.rs, offers.rs, ranking.rs, season_eval.rs, ai_coaches.rs}`, `competitions/{season_rollover.rs, history.rs}`, `living_world/finance.rs` e `inbox.rs` (`Delegacao { clube, motivo }`). Views puras em `crates/engine/src/views/{career.rs, my_club.rs, coaches.rs, competitions.rs, feed.rs}` via `crates/engine/src/{session.rs, dto.rs}` e `app/ui/src/bindings.ts` (`specta`).
- **Escrita única e ciclo:** Sistemas `System: Sync` leem `&World` e emitem `Vec<Command>` ordenados por `order_key = (etapa, tipo, id_entidade, SystemTag, idx_emissao_local)`, aplicados só em `crates/core/src/apply.rs`. No ciclo (`crates/core/src/cycle.rs`), matrícula é `UserCommand` em `ComandosDoUsuario`; `Career` é dona exclusiva do técnico (atributos, licença, curso, histórico e `Delegacao` na véspera da ausência) e emite pedido de despesa consumido por `Club` (`Money(i64)` em centavos por delta `checked_*`). Técnico do mês roda em `MonthStart`; prêmios anuais, artilharia, evolução anual e compactação (por último) rodam em `Virada`.
- **Determinismo e `SimState`:** Proibidos float, `HashMap`/`HashSet`, I/O, relógio e `unsafe` no core; usar `u8` saturado em `20`, pontos-base, `Arena<CoachId, Coach>`, `BTreeMap`/`IndexMap`/`Vec`, `NameTable`/`NameId` e `SeedTree::stream` (`ChaCha8`/SplitMix64 com `SystemTag` dedicada). Em `SimState` (`crates/core/src/world.rs`, `crates/save/src/format.rs` com `postcard = "=1.2.0"`, `lz4_flex = "=0.14.0"`, `blake3`), temporadas anteriores às 2 recentes viram resumos sem `tag`/`untagged`/`flatten`/`skip_serializing_if` (`#[serde(skip)]` em índices). Mudar `SimState` sobe `format_version`, atualiza `tests/golden_save.rs` e sustenta `crates/save/src/migration.rs`. `GameEventKind` no passado só com IDs/números; domínio em português sem acento.

## UX & Interaction Patterns

- **Telas e componentes:** Expandir `app/ui/src/screens/carreira/` (sob `AppShell.tsx`, isolada de outras telas) com evolução, cursos, prêmios/troféus e histórico por décadas, refletindo conquistas em `screens/meu-clube/`, `screens/fim-temporada/` e `screens/tecnicos/`. Reutilizar `PillTabs.tsx` (ARIA tabs), `MeterBar.tsx` (atributos `1–20` e progresso do curso com número + rótulo), `DataTable.tsx` (TanStack Table 9 + Virtual 3), `StarRating.tsx`, `ClubCrest.tsx` (`Escudo::Pack | Gerado`), `CountryFlag.tsx`, `AttributeTooltip.tsx`, `ConfirmDialog.tsx` (prazo, custo ao clube e ausências) e `FeedTicker.tsx`.
- **Transporte, navegação e acessibilidade:** Leituras só por `GameClient.view` e hooks TanStack Query em `app/ui/src/api/`; textos em `app/ui/src/i18n/pt-BR/` (`textRng.ts`), pt-BR coloquial sem regionalismos. Ações a ≤ 2 cliques do Início, deep links clicáveis (`PlayerDrawer.tsx`/fichas, `Esc` devolve foco), `shortcuts.ts`, temas escuro (`#0F1512`/`#17201B`, acento `#4ADE80`) e claro AA (`theme/tokens.ts`), fontes locais `Inter`/`Space Grotesk`, `1366×768` HiDPI sem scroll horizontal, alvos ≥ 36 px (44 px primários), vazios explicativos e zero informação só por cor.

## Cross-Story Dependencies

- **Ordem interna (`14.1..14.4`):** `14.1` cria `career/progression.rs` e a evolução dos 6 atributos (`1–20`) para usuário e IA. `14.2` depende de `14.1` para somar atributos ao concluir o curso, subir licença (`C → B → A → Pro`), debitar o clube e agendar `Delegacao`. `14.3` roda em paralelo após `14.1` (`MonthStart`/`Virada`, artilharia, feed e troféus). `14.4` depende de `14.1..14.3` para consolidar licenças, prêmios, títulos, clubes/seleções, ranking e recordes no `SimState` e em `screens/carreira/`, validando ≤ 50 MB em 30 temporadas.
- **Interfaces com outros épicos:** Consome ficha, propostas por licença/reputação, avaliação, ranking e feed (Épico 4); dupla função, trocas de seleção e `Delegacao` (Épico 5); competições, artilharia, `Virada` e `competitions/history.rs` (Épico 3); notas em estrelas (Épico 2); telas dos Épicos 6 e 8; caixa e ex-jogadores técnicos (Épico 10); troféus em Meu clube (Épico 12); e continentais (Épico 13). Entrega o `SimState` final ao Épico 15 (`1.0.0`) para congelar o save dourado e as migrações.
