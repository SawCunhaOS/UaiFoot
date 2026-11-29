# Extração — "Prancheta — Arquitetura do código em Rust"

- **Fonte:** `Docs/Prancheta — Arquitetura do código em Rust.md` (Nov 29, 2026 · @Samuel Gonçalves Cunha)
- **Nota de nome:** "Prancheta" é o nome de trabalho anterior do UaiFoot; crates, extensão de save (`.prancheta`) e CLI usam esse nome no doc-fonte.
- **Docs referenciados pela fonte (não lidos aqui):** "Sucessor do Brasfoot — Regras e Funcionalidades" (regras do jogo) e o canvas "Prancheta — Protótipo da interface" (referência visual).
- Texto entre aspas ou em `código` preserva a redação original.

---

## Parte A — Implicações para o PRD

### A.1 Capacidades de produto implícitas na arquitetura

**Simulação e partida**
- Partida "minuto a minuto", com "zebras" e "fatores do dia" (forma do dia ±10% sorteada por jogador no apito inicial).
- Fatores de mando: fator casa, gramado, público, viagem.
- Árbitro com precisão e rigor; erros de arbitragem possíveis conforme a precisão.
- VAR "ligado por padrão", configurável; tipos revisáveis: `Goal, Penalty, DirectRed, SecondYellow, MistakenIdentity, Corner`; resultados: confirmado, correção factual (impedimento, bola fora), revisão no monitor (subjetivo). Checagem do VAR tem duração em segundos.
- Leis do Jogo 2026/27: substituições, contagens (5 s, "8 s do goleiro", "1 minuto fora após atendimento", "10 s para substituição").
- Tipos de partida: pontos corridos, ida, volta, jogo único (+ pênaltis); fases: Jogo, Intervalo, Prorrogação, Pênaltis, Fim.
- Dentro de um tick: disputa de posse, chance criada (com bônus de características, ex.: driblador, armador), finalização (trave, desvio, defesa difícil), faltas e cartões, revisão do VAR, lesões/cansaço/substituições.
- **Rodada ao vivo:** UI reproduz eventos em ordem de minuto; o jogador pode intervir (ordens táticas no intervalo / quando quer intervir). Engine pausa sozinho no intervalo e em toda lesão que exige troca.
- Narração lance a lance ("completa ou só os lances importantes"), estatísticas e os outros jogos da rodada; preleção no intervalo.
- Controles na partida: iniciar/pausar, velocidade, "Substituições e tática", pular, sair.

**Competições e calendário**
- Séries A a D, Copa do Brasil, regionais, Supercopa, 27 estaduais.
- Vagas Libertadores/Sul-Americana e datas vazias para clubes em torneios da Conmebol.
- Calendário integrado com datas FIFA; uma rodada inteira cai numa única data.
- Ranking CBF (pontuação inicial e pesos configuráveis); Ranking CBF 2026 no pack.
- Formatos mudam por temporada (ex.: "Série C com 24 e 28 clubes, Copa do Brasil com 128"); após o último formato conhecido, o jogo repete o formato.
- Acesso, rebaixamento, playoff, vagas, título, premiação (`prize_money`); desempates configuráveis (ex.: `Wins, GoalDiff, GoalsFor, HeadToHead, FewerReds, FewerYellows, Draw`).
- Amistosos: marcar e cancelar (no calendário), com renda estimada.

**Mundo vivo e jogadores**
- Atributos (1..=99; técnicos, físicos, mentais, goleiro), potencial oculto, até 2 características de 10, familiaridade por posição (natural, adaptado, improvisado).
- Estado: moral, condição, forma, lesão, suspensão.
- Evolução, treino (plano da semana, intensidade, efeito previsto, treino individual), lesões, aposentadoria.
- Base sub-21 e regens; jogadores do exterior gerados ao criar o save (não vêm do pack).
- Satisfação, pedidos e promessas.
- Aposentados saem do mundo ativo e ficam no histórico (nome, clubes, títulos).

