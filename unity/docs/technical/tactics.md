# Tática e vestiário: desenho técnico

summary: contratos de E03 sobre Career e FriendlyMatch, com plano de jogo, duelo, ensaio, foco, personalidades, promessas, sementes, save formato 3, arquivos por dono e modo de matriz

Regras e números: `design/tactics.md`. Base: `technical/season.md`. Tudo aqui **acrescenta**: nenhuma assinatura de E02 muda.

## Visão geral

```mermaid
flowchart LR
    Json[tactics.json] --> PlanRules
    PlanRules --> Data[FriendlyData.Plan]
    Week[Career.Week: focus, rehearsal] --> SidePlan
    Scout[Career.Scout: main and second approach] --> SidePlan
    SidePlan --> MatchInput
    MatchInput --> Chance[PlayMinute: chance of the minute]
    Data --> Chance
    Chance --> Match[FriendlyMatch]
    Match -->|CloseRound| Week
    Match -->|CloseRound| Promises[Career.Promises]
    Promises --> Inbox
    Balance[Balance --matrix] --> Match
```

## Regras
1. As seis regras de `season.md` continuam: inteiros, sem relógio, mesma seed e mesmas escolhas dão os mesmos bytes.
2. **Sem `tactics.json`, o motor é o de antes.** `FriendlyData.Plan` nulo mantém os pesos de setor das posturas. Os gabaritos de `GoldenTests` leem só `friendly.json` e por isso continuam valendo sem refazer. Se um gabarito mudar, há defeito.
3. Nenhum sorteio novo dentro do minuto: a regra nova só muda a chance passada a `rng.Chance` em `PlayMinute`. A ordem dos sorteios fica igual.
4. Máquina e pessoa usam a mesma conta. A máquina não sabe o jeito escolhido antes do apito, a não ser pela regra do manjado.

## Arquivos
| Arquivo | Dono |
|---|---|
| `Core/Plan.cs`, `Core/FriendlyData.cs`, `Core/FriendlyMatch.Plan.cs` (vazio), `Resources/Data/tactics.json` | T013-P1 |
| `Core/Season/SeasonTypes.cs`, `SeasonContent.cs`, `Career.cs`, `SaveCodec.cs`, `Career.Week.cs`, `Career.Scout.cs`, `Career.Promises.cs` (vazios), `tools/season-data/events.py`, `Game/App.cs` | T013-P1 |
| `Core/Minute.cs`, `MatchState.cs`, `Tactics.cs`, `Live.cs`, `Laws.cs`, `Policy.cs`, `FriendlyMatch.Plan.cs` | T013-P2 |
| `tools/dotnet/Balance/**` | T013-P3 |
| `Core/Season/Career.Week.cs`, `Career.Scout.cs`, `Career.Rounds.cs`, `Career.People.cs`, `Career.YearEnd.cs` | T014-P1 |
| `Core/Season/Career.Promises.cs`, `Career.Inbox.cs`, `InboxRules.cs`, `Resources/Data/events.json` | T014-P2 |
| Telas | T015, no plano |

## Dados
`tactics.json`, um objeto, chave ausente ou a mais é erro:

```json
{"version":1,
 "ownBps":[4300,7700,10000,12300,14500],
 "concedeBps":[4300,7350,10000,12080,15600],
 "shareBps":[4000,6500,10000,6500,4000],
 "duelBps":1300, "fitMaxBps":400, "fitBpsPerPoint":200,
 "fitAttributes":[["Passe","Decisao"],["Resistencia","Desarme"],["Velocidade","Posicionamento"],["Cabeceio","Forca"],["Cruzamento","Drible"]],
 "rehearsalStart":[60,40,20], "rehearsalAi":[70,45], "rehearsalFriendly":70,
 "rehearsalMatch":5, "rehearsalTraining":2, "rehearsalIdle":-2, "rehearsalRestEveryDays":2,
 "rehearsalMin":10, "rehearsalMax":100, "rehearsalYearLossPercent":25, "rehearsalYearMin":20,
 "aiMainPercent":75, "predictableMatches":4, "approachDelayMinutes":5, "revealMinute":15,
 "aiPostureGaps":[-7,-3,3], "aiHomeGap":3,
 "focusConditionPhysical":1, "focusConditionTactical":-1, "focusConditionRest":1,
 "focusCohesionEveryDays":3, "focusMoraleEveryDays":2, "focusTiredDays":10, "focusFreshDays":3,
 "physicalDaysForInjury":3, "physicalInjuryBps":7500, "lowMorale":40,
 "parkedBusCrowd":-2, "parkedBusGap":3,
 "promiseMax":3, "promiseRounds":4, "promiseStarts":2, "promiseKeptPlayer":8, "promiseKeptSquad":1,
 "promiseBrokenPlayer":-12, "promiseBrokenSquadLeader":-2, "promiseChaseDays":[2,6]}
```

