# Prancheta — Arquitetura do código em Rust

Nov 29, 2026 · @Samuel Gonçalves Cunha

## Visão geral

O Prancheta é um workspace Cargo com um core de simulação puro, determinístico e paralelo, cercado por crates finas de dados, persistência, CLI e interface Tauri. As regras do jogo estão no doc "Sucessor do Brasfoot — Regras e Funcionalidades"; este doc diz onde cada uma vive no código.

**Princípios**

1. **Core sem I/O:** `prancheta-core` não lê arquivo, não acessa rede, não conhece Tauri. Entra estado e comandos, sai estado e eventos.
2. **Dados no lugar de código:** formatos de competição, regras de desempate, Leis do Jogo, VAR e limites configuráveis ficam no pack, não em `if` espalhado.
3. **Determinismo:** mesma seed e mesmos comandos geram o mesmo save, com 1 ou N threads.
4. **Paralelo por etapas:** cada dia simulado roda em etapas; dentro da etapa, `rayon`; entre etapas, aplicação em lote.
5. **IDs, não referências:** entidades em vetores indexados por IDs tipados; nada de `Rc<RefCell>` no core.
6. **Erros explícitos:** `Result` com `thiserror` no core e `anyhow` só nas bordas (CLI, app, data-builder).

## Mapa da arquitetura

&#91;embedded content: crates do Prancheta e suas dependências\]

A UI e a CLI falam só com o engine; o engine usa pack e save; todos convergem no core, que só conhece os tipos de regras.

## Workspace Cargo e crates

Oito crates com dependências em uma direção só: tudo depende do `core`, e o `core` não depende de ninguém do projeto.

```text
prancheta/
├── Cargo.toml              # [workspace], edition 2024, lints compartilhados
├── CLAUDE.md
├── crates/
│   ├── core/               # prancheta-core: mundo, regras, simulação
│   ├── rules/              # prancheta-rules: tipos das regras configuráveis (Leis, VAR, formatos)
│   ├── pack/               # prancheta-pack: leitura e validação de packs
│   ├── save/               # prancheta-save: save, load, migração de versão
│   ├── engine/             # prancheta-engine: loop do jogo, threads, canais
│   ├── cli/                # prancheta-cli: jogo e ferramentas no terminal
│   └── data-builder/       # geração offline dos packs reais
├── app/
│   ├── src-tauri/          # prancheta-app: comandos e eventos Tauri
│   └── ui/                 # React + TypeScript
├── data/
│   ├── sample/             # pack fictício, commitado
│   └── generated/          # .gitignore
└── tests/                  # testes de integração e determinismo
```

| Crate | Responsabilidade | Depende de | Dependências externas principais |
| --- | --- | --- | --- |
| `prancheta-rules` | Tipos das regras configuráveis | — | `serde` |
| `prancheta-core` | Mundo, sistemas, partida, competições | rules | `rayon`, `rand`, `rand_chacha`, `serde`, `thiserror` |
| `prancheta-pack` | Ler, validar e montar o `World` inicial | core, rules | `serde`, `ron`, `serde_json` |
| `prancheta-save` | Serializar e migrar saves | core | `serde`, `postcard`, `zstd` |
| `prancheta-engine` | Loop de dias, threads, canais, autosave | core, pack, save | `crossbeam-channel` |
| `prancheta-cli` | Jogo em terminal, simulação em massa, calibragem | engine | `clap`, `anyhow` |
| `prancheta-app` | Ponte Tauri com a UI | engine | `tauri`, `anyhow` |
| `data-builder` | Packs reais offline | pack | `reqwest`, `rusqlite`, `anyhow` |

O crate `rules` é separado para que pack, core e data-builder compartilhem os mesmos tipos sem o pack depender da lógica de simulação.

## Regras do jogo por módulo

Cada regra do doc de funcionalidades tem um dono no código; o que é configurável vem do pack.

| Regra (doc de funcionalidades) | Módulo | Configurável no pack |
| --- | --- | --- |
| Partida minuto a minuto, zebras, fatores do dia | `core::matchsim` | Pesos de calibragem |
| Leis do Jogo 2026/27 (substituições, contagens, goleiro 8 s) | `core::matchsim::laws` | Sim (`rules::Laws`) |
| Árbitro, erros e VAR | `core::matchsim::referee`, `core::matchsim::var` | Sim (VAR ligado por padrão) |
| Séries A a D, Copa do Brasil, regionais, Supercopa, 27 estaduais | `core::competition` | Sim (formato, desempate, vagas) |
| Vagas Libertadores/Sul-Americana e datas vazias | `core::competition::qualification` | Sim |
| Calendário integrado e datas FIFA | `core::calendar` | Sim |
| Ranking CBF | `core::ranking::cbf` | Pontuação inicial e pesos |
| Atributos, características, evolução, treino, lesões | `core::player` | Curvas e taxas |
| Base sub-21 e regens, jogadores gerados do exterior | `core::player::generation` | Listas de nomes por país |
| Satisfação, pedidos e promessas | `core::squad_relations` | Limiares |
| Mercado, contratos, IA dos clubes, rumores | `core::market` | Janelas, limites de inscrição |
| Finanças, patrocínio, estádio | `core::club::finance`, `core::club::stadium` | Valores por divisão |
| Diretoria, torcida e processo de demissão | `core::club::board` | Limiares (50, 30, 15) |
| Ficha do técnico, propostas, contrato, avaliação | `core::coach` | Pontos de atributo, faixas |
| Ranking de técnicos e prêmios | `core::ranking::coaches`, `core::awards` | Pesos |
| Seleções, convite e convocação | `core::national` | Reputação exigida por seleção |
| Feed e notícias | `core::events` + `engine::feed` | Prioridade por tipo |
| Multithread e determinismo | `core::sim` + `engine` | Número de threads |

## Modelo de dados do mundo

O mundo inteiro é um `World` com vetores de entidades indexados por IDs tipados; relações são IDs, nunca referências.

```rust
// core/src/ids.rs — IDs tipados evitam trocar clube por jogador
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PlayerId(pub u32);
// idem: ClubId, CoachId, CompetitionId, MatchId, NationId, RefereeId, ContractId

// core/src/arena.rs — vetor indexado pelo ID, com iteração paralela
pub struct Arena<Id, T> { items: Vec<T>, _id: PhantomData<Id> }
impl<Id: Into<usize> + Copy, T> Arena<Id, T> {
    pub fn get(&self, id: Id) -> &T { &self.items[id.into()] }
    pub fn par_iter(&self) -> impl ParallelIterator<Item = (Id, &T)> { /* ... */ }
}
```

