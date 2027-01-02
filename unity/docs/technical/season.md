# Temporada: desenho técnico

summary: camada de temporada do UaiFoot.Core em E02, com arquivos, contratos exatos, sementes, save, dia da partida, tamanhos, tempo de simulação e ferramenta de equilíbrio

Regras do jogo e números: `design/season.md`. Textos: `design/inbox-events.md`. Regras gerais do motor: `architecture.md`.

## Visão geral

```mermaid
flowchart LR
    Files["friendly.json, season.json, events.json, season-tuning.json"] --> Content[SeasonContent]
    Content --> Career
    State[CareerState] <--> Career
    Career -->|CreateUserMatch| Match[FriendlyMatch]
    Match -->|FinishUserMatch| Career
    Career --> Screens[Career screens]
    State <-->|bytes| Codec[SaveCodec]
    Codec <--> Store[SaveStore: disk or IndexedDB]
    Career --> Balance[Balance tool]
```

`Career` é a única porta para as telas e para a ferramenta. `CareerState` é tudo o que se salva. As telas leem o estado e nunca escrevem nele.

## Regras
1. C# 9, inteiros, sem `UnityEngine`, relógio, thread ou `System.Random`. `DateTime` só para conta de calendário a partir do número do dia, nunca `Now`.
2. Datas são `int`, dias desde 01/01/1970, como em `FriendlyData.Date` (01/01/2027 = 20819).
3. Listas que aparecem no resultado têm ordem definida: jogadores e clubes por id, jogos por rodada e posição.
4. Mesma seed e mesmas escolhas dão o mesmo `CareerState`, byte a byte depois de `SaveCodec.Write`.
5. Valor ajustável mora em `season-tuning.json`, nunca solto no código.
6. Erro de quem joga volta como texto em português. Erro de programação lança exceção.

## Arquivos

| Arquivo | Dono |
|---|---|
| `Assets/UaiFoot/Core/Season/SeasonTypes.cs`, `SeasonContent.cs` | T007-P1 |
| `Assets/UaiFoot/Resources/Data/season.json`, `season-tuning.json`, `tools/season-data/build.py` | T007-P1 |
| `Core/Season/Career.cs`, `Career.Rounds.cs`, `Schedule.cs`, `Standings.cs` | T007-P2 |
| `Core/Season/Career.People.cs`, `LineupBuilder.cs`, `Confidence.cs`, `Career.YearEnd.cs` | T007-P3 |
| `Core/Season/Career.Inbox.cs`, `Resources/Data/events.json` | T008-P1 |
| `Core/Season/SaveCodec.cs`, `Game/Career/SaveStore.cs`, `Plugins/WebGL/SaveSync.jslib` | T008-P2 |
| `tools/dotnet/Balance/**` | T008-P3 |

`Career` é `partial`. T007-P1 cria todos os arquivos `Career.*.cs`, `LineupBuilder.cs`, `SaveCodec.cs` e `SaveStore.cs` com as assinaturas abaixo e `throw new NotImplementedException()`. Assim tudo compila desde o primeiro dia, e cada dono troca o corpo do seu arquivo.

## Dados

`season.json`, feito por `tools/season-data/build.py` (Python 3, só biblioteca padrão) a partir de `../data/sample` e dos ids de `friendly.json`, ligados pelo `slug` do clube:

```json
{"version":1,"seasonYear":2027,
 "divisions":[{"level":1,"name":"Série A","clubs":[20 ids]},{"level":2,...},{"level":3,...}],
 "pool":[100 ids],
 "births":[[playerId,1998],...],
 "rivals":[[lowerClubId,higherClubId],...]}
```

- O elenco de um clube brasileiro é `DefaultLineup.Starters` mais `DefaultLineup.Bench`: sempre 23 (conferido nos 242). Não se repete em `season.json`.
- `births`: os 23 ids do clube em ordem crescente casam com `profissionais` na ordem do arquivo do clube (conferido nos 242, pelos nomes). O script confere de novo e falha se um nome não bater.
- `rivals`: pares de `rivais`, sem repetir, dos 160 clubes de A a D.

`season-tuning.json`: um número por chave, com os valores iniciais de `design/season.md`.

## Contratos públicos

