# Mercado: desenho técnico

summary: contratos de E04 sobre Career, com elenco no estado, caixa por rodada, contratos, negociação sem espera, máquina no mercado, evolução e fichas reaproveitadas, sementes, save formato 4 e arquivos por dono

Regras e números: `design/market.md`. Base: `technical/season.md` e `technical/tactics.md`. Tudo **acrescenta**, com uma troca interna: quem pergunta pelo elenco deixa de usar `Content.Squad` e usa `Career.Squad`.

## Visão geral

```mermaid
flowchart LR
    Json[market.json] --> MarketRules
    MarketRules --> Math[MarketMath: pure functions]
    State[CareerState: club, wage, contract, growth] <--> Career
    Math --> Market[Career.Market: the user's deals]
    Math --> Ai[Career.MarketAi: the other 59 clubs]
    Market --> Move[Career.Squads.Move]
    Ai --> Move
    Move --> State
    Money[Career.Money] --> State
    Growth[Career.Growth] --> State
    Career --> Screens
    Career --> Balance[Balance --market]
```

## Regras
1. As de `season.md` e `tactics.md`.
2. **Um caminho para mudar de clube:** `Career.Move`. Compra, venda, empréstimo, volta, dispensa, fim de contrato e garoto novo passam por ele, e é ele que garante 18 a 30 jogadores e 2 goleiros.
3. **Dinheiro em `int`, em mil reais.** O maior caixa possível fica abaixo de 1 milhão (R$ 1 bilhão); a soma usa `checked`.
4. `MarketMath` só tem funções puras: recebe números e devolve número e motivo. A tela, a máquina e a ferramenta chamam as mesmas.
5. Sem `market.json`, não há mercado: caixa zero, `MarketOpen` falso, elencos de origem. E03 continua passando igual.

## Arquivos
| Arquivo | Dono |
|---|---|
| `Core/Season/SeasonTypes.cs`, `SeasonContent.cs`, `Career.cs`, `SaveCodec.cs`, `Career.Squads.cs`, `MarketMath.cs`, e vazios `Career.Money.cs`, `Career.Market.cs`, `Career.MarketAi.cs`, `Career.Growth.cs`; troca de `Content.Squad` em todo lugar; `market.json`; `events.py` | T017-P1 |
| `Career.Money.cs`, `Career.Rounds.cs` | T017-P2 |
| `Career.Growth.cs`, `Career.YearEnd.cs`, `Career.People.cs` | T017-P3 |
| `Career.Market.cs` | T018-P1 |
| `Career.MarketAi.cs` | T018-P2 |
| `Career.Inbox.cs`, `InboxRules.cs`, `events.json`, `tools/dotnet/Balance/**` | T018-P3 |
| Telas | T019, no plano |

## Elenco no estado
- `PlayerState.ClubId` diz onde joga. -1 é livre. `State.Players` continua ordenado por id e passa a ter quem está nas três divisões, os livres e os emprestados.
- `Career.Squad(clubId)` devolve ids em ordem crescente, de um índice refeito a cada `Move` e em `Resume`. Mesma ordem de hoje para elenco sem mudança: a temporada de E03 sem nenhum negócio dá os mesmos placares.
- `Content.Squad` continua existindo para o começo, para clube da reserva e para o `EnrolClubs` de quem sobe.
- **Trocar:** `Career.Inbox.cs`, `Career.People.cs`, `Career.YearEnd.cs`, `Career.History.cs`, `Career.Rounds.cs`, `InboxRules.cs`, `Game/Career/SquadView.cs`, `tools/dotnet/Balance/Program.cs` e testes que trocam de elenco. Hoje são 27 chamadas; `grep "Content.Squad"` no fim deve achar só `Career.Squads.cs` e testes do conteúdo.
- **`Club.Strength` é do elenco de origem.** Ordem de força, favoritismo, propostas e o relatório de E03 passam a usar `Career.Strength(clubId)`: média dos 11 de `AutoLineup` na formação padrão, sem condição, guardada até o próximo `Move` daquele clube.