**Mercado e clube**
- Mercado, contratos, IA dos clubes, rumores, negociação; janelas e limites de inscrição configuráveis.
- Finanças, patrocínio (com metas), estádio e ingressos; valores por divisão.
- Diretoria, torcida e processo de demissão (limiares "50, 30, 15").

**Carreira do técnico**
- Ficha do técnico (pontos de atributo, faixas), propostas, contrato, avaliação.
- Ranking de técnicos e prêmios.
- Seleções: convite por reputação ("reputação exigida por seleção"), seleção-alvo, convocação, datas FIFA, eliminatórias e Copa do Mundo.
- Modos de save: "modo livre ou por propostas".

**Feed, notícias e pausa**
- Feed e notícias com prioridade por tipo: `Interrompe | Feed | Silencioso`.
- `Interrompe` (ex.: "proposta pelo titular, ultimato, convite da seleção") para o tempo.
- "Avançar até o próximo jogo": avança dias até o próximo compromisso, parando em decisão urgente e levando o jogador à caixa de entrada.
- O que interrompe o avanço é ajustável por save.

**Telas (MVP) — rotas**
- Principal: Início (`/`), Caixa de entrada (`/inbox`), Calendário (`/calendario`).
- Time: Elenco (`/elenco`), Treinos (`/treinos`), Tática (`/tatica`, campo com arrastar e soltar, banco, formação, postura), Partida (`/partida/:id`).
- Mundo: Competições (`/competicoes/:id`), Clubes (`/clubes`, `/clubes/:id`), Técnicos (`/tecnicos`, `/tecnicos/:id`), Contratações (`/mercado`: busca com filtros, observados, propostas enviadas).
- Gestão: Meu clube (`/clube`), Seleção (`/selecao`), Carreira (`/carreira`).
- Dois layouts e "nada mais": layout de gestão (cabeçalho + menu lateral) e layout de partida (tela cheia, modos Narração e Campo "no estilo Brasfoot").
- Busca global (Ctrl+K), ficha do jogador em gaveta acessível de qualquer nome, deep link para clube, jogador, partida.

**Ferramentas / modding**
- Packs de dados editáveis pela comunidade (texto `.ron`/`.json`); "editor do jogo" mencionado como autor de packs; o editor trabalha só sobre packs.
- CLI `prancheta-cli`: jogo em terminal, simulação em massa, calibragem, `pack validate`.
- `data-builder`: gera packs reais offline a partir de fontes públicas.
- Relatório de erro: zip com último autosave, log de comandos e log de `tracing`.

### A.2 Plataformas e form-factor
- Desktop: app Tauri (React + TypeScript). Empacotamento: `.msi` no Windows; `.AppImage`/`.deb` no Linux.
- CI em `ubuntu-latest` e `windows-latest`. macOS e mobile não são mencionados.
- Também jogável em terminal (CLI usa o mesmo engine: "tudo que funciona no terminal funciona no app").
- Interação por teclado (atalhos Espaço, Ctrl+K, 1 a 0, Esc, ?) e mouse (arrastar com alternativa por clique).
- Idioma: i18next, "pt-BR primeiro". Tema claro e escuro desde o início.

### A.3 Requisitos não funcionais

**Desempenho (metas iniciais, "a validar com `criterion`")**
| Meta | Valor inicial |
| --- | --- |
| Dia cheio (~200 partidas + sistemas), 8 threads | até 100 ms |
| Temporada completa sem UI | até 30 s |
| Criar novo jogo a partir do pack | até 3 s |
| Carregar um save | até 2 s |
| Memória com o mundo carregado | até 1 GB |

- Listas com milhares de jogadores "sem travar" (rolagem virtual). Escala: "dezenas de milhares de jogadores"; ~12 mil jogadores de clubes em ~400 arquivos; ~200 partidas num dia cheio.
- "Dias sem jogo são baratos".
- Número de threads configurável.

