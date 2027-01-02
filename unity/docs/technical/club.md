# Meu clube: desenho técnico

summary: contratos de E06 sobre Career, com obras, patrocinador, conversa do mês, base e peneira, fichas para garotos sem id novo, save formato 6 e arquivos por dono

Regras e números: `design/club.md`. Depende do caixa de E04 (`technical/market.md`) e vem depois de E05 (`technical/cups.md`). Conferido no código em 02/01/2027.

## Visão geral

```mermaid
flowchart LR
    Json[club.json] --> ClubRules
    ClubRules --> Works[Career.Works: levels, one job at a time]
    ClubRules --> Sponsor[Career.Sponsor: offers, demand]
    ClubRules --> Youth[Career.Youth: trial, house, promotion]
    Works -->|percent| Money[Career.Money]
    Works -->|percent, +n| Week[Career.Week and People]
    Sponsor -->|per round| Money
    Youth --> Squads[Career.Squads]
    Works --> Talk[Monthly talk notice]
    Sponsor --> Talk
    Youth --> Talk
```

## Regras
1. As das etapas anteriores. **Sem `club.json`, ou sem mercado, E06 não existe:** menu sem o item, efeitos em 100%.
2. **Efeito de obra só no clube de quem joga.** Os outros 59 têm níveis calculados, nunca salvos. A economia medida em E04 não muda para eles.
3. Cada efeito é **uma função** que devolve um número, chamada em um ponto só.
4. Garoto da base não entra em `State.Players` até subir.

## Dados
`club.json`, chave ausente ou a mais é erro:

```json
{"version":1, "costLevelPercent":[160,120,100],
 "works":{"Stands":{"cost":[300,700,1500],"rounds":[5,8,12]}, "Pitch":{"cost":[120,260,500],"rounds":[2,3,4]},
          "Training":{"cost":[200,450,900],"rounds":[4,6,9]}, "Academy":{"cost":[180,400,800],"rounds":[4,6,9]},
          "Lockers":{"cost":[100,220,400],"rounds":[2,3,4]}},
 "startLevels":[[7,11],[4,7],[1,3]], "aiYearsPerLevel":3, "idleWeekRounds":1,
 "gatePerStands":12, "gateWhileBuilding":-15, "injuryPerPitch":-10, "moralePerLockers":1,
 "drillEveryDays":[0,2,1,1], "trainingConditionLevel":3,
 "sponsorPay":[15,24,36], "sponsorLevelPercent":[200,130,100], "sponsorReputationFrom":20, "sponsorOfferRounds":2,
 "missedPayPercent":50, "boldBoard":-4, "cidaSquad":2,
 "talkEveryRounds":4, "trialAfterRound":6, "trialKids":3, "trialPicks":2, "houseMax":6, "kidAge":[16,18],
 "kidBelow":[10,18], "kidTalent":[8,22], "hintRightPercent":75, "kidWage":1, "kidYears":3, "leaveAge":19,
 "sellHomegrownCrowd":-5}
```

## Contratos públicos