`aiPostureGaps`: até o 1º, Retranca; até o 2º, Defensiva; até o 3º, Equilibrada; acima, Ofensiva.

## Conta da chance
No lugar de `rng.Chance(ScaleLinear(ChanceBase, attack.Attack, defence.Defence))`, em `MatchState.PlayMinute`:

```csharp
int chance = ScaleLinear(ChanceBase, attack.Attack, defence.Defence);
if (Data.Plan != null) { chance = Data.Plan.Chance(chance, attack, defence); }
if (rng.Chance(chance)) { ... }
```

`PlanRules.Chance(c, a, d)`, divisão inteira que trunca, nesta ordem, com `long`:

1. `x = c * own[a.posture] / 10000 * concede[d.posture] / 10000`
2. `share = share[a.posture] * share[d.posture] / 10000`
3. `a` ganha o duelo: `x = x * (10000 + duel * a.Rehearsal / 100 * share / 10000) / 10000`
4. `d` ganha o duelo: `x = x * (10000 - duel * d.Rehearsal / 100 * share / 10000) / 10000`
5. `x = x * (10000 + a.FitBps) / 10000`
6. devolve no máximo 9500.

Com plano, `MatchTactic` usa `Sectors.One` para a postura, em `Create` e em `ChangePosture`. Capitão, encaixe de formação e entrosamento ficam como estão. Time sem `SidePlan` conta como sem duelo, ensaio 0 e `FitBps` 0.

**Quem ganha de quem,** na ordem do enum: `ShortPassing` ganha de `LongBall` e `CounterAttack`; `HighPress` de `ShortPassing` e `Wings`; `CounterAttack` de `HighPress` e `Wings`; `LongBall` de `HighPress` e `CounterAttack`; `Wings` de `ShortPassing` e `LongBall`. É código, não dado: mudar isso muda o texto das telas.

**Combina:** `raw` = média dos dois atributos nos 10 de linha titulares menos a média dos 12 primeiros atributos neles, em décimos. Referência: média de `raw` nos 60 clubes com `DefaultLineup`, calculada uma vez em `SeasonContent`. `FitBps = clamp((raw - reference) * fitBpsPerPoint / 10, -fitMax, fitMax)`. Até -150 é "sofre", acima de 150 é "leva jeito".

## Contratos públicos
Namespace `UaiFoot.Core`.

```csharp
// Core/Plan.cs, T013-P1
public enum Approach { ShortPassing, HighPress, CounterAttack, LongBall, Wings }     // saved: new ones go at the end
public enum DuelResult { Lost = -1, Even = 0, Won = 1 }
public enum ApproachFit { Struggles, Manages, Natural }
public static class Approaches {
    public static DuelResult Duel(Approach mine, Approach theirs);
    public static IReadOnlyList<Approach> Beats(Approach a);        // 2, enum order
    public static IReadOnlyList<Approach> LosesTo(Approach a);      // 2, enum order
}
internal sealed class SidePlan {
    public Approach Approach;  public int Rehearsal;  public int FitBps;
    public Approach Main;                       // what the scout report says; the match tells when Approach differs
    public int[] Rehearsals;                    // by approach, for the user's changes; null for the AI
    public int[] Fits;                          // FitBps by approach; null for the AI
    public int InjuryBps = 10000;
}
internal sealed class PlanRules {
    public static PlanRules Parse(string json);
    public int Chance(int chance, Team attack, Team defence);
    public Posture AiPosture(int gap);          // gap already with home and away
}
public sealed class FriendlyData { public void UsePlan(string tacticsJson);  internal PlanRules Plan; }   // Fork shares it
internal sealed class MatchInput { public SidePlan HomePlan, AwayPlan; }   // null = no approach

// Core/FriendlyMatch.Plan.cs, T013-P2
public sealed partial class FriendlyMatch {
    public Approach? KnownApproach(int side);   // the user's own always; the other: Main until the reveal, then the real one
    public DuelResult DuelFor(int side);        // with what is really on the pitch
    public CommandResult ChangeApproach(Approach approach);   // refusals in Portuguese
    public int ApproachChangesLeft { get; }     // 1 per half; half time does not count
    public (int Ours, int Theirs) ChancePercent(int side);    // 100 = Equilibrada against Equilibrada, no duel
}
// new, at the end of MatchEventKind: ApproachChanged   ClubId; Detail = Approach. Also the reveal at minute 15.
```