**Determinismo**
- "Mesma seed e mesmos comandos geram o mesmo save, com 1 ou N threads."
- Hash do save igual em qualquer máquina (teste compara hash Linux vs Windows).
- Bugs reproduzíveis: save + seed + log de comandos reproduzem qualquer bug.
- Salvar, carregar e continuar dá o mesmo hash que simular direto.

**Save/load**
- Save manual e autosave (frequência ajustável); vários slots por carreira (manual 1, manual 2, autosave), arquivo `.prancheta`.
- Save sem pausar o jogo (thread de I/O).
- Gravação atômica (arquivo temporário + renomear): save nunca corrompido se o jogo fechar no meio.
- Carregar continua "do mesmo dia, com o mesmo RNG".
- Migração automática de saves antigos (`v1 -> v2 -> v3`) com backup automático do original.
- Save autossuficiente: o pack só é lido na criação do jogo.
- Editar save não está no MVP.

**Tamanho / crescimento**
- Save compacto (binário comprimido). Histórico completo só das últimas 2 temporadas; o resto vira resumo, "para o save não crescer sem limite em carreiras de décadas".

**Offline / segurança**
- Nenhum conteúdo remoto carregado pela UI; capabilities mínimas do Tauri 2 (só comandos do jogo e pasta de saves); CSP restritiva.
- Core sem rede; `data-builder` é a única peça com coleta (offline, fora da distribuição).

**Acessibilidade / usabilidade**
- "Nada depende só de cor" (zona da tabela, cansaço, insatisfação também em texto).
- Alvos de clique ≥ 36 px de altura, 44 px nos botões principais.
- `aria-pressed` em grupos de escolha; confirmação só no que não se desfaz (vender jogador, demitir, rescindir contrato); estados vazios explicam o próximo passo.

**Qualidade / estabilidade do mundo (metas estatísticas)**
- Gols 2,8–3,3 por jogo; favorito vence 55–60% e perde 20–25%; mundo estável em 20 temporadas.
- Calibração em 10 mil partidas.
- Critério MVP: "10 temporadas com todo o calendário, sem erro e com save idêntico em 1 e N threads".

### A.4 Restrições e sinais de escopo
- **Dados reais não distribuídos:** o `data-builder` "não é distribuído junto com dados reais, e o resultado fica fora do Git". Repositório traz um pack fictício (`data/sample/`). Patrocinadores: "marcas fictícias". Técnicos fictícios gerados com a seed.
- **Pack novo vale só para novos jogos**; save em andamento segue seu mundo. Regulamentos futuros previstos no pack são aplicados na virada de temporada.
- **Sem assinatura de código:** Windows mostra aviso do SmartScreen na primeira execução.
- **Configurações:** fixas do save (pack, seed, modo livre ou por propostas, seleção-alvo); ajustáveis do save (VAR, "nível de caos", o que interrompe o avanço, frequência de autosave); globais (`config.toml`: idioma, tema, velocidade da rodada ao vivo, número de threads, pasta dos saves).
- **Ordem de implementação:** interface só entra quando o core "já simula temporadas inteiras pelo terminal"; MVP fecha no passo 9 (seleções); UI Tauri é o passo 10; data-builder o passo 11.
- **Fora do MVP explícito:** edição de save.
- **Desenvolvimento assistido por IA:** o `CLAUDE.md` é "o contrato com o Sonnet"; testes substituem revisão linha a linha.

---

## Parte B — Decisões técnicas (para addendum/arquitetura)

### B.1 Stack
- **Rust**, workspace Cargo, `edition = "2024"`, `rust-version = "1.85"` ("mínimo da edition 2024; ajustar à versão fixada no toolchain"); `rust-toolchain.toml` fixo.
- **UI:** Tauri 2 + React + TypeScript (`strict`) + Vite.
- **Front:** `tauri-specta` (tipos e funções dos comandos), TanStack Query (dados, invalidado por eventos), Zustand (só estado de UI), TanStack Router (rotas tipadas), TanStack Table + TanStack Virtual, i18next, Vitest + Testing Library, WebDriver (`tauri-driver`) para ponta a ponta.