Namespace `UaiFoot.Core`. `level`: 1 Série A, 2 Série B, 3 Série C.

```csharp
public sealed class SeasonContent {
    public static SeasonContent Parse(string friendlyJson, string seasonJson, string eventsJson, string tuningJson);
    public FriendlyData Base { get; }                       // never changed
    public int SeasonYear { get; }                          // first year: 2027
    public IReadOnlyList<DivisionInfo> Divisions { get; }   // levels 1..3
    public IReadOnlyList<int> Pool { get; }
    public IReadOnlyList<int> Squad(int clubId);            // 23 ids, ascending
    public int BirthYear(int playerId);
    public bool IsDerby(int clubA, int clubB);
    public Tuning Tuning { get; }
    public IReadOnlyList<EventDef> Events { get; }          // in file order
    public EventDef FindEvent(string id);                   // decision or notice; null if unknown
}
public sealed class DivisionInfo { public int Level; public string Name; public int[] ClubIds; }

// ---- state: everything below is saved ----
public enum CareerPhase { Preseason, InSeason, SeasonOver, Unemployed }
public enum BoardPressure { None, Alert, Ultimatum }

public sealed class CareerState {
    public ulong Seed;  public string CoachName;  public int Reputation;
    public int Year, Date;  public CareerPhase Phase;
    public int ClubId;                       // -1 when Unemployed
    public int Board, Crowd;  public BoardPressure Pressure;
    public int PressurePoints, PressureGames;    // still missing, only in Ultimatum
    public int GamesInCharge;  public int Goal;  // worst accepted position
    public int ResultStreak;                 // +3 = three wins in a row, -2 = two defeats
    public LineupChoice Lineup;
    public DivisionState[] Divisions;        // index = level - 1
    public int[] Pool;                       // ascending
    public ClubState[] Clubs;                // the 60 in the divisions, by Id
    public PlayerState[] Players;            // their 1380 players, by Id
    public List<InboxItem> Inbox;            // newest last, at most 60: the oldest closed one leaves
    public List<Scheduled> Scheduled;  public List<Seen> Seen;
    public List<SeasonRecord> History;
    public int NextItemId;
    public int[] OfferClubIds;               // open offers; empty when none
}
public sealed class DivisionState { public int Level; public int[] ClubIds; public Fixture[] Fixtures; } // by round, then index: 190
public sealed class Fixture {
    public int Id, Level, Round, Date, Home, Away;
    public int HomeGoals = -1, AwayGoals = -1;
    public int HomeYellows, AwayYellows, HomeReds, AwayReds;
    public bool Played => HomeGoals >= 0;
}
public sealed class ClubState { public int Id; public int Cohesion; public int[] LastEleven; } // empty before the first match
public sealed class PlayerState {
    public int Id, Condition, Morale;
    public int InjuredUntil;                 // first day available again; 0 = fit
    public int Suspended;                    // matches still to miss
    public int Yellows;                      // towards the next suspension: 0..2
    public int Streak, LastPlayed;           // matches in a row with short rest; date, 0 = never
    public int Apps, Goals, Assists, RatingSum, RatingCount;   // of the season, half stars
    public int UnusedInRow;
}
public sealed class LineupChoice { public string Formation; public Posture Posture; public SlotChoice[] Starters; public int[] Bench; }
public struct SlotChoice { public int PlayerId, Row, Col; }   // -1,-1 goalkeeper; always 11, goalkeeper first
public sealed class InboxItem { public int Id; public string EventId; public int PlayerId, OpponentId; public int Created, Deadline; public int Chosen; public int Outcome; public bool Read; } // Chosen: -1 open, -2 notice; Deadline 0 in notices
public sealed class Scheduled { public string EventId; public int Date, PlayerId; }
public sealed class Seen { public string EventId; public int Date; }
public sealed class SeasonRecord { public int Year, Level, ClubId, Position, Points, Goal; public bool Champion, Promoted, Relegated, Sacked; public int ScorerId, ScorerGoals; }

// ---- the facade ----
public enum AdvanceStop { None, MatchDay, Decision, Notice, Sacked, SeasonOver }

public sealed partial class Career {
    // T007-P2
    public static Career Start(SeasonContent content, ulong seed, string coachName, int clubId);
    public static Career Resume(SeasonContent content, CareerState state);
    public SeasonContent Content { get; }
    public CareerState State { get; }
    public FriendlyData Data { get; }                 // private copy with today's condition, morale and cohesion
    public AdvanceStop AdvanceDay();                  // on a match day with the match not played: returns MatchDay, changes nothing
    public Fixture NextFixture { get; }               // of the user's club; null after the last round or without club
    public FriendlyMatch CreateUserMatch();           // throws if the lineup is not valid
    public void FinishUserMatch(FriendlyMatch match); // throws if it is not Finished or not today's
    public int PendingMatches { get; }
    public bool SimulateNext();                       // plays one other match of the day; false when none was left
    public RoundReport CloseRound();                  // throws while PendingMatches > 0 or the user's match is open
    public int LevelOf(int clubId);                   // 0 = pool
    public IReadOnlyList<TableRow> Table(int level);
    public IReadOnlyList<Fixture> Round(int level, int round);   // round 1..19
    public IReadOnlyList<ScorerRow> Scorers(int level, int count);

    // T007-P3
    public PlayerState Player(int playerId);
    public bool IsAvailable(int playerId);
    public IReadOnlyList<string> Formations { get; }
    public IReadOnlyList<SlotChoice> Slots(string formation);    // 11 cells, PlayerId -1, goalkeeper first
    public Position SlotPosition(int row, int col);
    public int StrengthAt(int playerId, Position position);      // 0..100, without condition
    public LineupChoice AutoLineup(string formation, Posture posture);
    public LineupCheck CheckLineup(LineupChoice choice);
    public LineupCheck SetLineup(LineupChoice choice);           // stores only when Ok
    public static IReadOnlyList<JobOffer> OpeningOffers(SeasonContent content, ulong seed);   // 3, strong to weak
    public IReadOnlyList<JobOffer> Offers { get; }
    public void AcceptOffer(int clubId);              // takes over today, or next season after SeasonOver
    public SeasonSummary Summary { get; }             // null unless Phase is SeasonOver
    public void StartNextSeason();                    // throws if the user was sacked and has no club

    // T008-P1
    public IReadOnlyList<InboxItem> OpenDecisions { get; }       // by deadline, then id
    public InboxText Describe(InboxItem item);
    public DecisionResult Decide(int itemId, int option);
    public void MarkRead(int itemId);
    public IReadOnlyList<HomeLine> HomeLines();       // 0 to 6
}

public sealed class TableRow { public int Position, ClubId, Points, Played, Wins, Draws, Losses, GoalsFor, GoalsAgainst; public bool ByLot; }
public sealed class ScorerRow { public int PlayerId, ClubId, Goals; }
public sealed class LineupCheck { public bool Ok; public IReadOnlyList<string> Problems; public IReadOnlyList<int> PlayerIds; } // Portuguese; who causes them
public sealed class JobOffer { public int ClubId, Level, Goal, StrengthRank; }
public sealed class RoundReport { public Fixture UserFixture; public int BoardBefore, BoardAfter, CrowdBefore, CrowdAfter, PositionBefore, PositionAfter; public IReadOnlyList<int> NewlyInjured, NewlySuspended; public AdvanceStop Stop; }
public sealed class SeasonSummary { public SeasonRecord Record; public int[] Champions, Promoted, Relegated; public int BestPlayerId; public int CoachOfYearClubId; public int ReputationChange; public bool Sacked; } // Champions by level
public sealed class InboxText { public string Sender, Title, Body; public IReadOnlyList<string> Options; public string Reply; public int Default; } // Reply null while open
public sealed class DecisionResult { public string Reply; public int Board, Crowd, Squad, Player, Condition, Cohesion; }  // what moved, for the arrows
public enum HomeTarget { None, Inbox, Squad }
public sealed class HomeLine { public int PlayerId; public string Text, Action, Clip; public HomeTarget Target; public int ItemId; public bool MedBag; } // Text up to 22 letters, Action up to 20

// events.json
public sealed class EventDef { public string Id, Sender, Title, Body, When, Subject; public int Weight; public bool Notice; public EventOption[] Options; }
public sealed class EventOption { public string Label; public bool IsDefault; public EventOutcome[] Outcomes; }
public sealed class EventOutcome { public int Chance; public string Reply; public EventEffect[] Effects; }
public struct EventEffect { public string Kind; public int Amount; public string Event; }   // Kind as in inbox-events.md; Event only for Next

// T008-P2
public enum LoadError { None, Empty, Damaged, TooNew }
public sealed class SaveSummary { public string CoachName; public int ClubId, Level, Position, Year, Date, Round; }
public static class SaveCodec {
    public const int Format = 1;
    public static byte[] Write(CareerState state, SaveSummary summary);
    public static LoadError Read(byte[] bytes, out CareerState state);
    public static LoadError ReadSummary(byte[] bytes, out SaveSummary summary);   // checks the whole file, decodes only the head
}
```

