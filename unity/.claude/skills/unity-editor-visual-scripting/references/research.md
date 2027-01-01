# Research: Visual Scripting

Checked on 2026-12-28 in the package (1.9.12 for Unity 6 and 2.0.0-pre.2 for Unity 7).

## How it works
- **Script Graph**: actions in order, per frame or per event. Runs in a **Script Machine**.
- **State Graph**: states and transitions. Runs in a **State Machine**.
- Nodes have control ports (order) and value ports (data).

Editing during Play:

| Graph origin | On leaving Play |
|---|---|
| Asset (Graph) | The change stays |
| Embedded (Embed) | The change is lost |

During Play, drops running along the links show the flow, which helps find where it stops.

The package keeps receiving fixes, including in December 2026.

## How it is applied
- Unity's level design e-book devotes its second part to Visual Scripting, physics, animation and the Asset Store, for people who never used Unity.
- Typical use: doors, triggers, simple waves, test interface, a match's state machine.

| Situation | Best path |
|---|---|
| Test a rule in one day | Visual Scripting or short C# |
| Enemy with priorities | Unity Behavior |
| Many objects per frame | C# |
| A system others use | C# with parts exposed to the graph |

## What to expect
- Within hours, an ugly version that answers yes or no.
- The designer changes values and rules without waiting for compilation.

## Sources
- https://docs.unity3d.com/Packages/com.unity.visualscripting@1.9/manual/index.html
- https://unity.com/pt/blog/games/e-book-for-level-designers
