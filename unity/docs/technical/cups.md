# Copas e estadual: desenho técnico

summary: contratos de E05 sobre Career, com uma só regra de mata-mata para estadual e copa, dias sem jogo que passam sozinhos, clubes sem ficha, memória da carreira, save formato 5 e arquivos por dono

Regras e números: `design/cups.md`. Base: `technical/season.md`, `tactics.md` e `market.md`. O que a carreira longa vai precisar: `technical/career.md`. Conferido no código em 02/01/2027, com `SaveCodec.Format` em 4.

## Visão geral

```mermaid
flowchart LR
    Json[cups.json] --> CupRules
    CupRules --> Draw[CupDraw: pure draws and dates]
    Draw --> Cups[Career.Cups: ties, phases, silent days]
    Cups -->|today's ties| Rounds[Career.Rounds: same match day flow]
    Rounds -->|CloseRound| Cups
    Cups --> Legacy[Career.Legacy: cup records, legends, memories]
    Cups -->|DrawDue| Scene[DrawView]
    Cups --> Bracket[CupView]
```

## Regras
1. As de `season.md`. **Sem `cups.json`, nada muda:** o ano começa 6 dias antes, não há copa, e as temporadas dão os mesmos placares de E04.
2. **Uma competição é uma lista de confrontos por fase.** Estadual e copa diferem só em quantos clubes, datas, desempate e sorteio. Não existe código "do estadual".
3. **Um confronto é um `Fixture`.** O dia de jogo, a partida, o jogo rápido e o fim de jogo usam o mesmo caminho da liga.
4. **Clube sem ficha** (`LevelOf` 0) joga com `DefaultLineup`, e nada dele é gravado.
5. Nenhum sorteio novo dentro da partida. O peso de divisão entra somado em `SidePlan.FitBps`: o motor não muda.

## O que o código de hoje impede, e a saída
| Onde | Hoje | Com copa |
|---|---|---|
| `TodayFixtures`, `NextFixture` | Só divisões | Inclui `State.Cups`; `NextFixture` é o de menor data |
| `RecoverDay` | Ninguém se recupera em dia de rodada | Não se recupera quem **joga** hoje: `PlaysToday(clubId)`. Liga: igual, menos para livres, que passam a se recuperar |
| `ApplyClub`, `EngineLineup`, `Strength` | `Player(id)` e `Content.Squad` falham para clube fora das divisões ou dos 160 | `LevelOf` 0 sai antes, com a escalação e a força dos dados |
| `CloseRound` | Confiança e pagamento da liga; fim do ano quando a liga acaba | Separa por `Fixture.Cup`; fim do ano quando `SeasonPlayed` |
| `CleanInARow`, `OtherScores`, `RecordMatch`, `FullTimeView.ShowRound`, `CareerHomeView` | Indexam `Divisions[Level - 1]`; em copa `Level` é 0 | `MyMatches()` e `SameDay(fixture)` |
| `Scorers` e `BestPlayer` | Usam `p.Goals` | Gol de copa vai para `p.CupGoals` |
| `DrawEvent` | `seasonStart = matchDays[0] - 6` | `SeasonStart`, o dia em que o ano começou |
| `SackUser` no fim da liga | Demite assim que `MustSack` | Com a liga acabada e a final por jogar, espera `CloseSeason` |
| `FrontUses` | Tamanho do enum no dia em que a carreira nasceu | `Resume` cresce o vetor até o enum de hoje |

## Dados
`cups.json`, chave ausente ou a mais é erro:

```json
{"version":1, "startDaysBefore":17, "weekDecisions":1, "stepBps":1700, "countYellows":false, "injuryPercent":92,
 "state":{"clubs":8, "daysBefore":[11,7,4], "board":[0,0,6], "crowd":[2,4,10], "outCrowd":[-3,-1,0], "reputation":4,
          "prize":[20,40,120]},
 "national":{"clubs":64, "afterSunday":[2,4,6,9,12,15], "board":[1,1,3,3,5,12], "crowd":[3,3,5,5,8,20],
             "outCrowd":[-2,-2,-1,-1,0,0], "outBoardToLower":-2, "giantCrowdPercent":200, "reputation":12,
             "prize":[60,90,150,250,400,900]}}
```