### Virada de divisão
1. Emprestados voltam ao dono.
2. Quem cai da Série C para a reserva leva só os jogadores que ainda são de lá. O `PlayerState` deles sai do estado. Comprados de outros clubes que estavam nele viram livres.
3. Quem sobe da reserva traz `Content.Squad` menos quem já está no estado com outro clube. Abaixo de 18, completa com livres, do mais forte ao mais fraco, goleiro primeiro se faltar.

## Evolução e ficha reaproveitada
- `Growth` (-40 a +40) soma em todos os atributos, limitado a 1 a 99. `SyncData` escreve na cópia `Data` um vetor novo de atributos e a `Strength` natural, só quando `Growth` mudou. `Content.Base` nunca muda.
- Quem se aposenta dá a ficha a um garoto: mesmo `Id`, `Generation` mais 1, `BornYear` novo, `Growth` que o deixa 8 a 14 abaixo, `Talent` de 10 a 20. Nome: o primeiro nome de um jogador dos dados com o sobrenome de outro, sorteados, sem repetir quem está no estado. Fica no mesmo estilo inventado dos outros e dispensa lista nova. Número de camisa livre.
- **Motivo:** o motor, as folhas de sprite e o save dependem de ids que existem em `friendly.json`. Um id novo pediria jogador fora dos dados em todo lugar.
- **Consequência:** nome e rosto não saem mais só do id. `Career.NameOf(id)` e `Career.LookOf(id)` (`id * 31 + Generation`) são o caminho; a cópia `Data` já leva o nome novo. Recortes, recordes e `SeasonRecord` guardam o **nome** como texto a partir do formato 4.
- Idade: `Career.Age(id)`, com `BornYear` quando `Generation > 0`, senão `Content.BirthYear`.