### B.2 Crates e dependências
| Crate | Responsabilidade | Depende de | Externas principais |
| --- | --- | --- | --- |
| `prancheta-rules` | Tipos das regras configuráveis | — | `serde` |
| `prancheta-core` | Mundo, sistemas, partida, competições | rules | `rayon`, `rand`, `rand_chacha`, `serde`, `thiserror` |
| `prancheta-pack` | Ler, validar e montar o `World` inicial | core, rules | `serde`, `ron`, `serde_json` |
| `prancheta-save` | Serializar e migrar saves | core | `serde`, `postcard`, `zstd` |
| `prancheta-engine` | Loop de dias, threads, canais, autosave | core, pack, save | `crossbeam-channel` |
| `prancheta-cli` | Jogo em terminal, simulação em massa, calibragem | engine | `clap`, `anyhow` |
| `prancheta-app` | Ponte Tauri com a UI | engine | `tauri`, `anyhow` |
| `data-builder` | Packs reais offline | pack | `reqwest`, `rusqlite`, `anyhow` |

- Outras citadas: `directories` (pasta de saves Windows/Linux), `tracing`, `proptest`, `insta`, `criterion`, `IndexMap`, `cargo deny`.
- Dependências em uma direção só; `core` não depende de ninguém do projeto. `rules` separado para que pack, core e data-builder compartilhem tipos "sem o pack depender da lógica de simulação".
- UI e CLI falam só com o engine.

### B.3 Layout do repositório
`prancheta/` → `Cargo.toml`, `CLAUDE.md`, `crates/{core,rules,pack,save,engine,cli,data-builder}`, `app/{src-tauri,ui}`, `data/{sample (commitado), generated (.gitignore)}`, `tests/` (integração e determinismo).

Front (`app/ui/src/`): `main.tsx`, `router.tsx`, `bindings.ts` (gerado, nunca editado), `api/` (um hook por view), `events/`, `store/`, `layouts/` (`AppShell`, `MatchShell`), `screens/` (uma pasta por rota; tela nunca importa outra tela), `components/`, `i18n/pt-BR/`, `theme/tokens.ts`, `shortcuts.ts` (registro único de atalhos).

### B.4 Princípios
1. Core sem I/O (sem arquivo, rede, Tauri, relógio real).
2. Dados no lugar de código (formatos, desempates, Leis, VAR, limites no pack).
3. Determinismo (1 ou N threads).
4. Paralelo por etapas (`rayon` dentro, aplicação em lote entre etapas).
5. IDs, não referências (sem `Rc<RefCell>` no core).
6. Erros explícitos (`thiserror` no core, `anyhow` só nas bordas).

### B.5 Modelo de dados
- `World` com `Arena<Id, T>` (vetor indexado por ID tipado, com `par_iter`): `nations, clubs, players, coaches, referees, contracts, competitions`, mais `meta` (seed, data, versão do pack), `rules: RuleSet`, `calendar`, `rankings` (CBF, técnicos, seleções), `market` (propostas, rumores, janelas), `user: UserCareer`.
- IDs tipados `u32`: `PlayerId, ClubId, CoachId, CompetitionId, MatchId, NationId, RefereeId, ContractId`.
- `Player`: name, birth, nation, club (`None` = livre; gerado do exterior usa `ForeignClub`), positions, attrs, potential, traits `[Option<Trait>; 2]`, state, satisfaction, contract.
- Strings internadas (`NameTable`/`NameId`); atributos `u8`; `Money(i64)` em centavos; `Date` próprio.
- **Sem ponto flutuante no estado**; `f32` só em cálculos temporários.