`FriendlyMatch` do menu cria os dois `SidePlan` sozinho quando há `Plan`: principal do elenco, ensaio 70.

```csharp
// SeasonTypes.cs, T013-P1. Saved.
public enum Focus { Physical, Tactical, Rest }
public enum Trait { Leader, Hothead, Vain, Homebody, Partygoer, Hardworker, Quiet }
public enum PromiseKind { Starter, Place, Rest, Renew }
public sealed class Promise { public int Id, PlayerId, Made, Done, Needed, RoundsLeft;  public PromiseKind Kind; }   // open ones only
public sealed class CareerState {   // added at the end
    public int[] Rehearsal;                 // user's club, by Approach
    public int[] RecentApproaches;          // last 4, newest last; -1 empty
    public Focus Focus;  public Approach FocusApproach;  public int FocusDays;   // same focus in a row
    public int PhysicalDays;                // since the last match
    public int LastDuel, LastDuelDate;      // DuelResult of the last match
    public int RehearsedWeek;               // bit by Approach used or trained since Monday
    public List<Promise> Promises;  public int NextPromiseId;
}
public sealed class LineupChoice { public Approach Approach; }   // added
public sealed class DecisionResult { public int Drill;  public PromiseKind? Promise; }   // added
public sealed class RoundReport { public DuelResult Duel; public int RehearsalBefore, RehearsalAfter; public Approach Approach;
    public IReadOnlyList<Promise> Kept, Broken; }   // added

// Career.Week.cs, T014-P1
public int Rehearsal(Approach approach);
public ApproachFit Fit(Approach approach);              // with the lineup in State.Lineup
public Approach BestFit { get; }
public void SetFocus(Focus focus, Approach approach);   // any day; changing it resets FocusDays
public bool FocusTired { get; }                         // half effect
// Career.Scout.cs, T014-P1
public ScoutReport Scout(int clubId);                   // any of the 60
public IReadOnlyList<Fixture> NextFixtures(int count);
public (int Ours, int Theirs) PreviewChances(int clubId, Approach mine, Posture posture);   // percent, against its Main and its kick-off posture
public sealed class ScoutReport { public int ClubId; public Approach Main, Second; public IReadOnlyList<Approach> Weak;
    public Sector Weakest; public int Gap; public bool KnowsYourWay; public Approach? Suggestion; public Posture SuggestedPosture; }
public enum Sector { Midfield, Attack, Defence, Goalkeeper }
// Career.Promises.cs, T014-P2
public Trait TraitOf(int playerId);
public IReadOnlyList<Promise> OpenPromises { get; }     // by RoundsLeft, then Id
public IReadOnlyList<int> PromisesAtRisk(LineupChoice choice);   // player ids whose promise this lineup breaks today
```

`SeasonContent.Parse` ganha um quinto parâmetro opcional: `string tacticsJson = null`. Com nulo, tudo de E02 passa igual. `App`, `TestFiles` e a ferramenta passam o arquivo.

### Entre os arquivos do motor
```csharp
// Career.Week.cs
internal void StartWeeks();                     // Start, AcceptOffer: rehearsal by fit, focus, recent ones
internal void AgeRehearsal();                   // StartNextSeason
internal void TrainDay();                       // called by RecoverDay on a day with no match, after the recovery
internal SidePlan PlanFor(Fixture fixture, int clubId);   // called by BuildMatch for both sides
internal void ApplyPlan(Fixture fixture, FriendlyMatch match, RoundReport report);   // called by CloseRound after ApplyMatch
// Career.Promises.cs
internal int TraitMorale(int playerId, int change, MoraleCause cause);   // every automatic morale change goes through it
internal enum MoraleCause { Result, Goal, Bench, Focus, Event, Promise }
internal int MoraleTargetFor(int clubId);       // 55, 58 or 52; the leaders count only in the user's club
internal void TraitAfterWin();                  // Partygoer, called by CloseRound
internal bool CanPromise(int playerId, PromiseKind kind);
internal void AddPromise(int playerId, PromiseKind kind);
internal void CheckPromises(Fixture userFixture, FriendlyMatch match, RoundReport report);   // called by CloseRound before ApplyConfidence
internal void DropPromises();                   // AcceptOffer, SackUser, StartNextSeason
```

T013-P1 cria todos. Os vazios devolvem o neutro (0, 100%, lista vazia, `change` sem mexer) em vez de lançar: assim E02 continua passando em cada passo, e as telas abrem.

**Ordem de `CloseRound`:** a de E02, com `ApplyPlan` e `CheckPromises` entre "números da temporada" e "confiança", e `TraitAfterWin` depois de moral. **Ordem de `AdvanceDay`:** `TrainDay` logo depois de `RecoverDay`.

