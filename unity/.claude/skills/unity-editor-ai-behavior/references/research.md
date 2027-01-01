# Research: Unity Behavior

Checked on 2026-12-28 in the documentation of package 1.0.17.

## How it works
The graph starts at **On Start** and goes down. Each node returns success or failure, and that decides the next.

| Node | Rule |
|---|---|
| Sequence | In order, until one fails |
| Try In Order | In order, until one succeeds |
| Conditional Branch | Chooses by true or false |
| Switch | Chooses by the value of an enumeration |
| Repeat | Repeats, with different modes |
| Cooldown | Waits between runs |
| Time Out | Ends the branch after a time |
| Random | Draws a branch |
| Inverter, Succeeder | Swap or force the result |
| Run Subgraph | Runs another graph, fixed or chosen by a variable |

**Observer Abort**, Abort Target options:

| Option | Interrupts |
|---|---|
| None | Nothing |
| Self | Its own branch |
| Lower Priority | Branches to the right that are running |
| Both | Both cases |

Without it, each lower branch would have to repeat the checks of those above.

**Events**: an event channel links graphs and C#. Send Event Message sends; Start On Event Message and Wait for Event Message react. It is the path for "one guard alerts the others".

## How it is applied
Example of a simple enemy:

    Try In Order
    ├─ [health < 25%]      Flee: shout, run away
    ├─ [target in range]   Attack: windup 0.5 s, hit, recover
    ├─ [sees the target]   Chase
    └─                     Patrol: point, wait, next

The first three use Abort with Lower Priority.

## What to expect
- The player predicts the next step after 2 or 3 encounters.
- The designer changes range and wait without asking for help.

## Sources
- https://docs.unity3d.com/Packages/com.unity.behavior@1.0/manual/index.html