`Tuning` é uma classe de campos `int` públicos, com os nomes das chaves de `season-tuning.json`. Chave ausente ou a mais é erro na leitura.

### Entre os arquivos do motor
`internal`, para T007-P2, T007-P3 e T008-P1 trabalharem ao mesmo tempo. T007-P1 cria todos vazios.

```csharp
// Career.People.cs, T007-P3
internal void ResetPeople(bool newCareer);        // Start and StartNextSeason: condition, morale, cards, cohesion, first lineup, goal
internal void RecoverDay();                       // condition, return from injury, Monday morale
internal void ApplyMatch(Fixture fixture, FriendlyMatch match, RoundReport report);   // both sides: condition, injuries, cards, morale, cohesion, season numbers; report gets only the user's players
internal void ApplyConfidence(Fixture userFixture);   // both bars, streak, alert, ultimatum
internal void SundayProtest();
internal bool MustSack { get; }                   // the ultimatum failed
internal Lineup EngineLineup(int clubId);         // the user's choice, or AutoLineup for the others; applies the emergency release
// Career.YearEnd.cs, T007-P3
internal void CloseSeason();                      // Phase = SeasonOver, Summary, History, reputation, offers
internal void SackUser();                         // Phase = Unemployed, offers, reputation
// Career.Rounds.cs, T007-P2
internal void BuildSeason();                      // fixtures of State.Year for the clubs in State.Divisions
// Career.Inbox.cs, T008-P1
internal AdvanceStop RunInboxDay();               // expires, chains, draws; Decision, Notice or None
internal void PostNotice(string eventId, int playerId = -1, int number = 0);   // number goes to InboxItem.Outcome: days, or the option applied
internal void DropDecisions();                    // closes the open ones without effect
```

