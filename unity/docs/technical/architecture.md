# Arquitetura da versão Unity

summary: camadas, pastas, contratos entre motor e jogo, folha de sprites e regra de resultado repetível; a temporada está em season.md

Unity 6000.7 LTS (Unity 6.7), C# 9. Alvos: Windows, Linux e navegador (WebGL, uma thread só).

## Camadas

| Camada | Pasta | Assembly | Pode usar |
|---|---|---|---|
| Motor | `Assets/UaiFoot/Core/` | `UaiFoot.Core` (`noEngineReferences`) | Só .NET e Newtonsoft.Json |
| Jogo | `Assets/UaiFoot/Game/` | `UaiFoot.Game` | Core, UnityEngine, UI Toolkit |
| Editor | `Assets/UaiFoot/Editor/` | `UaiFoot.Editor` | Tudo |
| Testes | `Assets/UaiFoot/Tests/EditMode/` | `UaiFoot.Core.Tests` | Core e NUnit |

Fora de `Assets/`: `tools/dotnet/` (roda os mesmos testes do motor com `dotnet test`, sem a Unity), `tools/parity-export/` (crate Rust que gera os dados e os gabaritos), `art/` (fontes dos sprites).

## Regras do motor

1. **Resultado repetível:** mesma entrada e seed, mesmos eventos, placar e notas. Os gabaritos em `Assets/UaiFoot/Tests/EditMode/Golden/` vieram do Rust e hoje servem para acusar mudança sem querer. Mudou a regra de propósito: refazer o gabarito a partir do C# e dizer o motivo no commit.
2. Sem `float`/`double`, relógio, thread, `System.Random` nem ordem de `Dictionary`/`HashSet` que apareça no resultado (usar `SortedDictionary` ou lista ordenada por ID).
3. Nas contas que vieram do Rust, mesmas larguras de inteiro. Divisão trunca igual; `saturating_*`, `wrapping_*` e `as u8` são escritos à mão.
4. Nomes em inglês no código; textos do jogador em português. Comentário só para o motivo.
5. Arquivo que veio do Rust diz no topo de qual arquivo. O que nasceu aqui não precisa.

## Contratos do motor (namespace `UaiFoot.Core`)

O jogo só enxerga isto. IDs são `int`. `side`: 0 mandante, 1 visitante.

```csharp
public sealed class FriendlyData {
    public static FriendlyData Parse(string json);
    public IReadOnlyList<Club> Clubs { get; }            // ordered by Id
    public Club GetClub(int id);
    public Player GetPlayer(int id);
}
public sealed class Club {
    public int Id; public string Slug, Name, State, CoachName, StadiumName;
    public string PrimaryColor, SecondaryColor;          // "#rrggbb"
    public IReadOnlyList<Kit> Kits;                      // Kit { Shirt, Shorts, Socks } "#rrggbb"
    public int Strength;                                 // 0..100, mean strength of the default eleven
    public Lineup DefaultLineup;
}
public sealed class Player { public int Id; public string Name; public Position NaturalPosition; public int ShirtNumber; public int Strength; }
public enum Position { /* same order as the Rust enum: Gol, Zag, Ld, Le... */ }
public enum Posture { /* same five as Rust, same order */ }
public sealed class Lineup { int ClubId; string Formation; Posture Posture; IReadOnlyList<Starter> Starters; IReadOnlyList<int> Bench; }
public readonly struct Starter { int PlayerId; Position Position; int Row; int Col; }  // tactical grid cell; Row 0 nearest own goal, Col 0 attacker's left; -1,-1 for the goalkeeper

public sealed class FriendlyMatch {
    public FriendlyMatch(FriendlyData data, int homeClubId, int awayClubId, ulong seed, int userSide = -1, bool knockout = false);
    public MatchPhase Phase { get; }  public bool Finished { get; }
    public MatchClock Clock { get; }                     // Minute, Stoppage
    public int Score(int side);  public int[] ShootoutScore { get; }   // null without shootout
    public IReadOnlyList<PitchPlayer> OnPitch(int side); // PlayerId, Position, Row, Col, SentOff never listed
    public IReadOnlyList<int> Bench(int side);
    public TeamStats Stats(int side);                    // PossessionPercent, Shots, OnTarget, Corners, Fouls, Offsides, Yellows, Reds
    public int SubstitutionsUsed(int side);  public int SubstitutionsLimit { get; }
    public int KitIndex(int side);                       // kits that do not clash, same rule as the Rust
    public int PossessionSide { get; }                   // of the last step; -1 in breaks and shootout
    public Posture Posture(int side);  public string Formation(int side);
    public IReadOnlyList<MatchEvent> Step();             // one engine step: a minute, a break or one shootout kick; new events in order
    public IReadOnlyList<MatchEvent> Events { get; }     // all so far
    public CommandResult Substitute(int playerOut, int playerIn);   // user side only
    public CommandResult ChangePosture(Posture posture);
    public CommandResult TeamTalk(TeamTalk talk);        // half time only, once
    public IReadOnlyList<PlayerRating> Ratings();        // after Finished: PlayerId, ClubId, HalfStars (0 = s/n), IsManOfTheMatch, Goals, Assists
}
public readonly struct CommandResult { public bool Ok; public string Reason; public IReadOnlyList<MatchEvent> Events; } // Reason in Portuguese
public readonly struct MatchEvent {
    public MatchEventKind Kind; public int Minute, Stoppage; public int ClubId, PlayerId;
    public int OtherPlayerId;     // who came in, goalkeeper of a shootout kick; -1 if none
    public int Detail;            // shootout outcome, VAR decision, team-talk reaction; see MatchEventKind comments
    public int HomeScore, AwayScore;   // right after the event
    public ShotInfo Shot;         // Origin, Outcome, Deflected; only for Shot, Goal and OwnGoal
}
public enum MatchEventKind { Goal, Assist, Shot, Tackle, Corner, Foul, DifficultSave, OwnGoal, PenaltyAwarded, Offside,
    YellowCard, RedCard, Advantage, MedicalAttention, Injury, PlaysThroughInjury, Substitution, CountdownViolation,
    ThrowInReversed, StaffCard, AssistantInCharge, Walkover, DecisionReviewed, ExtraTimeStarted, ShootoutKick,
    ShootoutEnded, TeamTalkHeard }
public enum MatchPhase { FirstHalf, HalfTime, SecondHalf, ExtraFirstHalf, ExtraHalfTime, ExtraSecondHalf, PenaltyShootout, Finished }
```