Prêmio em mil reais, pago só com `MarketOn`.

## Contratos públicos

```csharp
// SeasonTypes.cs, T022-P1. Saved.
public enum Cup { None, State, National, Continental }      // Continental is for E07; new ones go at the end
public sealed class Fixture {                               // added
    public Cup Cup;                         // None in the league; then Level is 0 and Round is the phase, from 1
    public int HomePens = -1, AwayPens = -1;
    public bool ExtraTime;
    public int Winner { get; }              // club id; -1 while not played or drawn in the league
}
public sealed class CupState {
    public Cup Cup;  public string State;   // "MG"; empty in the others
    public int Phase;                       // from 1; of the last ties drawn
    public int[] Alive;                     // ascending
    public Fixture[] Ties;                  // all phases, by id
    public int ChampionId;                  // -1 while open
    public int[] Groups;                    // null; E07 uses it
}
public sealed class CareerState {           // added at the end
    public List<CupState> Cups;
    public bool DrawDue;                    // the draw of a phase the user is in, not seen yet
    public int SeasonStart;                 // first day of the year
    public List<CupRecord> CupHistory;  public List<LeagueSummary> Leagues;
    public List<Legend> Legends;  public List<Memory> Memories;
}
public sealed class PlayerState { public int CupGoals; }
public sealed class RoundReport { public int Prize; public bool Through, Champion; }    // only for a tie of the user
// history that E07 reads and only E05 on can write (technical/career.md)
public sealed class CupRecord { public Cup Cup; public int Year, ClubId, Phase, OpponentId, GoalsFor, GoalsAgainst; public bool Won, ByPens; public string State; }   // the last tie of the user's club
public sealed class LeagueSummary { public int Year, Level, ChampionId, Points, ScorerId, ScorerClubId, ScorerGoals; public string ScorerName; }
public sealed class Legend { public int PlayerId, Generation, ClubId, FromYear, ToYear, Apps, Goals, Look; public string Name; }
public enum MemoryKind { Title, CupTitle, Promotion, Relegation, Sacking, GiantKilled, BigWin, BigLoss, DerbyWin, Sold, Signed, PromiseBroken, YouthDebut }
public sealed class Memory { public MemoryKind Kind; public int Date, Year, ClubId, OtherClubId, PlayerId, A, B; public string PlayerName; }

// CupDraw.cs, T022-P2: pure
internal static class CupDraw {
    public static int[] StateClubs(FriendlyData data, string state, int mustHave, int count);     // by strength, then id
    public static Fixture[] StateQuarters(int year, int[] clubs, Func<int, int> strength, int date, ChaCha8Rng rng);
    public static Fixture[] FirstNational(int year, int[] clubs, Func<int, int> strength, int date, ChaCha8Rng rng);
    public static Fixture[] Next(int year, CupState cup, int date, ChaCha8Rng rng);               // State keeps the bracket, National draws
    public static int Id(int year, Cup cup, int phase, int index);
}
// Schedule.cs, T022-P2
public static int[] CupDates(int year, CupRules rules, Cup cup);
public static int StartOf(int year, CupRules rules);        // null rules: 6 days before round 1

// Career.Cups.cs, T022-P2
public IReadOnlyList<CupState> Cups { get; }
public CupState FindCup(Cup cup);                           // null when it is not played this year
public bool AliveIn(Cup cup);                               // the user's club
public IReadOnlyList<Fixture> Ties(Cup cup, int phase);
public static string PhaseName(Cup cup, int phase);         // "Oitavas de final"
public int StepsAbove(int clubId);                          // divisions above the user's; negative = below
public Fixture UserTie(Cup cup);                            // the last drawn one with the user's club; null if out
public void SeeDraw();
internal void BuildCups();                                  // Start and StartNextSeason, after BuildSeason
internal void CloseCupDay(IReadOnlyList<Fixture> ties, RoundReport report);   // winners, draw of the next phase, champion
internal void DrawNational();                               // at the close of league round 1
internal bool SilentDay();                                  // today has ties and none is the user's: plays them all
internal void FinishCups();                                 // league over and the user out: plays what is left
internal bool SeasonPlayed { get; }                         // leagues and cups

// Career.Rounds.cs, T022-P3
internal List<Fixture> MyMatches();                         // of the user's club this year, played, by date
internal List<Fixture> SameDay(Fixture fixture);            // the round of the league, or the ties of the phase
internal bool PlaysToday(int clubId);

// Career.Legacy.cs, T023-P1
internal void RecordTie(Fixture tie, RoundReport report);   // CupRecord when out or champion, medals, memories, front
internal void CloseYearBook();                              // CloseSeason, before anything is reset
internal void Remember(MemoryKind kind, int otherClub = -1, int playerId = -1, int a = 0, int b = 0);
```