```csharp
// SeasonTypes.cs, T025-P1. Saved.
public enum Work { Stands, Pitch, Training, Academy, Lockers }
public enum SponsorKind { Calm, Goal, Bold }
public enum Demand { None, PositionByRound10, ThreeWinsInARow, TwentyGoalsByRound12, AttackAtHome, HomegrownFive, NoRedFiveRounds, CupPhaseOne }
public sealed class ClubBook {                  // one for each club the user has coached
    public int ClubId;  public int[] Levels;    // by Work, 0..3
    public int Building;                        // Work + 1; 0 = nothing
    public int RoundsLeft, Owed;  public bool Stopped;
    public int Delivered;                       // date of the last delivery; 0 = none
    public List<Plaque> Plaques;
}
public sealed class Plaque { public Work Work; public int Level, Year; }
public sealed class SponsorDeal { public int Brand, PerRound, Target, Progress, LastYear; public SponsorKind Kind; public Demand Demand; public bool Met, Failed; }
public sealed class Youngster { public int PlayerId, Growth, Talent, BornYear; public int Hint; public string Name; }   // Hint 0..2, what Tião says
// Youngster also has Bonus (growth points owed, paid at the turn); CareerState also has Candidates (the trial of the week)
public sealed class CareerState {               // added at the end
    public List<ClubBook> Books;  public SponsorDeal Sponsor;  public List<SponsorDeal> SponsorOffers;  public int OffersUntilRound;
    public List<Youngster> House;  public int TrialYear;   // last year with the trial done
}
public sealed class PlayerState { public bool Homegrown, Debuted; }
public sealed class RoundReport { public int Sponsor; public Work? Opened; public int DebutId; }   // DebutId -1 when none

// Career.Works.cs, T025-P2
public int WorkLevel(int clubId, Work work);    // the book, or worked out from division, strength and year
public int WorkCost(Work work);                 // of the next level; 0 at the top
public MarketResult StartWork(Work work);       // refusals in Portuguese; half is paid now
public ClubBook Book { get; }                   // the user's club
internal void TickWorks(RoundReport report);    // CloseRound of the league, after PayRound
internal int GatePercent(int clubId);           // 100 for everyone but the user's club
internal int InjuryPercent(Fixture fixture, int clubId);
internal int DrillBonusToday();  internal int ConditionBonus();  internal int MoraleBonus();

// Career.Sponsor.cs, T025-P2
public static IReadOnlyList<Brand> Brands { get; }          // 8: name, art name, code only
public MarketResult SignSponsor(int index);
public (int Done, int Target, string Text) SponsorProgress { get; }
public static string DemandText(Demand demand, int target);   // for the offer cards
internal void TickSponsor(Fixture fixture, FriendlyMatch match, RoundReport report);
internal void OfferSponsors();

// Career.Youth.cs, T025-P3
public IReadOnlyList<Youngster> Trial { get; }  // who came this year; empty out of the week or once done
public void CloseTrial(IReadOnlyList<int> keep, IReadOnlyList<int> release);   // ids; at most 2, and the house up to 6
public MarketResult Promote(int playerId);
public int StrengthOfKid(Youngster kid);
internal void GrowHouse();                      // TurnYear; who is 19 leaves or goes up
internal int DebutIn(FriendlyMatch match);      // homegrown, first time on the pitch

// Career.Talk.cs, T025-P2
public enum TalkTopic { None, Sponsor, WorkDone, Trial, ChooseWork, SpareCash }
public TalkTopic Talk { get; }                  // what the board wants to talk about today
```

`SeasonContent.Parse` ganha o oitavo parâmetro opcional, `string clubJson = null`. T025-P1 cria tudo com resposta neutra.

### Ganchos
| Onde | Chamada | Dono |
|---|---|---|
| Bilheteria, em `Career.Money.cs` | `* GatePercent(club) / 100` | T025-P2 |
| `PlanFor`, em `Career.Week.cs` | `InjuryBps * InjuryPercent / 100` para quem joga, em casa | T025-P2 |
| `TrainDay` | `DrillBonusToday` no foco tático; `ConditionBonus` em dia sem jogo | T025-P2 |
| `MoraleTargetFor`, em `Career.Promises.cs` | `+ MoraleBonus()` | T025-P2 |
| `CloseRound` da liga | `PayRound`, `TickWorks`, `TickSponsor`, e `DebutIn` antes de aplicar a partida | T025-P2 |
| `TurnYear`, em `Career.Growth.cs` | `GrowHouse` depois da evolução | T025-P3 |
| `AcceptOffer`, `SackUser` | Patrocínio e casa ficam no clube antigo e somem do estado; o livro dele fica | T025-P2 |
| `TraitOf`, em `SeasonContent` | Id fora das divisões e da reserva: sorteio pelo id, sem exceção | T025-P1 |

## Garoto sem id novo
O motor, as folhas de sprite e o save dependem de ids de `friendly.json`. E04 já reaproveita a ficha de quem se aposenta. Na base não há ficha livre, e a saída é **emprestar a de jogadores de ligas de longe**: os clubes `ext-` de `coreal`, `franconia`, `germania`, `iberia`, `japonia`, `lusitana`, `marroca`, `senegala` e `zelandia`. São 39 clubes e 702 jogadores nas escalações dos dados.

- **Nunca** usar `argental`, `paraqui`, `uruvia`, `mexara` e `estadana`: são os adversários da Taça do Condor (E07). O mesmo id em dois times quebra `MatchState.Performances`.
- `friendly.json` não diz o país. A lista sai do `slug`, e o teste confere que nenhum id serve aos dois usos.
- Escolha: posição sorteada pela carência do elenco, depois o id ainda sem uso cuja força com `Growth` chega mais perto da desejada. `Growth` fica entre -40 e +40.
- Ao subir, vira `PlayerState` com `Generation = 1`, `Name`, `BornYear`, `Growth`, `Talent` e `Homegrown`, inserido em ordem de id, por `Move` com `DealKind.Newcomer`.
- Garoto dispensado da peneira devolve a ficha. `Name` segue a regra de E04: primeiro nome de um, sobrenome de outro.

