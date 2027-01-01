# Writing the cases

General guidance. Session-based testing is an established method: one mission per session, a time limit and a written record. Sources: https://en.wikipedia.org/wiki/Session-based_testing and Jonathan Bach's article, https://www.ida.liu.se/~TDDD04/labs/2019/exploratory_testing/stqe-sbtm.pdf

## Contents
- A good case
- Try to break it
- By genre
- Exploration round
- Test commands inside the game
- When to automate

## A good case

One action, one expected result that can be seen, and the starting point.

- Weak: "test the shop".
- Strong: "With 30 coins, buy the 50 tower. Expected: refused, coins still 30, message visible."

## Try to break it

Two commands at once. Zero and maximum. The same button ten times. Pausing, minimizing and unplugging the controller in the middle of the action. The target that dies during the shot. Closing the game while it saves. Restarting right after losing. Changing language and resolution during the match. Playing for 30 minutes without closing.

## By genre

| Genre | Do not forget |
|---|---|
| Tower defense | Selling during the wave, enemy in two ranges, last enemy and last life together, accelerated time |
| Platform | Jump at the edge, holding the button on landing, corner, moving platform, checkpoint |
| Roguelike | Same seed twice, dying in the first room, item combinations, saving mid-run |
| Puzzle | Undo to the beginning, impossible state, solving in an unexpected way |
| RPG, story | Refusing the quest, speaking out of order, full inventory, old save |
| Shooter | Reloading and switching weapons, dying while shooting, wall between shooter and target |
| VR | Leaving the area, taking off the headset, sitting, left-handed. The human always tests |
| Multiplayer | Player leaves midway, high latency, two hosts |

## Exploration round

1. One mission: "Explore selling towers during the wave to find ways to gain money for free".
2. 20 to 30 minutes, no script. Follow what looks strange.
3. Note what was tried, even what worked: it shows what is covered.
4. Each strange thing becomes a case with a result, and a failure becomes a fix.

## Test commands inside the game

Without them, reaching wave 10 takes 10 minutes every round. Create as a normal task, few at a time:

- Go to a level, wave or checkpoint. Give a resource. Fix the random seed. Speed up time. Press an action.
- **Outside the final game:** `#if UNITY_EDITOR || DEVELOPMENT_BUILD` in Unity, `#if !UE_BUILD_SHIPPING` in Unreal.
- A command that prepares the situation is good. One that skips what is being tested hides the defect: at least one case per round goes the long way.

## When to automate

The same case in three rounds, with a result that is a number or a state: make it an automated test (`code-tests-unity`, `code-tests-unreal`) and take it out of the round.
