# Carreira longa: desenho técnico

summary: contratos de E07 sobre Career, com Taça do Condor em grupos, retrospectiva, história, reencontro, ex-jogador técnico, lembranças nas mensagens, aposentadoria, save formato 7, requisitos de histórico e de versão

Regras, números e textos: `design/career.md`. Conferido no código em 02/01/2027, às 7h, com E05 pronta e E06 em obra (T025). O que E05 e E06 já gravam está em "Requisitos", no fim.

## Visão geral

```mermaid
flowchart LR
    Json1[continental.json] --> ContinentalRules
    Json2[career.json] --> CareerRules
    ContinentalRules --> Continental[Career.Continental: places, groups, close of the day]
    Cups[Career.Cups] --> Continental
    CareerRules --> Long[Career.Long: recap, story, meeting, coaches, retire]
    CareerRules --> Past[InboxPast: recall for a message]
    Facts[Memories, Legends, Spells, History, CupHistory] --> Long
    Facts --> Past
    Long --> Tales[Game: Tales puts into words]
    Past --> Inbox[Career.Inbox]
```

## Regras
1. As das etapas anteriores. **Sem `continental.json`, não há Condor. Sem `career.json`, não há lembrança, álbum, reencontro nem ex-jogador técnico.** A carreira fica idêntica à de E06, byte a byte nos campos antigos. `Retire` existe sempre.
2. **O núcleo devolve fatos, nunca frases.** `RecapPage` e `Meeting` têm números, nomes e ids. Quem escreve é `Tales`, na camada do jogo.
3. **Consulta não muda estado:** `Recap`, `Story`, `MeetingFor` e `GroupTable` podem ser chamadas quantas vezes for, na mesma tela.
4. Nome de jogador em fato antigo vem do texto gravado (`PlayerName`, `Legend.Name`), nunca de `GetPlayer(id)`: a ficha muda de dono.
5. Clube de fora não tem divisão, ficha, caixa nem cansaço. Todo `LevelOf(...) == 0` já trata isso. Nenhum `Divisions[Level - 1]` novo sem guarda.

## Dados
Chave ausente ou a mais é erro. `continental.json`:

```json
{"version":1, "leagues":["argental","paraqui","uruvia"], "perLeague":4, "fromStrongest":8,
 "strengthTop":66, "strengthStep":1, "leaguePlaces":3, "afterSunday":[1,5,8,10,13], "weekDecisions":0,
 "board":[1,1,1,6,15], "crowd":[2,2,2,10,25], "outCrowd":-2, "throughBoard":4, "throughCrowd":6, "reputation":15,
 "prize":[100,100,100,600,1500], "throughPrize":300}
```

`career.json`:

```json
{"version":1, "recallPercent":[0,0,20,35,45], "recallEventPercent":50,
 "recapWinBy":2, "recapScorerGoals":3, "recapNewcomerAge":21, "recapNewcomerGames":10,
 "legendMinGames":15, "legendGoal":2, "legendKid":20, "legendsShown":11,
 "coachMinGames":50, "coachPercent":50, "coachPerYear":1, "coachMax":6, "coachYears":8}
```

## Contratos públicos