`FriendlyMatch` simulada pelos outros vale só até o fim de `CloseRound`.

`RunInboxDay` só devolve `Notice` para `alerta`, `ultimato` e `protesto`: lesão e volta ficam na caixa sem parar o avanço. A liberação de emergência do clube de quem joga roda em `AdvanceDay`, ao chegar ao dia da partida.

### Telas e save
Na camada do jogo (`UaiFoot.Game`):

```csharp
public sealed class SaveStore {
    public const int Slots = 3;
    public SaveStore(string folder);                       // tests pass a temporary folder
    public static SaveStore Default { get; }
    public LoadError Summary(int slot, out SaveSummary summary, out bool fromBackup);
    public LoadError Load(int slot, out CareerState state, out bool fromBackup);
    public bool Save(int slot, Career career);             // false: could not write; the previous file stays
    public void Delete(int slot);
}
```

## Sementes
`SeedTree.Stream(seed, tag, purpose, date, id, minute)`, que já existe. Tags novas, que não batem com a 3 da partida:

| Uso | tag | purpose | id |
|---|---|---|---|
| Ordem dos clubes no sorteio da tabela | 40 | 1 | level |
| Sorteio de desempate | 40 | 2 | level (date = 1º de janeiro do ano) |
| Quem sobe da reserva, e propostas | 40 | 3 e 4 | 0 |
| Dias e escolha dos acontecimentos | 41 | 1 | 0 |
| Resultado de uma opção | 41 | 2 | item id |

Partida: a seed é a da carreira; `MatchInput.Match = Year * 1000 + (Level - 1) * 200 + (Round - 1) * 10 + index`, com `index` de 0 a 9, e `Days = Date`. É também o `Fixture.Id`. O resultado não depende da ordem em que as partidas são simuladas.