```rust
// core/src/world.rs
pub struct World {
    pub meta: WorldMeta,              // seed, data atual, versão do pack
    pub rules: rules::RuleSet,        // Leis, VAR, limites configuráveis
    pub nations: Arena<NationId, Nation>,
    pub clubs: Arena<ClubId, Club>,
    pub players: Arena<PlayerId, Player>,
    pub coaches: Arena<CoachId, Coach>,
    pub referees: Arena<RefereeId, Referee>,
    pub contracts: Arena<ContractId, Contract>,
    pub competitions: Arena<CompetitionId, Competition>,
    pub calendar: Calendar,
    pub rankings: Rankings,           // CBF, técnicos, seleções
    pub market: MarketState,          // propostas abertas, rumores, janelas
    pub user: UserCareer,             // CoachId do jogador, seleção-alvo, ficha
}
```

```rust
// core/src/player.rs
pub struct Player {
    pub name: String,
    pub birth: Date,
    pub nation: NationId,
    pub club: Option<ClubId>,         // None = livre; jogador gerado do exterior usa ForeignClub
    pub positions: PositionFamiliarity, // natural, adaptado, improvisado por posição
    pub attrs: Attributes,            // 1..=99, técnicos, físicos, mentais, goleiro
    pub potential: u8,                // oculto
    pub traits: [Option<Trait>; 2],   // até 2 características de 10
    pub state: PlayerState,           // moral, condição, forma, lesão, suspensão
    pub satisfaction: Satisfaction,   // com o técnico, pedidos e promessas
    pub contract: Option<ContractId>,
}
```

- **Strings internadas:** nomes ficam numa tabela (`NameTable`) e as entidades guardam `NameId`, para reduzir memória com milhares de jogadores.
- **Tipos pequenos e `Copy`:** atributos em `u8`, dinheiro em `Money(i64)` em centavos, datas num `Date` próprio (dia do calendário do jogo).
- **Sem ponto flutuante no estado:** valores salvos em inteiros ou ponto fixo, para o hash do save ser igual em qualquer máquina; `f32` só em cálculos temporários.

## Ciclo do dia, sistemas e comandos

O jogo avança um dia por vez; cada dia roda os sistemas em ordem fixa, e cada sistema lê o `World` sem alterá-lo e devolve comandos que são aplicados em lote.

```rust
// core/src/sim/system.rs
pub trait System: Sync {
    const NAME: &'static str;
    /// Lê o mundo (somente leitura) e produz comandos; pode usar rayon por dentro.
    fn run(&self, world: &World, ctx: &DayCtx) -> Vec<Command>;
}

pub struct DayCtx { pub date: Date, pub seed: SeedTree }

// core/src/sim/command.rs — toda mudança de estado passa por aqui
pub enum Command {
    ApplyMatchResult(MatchResult),
    SetInjury { player: PlayerId, days: u16 },
    AdjustMorale { player: PlayerId, delta: i8 },
    OpenOffer(Offer),
    CompleteTransfer(TransferId),
    FireCoach { club: ClubId, reason: FireReason },
    PayMoney { from: Account, to: Account, amount: Money, kind: MoneyKind },
    Emit(GameEvent),                  // vai para o feed
    // ...
}
```

```rust
// core/src/sim/day.rs
pub fn advance_day(world: &mut World, inputs: &[UserCommand]) -> DayReport {
    let ctx = DayCtx::new(world);
    apply(world, inputs.iter().map(Command::from));       // decisões do jogador primeiro
    run_stage(world, &ctx, &MatchDaySystem);              // 1. partidas do dia
    run_stage(world, &ctx, &PostMatchSystem);             // 2. lesões, moral, notas, satisfação
    run_stage(world, &ctx, &MarketSystem);                // 3. IA de mercado + resolução
    run_stage(world, &ctx, &ClubSystem);                  // 4. finanças, diretoria, torcida, estádio
    run_stage(world, &ctx, &CareerSystem);                // 5. técnicos, seleções, convites
    run_stage(world, &ctx, &AggregateSystem);             // 6. tabelas, rankings
    world.meta.date = ctx.date.next();
    DayReport::from_events(world.drain_events())          // 7. feed ordenado
}

fn run_stage<S: System>(world: &mut World, ctx: &DayCtx, s: &S) {
    let mut cmds = s.run(world, ctx);
    cmds.sort_by_key(Command::order_key);                 // ordem fixa = determinismo
    apply(world, cmds);
}
```

- **Um único ponto de escrita:** `apply` é a única função que recebe `&mut World`. Isso facilita testes, replays e o log de depuração.
- **Conflitos resolvidos na aplicação:** duas propostas pelo mesmo jogador viram comandos; o `MarketSystem` escolhe a vencedora por regra fixa (valor, depois `ClubId`).
- **Eventos são comandos:** `Command::Emit` alimenta o feed sem que os sistemas conheçam a UI.
- **Dias sem jogo são baratos:** sistemas pulam o trabalho quando não há nada no calendário; "avançar até o próximo jogo" só chama `advance_day` em sequência.

## Motor de partida, árbitro e VAR

Cada partida é uma máquina de estados pura: recebe uma foto dos dois times e uma seed, avança por ticks de 1 minuto e devolve resultado e eventos, sem tocar no `World`.

```rust
// core/src/matchsim/mod.rs
pub struct MatchInput {
    pub id: MatchId,
    pub home: TeamSnapshot,          // titulares, banco, tática, grade, moral, condição
    pub away: TeamSnapshot,
    pub venue: VenueFactors,         // fator casa, gramado, público, viagem
    pub referee: RefereeSnapshot,    // precisão, rigor
    pub laws: rules::Laws,           // substituições, contagens, VAR on/off
    pub kind: MatchKind,             // pontos corridos, ida, volta, jogo único (+ pênaltis)
}

pub struct MatchState {
    minute: u8, added_time: u8, score: (u8, u8),
    possession: Side, phase: Phase,  // Jogo, Intervalo, Prorrogação, Pênaltis, Fim
    on_pitch: [Lineup; 2], subs_used: [SubCount; 2],
    day_form: DayForm,               // ±10% sorteado por jogador no apito inicial
    rng: MatchRng,
}

impl MatchState {
    pub fn new(input: &MatchInput, seed: Seed) -> Self { /* sorteia fatores do dia */ }
    pub fn tick(&mut self, input: &MatchInput, out: &mut Vec<MatchEvent>) { /* 1 minuto */ }
    pub fn intervene(&mut self, side: Side, order: TacticalOrder) { /* UI no intervalo */ }
    pub fn is_over(&self) -> bool { /* ... */ }
}

pub fn simulate(input: &MatchInput, seed: Seed) -> (MatchResult, Vec<MatchEvent>) {
    let mut s = MatchState::new(input, seed);
    let mut ev = Vec::with_capacity(64);
    while !s.is_over() { s.tick(input, &mut ev); }
    (s.result(), ev)
}
```

**Dentro de um tick**