## Regras de detalhe
- **Traço:** `SeasonContent` calcula no carregamento, no elenco de origem de cada clube: 2 com mais Liderança (empate: id menor), 3 com menos Temperamento entre os outros, e o resto por `(uint)id * 2654435761 >> 16 % 5`. Nada no save.
- **Jeito da máquina:** principal e segundo são os dois maiores `FitBps` (empate: ordem do enum). Sorteio 75 a 25 por `SeedTree.Stream(seed, 42, 1, date, clubId, null)`. Manjado: as 4 posições de `RecentApproaches` iguais; se o principal ou o segundo ganha dele, usa esse, principal primeiro.
- **Troca do jeito:** `ChangeApproach` fica pendente e entra 5 minutos depois, com o evento. No intervalo entra no primeiro minuto do 2º tempo. Nova troca no mesmo tempo é recusada: "Uma troca por tempo, chefe." Na prorrogação cada tempo dá mais uma.
- **Postura da máquina:** em `EngineLineup`, só para clube que não é o de quem joga, e só com `Plan`. `BasePosture` vira essa.
- **Lesão:** `InjuryBps` multiplica o risco dentro de `MaybeInjure` (`Laws.cs`), só no time do `SidePlan`. É o ponto único: falta e lesão sem contato passam por lá.
- **Torcida e Retranca:** em `ApplyPlan`: casa, `Gap` 3 ou mais, `Posture(side)` igual a Retranca no apito final.
- **Calado:** metade, truncada para zero; mudança de 1 vira 0. Quebra de promessa não passa por metade: é -16.
- **Promessa no evento:** efeito `{"kind":"Promise","amount":1,"event":"starter"}`. Em acontecimento sem sujeito é erro de leitura. Sem vaga (`CanPromise` falso), o acontecimento inteiro sai do sorteio.
- **`Starter` e `Place`:** contam jogo em que o jogador foi titular de verdade. Rodada com ele suspenso ou machucado não desconta `RoundsLeft`.

## Sementes
| Uso | tag | purpose | id |
|---|---|---|---|
| Jeito da máquina no dia | 42 | 1 | clubId |
| Dia da cobrança de promessa | 42 | 2 | promise id |

## Save
Formato **3**. Campos novos no fim de `CareerState` e de `LineupChoice`. Perto de 60 bytes mais 14 por promessa. Nenhuma versão foi publicada até aqui: formato 2 continua recusado, como `SaveCodec` já faz com o 1. Se uma versão for publicada antes de E03, T013-P1 passa a ler o formato dela e preenche com `StartWeeks`.

## Ferramenta: modo de matriz
```
dotnet run -c Release --project tools/dotnet/Balance -- --matrix --matches 10000 --seed 1
```

- Casas: diferença {-6, -4, -2, 0, 2, 4, 6} x duelo {ganha, igual, perde} x 5 posturas, ensaio 80 contra 70, `FitBps` zero nos dois. Mais 5 casas a partir do placar: perdendo por 1 aos 60, 70 e 80, empatando aos 70, ganhando por 1 aos 70.
- Pares de clubes da mesma divisão com aquela diferença de `Club.Strength`, mesma lista de seeds em todas as casas de uma linha, metade em casa. O time medido não troca de postura; o outro reage como no jogo.
- Torneio dos jeitos: 5 x 5, diferença 0, ensaio igual.
- Imprime as tabelas de `design/tactics.md` e uma linha por medida de "Como medir", com `OK` ou `FORA`. Sai com 1 se algo ficou fora.
- **Tempo:** medido em 2 núcleos, 10.000 partidas levam perto de 12 s por casa. A matriz inteira (155 casas) leva perto de 35 minutos; com `--matches 2000`, 7. Não entra no CI: roda quando um número de `tactics.json` muda.
- `Core/AssemblyInfo.cs` (T013-P1) ganha `InternalsVisibleTo("Balance")`, para pôr placar e ensaio na mão.

## Testes
`Tests/EditMode/PlanTests.cs`, `Season/WeekTests.cs`, `Season/ScoutTests.cs`, `Season/PromiseTests.cs`. O que segura tudo: gabaritos iguais sem plano; temporada inteira duas vezes com os mesmos bytes, com foco, trocas e promessas sorteadas por uma seed fixa.

## Não confirmado
- As tabelas vieram de uma cópia do motor com a mesma conta, sem `FitBps` e com ensaio fixo. T013-P3 repete dentro do projeto antes de fechar os números.
- Duração da troca de jeito na partida ao vivo sem confundir quem assiste: só jogando.