```csharp
// SeasonTypes.cs, T028-P1. Saved (format 7), new fields at the end of each block.
public enum CareerPhase { /* ... */ Retired }
public enum Front { /* ... */ ContinentTitle, ContinentThrough, ContinentOut, ContinentNight, ExPlayerCoach, Retirement }
public enum PageKind { /* ... */ Retirement }
public sealed class ExCoach {
    public int ClubId, PlayerId, Generation, Since, Look, Apps, Goals;  public string Name;   // frozen on the day
}
public sealed partial class CareerState { public List<ExCoach> Coaches; }     // never null
public sealed class InboxItem { /* ... */ public Memory Past; public int PastLine = -1; }
//   Past: null = nothing recalled. PastLine: -1 = the event itself tells it; 0.. = the line of Bia's notebook

// SeasonTypes.cs, not saved
public sealed class SaveSummary { /* ... */ public bool Retired; public int Titles, FirstYear; }   // saved in the head, format 7
public sealed class RoundReport { /* ... */ public bool InGroup; public int GroupPosition; }
//   InGroup: a group game that settled nothing for the user. Out = a cup tie, !InGroup && !Through
public sealed class InboxText { /* ... */ public string Notebook; }           // null = no line

public enum RecapKind { Win, Worst, Scorer, Deal, Newcomer, BiaTitle, BiaUp, BiaGood, BiaMissed, BiaDown, BiaSacked,
                        First, Best, BestRun, Fall, FallGame, Star, Last, Numbers, Close }
public sealed class RecapPage {
    public RecapKind Kind;  public int Year, Date, ClubId = -1, OpponentId = -1, GoalsFor, GoalsAgainst, Price, Goals, Apps;
    public string Name;  public int Look;                       // of the player, null = none
    public Cup Cup;  public int Level, Position, Seasons, Games, Wins, Titles;
}
public enum MeetingKind { Coach, Sacked, Sold, Home, Giant, Beaten }
public sealed class Meeting { public MeetingKind Kind;  public int ClubId, Year, Look;  public string Name; }

public sealed partial class Career {
    // Career.Continental.cs
    public IReadOnlyList<int> Group(int group);                 // 4 ids; empty before the draw
    public IReadOnlyList<TableRow> GroupTable(int group);
    public int ContinentalGroupOf(int clubId);                             // 0..3, -1 = not in it
    public bool IsForeign(int clubId);
    public string ForeignLeague(int clubId);                    // "argental", null at home
    public static int PhaseCount(Cup cup);                      // 3, 6, 5
    public static bool IsGroupPhase(Cup cup, int phase);        // continental, 1 to 3
    // Career.Long.cs
    public IReadOnlyList<RecapPage> Recap();                    // empty unless Phase is SeasonOver; else 1 to 6
    public IReadOnlyList<RecapPage> Story();                    // First .. Close; any time
    public Meeting MeetingFor(Fixture next);                    // null = nothing to say
    public ExCoach CoachOf(int clubId);                         // null = nobody known
    public bool CanRetire { get; }
    public void Retire();                                       // throws if !CanRetire
}

// Game/Career/Tales.cs, over the "career" part of newspaper.json; T028-P1 leaves it answering the name of the kind
public static class Tales {
    public static (string Title, string Text) Of(SeasonContent content, RecapPage page);
    public static string Of(SeasonContent content, Meeting meeting);
    public static string Legend(SeasonContent content, Remarkable player);
}

// Game/Career/CareerRecords.cs, T030-P3
public sealed class Remarkable { public Legend Main; public int Apps, Goals, FromYear, ToYear; public RemarkableWhy Why; public int Year, OtherClubId; }
public enum RemarkableWhy { Coach, Kid, TopScorer, MostApps, Sold, Long, Any }
public sealed class DivisionRecords { public int Level, MostTitlesClubId, MostTitles, BestPointsClubId, BestPoints, BestPointsYear, ScorerGoals, ScorerYear; public string ScorerName; }
```

Internas que outro pacote chama. **P1 cria todas, já chamadas no lugar certo, com resposta neutra:**

| Função | Arquivo | Quem chama | Neutra |
|---|---|---|---|
| `int[] ContinentalPlaces()` | Career.Continental.cs | `StartNextSeason`, **antes** de `TurnYear` e de trocar as divisões | `null` |
| `BuildContinental()` | Career.Continental.cs | `BuildCups`, no começo (P2 liga); usa `_places`, não salvo | nada |
| `CloseContinentalDay(today, report)` | Career.Continental.cs | `CloseCupDay`, para `Cup.Continental` | nada |
| `int[] ForeignAttributes(clubId, int[] origin)` | Career.Continental.cs | `OutsideChoice`, onde copia `Attributes` | devolve `origin` |
| `NoteRetired(PlayerState p)` | Career.Long.cs | `Retire(p, ...)` de `Career.Growth.cs`, **antes** de `Generation++` | nada |
| `AppointCoaches()` | Career.Long.cs | `StartNextSeason`, depois de `BuildSeason` e da capa de abertura | nada |
| `bool Recall(InboxItem item, ...)` | InboxPast.cs | `DrawEvent` e `Deliver` (T029-P1) | `false` |