1. Disputa de posse pelo meio-campo (atributos × tática × forma do dia).
2. Chance criada: ataque contra defesa, com bônus de características (driblador, armador).
3. Finalização contra goleiro, com trave, desvio e defesa difícil sorteados.
4. Faltas e cartões pelo `referee`; possível erro conforme a precisão do árbitro.
5. Lance revisável passa pelo `var::review`, se o VAR estiver ligado.
6. Lesões, cansaço e substituições da IA ou ordens do jogador.

```rust
// core/src/matchsim/var.rs
pub enum Reviewable { Goal, Penalty, DirectRed, SecondYellow, MistakenIdentity, Corner }

pub enum VarOutcome {
    Confirmed,
    FactualOverturn,                 // impedimento, bola fora: VAR corrige direto
    OnFieldReview { overturned: bool }, // subjetivo: árbitro no monitor
}

pub fn review(incident: &Incident, truth: &Truth, laws: &rules::Laws, rng: &mut MatchRng)
    -> Option<(VarOutcome, u8 /* segundos de checagem */)>
```

- **Verdade e decisão separadas:** cada lance gera a `Truth` (o que aconteceu) e a decisão do árbitro, que pode divergir; o VAR compara as duas só nos tipos de `Reviewable` ligados em `Laws`.
- **Regras como dados:** contagem de 5 s, 8 s do goleiro, 1 minuto fora após atendimento e 10 s para substituição vêm de `rules::Laws`.
- **Partida é função pura:** `simulate` não tem efeito colateral, então roda em qualquer thread e é fácil de testar em massa.
- **Rodada ao vivo:** a UI recebe os `MatchEvent` em ordem de minuto; o motor pode calcular tudo antes e a UI só reproduz, ou avançar tick a tick quando o jogador quer intervir.

## Competições declarativas no pack

Nenhuma competição é programada à mão: todas são uma lista de fases descrita no pack, e um único motor genérico executa qualquer formato, das Séries A a D aos 27 estaduais.

```rust
// rules/src/competition.rs
pub struct CompetitionDef {
    pub id: String,                  // "brasileirao-b"
    pub name: String,
    pub season_window: (MonthDay, MonthDay),
    pub entrants: Vec<EntrySource>,  // de onde vêm os clubes
    pub stages: Vec<StageDef>,
    pub outcomes: Vec<OutcomeRule>,  // acesso, rebaixamento, vagas, título
    pub tiebreakers: Vec<Tiebreaker>,
    pub var: bool,                   // padrão: true
    pub prize_money: PrizeTable,
    pub valid_from: Season,          // primeira temporada em que este formato vale
    pub valid_until: Option<Season>, // None = repete dali em diante
}

pub enum StageDef {
    League   { groups: GroupSpec, legs: u8, cross_groups: bool, advance: AdvanceRule },
    Knockout { legs: Legs, draw: DrawRule, home: HomeRule, extra_time: bool },
    Playoff  { pairs: Vec<(Pos, Pos)>, legs: Legs },
    Final    { legs: Legs, neutral_venue: Option<VenueRef> },
}

pub enum EntrySource {
    Fixed(Vec<ClubRef>),
    FromOutcome { competition: String, outcome: String }, // "campeao-serie-c"
    CbfRanking(RankSlice),           // RankSlice::Worst(28) ou RankSlice::Best(74)
    StateQualifiers { state: Uf, slots: u8 },
}
```

```ron
// data/sample/competitions/brasileirao-b.ron
CompetitionDef(
    id: "brasileirao-b",
    stages: [
        League(groups: Single(20), legs: 2, cross_groups: false, advance: Top(6)),
        Playoff(pairs: [(3, 6), (4, 5)], legs: Two),
    ],
    outcomes: [
        Promote(positions: [1, 2], to: "brasileirao-a"),
        Promote(from_stage: 1, winners: true, to: "brasileirao-a"),
        Relegate(positions: [17, 18, 19, 20], to: "brasileirao-c"),
    ],
    tiebreakers: [Wins, GoalDiff, GoalsFor, HeadToHead, FewerReds, FewerYellows, Draw],
    var: true,
)
```

- **Formato muda por temporada:** cada `CompetitionDef` tem `valid_from` e `valid_until`; mudanças anunciadas (Série C com 24 e 28 clubes, Copa do Brasil com 128) entram como novas versões, e depois da última o jogo repete o formato.
- **Grafo de dependências:** `EntrySource::FromOutcome` liga competições (campeão da Série D → 3ª fase da Copa do Brasil). O `pack` valida que não há ciclo e que toda vaga tem origem.
- **Calendário gerado:** o motor de competições distribui as rodadas nas datas-base do pack e resolve conflitos (datas FIFA, datas vazias para clubes em torneios da Conmebol).
- **Sorteios e mandos** usam o RNG da competição, nunca o da partida.

**Rodada concentrada no calendário**

```rust
// core/src/calendar.rs — uma rodada inteira cai numa única data
pub struct Fixture { pub competition: CompetitionId, pub round: u16, pub date: Date, pub matches: Vec<MatchId> }

impl Calendar {
    /// Todas as partidas da data, de todas as competições (alimenta o MatchDaySystem).
    pub fn matches_on(&self, date: Date) -> &[MatchId] { /* índice por data */ }
    /// Próxima data com jogo do clube ou da seleção do técnico.
    pub fn next_user_date(&self, user: &UserCareer, from: Date) -> Option<Date> { /* ... */ }
}
```

- O gerador de calendário atribui uma data por rodada e por competição, nunca espalha uma rodada por dias diferentes.
- O engine implementa "avançar até o próximo jogo" como um laço de `advance_day` até `next_user_date`, parando antes se o `DayReport` trouxer evento com prioridade `Interrompe`.

## RNG, determinismo e concorrência

Cada coisa sorteada tem o próprio gerador, derivado da seed do save e de um caminho fixo; por isso a ordem das threads nunca muda o resultado.

```rust
// core/src/rng.rs
use rand_chacha::ChaCha8Rng;

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Seed(pub u64);

/// Árvore de seeds: o mesmo caminho sempre dá a mesma seed.
pub struct SeedTree { root: Seed }
impl SeedTree {
    pub fn for_match(&self, date: Date, id: MatchId) -> ChaCha8Rng {
        rng_from(self.root, &[Domain::Match as u64, date.0 as u64, id.0 as u64])
    }
    pub fn for_club(&self, date: Date, domain: Domain, id: ClubId) -> ChaCha8Rng { /* ... */ }
}

fn rng_from(root: Seed, path: &[u64]) -> ChaCha8Rng {
    // mistura estável (ex.: SplitMix64 encadeado) — nunca HashMap/hasher aleatório
    ChaCha8Rng::seed_from_u64(mix(root.0, path))
}
```