`SeasonContent.Parse` ganha o sétimo parâmetro opcional, `string cupsJson = null`, e a propriedade `CupRules Cups`.

T022-P1 cria todos os métodos com resposta neutra: lista vazia, nulo, falso, nada feito. Assim as três tarefas compilam e E04 segue igual.

## Regras de detalhe
- **Ids:** `Year * 1000 + 600 + (phase - 1) * 10 + index` no estadual; `Year * 1000 + 700 + n` na copa, com `n` corrido de 0 a 62. A liga usa de 0 a 589. Livres para E07: 800 a 999.
- **Ordem de `AdvanceDay`:** igual, com um passo no começo do dia novo: se há confrontos e nenhum é de quem joga, `SilentDay` os joga com `BuildMatch`, aplica com `ApplyMatch`, fecha com `CloseCupDay` e o dia segue normal. Nunca devolve `MatchDay`. Se era a última partida do ano, chama `CloseSeason` e devolve `SeasonOver`.
- **Ordem de `CloseRound` em dia de copa com quem joga:** placares; `ApplyMatch` sem contar amarelos; `ApplyPlan`, `CheckPromises`, `TraitAfterWin`; `CloseCupDay` com barras e prêmio; `RecordTie`. Não chama `ApplyConfidence` nem `PayRound`. `State.Phase` só vira `InSeason` na liga.
- **Último dia da liga:** se quem joga não está na final, `FinishCups` e `CloseSeason` na mesma chamada. Se está, `Stop` é `None`, e a final chega em 3 dias.
- **Sorteio da copa:** 1ª fase ao fechar a rodada 1; as outras ao fechar a fase anterior. `DrawDue` só se o clube está dentro. Empate de força nos potes: id menor.
- **Desempate:** `TiebreakMode.PenaltiesOnly` no estadual, `ExtraTimeThenPenalties` na copa. `Winner` vem de `ShootoutScore`, depois dos gols.
- **Tipo da partida:** `Classico` se for rival, senão `Copa`. `MatchType.Copa` já aumenta a chance do azarão (`UnderdogBonus`): a tabela de `design/cups.md` foi medida com isso ligado.
- **Peso de divisão:** em `PlanFor`, só com `Fixture.Cup != None`: `edge = (level do outro - meu level) * stepBps`, com reserva e menores valendo 4. Soma em `FitBps` e em cada posição de `Fits`, sobre uma **cópia** do vetor. Sem `tactics.json` não há peso.
- **Suspensão:** `p.Suspended` continua um número só. Um jogo de copa cumpre suspensão da liga, e o vermelho de copa tira da liga.
- **Bilheteria:** mandante de copa recebe a de um jogo em casa, por `Spend` negativo. Clube sem ficha, nada.
- **Semana de copa:** em `DrawWeek`, se há jogo de copa do clube de segunda a domingo, ou a semana começou no meio, `weekDecisions` no lugar de 2 ou 3. `matchDays` passa a ser o das partidas do clube, com copas.
- **`Winner` na liga** é -1 em empate; quem precisa de resultado da liga não usa essa propriedade.