`ContinentalPlaces()` guarda a resposta em `_places`, e `BuildCups` segue sem parâmetro. Nomes já ocupados em `Career`: `Retire(PlayerState...)`, privado, convive com `Retire()`; `GroupOf(playerId)`, do mercado, é por isso que o novo se chama `ContinentalGroupOf`.

## Taça do Condor no motor
- **Vagas:** `Table(1)` e `FindCup(Cup.National).ChampionId`, lidos com o ano velho ainda em pé. `null` sem Copa Nacional ou sem campeão. Não precisa de campo salvo: `SeasonOver` guarda as tabelas.
- **De fora:** liga é a segunda parte do `Slug` (`ext-argental-1`). Os 8 de maior `Strength`, depois id. Dois clubes de fora nunca têm jogador em comum com a base de E06 (`technical/club.md`).
- **Estado:** `CupState` com `Groups` = 16 ids, de 4 em 4; `Alive` = todos até a 3ª rodada; `Phase` 1 a 5; `Ties` com os 24 jogos desde o primeiro dia.
- **Rodadas,** com as quatro posições sorteadas em cada grupo: (0,1)(2,3); (2,0)(3,1); (0,3)(1,2).
- **Ids:** `Year * 1000 + 800 + n`: 0 a 23 grupos, 24 e 25 semifinais, 26 final.
- **Sementes:** tag 44, finalidade 4 grupos, 5 mando da semifinal e da final, 6 desempate do grupo. Tag **46**, nova, para `Career.Long` e `InboxPast`: 1 técnico, 2 lembrança.
- **Datas:** `Schedule.CupDates(year, rules, Cup.Continental)` com `afterSunday`, mesma conta da copa.
- **Tabela do grupo:** `Standings.Build` com os jogos do grupo. Ela soma pelo dicionário de clubes: passar só os 6 jogos dele.
- **Fecho do dia:** rodada 1 e 2: prêmio e barras de quem venceu, `InGroup = true`. Rodada 3: 1º de cada grupo segue, `Alive` fica com 4, `throughPrize` e barras, sorteio do mando da semifinal. Depois, igual à copa, com chave fixa.
- **Estadual:** `BuildCups` não cria o do ano se o clube de quem joga está em `_places`.
- **`UserTie`:** passa a devolver o **primeiro jogo por disputar** de quem joga e, sem nenhum, o último. Na copa dá no mesmo; no grupo, não.
- **`BuildMatch`:** `TiebreakMode.None` em `IsGroupPhase`; prorrogação e pênaltis depois.
- **`Depth`:** clube de fora vale 1. Reserva continua um abaixo da terceira.
- **`RecordTie`:** jogo `InGroup` não escreve `CupRecord`. Cair no grupo escreve `Phase = 3`. Título: `MemoryKind.CupTitle` com `A = Continental`.

**O que supõe duas copas hoje e precisa de saída:**

| Arquivo | Ponto |
|---|---|
| `Career.Cups.cs` | `PhaseName` (`8 : 64`), lista de `CloseCupDay`, `spec`, `AnnounceDraw`, `UserTie` |
| `Career.Legacy.cs` | escolha de `CupTitle` ou `StateTitle` |
| `Schedule.cs` | `CupDates` com dois casos |
| `InboxRules.cs` | `IsFinal` (`8 : 64`); `CupLost` com `Winner` -1; `CupWeekFrom` com um só `WeekDecisions` |
| `CupUi.cs`, `CupView.cs`, `CupTabs.cs`, `CeremonyView.cs`, `CareerRecords.CupTitle`, `GalleryView.CupArt` | `Cup.State ? ... : ...` |
| `CareerMatchFlow.cs` | `Knockout = Cup != None` |
| `FullTimeView.ShowVerdict` | só conhece passar ou cair |