```rust
// core/src/sim/match_day.rs — partidas do dia em paralelo
impl System for MatchDaySystem {
    const NAME: &'static str = "match_day";
    fn run(&self, world: &World, ctx: &DayCtx) -> Vec<Command> {
        world.calendar.matches_on(ctx.date)
            .par_iter()
            .map(|m| {
                let input = MatchInput::build(world, m);
                let (res, ev) = matchsim::simulate(&input, ctx.seed.for_match(ctx.date, m.id));
                (m.id, res, ev)
            })
            .collect::<Vec<_>>()          // rayon preserva a ordem do iterador indexado
            .into_iter()
            .flat_map(|(id, res, ev)| into_commands(id, res, ev))
            .collect()
    }
}
```

**Regras de determinismo**

- **Nunca `HashMap` para iterar:** usar `BTreeMap`, `Vec` ordenado ou `IndexMap`; o hasher padrão do Rust é aleatório por processo.
- **Nunca RNG global ou `thread_rng()`** no core; só `SeedTree`.
- **Ordem antes de aplicar:** todo `Vec<Command>` é ordenado por `order_key` antes de `apply`.
- **Sem funções transcendentais no estado:** `exp`, `ln`, `pow` com float podem diferir entre CPUs; usar tabelas pré-calculadas ou ponto fixo nos cálculos que viram estado salvo.
- **Relógio fora do core:** o core só conhece a data do jogo; hora real é coisa do `engine` (autosave, UI).

**Concorrência**

| Camada | Mecanismo | Observação |
| --- | --- | --- |
| Dentro de um sistema | `rayon` (`par_iter`, `par_chunks`) | Pool global; número de threads configurável no `engine` |
| Entre sistemas | Etapas sequenciais | Barreira natural: uma etapa termina antes da próxima |
| Core ↔ engine | `&World` / `&mut World` | Sem `Mutex`: o borrow checker garante leitura paralela e escrita exclusiva |
| Engine ↔ UI | `crossbeam-channel` | Comandos do jogador entram, eventos saem |
| Engine ↔ save | Thread de I/O | Recebe uma cópia serializada do `World` e grava sem pausar o jogo |

## Eventos, feed e ponte com a UI Tauri

A UI nunca mexe no `World`: ela envia `UserCommand` e recebe `GameEvent` e visões (DTOs) prontas para exibir.

```rust
// core/src/events.rs
pub struct GameEvent {
    pub date: Date, pub minute: Option<u8>, pub seq: u32,   // ordenação estável
    pub priority: Priority,          // Interrompe | Feed | Silencioso
    pub kind: EventKind,
}
pub enum EventKind {
    Goal { m: MatchId, scorer: PlayerId }, VarReview { m: MatchId, outcome: VarOutcome },
    TransferDone { player: PlayerId, from: ClubId, to: ClubId, fee: Money },
    Rumor { player: PlayerId, club: ClubId }, CoachFired { club: ClubId, coach: CoachId },
    OfferForUser(OfferId), PlayerRequest { player: PlayerId, req: Request },
    NationalInvite { nation: NationId }, BoardWarning { level: WarningLevel },
    // ...
}
```

```rust
// engine/src/lib.rs — dono do World e do loop
pub struct Engine { world: World, cmd_rx: Receiver<UserCommand>, ev_tx: Sender<EngineMsg> }

pub enum EngineMsg { Events(Vec<GameEvent>), Paused(PauseReason), Saved(SaveInfo) }

impl Engine {
    pub fn run(mut self) {             // roda numa thread própria
        loop {
            let inputs = self.drain_commands();
            let report = core::sim::advance_day(&mut self.world, &inputs);
            let stop = report.has_interrupting_event();
            self.ev_tx.send(EngineMsg::Events(report.events)).ok();
            if stop || self.user_paused() { self.wait_for_user(); }
        }
    }
}
```

```rust
// app/src-tauri/src/commands.rs
#[tauri::command]
fn squad_view(state: State<AppState>) -> Result<SquadView, AppError> {
    state.query(|w| views::squad(w, w.user.club()?))
}

#[tauri::command]
fn send(state: State<AppState>, cmd: UserCommand) -> Result<(), AppError> {
    state.cmd_tx.send(cmd).map_err(AppError::from)
}
// uma thread repassa EngineMsg::Events para a UI com app.emit("game-events", ...)
```

- **Leituras da UI:** feitas sobre um snapshot do último dia (`Arc<WorldSnapshot>` trocado a cada dia), para a UI ler enquanto o engine simula o próximo. O snapshot guarda só as views que a UI usa (elenco, tabelas, feed), montadas no fim do dia; clonar o World inteiro, com dezenas de milhares de jogadores, a cada dia seria caro.
- **DTOs:** `views::*` montam structs planas com `serde`; tipos gerados para TypeScript com `ts-rs` ou `specta`, para o React não divergir do Rust.
- **Prioridade decide a pausa:** `Interrompe` (proposta pelo titular, ultimato, convite da seleção) para o tempo; `Feed` só entra na timeline.
- **CLI usa o mesmo engine:** o `prancheta-cli` troca a UI por texto, então tudo que funciona no terminal funciona no app.

## Interface: arquitetura do front

A UI é uma casca fina: mostra views prontas que vêm do Rust, envia comandos e nunca calcula regra de jogo.

| Camada | Escolha | Motivo |
| --- | --- | --- |
| Linguagem e build | TypeScript em modo `strict`, Vite | Erros de tipo pegos antes de rodar |
| Tipos Rust ↔ TS | `tauri-specta` gerando os tipos e as funções dos comandos | Um só contrato; mudou o Rust, o TS quebra na compilação |
| Dados do jogo | TanStack Query sobre os comandos Tauri, invalidado pelos eventos do engine | Cache e recarga sem código manual |
| Estado local da tela | Zustand, só para coisas de UI (aba aberta, filtros) | Nada de regra de jogo no front |
| Rotas | TanStack Router | Rotas tipadas, deep link para clube, jogador, partida |
| Tabelas | TanStack Table + TanStack Virtual | Listas com milhares de jogadores sem travar |
| Textos | i18next, pt-BR primeiro | O core emite eventos estruturados; a UI monta a frase |
| Testes | Vitest + Testing Library; ponta a ponta com WebDriver (`tauri-driver`) | Telas críticas testadas no app real |

- **Narração e notícias:** o core nunca gera texto; `GameEvent` traz tipo e IDs, e a UI escolhe a frase do catálogo de tradução, com variações sorteadas para não repetir.
- **Segurança do Tauri 2:** capabilities mínimas (só os comandos do jogo e a pasta de saves), CSP restritiva, nenhum conteúdo remoto carregado.
- **Design tokens:** cores, espaçamento e tipografia num arquivo de tokens, com tema claro e escuro desde o início.
- **Sem lógica duplicada:** se a UI precisa de um número (ex.: chance de lesão), ele vem pronto na view; o front não recalcula.
- **Empacotamento:** o bundler do Tauri gera `.msi` no Windows e `.AppImage`/`.deb` no Linux; sem assinatura de código, o Windows mostra o aviso do SmartScreen na primeira execução.

