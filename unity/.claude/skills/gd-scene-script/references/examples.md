# Two complete scenes

Same story as the example in `gd-story`: Tomé must lose without the king noticing. The text here is in English only because this file is. In the project it follows `document_output_language`.

## Contents
- S1, played
- S4, watched

## S1, played

```markdown
# S1: The match nobody can win

- tier: medium
- control: mixed
- place: Great hall
- when: 1 morning
- who: Tomé, King Brás
- tension: 2
- minutes: 6
- trigger: enters the hall
- exit: loses the match
- reads:
- writes: first_loss
- status: draft

## Plot

The hall is too bright and too clean. The chair of King Brás is so tall that his feet do not touch the floor, and nobody looks at them. Tomé, who has never been noticed, is called because yesterday's opponent "fell ill". The king plays badly, fast and happily. Losing to him takes work: each good move of Tomé's has to look like a mistake. When he finally loses, the king laughs like a child, and for a second he looks at the board a little longer than he should.

## Beats
| Beat | Player does | Story shows | Lines | Sound | Seconds |
|---|---|---|---|---|---|
| B1 | Walks to the board | Courtiers move away from the chair | S1_KING_010 | Steps echo | 20 |
| B2 | Plays, trying to lose | The king celebrates each move | S1_KING_020, S1_TOME_030 | Pieces on wood | 240 |
| B3 | Chooses how to react to the defeat | The king looks at the board and says nothing | | Laughter that stops | 25 |

## What if the player
| When | Happens |
|---|---|
| fails | Winning by accident: the hall goes silent, and the king asks for a rematch, with no penalty the first time |
| waits | After 20 s the king drums his fingers. After 40 s he moves a piece of Tomé's himself |
| explores | The courtiers whisper about who won yesterday. Optional |
| leaves | The guard closes the door until the end of the match |
| skips | The match counts as lost and first_loss is written |
| reloads | Comes back at the start of the match |

## Knowledge
| Fact | Learned by | Used by |
|---|---|---|
| F2 | Tomé, Player | |

## Map
| Mark | Kind | X | Y | W | H | Note |
|---|---|---|---|---|---|---|
| Door | start | 10 | 80 | | | |
| Corridor | path | 45 | 75 | | | |
| Board | exit | 50 | 40 | | | |
| Call | trigger | 30 | 55 | 40 | 15 | The king speaks for the first time |
| King | person | 50 | 25 | | | |
```

## S4, watched

```markdown
# S4: He already knew

- tier: special
- control: watch
- place: Great hall
- when: 6 night
- who: Tomé, King Brás
- tension: 5
- minutes: 0.5
- trigger: finishes S3
- exit: the king pushes the board to Tomé
- reads: first_loss
- writes: truth_told
- status: draft

## Plot

The hall is empty, with one candle. ...

## Beats
| Beat | Player does | Story shows | Lines | Sound | Seconds |
|---|---|---|---|---|---|
| B1 | | The king puts the pieces back in the position of the first match | S4_KING_010 | One piece at a time | 14 |
| B2 | | Tomé sees his own mistake on the board | S4_TOME_020 | Silence | 16 |

## What if the player
| When | Happens |
|---|---|
| skips | truth_told is written, and the board stays in the position of the first match |

## Knowledge
| Fact | Learned by | Used by |
|---|---|---|
| F1 | Tomé, Player | King Brás |
```