## Lembrança nas mensagens
1. Em `DrawEvent`, com a semente da tag 46: sorteia `recallPercent` da temporada de número `Year - SeasonYear`.
2. Passou: sorteia `recallEventPercent`. Dentro, tenta um acontecimento `Past*`; fora, ou sem nenhum possível, entrega o comum com `PastLine`. Sem lembrança que sirva, entrega o comum e pronto.
3. **Lembrança que serve:** `Year` menor que o atual; do tipo pedido; não está em outro `InboxItem.Past` da caixa. Sorteio igual entre as que servem, e as do clube atual contam em dobro.
4. Acontecimento `Past*` sem o passo 1 nunca sai: fica fora da lista comum.
5. `Fill` troca `{year}`, `{was}`, `{them}` e `{who}` por `item.Past`. A cópia inteira fica na mensagem: a lista de lembranças tem teto e pode perdê-la.
6. As linhas do caderno entram em `events.json` como avisos de id `caderno-<tipo>`, um por linha separada, sem peso. `PastLine` é a posição.

## Álbum, história e reencontro
- **`Recap`:** de `MyMatches()`, das fichas do elenco, de `Deals`, `Memories` do ano e do último `SeasonRecord`. Chamar antes de `StartNextSeason`: a virada apaga tudo isso. Demitido no fim do ano, usa `record.ClubId`, porque `State.ClubId` já é -1: `MyMatches` e `Squad` recebem o clube por parâmetro.
- **Linha da Bia,** a primeira que valer: `Sacked`, `Champion` ou copa ganha, `Promoted`, `Relegated`, `Position <= Goal`, resto.
- **"A maior conquista"** do livro, nesta ordem: Condor, Série A, Copa Nacional, Série B, Série C, estadual. A queda pesa mais que a demissão; entre iguais, a da série mais alta. Sem queda nem demissão, vale o pior jogo.
- **Chance do técnico:** cada candidato sorteia a sua, do que mais jogou ao que menos jogou; o primeiro que passa ocupa a vaga do ano.
- **`MeetingFor`:** só Liga, copas e Condor, a partir do segundo ano. Ordem de `MeetingKind`. `Sold` exige a mesma `Generation` e `ClubOf == adversário`: a `Memory` não tem geração, então compara `PlayerName` com o nome de hoje.
- **Técnico:** `NoteRetired` junta candidatos do ano (não salvo, vive dentro de `StartNextSeason`). `Apps` somam todas as `Legends` da mesma ficha e geração. Sem mercado ninguém se aposenta.
- **O que ele faz:** em `PlanFor`, contra `CoachOf(clubId) != null`, o hábito é o último de `RecentApproaches`, e não só o repetido. Uma linha.

## Aposentadoria
- `CanRetire`: `History.Count > 0` e fase `Preseason` sem jogo disputado no ano, `SeasonOver` ou `Unemployed`.
- `Retire()`: fecha a passagem, imprime `Front.Retirement`, `Phase = Retired`. `ClubId` e `Date` ficam como estão.
- `AdvanceDay`, `AcceptOffer` e `StartNextSeason` lançam erro em `Retired`. Nenhuma tela chega lá: `App.ShowCareer` abre a galeria.
- `SaveSummary.Retired` evita abrir o arquivo inteiro para desenhar o espaço, e faz `NewestSave` pular.

## Save
`Format = 7`, **`MinFormat` continua 6.** É a primeira leitura por versão de verdade, antes de haver público: campos novos com `format >= 7 ? ler : padrão`, também no cabeçalho (`ReadHead` passa a receber o formato). Um arquivo de carreira em formato 6 vai para `Tests/EditMode/Saves/`, gravado **antes** de mudar o codec.