### Estrutura das telas

O protótipo navegável (canvas "Prancheta — Protótipo da interface") é a referência visual desta seção. O app tem dois layouts e nada mais: o **layout de gestão**, com cabeçalho e menu lateral, e o **layout de partida**, em tela cheia.

**Layout de gestão**

- **Cabeçalho fixo:** clube e data do jogo, próximo compromisso, busca global, botão de atalhos e o botão **Avançar**. O Avançar mostra o destino embaixo do rótulo ("até o dia do jogo", "abrir a partida") e fica âmbar quando há decisão pendente que trava o tempo.
- **Faixa de aviso:** logo abaixo do cabeçalho, para avisos que pedem atenção (avanço pausado, dia de jogo). Fecha com Esc.
- **Menu lateral agrupado:** quatro grupos com atalho numérico em cada item; o item da caixa de entrada mostra o número de pendências.
- **Área principal:** uma rota por vez; telas de detalhe (clube, técnico) têm link de volta para a lista.

| Grupo | Rota | Tela | O que mostra |
| --- | --- | --- | --- |
| Principal | `/` | Início | Próximo jogo, confiança da diretoria e da torcida, posição, feed do mundo, topo da tabela |
| Principal | `/inbox` | Caixa de entrada | Propostas, pedidos de jogadores e alertas, com as ações no próprio cartão |
| Principal | `/calendario` | Calendário | Mês em grade com jogos, data FIFA e prazos; marcar e cancelar amistoso |
| Time | `/elenco` | Elenco | Tabela do elenco com filtro por setor e ordenação |
| Time | `/treinos` | Treinos | Plano da semana, intensidade, efeito previsto e treino individual |
| Time | `/tatica` | Tática | Campo com arrastar e soltar, banco, formação, postura e ficha do selecionado |
| Time | `/partida/:id` | Partida | Layout de partida (abaixo) |
| Mundo | `/competicoes/:id` | Competições | Liga, grupos, mata-mata ou resumo, conforme o formato da competição |
| Mundo | `/clubes`, `/clubes/:id` | Clubes | Lista com busca e filtro por divisão; ficha com elenco e últimos jogos |
| Mundo | `/tecnicos`, `/tecnicos/:id` | Técnicos | Ranking nacional e ficha de carreira |
| Mundo | `/mercado` | Contratações | Busca com filtros, observados e propostas enviadas |
| Gestão | `/clube` | Meu clube | Estádio e ingressos, patrocínios com metas, finanças |
| Gestão | `/selecao` | Seleção | Reputação rumo à seleção-alvo e convites |
| Gestão | `/carreira` | Carreira | Ficha do técnico, contrato, avaliação e ranking |

**Layout de partida**

A partida esconde cabeçalho e menu: só existe o jogo. No topo ficam placar, minuto, barra de progresso e os controles (iniciar ou pausar, velocidade, "Substituições e tática", pular, sair). O corpo tem dois modos, nunca os dois ao mesmo tempo:

| Modo | Quando aparece | Conteúdo |
| --- | --- | --- |
| Narração | Com a bola rolando, ou pausado sem pedido de mudança | Narração lance a lance (completa ou só os lances importantes), estatísticas e os outros jogos da rodada |
| Campo | Intervalo, lesão que exige troca, ou o botão "Substituições e tática" | Campo no estilo Brasfoot com os 11 em campo, condição física em cada jogador, banco, formação, postura e, no intervalo, a preleção |

O engine pausa a simulação sozinho no intervalo e em toda lesão que exige troca, e o front abre o modo campo ao receber esses eventos. "Voltar ao jogo" (ou "Começar o 2º tempo") fecha o campo e retoma.

### Componentes compartilhados

| Componente | Uso |
| --- | --- |
| `AppShell` | Layout de gestão: cabeçalho, faixa de aviso, menu e área principal |
| `MatchShell` | Layout de partida em tela cheia |
| `Pitch` | Campo com jogadores posicionáveis; usado na Tática e no modo campo da partida |
| `PlayerChip` | Jogador no campo: função, nome curto, barra de condição e etiqueta (adaptado, cansado, lesionado) |
| `PlayerDrawer` | Ficha do jogador em gaveta lateral, aberta a partir de qualquer nome de jogador em qualquer tela |
| `DataTable` | Tabelas com ordenação, filtro e rolagem virtual (TanStack Table + Virtual) |
| `PillGroup` | Grupo de botões de escolha única (filtros, formação, postura); expõe `aria-pressed` |
| `ConfirmDialog` | Confirmação para ações que não se desfazem |
| `Toast` | Aviso curto de que uma ação deu certo (observar, enviar proposta) |
| `CommandSearch` | Busca global de clubes, jogadores e técnicos |
| `NarrationFeed` | Lista de eventos da partida com selo por tipo (gol, cartão, VAR, lesão, troca) |

### Padrões de interação

- **Todo nome é um link:** nome de jogador abre a `PlayerDrawer`; nome de clube ou técnico abre a ficha. Ninguém precisa decorar onde fica cada coisa.
- **Arrastar sempre tem alternativa por clique:** clicar em quem sai e depois em quem entra faz o mesmo que arrastar. Vale na Tática e no modo campo.
- **Confirmação só no que não se desfaz:** vender jogador, demitir, rescindir contrato. O resto é imediato e avisado por `Toast`.
- **O tempo só para por motivo:** o Avançar pula até o próximo compromisso, mas para em decisão urgente, levando o jogador direto à caixa de entrada.
- **Ações no lugar do contexto:** responder proposta dentro do cartão, marcar amistoso clicando no dia, substituir no campo.
- **Estado vazio explica o próximo passo:** por exemplo, "Nenhum jogador observado ainda. Use Observar na busca ou na ficha de um clube."
- **Nada depende só de cor:** zona da tabela, cansaço e insatisfação também aparecem em texto.
- **Alvos de clique com pelo menos 36 px de altura**, 44 px nos botões principais.

### Atalhos de teclado

| Tecla | Ação |
| --- | --- |
| Espaço | Avançar o tempo; na partida, iniciar ou pausar |
| Ctrl+K | Busca global |
| 1 a 0 | Ir para os 10 primeiros itens do menu, na ordem |
| Esc | Fechar, na ordem: confirmação, atalhos, ficha, busca, aviso |
| ? | Mostrar ou esconder a lista de atalhos |