## Como a partida do amistoso serve à carreira
O motor fica como está. `FriendlyMatch` já tem um construtor interno com `MatchInput`, e a camada de temporada mora no mesmo assembly.

1. `FriendlyData.Fork()` (novo, interno, T007-P2) copia clubes e jogadores e divide regras e árbitros. `Career.Data` é essa cópia. O amistoso do menu continua com `Base`.
2. Antes de criar partidas do dia, a carreira grava na cópia `Condition`, `Morale` e `Streak` de cada jogador e `Cohesion` de cada clube. Durante a rodada a cópia não muda: por isso a ordem não importa.
3. `MatchInput`: `Type = Liga`, ou `Classico` se `IsDerby`; `Referee` por `ChooseReferee(data, seed, match)`, com a data do dia; `Var = null`; `Tiebreak = None`; `Chaos` e `Limit` iguais aos do amistoso.
4. Escalação: `LineupChoice` vira o `Lineup` interno com `Tactic` (formação, postura, casas; capitão é o titular com mais liderança; cobradores em automático, como no dado). A IA usa `AutoLineup` com a formação e a postura do próprio `DefaultLineup`.
5. Depois do apito, a carreira lê `match.Live.State.Performances` (minutos, gols, assistências, amarelos, expulsão, dias de lesão) e `Ratings()`. `FinishUserMatch` guarda a partida; `CloseRound` aplica tudo na ordem do `Fixture.Id`.

Ordem de `CloseRound`: placares e cartões; condição e sequência; lesões; cumprir suspensão de quem já estava suspenso e só depois criar as novas; moral e entrosamento; números da temporada; confiança; avisos; demissão ou fim da temporada.

Ordem de `AdvanceDay`: recusa se há partida hoje; data mais 1; recupera condição; cura quem volta; segunda-feira, moral; domingo sem jogo, protesto; vence prazos; acontecimentos do dia; e devolve o motivo mais forte para parar: Sacked, SeasonOver, MatchDay, Decision, Notice, None.

Para `MatchScreen` e companhia funcionarem sem cópia, `App.Data` devolve `Career.Data` enquanto há carreira aberta (os ids são os mesmos) e `Base` fora dela:

```csharp
// App, T009-P1
public FriendlyData Data { get; }          // Career?.Data ?? Content.Base
public SeasonContent Content { get; }
public Career Career { get; private set; }
public int Slot { get; private set; }
public void OpenCareer(Career career, int slot);   // shows CareerHomeView
public void LeaveCareer();                         // saves and goes to the title screen
public bool SaveCareer();                          // false shows "Não foi possível salvar"
```

`MatchChoice` ganha `public FriendlyMatch CareerMatch` (nulo no amistoso). `PreMatchView` usa essa partida em vez de criar outra, e `MatchScreen` lê a postura inicial de `match.Posture(side)` em vez de `DefaultLineup.Posture`.

## Dia da partida nas telas
```mermaid
sequenceDiagram
    participant Home as CareerHomeView
    participant Career
    participant Play as MatchScreen or QuickMatchView
    participant End as FullTimeView
    Home->>Career: CreateUserMatch()
    Home->>Play: show(match)
    Play->>End: match finished
    End->>Career: FinishUserMatch(match)
    loop up to 8 ms per frame
        End->>Career: SimulateNext()
    end
    End->>Career: CloseRound()
    End->>End: SaveCareer(), results and arrows
    End->>Home: continue
```

## Save
**Arquivo:** `saves/slot1.sav` a `slot3.sav` em `Application.persistentDataPath`, cada um com `.bak`.

| Parte | Conteúdo |
|---|---|
| Cabeça | 4 bytes `UAIS`, `int` formato, `int` tamanho do corpo |
| Corpo | `SaveSummary`, depois `CareerState`, com `BinaryWriter`, campo a campo, na ordem da declaração |
| Fim | CRC32 (polinômio `EDB88320`) de tudo o que vem antes |