## Sementes
| Uso | tag | purpose | id |
|---|---|---|---|
| Chave do estadual | 44 | 1 | 0 |
| Sorteio de cada fase da copa | 44 | 2 | phase |
| Mando da semifinal e da final do estadual | 44 | 3 | phase |

A data é a do dia em que o sorteio acontece.

## Save
Formato **5**. A 70 confrontos x 40 bytes são 3 KB por ano, e só os do ano ficam. `CupHistory` até 3 por ano, `Leagues` 3 por ano, `Legends` até 200 x 40 bytes, `Memories` até 120 x 40. Dez anos somam perto de 16 KB. Teto do teste: 170 KB.

**Leitura por versão começa aqui.** Até o formato 4 nenhum save saiu de casa e os antigos são recusados. T022-P1 troca o leitor para `ReadState(BinaryReader r, int format)` e deixa o lugar pronto: campo novo se lê com `format >= 5 ? ... : padrão`. Assim que uma versão for publicada, o formato dela vira o menor aceito, e cada etapa só acrescenta. Detalhe em `technical/career.md`.

## Telas
```csharp
public enum CupTab { League, National, State }
public sealed class CupView : CareerScreen { public CupView(App app, Cup cup); }            // T024-P1
public static class CupTabs { public static VisualElement Build(App app, CupTab current); } // T024-P1, also on LeagueView
public static class CupUi {                                                                 // T024-P1
    public static string Title(App app, Fixture tie);        // "Copa Nacional · Oitavas"
    public static string Score(Fixture tie);                 // "1 x 1 (5 x 4 pên.)"
    public static string Steps(Career career, int clubId);   // "Duas divisões acima"; null when equal
}
public sealed class DrawView : ScreenView { public DrawView(App app, Action then); }        // T024-P2
public sealed class CeremonyView : ScreenView { public CeremonyView(App app, Cup cup, Action then); }   // T024-P2
```

`App.ShowCareer` ganha dois passos, nesta ordem: jornal, `CeremonyView` (título de copa do dia, uma vez), fim da temporada, despedida, propostas, apresentação, `DrawView` (`DrawDue`), tela inicial. A cerimônia não é salva: fechar o jogo antes dela perde só a cena, e a taça está na galeria.

**Nomes de arquivo:** um `.uss` nunca tem o nome do `.uxml`. Os dois moram em `Resources/UI` e o carregamento por nome se confunde. O projeto já usa `League.uxml` com `LeagueStyle.uss`.

## Ferramenta
```
dotnet run -c Release --project tools/dotnet/Balance -- --cups --matches 10000 --seed 1
dotnet run -c Release --project tools/dotnet/Balance -- --cups --seasons 200 --level 3
```
O primeiro refaz a tabela "Peso de divisão" com as posturas e os jeitos de verdade. O segundo joga o ano inteiro e imprime as medidas de `design/cups.md`: confrontos por fase, campeões de fora da Série A, dias entre jogos, jogos por temporada, e os minutos pela conta de "Tempo da temporada". Sai com 1 se algo ficou fora.

## Testes
`Season/CupDrawTests.cs`, `CupDayTests.cs`, `LegacyTests.cs`. Os que seguram tudo: E04 idêntico sem o arquivo; duas temporadas com copas dão os mesmos bytes; 200 anos com 1 campeão em cada copa, todo confronto com vencedor e nenhum clube com menos de 3 dias entre jogos.

## Não confirmado
- O peso de 15% foi medido numa cópia do motor sem duelo de jeitos. `--cups` mede de novo.
- Tempo de 32 partidas em um dia silencioso no navegador: a conta dá 0,3 s. Se travar, dividir em quadros como `FullTimeView`.
- As 3 horas supõem 3 minutos por jogo de copa.