Os atalhos ficam desligados enquanto o foco está num campo de texto, menos o Esc e o Ctrl+K. A lista vem de um registro único (`shortcuts.ts`) usado tanto pelo listener quanto pela tela de ajuda, para as duas nunca divergirem.

### Pastas do front

```text
app/ui/src/
  main.tsx
  router.tsx               # rotas tipadas (TanStack Router)
  bindings.ts              # gerado pelo tauri-specta, nunca editado à mão
  api/                     # hooks do TanStack Query, um por view do engine
    useInbox.ts  useSquad.ts  useMatch.ts  useCalendar.ts ...
  events/                  # assinatura dos GameEvent e invalidação de cache
  store/                   # Zustand: só estado de UI (filtros, gaveta, busca)
  layouts/
    AppShell.tsx  MatchShell.tsx
  screens/                 # uma pasta por rota
    home/  inbox/  calendar/  squad/  training/  tactic/
    match/  competitions/  clubs/  coaches/  market/
    club/  national/  career/
  components/              # Pitch, PlayerChip, PlayerDrawer, DataTable ...
  i18n/pt-BR/              # textos da UI e catálogo de narração
  theme/tokens.ts          # cores, espaços, tipografia
  shortcuts.ts
```

Uma tela nunca importa outra tela; o que é comum sobe para `components/`. Cada pasta de `screens/` tem a tela, os testes e, se precisar, componentes só dela.

### Views que o front consome

Cada tela pede uma view pronta ao engine e não monta dados por conta própria. As views do MVP:

| View | Tela | Atualiza quando chega |
| --- | --- | --- |
| `HomeView` | Início | `DayAdvanced`, `MatchFinished` |
| `InboxView` | Caixa de entrada | `InboxItemAdded`, `DecisionResolved` |
| `CalendarView { month }` | Calendário | `FixtureScheduled`, `FriendlyBooked` |
| `SquadView` | Elenco, Tática | `PlayerChanged`, `DayAdvanced` |
| `TrainingView { week }` | Treinos | `TrainingPlanChanged`, `DayAdvanced` |
| `MatchView { id }` | Partida | `MatchTick` (a cada minuto simulado) |
| `CompetitionView { id }` | Competições | `MatchFinished` |
| `ClubView { id }`, `CoachView { id }`, `PlayerView { id }` | Fichas | `PlayerChanged`, `TransferDone` |
| `MarketSearchView { filtros }` | Contratações | `TransferDone`, `OfferAnswered` |

A condição física, o efeito previsto do treino e a renda estimada do amistoso vêm calculados nessas views; o front só os desenha.

## Persistência: pack, save e versões

O pack é texto editável para humanos e para a comunidade; o save é binário compacto para a máquina.

|  | Pack | Save |
| --- | --- | --- |
| Formato | Pasta de arquivos `.ron` (regras, competições) e `.json` (clubes, jogadores) | `postcard` comprimido com `zstd`, um arquivo por save |
| Quem escreve | Comunidade, editor do jogo, data-builder | Engine (save manual e autosave) |
| Conteúdo | Foto inicial: clubes, elencos, regras, formatos, Ranking CBF 2026 | `World` completo + seed + versão do pack |
| Validação | `prancheta-pack validate` antes de carregar | Hash do conteúdo no cabeçalho |

```text
data/brasil-2027/
├── manifest.ron              # nome, temporada, versão do schema, autores, data-base
├── regras/
│   ├── leis-2026-27.ron      # Leis do Jogo, VAR, limites configuráveis
│   ├── cbf-2027.ron          # inscrição, estrangeiros, janelas, SSF
│   └── fifa.ron              # empréstimos, contratos, menores, compensações
├── competicoes/              # um .ron por competição e versão de formato
├── calendario-2027.ron       # datas-base, Datas FIFA, pausas
├── clubes/
│   ├── cruzeiro.json         # clube + elenco + base sub-21 + comissão + contratos
│   └── ...                   # ~400 arquivos
├── selecoes/
│   ├── BRA.json              # dados da seleção, não o elenco
│   └── ...                   # 211 arquivos, código FIFA
├── estadios.json             # todos os estádios (há estádios compartilhados)
├── jogadores-livres.json     # sem clube no início da temporada
├── tecnicos-livres.json      # técnicos sem clube
├── arbitros.json             # quadro de árbitros e VAR
├── patrocinadores.json       # marcas fictícias e faixas de valor
├── financas.ron              # faixas por divisão: TV, bilheteria, salários
├── rankings/
│   ├── cbf-2027.json         # Ranking CBF inicial
│   └── fifa.json             # pontos iniciais das seleções
├── nomes/
│   ├── BRA.txt               # nomes e sobrenomes para regens e gerados
│   └── ...
└── .cache/pack.bin           # gerado, fora do Git
```

**Como os dados se dividem**

| Dado | Onde fica | Por quê |
| --- | --- | --- |
| Jogadores de clubes | Dentro do arquivo do clube, no `elenco` | Cerca de 12 mil jogadores em \~400 arquivos; uma transferência no pack só mexe nos dois clubes |
| Jogadores sem clube | `jogadores-livres.json` | Poucos e sem dono natural |
| Jogadores do exterior | Não ficam no pack: o jogo gera ao criar o save | Decisão de design; o pack traz só `nomes/` e a força de cada seleção |
| Base sub-21 | Dentro do clube, em `base` | Pertence ao clube como o elenco |
| Técnico e comissão | Dentro do clube; os sem clube em `tecnicos-livres.json` | Mesma lógica dos jogadores |
| Estádios | `estadios.json`, referenciados por `id` | Estádios compartilhados (ex.: Maracanã) não podem ser duplicados |
| Seleções | Um arquivo por seleção, sem elenco | O elenco é convocado do mundo do jogo, não fixado no pack |
| Árbitros, patrocinadores, finanças | Um arquivo cada | Listas pequenas, editadas de uma vez |
| Regras e competições | `.ron` | Estruturas aninhadas (fases, desempates) ficam mais legíveis em RON |

**Regras de identidade**

- Todo registro tem um `id` estável em texto (`cruzeiro`, `jog-cruzeiro-0007`, `mineirao`, `BRA`); referências entre arquivos usam sempre o `id`, nunca o nome.
- O jogador tem `id` global, então pode mudar de arquivo de clube sem quebrar contrato, histórico ou convocação.
- Ao carregar, o `pack` converte os `id` de texto em IDs numéricos (`PlayerId(u32)`) e valida que toda referência existe.
- O save guarda só IDs numéricos; o pack de origem fica registrado no `SaveHeader`.

### Ciclo de vida do save

O pack só é lido uma vez, na criação do jogo; dali em diante o save é autossuficiente e nunca volta a consultar o pack.