| Campo | Lido de um save 6 |
|---|---|
| `Coaches` | lista vazia |
| `InboxItem.Past`, `PastLine` | `null`, -1 |
| `SaveSummary.Retired`, `Titles`, `FirstYear` | `false`, 0, 0 |
| `FrontUses` | cresce em `Resume`, como já faz |

## Telas
| Arquivo | O que é | Dono |
|---|---|---|
| `CupView` | ganha grupos e chave do Condor | T030-P1 |
| `TripView` | viagem, depois chama `then` | T030-P1 |
| `RecapView`, `RetireView` | álbum e livro | T030-P2 |
| `RecordsTab`, `LegendsTab` | abas da galeria, como classes próprias | T030-P3 |

Ordem no fim do ano: `SeasonEndView` (4 passos) > `RecapView` > despedida, propostas ou virada > `YearChangesView`. `App.ShowCareer`: `Retired` vem antes de tudo.

## Arquivos por dono
| Pacote | Núcleo | Jogo |
|---|---|---|
| T028-P1 | tipos, save, dados, ligações, arquivos novos vazios | `App.cs` (carregar JSON), `Tales.cs` vazio |
| T028-P2 | Condor | |
| T028-P3 | memória | |
| T029-P1 | caixa de entrada | `InboxView` |
| T029-P2 | | jornal e `Tales` |
| T029-P3 | `tools/dotnet/Balance`, números dos dois JSON | |
| T030-P1, P2, P3 | | telas |

## Requisitos para o histórico
Valem para tudo o que vier depois. **O que não foi gravado no dia não existe depois.**

1. **Nome como texto, no dia.** `ScorerName`, `PlayerName`, `Legend.Name`, `ExCoach.Name`.
2. **Chave de jogador é `PlayerId` e `Generation`.**
3. **Rosto congelado:** `Look` guarda `LookOf` do dia.
4. **Clube pelo id.** Nada de guardar nome de clube.
5. **Enums salvos só crescem no fim:** `Cup`, `MemoryKind`, `Medal`, `Front`, `PageKind`, `DealKind`, `Work`, `CareerPhase`.
6. **Vetor do tamanho de um enum** cresce ao abrir o save: `FrontUses`, `Rehearsal`, `ClubBook.Levels`.
7. **Listas com teto e regra de saída:** `Memories` 120, sai a mais antiga que não seja título, acesso, queda nem demissão; `Legends` 200, sai quem tem menos jogos; `Coaches` 6; `Leagues` e `CupHistory` sem teto; `Clippings` 60; caixa de entrada 60.
8. **O último ano fica.** `Leagues` e `CupHistory` são escritos antes de zerar, em `CloseYearBook`.

## Requisitos para o save
| Regra | Motivo |
|---|---|
| Campo novo no fim de cada bloco, com `format >= N ? ler : padrão` | O leitor antigo se lê junto do novo |
| Na primeira versão pública, `MinFormat` passa a ser o dela e nunca mais sobe | Hoje nada foi publicado |
| Um save de verdade de cada versão publicada em `Tests/EditMode/Saves/` | O teste abre todos, joga uma rodada e salva |
| Recusar não apaga | Já é assim |
| Teto de 300 KB com 10 anos | Estimativa: 126 KB de E06, mais 4 KB |

**O teste aberto (E08) é a primeira publicação:** antes dele, conferir `MinFormat`, guardar o save e congelar a ordem dos campos.

## Como saber que deu certo
Dez temporadas com o piloto, em 20 carreiras: nenhuma trava, save abaixo de 300 KB, 30% das mensagens com `Past` da 5ª à 10ª. Uma carreira de E06 aberta em E07 mostra recordes e marcantes dos anos de E06. Quadro vazio por falta de dado: alguma etapa deixou de gravar algo de "Requisitos para o histórico".