## Regras de detalhe
- **Nível dos outros:** soma sorteada na faixa da divisão pela posição na força, mais 1 a cada 3 anos desde 2027, distribuída pela seed com o id do clube. Quando quem joga assume, o livro nasce com esses números e daí em diante é salvo.
- **Prazo da obra:** conta uma rodada por rodada da liga, e uma por segunda-feira fora dela. Entrega cobra a outra metade; sem caixa, `Stopped`, e tenta de novo a cada rodada.
- **Inauguração:** `RoundReport.Opened` no jogo, ou aviso `obra-pronta` fora dele. A cena aparece na próxima visita a "Meu clube", por `Plaque` ainda não vista na sessão.
- **Patrocínio:** 3 propostas no primeiro dia do ano, uma de cada tipo, marcas diferentes. Exigência sorteada entre as possíveis: `HomegrownFive` só com alguém da casa no elenco ou na base, `CupPhaseOne` só se a copa ainda vem. Sem resposta em 2 rodadas, as propostas vão embora, e outras chegam na conversa seguinte.
- **Exigência por tipo:** "com meta" sorteia entre posição, ataque em casa, base, sem vermelho e copa; "ousado", entre 3 vitórias, 20 gols e posição. A copa da exigência é a Copa Nacional.
- **Avisos:** `conversa-mes` e `obra-pronta` vêm da tabela de `design/club.md`. A conversa é postada no fechamento da rodada e para o avanço no dia seguinte.
- **Recados:** os 20 saem do sorteio sem `club.json` (`"club": true` em `events.json`). `Works` mexe nas rodadas que faltam (mínimo 1); `Youth` soma em `Youngster.Bonus`, pago na virada.
- **Conversa do mês:** ao fechar as rodadas 4, 8, 12 e 16, `PostNotice("conversa-mes")` se `Talk` não for `None`. Ela para o avanço, como `alerta`. No primeiro dia do ano vem a do patrocínio. São 5 por ano.
- **Peneira:** de quando a rodada 6 fecha até a 7. Candidatos saem da seed do ano e do clube: recarregar não muda ninguém. Não escolher é mandar todos embora.
- **Estreia:** só em jogo oficial de quem joga. `Debuted` marca para sempre.

## Sementes
| Uso | tag | purpose | id |
|---|---|---|---|
| Níveis dos clubes | 45 | 1 | clubId |
| Patrocinadores do ano | 45 | 2 | clubId |
| Peneira: quantos, posição, força, talento, comentário, nome | 45 | 3 | clubId |
| Evolução da casa | 45 | 4 | playerId |

## Save
Formato **6**, sem leitura do 5: saves antigos não precisam abrir (decisão de 02/01/2027). Um livro tem cerca de 40 bytes; a casa, até 6 x 50. Menos de 2 KB ao todo.

## Telas
```csharp
public sealed class ClubView : CareerScreen { public ClubView(App app, TalkTopic topic = TalkTopic.None); }   // T027-P1
public sealed class StadiumScene : VisualElement { public StadiumScene(App app, int clubId); }                // T027-P1
public static class SponsorWindow { public static void Open(App app, VisualElement root, Action closed); }    // T027-P2
public sealed class OpeningScene : ScreenView { public OpeningScene(App app, Work work, Action then); }       // T027-P2
public static class PlaqueWindow { public static void Open(App app, VisualElement root); }                    // T027-P2
public sealed class TrialView : ScreenView { public TrialView(App app, Action then); }                        // T027-P3
public static class DebutBanner { public static void Show(App app, VisualElement root, int playerId); }       // T027-P3
```

## Ferramenta
`--club --years 20 --seeds 20 --level 3 --pilot careful`. Pilotos: `careful` (arquibancada, treino, base; patrocínio com meta), `builder` (sempre obra), `buyer` (nunca). Imprime as medidas de `design/club.md` e refaz as de `market.md` com E06 ligado.

## Testes
`Season/WorksTests.cs`, `SponsorTests.cs`, `YouthTests.cs`. Os que seguram tudo: E05 idêntico sem o arquivo; 20 anos sem id em dois lugares; mudar de clube e voltar acha os mesmos níveis.

## Não confirmado
- O dinheiro de E04 ainda não foi medido com negócios. Os custos de obra saem de `design/club.md` e podem precisar de um fator único: `costLevelPercent`.
- Folhas de sprite para garotos no vestiário usam o jogador adulto. Só a cena do clube e a peneira têm os `kid-`.