### B.6 Motor de simulação
- **Ciclo do dia** (ordem fixa): comandos do jogador → 1. `MatchDaySystem` → 2. `PostMatchSystem` → 3. `MarketSystem` → 4. `ClubSystem` → 5. `CareerSystem` → 6. `AggregateSystem` → 7. feed ordenado (`DayReport`).
- Trait `System: Sync` lê `&World` e devolve `Vec<Command>`; `apply` é o único ponto de escrita (`&mut World`). Comandos ordenados por `order_key` = (etapa, tipo, ID da entidade, sequência), total e estável.
- Conflitos resolvidos por regra fixa (ex.: proposta vencedora por valor, depois `ClubId`).
- Eventos são comandos (`Command::Emit`).
- **Partida:** máquina de estados pura (`MatchInput` + seed → `MatchState` com ticks de 1 minuto → `MatchResult` + `Vec<MatchEvent>`); `intervene` para ordens táticas; `simulate` sem efeito colateral.
- **VAR:** `Truth` (o que aconteceu) separada da decisão do árbitro; VAR compara as duas só nos `Reviewable` ligados em `Laws`.
- **Competições declarativas:** `CompetitionDef` (id, name, `season_window`, `entrants: Vec<EntrySource>`, `stages: Vec<StageDef>`, outcomes, tiebreakers, var, prize_money, `valid_from`, `valid_until`); `StageDef` = `League | Knockout | Playoff | Final`; `EntrySource` = `Fixed | FromOutcome | CbfRanking(RankSlice) | StateQualifiers`. Um único motor genérico; pack valida ausência de ciclo e origem de toda vaga. Sorteios e mandos usam o RNG da competição.
- **Calendário:** `Fixture` por (competição, rodada, data); `matches_on(date)`, `next_user_date`.
- **RNG:** `ChaCha8Rng` via `SeedTree` (seed derivada da seed do save + caminho fixo, mistura estável tipo SplitMix64 encadeado); `for_match`, `for_club`.
- **Concorrência:** `rayon` dentro do sistema; etapas sequenciais; `&World`/`&mut World` sem `Mutex`; `crossbeam-channel` engine↔UI; thread de I/O para save.
- **Engine:** dono do `World` e do loop, numa thread própria; `EngineMsg = Events | Paused | Saved`.

### B.7 Regras de determinismo (garantidas por lint quando possível)
- Proibido iterar `HashMap`/`HashSet` em código que gera estado (usar `BTreeMap`, `IndexMap`, `Vec` ordenado).
- Proibido `thread_rng`, `rand::random`, `rand::rng`, RNG global.
- Sem `f32`/`f64` salvo; sem `exp`/`ln`/`pow`/`powf` em cálculos que viram estado (tabelas ou ponto fixo).
- Reduções paralelas só com inteiros.
- Relógio real fora do core (`std::time::Instant` proibido no core).
- Lints de workspace: `unsafe_code = "forbid"`; clippy `unwrap_used`, `expect_used`, `panic`, `todo`, `dbg_macro`, `print_stdout` = deny; `indexing_slicing` = warn; `disallowed_types`/`disallowed_methods` = deny. `clippy.toml` restritivo vale para `prancheta-core`; demais crates podem usar relógio e `HashMap` onde não há estado salvo.
- Proibido `Rc`, `RefCell`, `Arc<Mutex<_>>`, `static mut`, e `Mutex`/`RwLock` no core sem justificativa.

### B.8 Ponte com a UI
- UI envia `UserCommand`, recebe `GameEvent` e views (DTOs); nunca mexe no `World`, nunca calcula regra nem gera texto.
- `GameEvent { date, minute, seq, priority, kind }`; core emite eventos estruturados (tipo + IDs), UI monta a frase do catálogo de tradução com variações sorteadas.
- Leituras via `Arc<WorldSnapshot>` trocado a cada dia, contendo só as views usadas (motivo: clonar o World inteiro a cada dia "seria caro").
- Comandos Tauri (`squad_view`, `send`, ...); eventos repassados com `app.emit("game-events", ...)`.
- Views do MVP: `HomeView`, `InboxView`, `CalendarView { month }`, `SquadView`, `TrainingView { week }`, `MatchView { id }`, `CompetitionView { id }`, `ClubView`/`CoachView`/`PlayerView { id }`, `MarketSearchView { filtros }` — cada uma invalidada por eventos específicos (ex.: `MatchTick`, `DayAdvanced`, `TransferDone`).
- Componentes compartilhados: `AppShell`, `MatchShell`, `Pitch`, `PlayerChip`, `PlayerDrawer`, `DataTable`, `PillGroup`, `ConfirmDialog`, `Toast`, `CommandSearch`, `NarrationFeed`.