1. **Novo jogo:** o jogador escolhe o pack, preenche a ficha do técnico e as opções do save. O `pack` monta o `World` inicial, o jogo gera os jogadores do exterior e os técnicos fictícios com a seed, e as propostas iniciais são calculadas.
2. **Primeiro save:** o `World` completo é gravado, junto com a seed, o id e a versão do pack de origem.
3. **Durante o jogo:** o `World` vive na memória e muda a cada dia pelo `apply`; nada é gravado a cada mudança.
4. **Gravações:** salvar manualmente e autosave gravam uma foto inteira do `World`, comprimida, na thread de I/O.
5. **Carregar:** lê a foto, aplica migrações se a versão do save for antiga e continua do mesmo dia, com o mesmo RNG.

**O que o save guarda**

| Parte | Conteúdo | Tamanho |
| --- | --- | --- |
| Cabeçalho | Versão, pack de origem, seed, data no jogo, nome do técnico, hash | Bytes |
| Mundo atual | Clubes, jogadores, contratos, competições em andamento, mercado, rankings | O grosso do arquivo |
| Histórico recente | Partidas e eventos completos das últimas 2 temporadas | Médio |
| Histórico antigo | Só resumos: tabelas finais, campeões, artilheiros, carreira do técnico | Pequeno |
| Opções do save | Ver tabela abaixo | Bytes |

- **Compactação na virada de temporada:** partidas e eventos com mais de 2 temporadas viram resumo, para o save não crescer sem limite em carreiras de décadas.
- **Jogadores aposentados** saem do `World` ativo e ficam só no histórico (nome, clubes, títulos), liberando memória.
- **Slots:** vários saves por carreira (manual 1, manual 2, autosave), cada um um arquivo `.prancheta`.

**Configurações: do save ou do jogo**

| Onde | Exemplos | Pode mudar depois? |
| --- | --- | --- |
| Fixas do save (escolhidas no novo jogo) | Pack, seed, modo livre ou por propostas, seleção-alvo | Não |
| Ajustáveis do save | VAR ligado ou desligado, nível de caos, o que interrompe o avanço, frequência de autosave | Sim, a qualquer momento |
| Globais do jogo (`config.toml`) | Idioma, tema, velocidade da rodada ao vivo, número de threads, pasta dos saves | Sim, valem para todos os saves |

**Atualizações de dados e do jogo**

- **Pack novo** (ex.: temporada 2028) vale só para novos jogos; o save em andamento segue o mundo dele.
- **Versão nova do jogo:** o save antigo é migrado ao carregar (`v1 -> v2 -> v3`), com backup automático do arquivo original antes da migração.
- **Regulamentos futuros** já previstos no pack (ex.: Série C com 28 clubes em 2028) são aplicados pelo próprio save na virada de temporada; depois do último formato conhecido, o save repete esse formato.
- **Editar um save** não é previsto no MVP; o editor trabalha só sobre packs.

* **Schema versionado:** `manifest.schema_version`; o `pack` recusa versão desconhecida com erro claro.
* **Migração de save:** `SaveHeader { version, pack_id, seed, hash }`; o `save` aplica migrações em sequência (`v1 -> v2 -> v3`) com testes para cada passo.
* **Save sem pausa:** o engine serializa o `World` em memória (rápido) e entrega os bytes à thread de I/O, que comprime e grava.
* **Gravação atômica:** escreve num arquivo temporário e renomeia, para um save nunca ficar corrompido se o jogo fechar no meio.
* **Diretórios do sistema:** crate `directories` para achar a pasta de saves no Windows e no Linux.

## data-builder

Uma CLI offline que transforma fontes públicas num pack; ela não é distribuída junto com dados reais, e o resultado fica fora do Git.

1. **Coleta** (paralela, com cache local em SQLite): openfootball para clubes e calendários, Wikidata para jogadores, transfermarkt-datasets para valores e contratos.
2. **Normalização:** casa IDs entre as fontes (nome + clube + data de nascimento) e mapeia posições para o modelo do jogo.
3. **Geração de atributos:** função determinística de valor de mercado, idade, posição, minutos e nível da liga, com seed fixa.
4. **Jogadores do exterior:** gerados com as listas de nomes por país e nível proporcional à força da seleção.
5. **Overrides manuais:** arquivo `overrides.ron` corrige atributos, posições e nomes.
6. **Exportação e validação:** grava o pack e roda `prancheta-pack validate`.

```text
cargo run -p data-builder -- build --season 2026 --out data/generated/brasil-2026
cargo run -p prancheta-cli -- pack validate data/generated/brasil-2026
```

O formato real dos 27 estaduais, o Ranking CBF 2026 e as finanças entram por arquivos curados à mão em `data-builder/curated/`, porque não há fonte estruturada para eles.

## Testes e qualidade

Como a simulação é determinística e sem I/O, a maior parte da revisão vira teste: você valida comportamento sem precisar ler cada linha que o Sonnet escrever.

| Tipo | O que garante | Ferramenta | Quando roda |
| --- | --- | --- | --- |
| Unitário | Regras pontuais: desempate, suspensão, multa, VAR | `cargo test` | Todo commit |
| Propriedade | Invariantes: elenco nunca abaixo do mínimo, dinheiro conservado em transferências, tabela soma 3/1/0 | `proptest` | Todo commit |
| Determinismo | Mesma seed com 1 e N threads gera o mesmo hash de save | Teste de integração | Todo commit |
| Snapshot | Uma temporada com seed fixa gera o mesmo resumo | `insta` | Todo commit |
| Estatístico | Gols 2,8–3,3 por jogo; favorito vence 55–60% e perde 20–25%; mundo estável em 20 temporadas | `prancheta-cli calibrate` | Antes de merge no `main` |
| Desempenho | Tempo de um dia cheio e de uma temporada | `criterion` | Semanal e antes de release |
| Pack | Todo pack de `data/` passa na validação | `prancheta-cli pack validate` | Todo commit |

```rust
// tests/determinism.rs
#[test]
fn mesma_seed_mesmo_mundo_com_qualquer_numero_de_threads() {
    let a = run_seasons(Seed(42), 3, Threads(1));
    let b = run_seasons(Seed(42), 3, Threads(8));
    assert_eq!(save::hash(&a), save::hash(&b));
}
```