## Contratos públicos
```csharp
// SeasonTypes.cs, T017-P1. Saved.
public sealed class PlayerState {       // added at the end
    public int ClubId;                  // where he plays; -1 free
    public int OwnerId;                 // loan: who owns him; otherwise = ClubId
    public int Wage;                    // thousand per round, whole; a loan is split in two
    public int ContractYear;            // last season of the contract
    public int Growth, Talent;          // Talent: most Growth he can reach
    public int Generation, BornYear;    // 0, 0 for who is in the data
    public string Name;                 // null unless Generation > 0
    public int Joined, PaidPrice;       // date of the last move and what the club paid; 0 at the start
}
public sealed class ClubState { public int Cash; public int TvPlus; public int NextSearch; }   // added; TvPlus free for E06
public sealed class CareerState {       // added at the end
    public MoneyLine LastRound;  public int RoundsInRed;
    public List<Bid> Bids;              // for the user's players, open
    public List<ClosedDoor> Doors;      // who does not talk until a date
    public List<Listing> Listings;      // the user's players for sale
    public List<Deal> Deals;            // of this season, newest last, at most 200
    public int NextBidId;  public bool MarketOn;
}
public sealed class MoneyLine { public int Tv, Gate, WinBonus, Wages, Other; }
public sealed class Bid { public int Id, PlayerId, ClubId, Price, Created, Deadline; public bool Raised, Loan; }
public sealed class ClosedDoor { public int PlayerId, Until; }
public sealed class Listing { public int PlayerId, Since; }
public sealed class Deal { public int Date, PlayerId, From, To, Price; public DealKind Kind; }
public enum DealKind { Transfer, Loan, LoanEnd, Free, Release, Renewal, ContractEnd, Retired, Newcomer }

// Career.Squads.cs, T017-P1
public IReadOnlyList<int> Squad(int clubId);            // ascending
public IReadOnlyList<int> FreeAgents { get; }
public int ClubOf(int playerId);  public int Strength(int clubId);  public int StrengthOf(int playerId);
public string NameOf(int playerId);  public int LookOf(int playerId);  public int Age(int playerId);
internal MoveCheck CanMove(int playerId, int toClub);   // limits of both squads
internal void Move(int playerId, int toClub, DealKind kind, int price);   // throws if CanMove refuses

// Career.Money.cs, T017-P2
public int Cash { get; }                                // the user's club
public int WageBill(int clubId);  public int MaxWageBill(int clubId);  public int ExpectedIncome(int clubId);
internal void PayRound(IReadOnlyList<Fixture> played);  // CloseRound, after the scores, before confidence
internal void PayYearEnd();                             // prizes, in CloseSeason
internal void Spend(int clubId, int amount);            // negative = receives
internal void StartMoney();                             // 6 rounds of wages

// Career.Growth.cs, T017-P3
public IReadOnlyList<YearChange> YearChanges { get; }   // the user's club, after StartNextSeason, until the first match; not saved
public GrowthHint HintOf(int playerId);
internal void StartContracts();                         // Start: contract years, wages, talent
internal void TurnYear();                               // StartNextSeason: loans back, contracts, growth, retirement, newcomers
public enum GrowthHint { Growing, Peak, Falling }
public sealed class YearChange { public int PlayerId, Before, After; public string Name; public YearChangeKind Kind; }
public enum YearChangeKind { Grew, Fell, Retired, Arrived, Left }

// MarketMath.cs, T017-P1 with the signatures, bodies and tests
public static class MarketMath {
    public static int Wage(MarketRules r, int strength, int level);
    public static int Value(MarketRules r, int strength, int age, bool lastYear);
    public static int Asking(MarketRules r, int value, bool starterThere, bool benchedThere);
    public static int AcceptPercent(MarketRules r, PriceOffer offer, int surplusThere);
    public static PlayerAnswer Answer(MarketRules r, PlayerView view, WageOffer offer);   // no draw
}
public enum PriceOffer { Bargain, Fair, Irresistible }
public enum WageOffer { Fair, Raise, Promise }
public sealed class PlayerView { public int LevelNow, LevelNew, Reputation, Morale, BetterAtPosition; public bool ClearStarter; }
public sealed class PlayerAnswer { public bool Yes; public int Score; public IReadOnlyList<(string Reason, int Points)> Reasons; }   // Portuguese, biggest first

// Career.Market.cs, T018-P1
public WindowInfo Window { get; }                       // Open, DaysLeft, NextOpens
public IReadOnlyList<MarketRow> Search(MarketFilter filter);          // by strength, then id; at most 200
public Negotiation Open(int playerId, bool loan);       // null with Refusal filled when not possible
public IReadOnlyList<Bid> OpenBids { get; }
public MarketResult AnswerBid(int bidId, BidAnswer answer);
public MarketResult List(int playerId, bool on);
public MarketResult Release(int playerId);              // ReleaseCost before, to confirm
public int ReleaseCost(int playerId);
public MarketResult Renew(int playerId, bool longer);
public enum BidAnswer { Accept, Refuse, AskMore }
public sealed class MarketResult { public bool Ok; public string Message; }   // Portuguese, always filled
public sealed class WindowInfo { public bool Open; public int DaysLeft, NextOpens; }
public sealed class MarketFilter { public Position? Position; public int MaxPrice, MinAge, MaxAge; public bool Affordable, FreeOnly, LoanOnly; public MarketSort Sort; }
public enum MarketSort { Strength, Price, Age, Name }
public sealed class MarketRow { public int PlayerId, ClubId, Strength, Age, Asking, Wage; public GrowthHint Hint; public bool DoorClosed; }
public sealed class Negotiation {
    public int PlayerId, FromClub, Asking, Price, Wage, Years; public bool Loan, Free;
    public int PricePercent(PriceOffer offer);  public int PriceOf(PriceOffer offer);
    public MarketResult ProposePrice(PriceOffer offer);      // once; a refusal closes the door
    public PlayerAnswer PreviewAnswer(WageOffer offer);
    public MarketResult ProposeWage(WageOffer offer);        // once; a refusal closes the door
    public MarketCost Cost { get; }                          // cash and wage bill after
    public MarketResult Sign();                              // checks everything again, then Move
}
public sealed class MarketCost { public int CashAfter, WageBillAfter, WageLimit; public bool Fits; }

// Career.MarketAi.cs, T018-P2
internal void RunMarketDay();                            // AdvanceDay, after TrainDay, before RunInboxDay
internal void RescueSquads();                            // below 18 or 2 goalkeepers: frees sign at once
internal IReadOnlyList<Bid> RescueBids(int count);       // three rounds in the red: the three best offers
```