- Binário escrito à mão, sem `BinaryFormatter`. Listas levam o tamanho na frente, e a leitura recusa tamanho negativo ou acima de 10.000. Valores de 0 a 100 em um byte.
- **Tamanho:** 1.380 jogadores x 30 bytes = 41 KB; 570 jogos x 24 bytes = 14 KB; resto perto de 5 KB. Cerca de **60 KB**, com teto de 100 KB no teste. Sem compressão: evita depender de zlib no navegador.
- **Versões:** a leitura troca por número de formato. Mudou o estado: o formato sobe, a leitura da anterior fica, e um save de verdade de cada versão publicada entra em `Tests/EditMode/Saves/`.
- **Escrita:** `.tmp`, lê de volta e confere, copia o `.sav` bom para `.bak`, troca. Um `.sav` danificado não vira `.bak`. Leitura com erro tenta o `.bak` e avisa. Nada ilegível é apagado.

**Quando salva sozinho:** ao criar a carreira, depois de cada `AdvanceDay` que para, de cada decisão, da escalação confirmada, de `CloseRound`, na virada do ano e ao sair. "Avançar até o jogo" salva uma vez, quando para. Nunca entre `CreateUserMatch` e `CloseRound`.

**Navegador:** o arquivo fica em memória até `FS.syncfs(false, ...)`. `SaveSync.jslib` expõe `UaiFootSyncSaves()`, chamado no fim de `Save` e `Delete`. Uma gravação por vez: pedido durante outra roda de novo no fim. Não usar `autoSyncPersistentDataPath`: a opção já derrubou o início do jogo em algumas versões, e a chamada direta diz se deu certo.

A pasta do navegador depende do endereço da página (documentação da Unity 6000.7): **mudar o endereço faz o save sumir**. O teste aberto (E03) precisa de endereço fixo, e do botão de exportar.

## Tempo e memória
Medido em 01/01/2027, .NET 10 em Linux, com partidas de verdade: **0,35 a 0,59 ms por partida**, e 173 ms para ler `friendly.json`.

| Conta | PC | Navegador, supondo 10 vezes mais lento |
|---|---|---|
| 29 partidas | 17 ms | 170 ms |
| 59 escalações da IA (estimativa, 0,2 ms cada) | 12 ms | 120 ms |
| Rodada inteira | perto de 30 ms | perto de 0,3 s |

- **Orçamento:** `SimulateNext` faz uma partida por chamada. A tela chama enquanto o quadro gastou menos de 8 ms. Teto de 1 s por rodada no navegador, medido no build. Não há motivo para thread nem para simular durante a partida.
- O fator 10 é suposição: T010 mede. Acima de 1 s, a primeira saída é simular as outras divisões durante a tela de fim de jogo, com a tabela da própria divisão antes.
- As partidas dos outros são descartadas depois de `CloseRound`. Só a de quem joga guarda os lances, até sair da tela.
- `Fork` e estado: menos de 5 MB.

## Ferramenta de equilíbrio
`tools/dotnet/Balance`, programa de console que só usa a API pública:

```
dotnet run -c Release --project tools/dotnet/Balance -- --seasons 200 --seed 1 --level 3 --pilot careful
```

| Piloto | Escala | Decide |
|---|---|---|
| `careful` | `AutoLineup` antes de todo jogo | A opção com a maior soma esperada: Board + Crowd + 3 x Squad + Player / 2 + FitAll + Team |
| `careless` | Só quando a escalação fica inválida | Sorteia |

Cada temporada começa do zero, em um clube da divisão por vez. Imprime uma linha por medida de "Faixas de equilíbrio" (`design/season.md`): valor, faixa, `OK` ou `FORA`, e a média por piloto de pontos, demissões, lesões e suspensões. Sai com 1 se algo ficou fora. `--csv ARQUIVO` grava uma linha por temporada. 200 temporadas são 114.000 partidas: cerca de 1 a 2 minutos.

## Testes
Os de motor ficam em `Tests/EditMode/Season/`, rodam com `dotnet test` em `tools/dotnet` e na Unity. `TestFiles` ganha `Content` (T007-P1). O teste que segura tudo: a temporada inteira, duas vezes com a mesma seed, dá os mesmos bytes; salvar e abrir em todo dia dá os mesmos bytes que não salvar.

## Não confirmado
- Tempo no navegador e escrita no IndexedDB: nada disso rodou em um navegador ainda.
- Ao vivo começando no meio da partida ("Assumir"): `MatchSession` lê a fase e quem está em campo, mas nunca foi usada assim.
- Duração de uma partida ao vivo: 8 minutos é palpite.