Dados: `Assets/UaiFoot/Resources/Data/friendly.json` (TextAsset), gerado pelo `parity-export`.

## Contrato dos sprites

Pixel art vista de lado e de cima, como nos jogos de futebol de 16 bits. Arquivos em `Assets/UaiFoot/Resources/Sprites/`.

- `player.png` e `player.json`: folha única de um jogador, **célula de 32x32**, pés na linha 28 (de cima), centro em x 16. O JSON: `{"cell":32,"pivotX":16,"pivotY":28,"clips":[{"name":"run","dir":"side","row":0,"count":6,"fps":10,"loop":true}]}`. Cada clipe é uma linha, começando na coluna 0.
- `dir`: `side` (olha para a direita; a esquerda é espelhada), `down`, `up`.
- Clipes: `idle`, `run` e `kick` nas três direções; só `side`: `header`, `slide`, `celebrate`, `hurt`, `gk_idle`, `gk_dive`, `gk_hold`.
- **Cores-chave**, trocadas em tempo de execução por jogador (valores exatos, alfa 255):

| Parte | Claro | Médio | Escuro |
|---|---|---|---|
| Camisa | `#ff0000` | `#c00000` | `#800000` |
| Detalhe da camisa (gola, manga) | `#ffff00` | `#c0c000` | `#808000` |
| Calção | `#00ff00` | `#00c000` | `#008000` |
| Meião | `#0000ff` | `#0000c0` | `#000080` |
| Pele | `#ff00ff` | `#c000c0` | `#800080` |
| Cabelo | `#00ffff` | `#00c0c0` | `#008080` |

  Contorno, chuteira, olhos e luvas usam cores fixas, que não podem ser cores-chave.
- `ball.png`: 4 quadros de 8x8. `shadow.png` 16x6, `ball_shadow.png` 6x3, pretos com alfa.
- `pitch.png`: campo inteiro com linhas, 960x600, área de jogo de (48,60) a (912,552) em pixels de cima para baixo. `goal_left.png` e `goal_right.png`: gols com rede, 32x104, a desenhar com a boca na linha de fundo e centro na altura do meio do gol.
- `stands.png`: arquibancada com torcida, 960x56, 2 quadros empilhados (960x112); pessoas com as cores-chave da camisa.
- `flag.png` (bandeirinha, 2 quadros 8x16), `cards.png` (amarelo e vermelho, 8x10 cada), `star.png` 8x8.

16 pixels por unidade, filtro Point, sem compressão. Não há `.meta` feito à mão: `Editor/SpriteImportRules.cs` define a importação pelo caminho.

## Cena e início

`Editor/ProjectSetup.cs` cria a cena `Assets/UaiFoot/Scenes/Main.unity`, põe na lista da build e ajusta o projeto quando ele abre pela primeira vez. Em jogo, `GameBootstrap` monta tudo por código; a cena só tem a câmera.

## Antes da Unity 7

A 6.7 é a última com o Built-in Render Pipeline, que o projeto usa hoje só para desenhar sprites. Trocar para URP e para o pacote Input System antes de subir para a 7.

## Não confirmado

- Nada foi aberto no editor da Unity ainda: aqui só há compilação contra as DLLs e testes do motor fora dela.