`SeasonContent.Parse` ganha um sexto parâmetro opcional, `string marketJson = null`.

`Negotiation` é um objeto de tela: não vai ao save. Fechar o jogo no meio perde só a conversa; porta fechada já foi salva em `Doors`.

### Ganchos nos arquivos que já existem
| Onde | Chamada |
|---|---|
| `Career.Start` | `StartContracts`, `StartMoney`, depois de `ResetPeople` |
| `AdvanceDay` | `RunMarketDay` depois de `TrainDay`; prazo de `Bids` vencido é recusa, com aviso |
| `CloseRound` | `PayRound` depois dos placares; três rodadas no vermelho chamam `RescueBids` |
| `CloseSeason` | `PayYearEnd` |
| `StartNextSeason` | `TurnYear` **antes** de montar as divisões novas, e `RescueSquads` depois |
| `SackUser`, `AcceptOffer` | `Bids`, `Listings` e `Doors` esvaziam; o caixa fica com o clube |
| `AdvanceStop` | Não ganha valor: proposta recebida é `Decision`, e `OpenBids` diz qual |
| `SetLineup`, `Move` | Quem sai do clube deixa a vaga com `PlayerId` -1; `CheckLineup` já acusa "Há uma vaga sem jogador." |

## Sementes
| Uso | tag | purpose | id | minute |
|---|---|---|---|---|
| Anos de contrato e talento no começo | 43 | 1 | playerId | |
| Evolução e aposentadoria | 43 | 2 | playerId | |
| Garoto novo: idade, força, nome | 43 | 3 | playerId | |
| Resposta do clube ao preço | 43 | 4 | playerId | ficha |
| Propostas por jogadores de quem joga | 43 | 5 | clubId | |
| Dia de mercado da máquina | 43 | 6 | clubId | |
| "Mais 15%" | 43 | 7 | bid id | |

A data entra em todas. Recarregar e propor de novo no mesmo dia dá a mesma resposta: não adianta tentar outra vez. Esperar um dia pode mudar.

## Save
Formato **4**. Por jogador, 14 bytes a mais (o nome só existe nos garotos novos): perto de 1.450 jogadores x 46 = 67 KB. Com jogos e o resto, **perto de 95 KB**. O teto do teste sobe de 100 para **150 KB**. Se houver versão publicada com formato 3, lê e completa com `StartContracts` e `StartMoney`.

## Tempo
Um dia de mercado: 59 clubes, e 4% procuram. Uma procura passa por 1.450 jogadores com contas de inteiro. Orçamento: 2 ms por dia no PC e 20 ms no navegador. Forças por clube ficam guardadas até o próximo `Move`. T018-P2 mede 365 dias.

## Ferramenta: modo de mercado
```
dotnet run -c Release --project tools/dotnet/Balance -- --market --years 10 --seeds 20 --level 3 --pilot careful
```
Pilotos: `careful` (compra quem mais melhora os 11 por mil reais, renova os titulares), `careless` (sorteia), `flipper` (só pechincha e põe à venda). Imprime as medidas de `design/market.md` com `OK` ou `FORA` e sai com 1 se algo ficou fora. Uma seed de 10 anos são 5.700 partidas, perto de 3 s por piloto.

## Testes
`Season/SquadsTests.cs`, `MarketMathTests.cs`, `MoneyTests.cs`, `GrowthTests.cs`, `MarketTests.cs`, `MarketAiTests.cs`. Os que seguram tudo: 10 anos sem ninguém fora de 18 a 30 e com 2 goleiros; cada id em um clube só, todo dia; soma dos caixas igual a entradas menos saídas; duas carreiras iguais byte a byte; salvar e abrir todo dia não muda nada.

## Não confirmado
- A conta de dinheiro foi feita no papel, com os elencos de hoje e sem negócios. A faixa de caixa negativo só se sabe com 10 anos simulados.
- Tempo no navegador com 1.450 jogadores na busca.
