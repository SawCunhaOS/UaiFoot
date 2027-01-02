# Research: game architecture

## Typical decisions

| Decision | Unity | Unreal | Expensive to change because |
|---|---|---|---|
| Visuals | URP or HDRP | Lumen, Lumen Lite or baked | Materials and lighting of every level |
| Language | C#, with graphs in places | Blueprint, C++ or both | Who is able to work on it |
| Data | ScriptableObject | Data Table and Data Asset | Every system reads from there |
| Communication | C# event or asset channel | Event Dispatcher, Interface | Spreads through the code |
| Many objects | Object pooling | Pooling, Mass for crowds | Changes how everything spawns and dies |
| Saving | Versioned file | SaveGame | Progress of current players |
| Networking | Defined at the start or never | Defined at the start or never | Touches every rule |

## How it works
One rule helps choose: the more files a decision touches, the earlier it must be made. The rest can wait for information to appear.

## How it is applied
Systems of a tower defense and who knows whom:

    Waves ──► Enemies ──► Routes
    Towers ──► Enemies
    Economy ◄── (event) Enemy destroyed
    UI ◄── (event) Economy, Waves

The UI listens and never commands the systems, so it can be redone without risk.

## What to expect
- A new task states which system it touches without debate.
- The worst scene measures within target before there is any art.

## Sources
- Unity best practices: https://docs.unity3d.com/6000.0/Documentation/Manual/best-practice-guides.html
- Data in Unreal: https://dev.epicgames.com/documentation/unreal-engine/data-driven-gameplay-elements-in-unreal-engine
- Recording decisions before production is also in the BMAD Game Dev Studio: https://github.com/bmad-code-org/bmad-module-game-dev-studio
- The table and the rule come from general game development knowledge, not from a single source.