### B.9 Persistência
| | Pack | Save |
| --- | --- | --- |
| Formato | Pasta `.ron` (regras, competições) e `.json` (clubes, jogadores) | `postcard` + `zstd`, um arquivo por save |
| Quem escreve | Comunidade, editor do jogo, data-builder | Engine (manual e autosave) |
| Conteúdo | Foto inicial: clubes, elencos, regras, formatos, Ranking CBF 2026 | `World` completo + seed + versão do pack |
| Validação | `prancheta-pack validate` | Hash do conteúdo no cabeçalho |

- Estrutura do pack `data/brasil-2027/`: `manifest.ron` (com `schema_version`), `regras/` (`leis-2026-27.ron`, `cbf-2027.ron`, `fifa.ron`), `competicoes/`, `calendario-2027.ron`, `clubes/` (~400 `.json`, com elenco, base sub-21, comissão, contratos), `selecoes/` (211 arquivos, código FIFA, sem elenco), `estadios.json`, `jogadores-livres.json`, `tecnicos-livres.json`, `arbitros.json`, `patrocinadores.json`, `financas.ron`, `rankings/`, `nomes/`, `.cache/pack.bin` (fora do Git).
- Racional: RON para estruturas aninhadas (mais legível); jogadores dentro do clube (transferência no pack só mexe em dois arquivos); estádios separados por serem compartilhados (ex.: Maracanã).
- Identidade: `id` estável em texto (`cruzeiro`, `jog-cruzeiro-0007`, `mineirao`, `BRA`), referências sempre por `id`; convertido para IDs numéricos ao carregar; save só guarda IDs numéricos, pack de origem no `SaveHeader { version, pack_id, seed, hash }`.
- Save: cabeçalho, mundo atual, histórico recente (2 temporadas completas), histórico antigo (resumos), opções; compactação na virada de temporada.
- Pack recusa `schema_version` desconhecida com erro claro; migrações de save em sequência com teste por passo; save serializado em memória e comprimido/gravado na thread de I/O; gravação atômica; `directories` para pasta de saves.
- Log de comandos (`UserCommand` por dia) gravado junto do autosave.

### B.10 data-builder
1. Coleta paralela com cache SQLite: openfootball (clubes, calendários), Wikidata (jogadores), transfermarkt-datasets (valores, contratos).
2. Normalização: casar IDs (nome + clube + data de nascimento), mapear posições.
3. Atributos: função determinística de valor de mercado, idade, posição, minutos e nível da liga, com seed fixa.
4. Jogadores do exterior: listas de nomes por país, nível proporcional à força da seleção.
5. Overrides manuais: `overrides.ron`.
6. Exportação e `prancheta-pack validate`.
- 27 estaduais, Ranking CBF 2026 e finanças vêm de arquivos curados à mão em `data-builder/curated/` ("não há fonte estruturada").

### B.11 Testes, CI e build/distribuição
- Testes: unitário (`cargo test`), propriedade (`proptest`: elenco nunca abaixo do mínimo, dinheiro conservado, tabela soma 3/1/0), determinismo (1 vs N threads, mesmo hash), snapshot (`insta`), estatístico (`prancheta-cli calibrate`, antes de merge no `main`), desempenho (`criterion`, semanal e antes de release), validação de pack (todo commit).
- CI GitHub Actions, matriz `ubuntu-latest` e `windows-latest`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, determinismo comparando hash Linux vs Windows, build do app Tauri nas duas plataformas; `cargo deny check`.
- Distribuição: bundler Tauri → `.msi` (Windows), `.AppImage`/`.deb` (Linux); sem assinatura de código.
- Convenções: comentários e nomes de domínio em português (`rebaixamento`, `convocacao`), tipos e infraestrutura em inglês; sem `unwrap()`/`expect()` fora de testes; mudança em tipo público do core atualiza DTOs e schema do pack na mesma tarefa; mudança de formato do save vem com migração e teste.