**CI no GitHub Actions** (matriz `ubuntu-latest` e `windows-latest`): `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, teste de determinismo comparando o hash gerado no Linux e no Windows, e build do app Tauri nas duas plataformas.

**Desempenho e diagnóstico**

| Meta (a validar com `criterion`) | Valor inicial |
| --- | --- |
| Dia cheio (\~200 partidas + sistemas), 8 threads | até 100 ms |
| Temporada completa sem UI | até 30 s |
| Criar novo jogo a partir do pack | até 3 s |
| Carregar um save | até 2 s |
| Memória com o mundo carregado | até 1 GB |

- **Logs:** `tracing` em todas as crates, com nível por módulo; no core, só `trace`/`debug` sem efeito no estado.
- **Log de comandos:** o engine grava os `UserCommand` de cada dia junto do autosave; save + seed + log de comandos reproduzem qualquer bug, que vira teste de regressão.
- **Relatório de erro:** em caso de falha, o app gera um zip com o último autosave, o log de comandos e o log de `tracing`.

## Regras do CLAUDE.md

O `CLAUDE.md` na raiz é o contrato com o Sonnet; estas são as regras que ele deve conter.

**Arquitetura**

- O `prancheta-core` não faz I/O, não usa relógio real e não depende de `tauri`, `reqwest` ou sistema de arquivos.
- Toda mudança de estado do `World` passa por `Command` e `apply`; sistemas recebem `&World`.
- Entidades vivem em `Arena` com IDs tipados; proibido `Rc`, `RefCell`, `Arc<Mutex<_>>` no core.
- Regras configuráveis ficam em `prancheta-rules` e no pack, nunca como constante solta no código.

**Determinismo e concorrência**

- RNG só via `SeedTree`; proibido `thread_rng`, `rand::random` e RNG global.
- Proibido iterar `HashMap`/`HashSet` em código que gera estado; usar `BTreeMap`, `IndexMap` ou `Vec` ordenado.
- Todo resultado paralelo é ordenado por `order_key` antes de aplicar.
- Proibido `static mut`, `unsafe` e `Mutex`/`RwLock` no core sem justificativa no PR.
- Sem `f32`/`f64` salvo no estado; sem `exp`/`ln`/`pow` em cálculos que viram estado.

**Código**

- Sem `unwrap()`/`expect()` fora de testes; erros com `thiserror` no core e `anyhow` nas bordas.
- `cargo fmt`, `cargo clippy -- -D warnings` e `cargo test --workspace` passam antes de cada commit.
- Todo sistema novo vem com teste unitário, e toda regra do doc de funcionalidades com um teste que a cita.
- Comentários e nomes de domínio em português (`rebaixamento`, `convocacao`), tipos e código de infraestrutura em inglês.

**Fluxo de trabalho**

- Uma tarefa por vez, de um módulo; antes de começar, ler a seção correspondente deste doc.
- Mudança em tipo público do core exige atualizar os DTOs da UI e o schema do pack na mesma tarefa.
- Toda mudança no formato do save vem com migração e teste.

**Regras que o compilador garante**

Regra escrita só no `CLAUDE.md` depende de o Sonnet lembrar dela; sempre que der, a regra vira lint e quebra o build.

```toml
# Cargo.toml (raiz)
[workspace.package]
edition = "2024"
rust-version = "1.85"          # mínimo da edition 2024; ajustar à versão fixada no toolchain

[workspace.lints.rust]
unsafe_code = "forbid"
missing_debug_implementations = "warn"

[workspace.lints.clippy]
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
todo = "deny"
dbg_macro = "deny"
print_stdout = "deny"           # saída só via tracing
indexing_slicing = "warn"        # preferir Arena::get com ID tipado
disallowed_types = "deny"
disallowed_methods = "deny"
```

```toml
# clippy.toml — bloqueia as armadilhas de determinismo
disallowed-types = [
  { path = "std::collections::HashMap", reason = "ordem não determinística; use BTreeMap ou IndexMap" },
  { path = "std::collections::HashSet", reason = "ordem não determinística; use BTreeSet" },
  { path = "std::time::Instant", reason = "relógio real fora do core" },
]
disallowed-methods = [
  { path = "rand::thread_rng", reason = "use SeedTree" },
  { path = "rand::random", reason = "use SeedTree" },
  { path = "rand::rng", reason = "nome novo do thread_rng no rand 0.9; use SeedTree" },
  { path = "f64::exp", reason = "pode variar entre CPUs; use tabela ou ponto fixo" },
  { path = "f64::ln", reason = "idem" },
  { path = "f64::powf", reason = "idem" },
]
```

- **Escopo:** o `clippy.toml` restritivo vale para o `prancheta-core`; `engine`, `app`, `cli` e `data-builder` herdam os lints gerais, mas podem usar relógio e `HashMap` onde não há estado salvo.
- **Toolchain fixo:** `rust-toolchain.toml` com a versão estável usada no CI, para o Sonnet, o CI e a sua máquina compilarem igual.
- **Dependências:** `cargo deny check` no CI para licenças, vulnerabilidades conhecidas e crates duplicadas; dependência nova só com justificativa no PR.
- **Reduções paralelas só com inteiros:** somas de ponto flutuante com `rayon` mudam com a ordem das threads.
- **`Command::order_key` total e estável:** (etapa, tipo, ID da entidade, sequência) — dois comandos nunca empatam.

## Ordem de implementação

Cada passo termina com um critério verificável por teste; a interface só entra quando o core já simula temporadas inteiras pelo terminal.

1. **Esqueleto:** workspace, lints, CI, `ids`, `Arena`, `SeedTree`, `Command`/`apply`.
   - Pronto quando: CI verde no Linux e no Windows e o teste de determinismo roda (mesmo vazio).
2. **Motor de partida:** `matchsim` com ticks, fatores do dia, Leis do Jogo e árbitro; VAR em seguida.
   - Pronto quando: `prancheta-cli calibrate` mostra gols e zebras dentro das metas em 10 mil partidas.
3. **Competições declarativas:** `CompetitionDef`, pontos corridos, mata-mata, playoff, final, desempate e calendário.
   - Pronto quando: Séries A e B e Copa do Brasil do pack fictício rodam uma temporada com acesso, rebaixamento e playoff.
4. **Pack e save:** leitura e validação do pack fictício, save/load, autosave em thread de I/O.
   - Pronto quando: salvar, carregar e continuar dá o mesmo hash que simular direto.
5. **Mundo vivo:** evolução, lesões, aposentadoria, regens, jogadores gerados do exterior, finanças básicas.
   - Pronto quando: 20 temporadas mantêm o nível médio das ligas estável.
6. **Carreira do técnico:** ficha, propostas, contrato, avaliação, diretoria, torcida, demissão, ranking de técnicos.
7. **Mercado e elenco:** IA dos clubes, negociação, contratos, satisfação, pedidos e promessas.
8. **Calendário nacional completo:** Séries C e D, regionais, Supercopa, 27 estaduais, Ranking CBF.
9. **Seleções:** convite por reputação, convocação, datas FIFA, eliminatórias e Copa do Mundo.
   - Pronto quando (MVP): 10 temporadas com todo o calendário, sem erro e com save idêntico em 1 e N threads.
10. **Interface Tauri + React:** painel, elenco, tática em grade, rodada ao vivo, feed, contratos, estádio.
11. **data-builder:** packs reais a partir das fontes públicas e dos arquivos curados.
