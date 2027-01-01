# Planning the tests

Checked on 2026-12-29. The table of kinds, the questions and the example are guidance of this set; the sources are at the end.

## Contents
- Research questions
- Patterns worth following
- Which kind of test for what
- Who does what and where it is written
- Speed, covers and task
- Example
- Sources

## Research questions

One `game-researcher` per question, all in the same message. Skip what an earlier `test-plan.md` already answers and still holds.

1. **The project:** which tests exist, how they are named, where they live, how they run, what has no test? The project's pattern wins over the ones below.
2. **The engine:** what does this version offer for testing, in the official documentation?
3. **The genre:** what do players of 3 similar games report as defects, in reviews, forums and patch notes?
4. **The subject of this version:** how is it usually tested (saving, network, controller, translation)?

Each answer comes with its source. What was not found is written as not found.

## Patterns worth following

| Pattern | In practice |
|---|---|
| **Arrange, Act, Assert** | Prepare, do one thing, check. One action per test |
| **Name in three parts** | `Sell_FrozenTower_ReturnsHalf`: what, situation, result |
| **Given, when, then** | For acceptance criteria and live cases, readable by anyone |
| **Pyramid** | Many small and fast tests, few that open a scene, very few of the whole game |
| **Risk first** | Chance of breaking times damage to the player. High risk is tested first and repeated before publishing |
| **Entry and exit** | What must be ready to start testing, and what decides that it is over. Here: it compiles, and a round passed |
| **Regression** | What worked is tested again after a change. Automate it as the game grows |
| **Mission with a time limit** | For exploring, `cases.md` |

An example at scale: Rare built *Sea of Thieves* with automated gameplay tests from the start, mixing unit, integration and "actor" tests, in between the two. For a small game the idea is useful, not the quantity.

## Which kind of test for what

| What | Type | Reason |
|---|---|---|
| Damage, price, economy, saving, every repaired rule | `automatic` | It has one right answer |
| Full flow, screens, restart, integration between systems | `live`, by `ai` | It needs the game running |
| Feel, sound, readability, controller | `live`, by `human` | Only a person perceives it |
| Is it fun, is it clear, is it too hard | `playtest`, by `players` | It takes someone who never saw the game |
| Frame rate | `live`, with `code-performance` | Measured on the weakest machine promised |
| PC variety: NVIDIA, AMD and integrated video, ultrawide, two monitors, alt-tab, user folder with an accent | `live`, by `human` or `players` | It only appears on other people's machines. Ask friends which one they have |

## Who does what and where it is written

| Who (`Who`) | Does | Written in (`Where`) |
|---|---|---|
| `programmer` | `game-programmer` writes the automated test together with the code | The test file |
| `ai` | `game-tester`, in the open editor or development build | The round, `rounds/` |
| `human` | The user, guided by the round or with F8 | The round and `fixes/` |
| `players` | People from outside, with `gd-playtest` | `docs/design/playtests/` |

`When`: `commit` (automated, at each wave), or the kinds of round: `smoke`, `feature`, `regression`, `explore`, `release`. More than one, separated by commas.

## Speed, covers and task

The last three columns save time later:

- **`Speed`:** `slow` for whatever runs the game, the interface or a screen: every `live` test, and automated ones in PlayMode or Functional Tests. `fast` for the automated test that does not open the game and takes under 2 seconds. `check-plan` rejects a live test marked `fast`.
- **`Covers`:** the paths that can break this test, separated by commas, such as `Assets/Scripts/Economy, Assets/Prefabs/Shop.prefab`. A folder counts whole. Empty means the whole game: the test repeats after any change, so fill it in for slow ones. A `high` risk live test only escapes the wait if it says what it covers. In doubt, include the folder: forgetting one hides a defect until the end of the milestone.
- **`Task`:** the task that must deliver it, such as `T012`. Empty when it belongs to the version as a whole.

Before marking a test as slow, try to make it fast: test the rule outside the scene, accelerate time, start from a prepared save.

## Example

```markdown
| Test | What | Risk | Type | Who | When | How | Expected | Where | Speed | Covers | Task |
|---|---|---|---|---|---|---|---|---|---|---|---|
| V1 | Selling price | high | automatic | programmer | commit | Sell for 100, 0 and frozen | 50, 0 and 25 | Tests/EditMode/WalletTests.cs | fast | | T004 |
| V2 | Selling during the wave | high | live | ai | regression, release | Wave 3, sell the tower while it shoots | Coins go up once, no error in the log | Round | slow | Assets/Scripts/Economy, Assets/Scripts/Towers | T004 |
| V3 | Sound of the sale | low | live | human | feature | Sell 5 towers in a row with sound | Each sale is heard, without distortion | Round | slow | Assets/Audio | |
| V4 | Is the shop clear? | medium | playtest | players | release | 5 new people buy their first tower | 4 of 5 without help | docs/design/playtests/ | | | |
```

Ten to twenty lines serve a small game. A plan nobody executes is worse than a short one.

## Sources
- https://learn.microsoft.com/dotnet/core/testing/unit-testing-best-practices
- https://unity.com/how-to/testing-and-quality-assurance-tips-unity-projects
- https://astqb.org/5-1-test-planning/ (ISTQB: test plan, risk, entry and exit criteria, pyramid)
- https://gdcvault.com/play/1026366/Automated-Testing-of-Gameplay-Features (Rare, 2019)