### B.12 Alternativas rejeitadas (explícitas no texto)
- `Rc<RefCell>` / referências entre entidades → IDs tipados em `Arena`.
- `Mutex`/`RwLock` no core → borrow checker (`&World` / `&mut World`).
- `HashMap`/`HashSet` iteráveis → `BTreeMap`/`IndexMap`/`Vec` ordenado (hasher aleatório por processo).
- `thread_rng`/RNG global → `SeedTree` por domínio/entidade.
- Float no estado e funções transcendentais → inteiros, ponto fixo, tabelas.
- Competições programadas à mão / `if` espalhado → `CompetitionDef` declarativo no pack.
- Clonar o `World` inteiro para a UI a cada dia → snapshot só das views.
- Save gravando a cada mudança → foto inteira em save manual/autosave.
- Texto gerado no core → eventos estruturados + i18n na UI.
- Jogadores do exterior no pack → gerados ao criar o save.
- `ts-rs` ou `specta` citados como opções de geração de tipos; a tabela do front escolhe `tauri-specta`.

### B.13 Ordem de implementação (com critério de pronto)
1. Esqueleto (CI verde Linux/Windows; teste de determinismo roda).
2. Motor de partida (calibragem em 10 mil partidas dentro das metas).
3. Competições declarativas (Séries A e B e Copa do Brasil do pack fictício com acesso, rebaixamento e playoff).
4. Pack e save (salvar/carregar/continuar = mesmo hash).
5. Mundo vivo (20 temporadas com nível médio estável).
6. Carreira do técnico. 7. Mercado e elenco. 8. Calendário nacional completo.
9. Seleções — critério MVP: 10 temporadas, todo o calendário, sem erro, save idêntico em 1 e N threads.
10. Interface Tauri + React (painel, elenco, "tática em grade", rodada ao vivo, feed, contratos, estádio).
11. data-builder.

---

## Questões em aberto
1. **Nome:** crates, CLI e extensão `.prancheta` usam "Prancheta"; renomear para UaiFoot?
2. **Plataformas:** só Windows e Linux são citados; macOS (e mobile) estão fora de escopo ou apenas não mencionados?
3. **Assinatura de código:** aceitar o aviso do SmartScreen no lançamento ou prever assinatura?
4. **Dados reais / licenciamento:** packs reais não são distribuídos; como o jogador obtém um pack real (roda o data-builder? comunidade?) e quais licenças das fontes (Wikidata, openfootball, transfermarkt-datasets) se aplicam a nomes reais de clubes/jogadores?
5. **Editor do jogo:** citado como autor de packs; faz parte do MVP? (A ordem de implementação não o lista.)
6. **Pack de lançamento:** a fonte cita Ranking CBF 2026, `brasil-2027` (exemplo de pasta) e `--season 2026` no data-builder; qual temporada é a base do lançamento?
7. **"Nível de caos"** (opção ajustável do save) não é definido no doc.
8. **"Modo livre ou por propostas"**: semântica detalhada fica no doc de regras, não aqui.
9. **Metas de desempenho** são "valor inicial, a validar"; hardware de referência não especificado (só "8 threads").
10. **Tática:** a seção de telas descreve campo com arrastar e soltar; a ordem de implementação fala em "tática em grade" — qual vale para o MVP?
11. **Seleções no MVP:** o MVP fecha no passo 9 (seleções), mas a UI só entra no passo 10; o "MVP" de produto inclui a UI?
12. **Versão do Rust:** `rust-version = "1.85"` marcado como "ajustar à versão fixada no toolchain"; versão final não fixada.
13. **Tamanho alvo do save/instalador:** não há número; só a regra de compactação de 2 temporadas e a meta de memória de 1 GB.
