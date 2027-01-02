# Strategy, simulation, management, city building

## Strategy

**The promise:** I won because I thought better.

1. **Choices that cost.** If one unit or order always serves, there is no strategy: `gd-balancing`.
2. **Information.** What do I see, what do I guess, what do I discover too late? Fog, scouts, warnings.
3. **Orders that are obeyed.** Selecting, grouping, moving and attacking without fighting the interface or the pathfinding. In real time, it is half of the game.
4. **An opponent that seems to have a plan.** Start with scripts of build and attack, and only then something that decides.

**Chance shown to the player:** people feel a 85% that fails as a lie. The team of XCOM 2 corrected in favor of the player at the lower difficulties and avoided series of misses. If you do that, do it on purpose, and never against the player.

**Turns or real time:** turns are cheaper for few people. No pathfinding under pressure, no hundreds of units, easier to test and to save.

**Prototype:** one map, two sides, three units that beat each other in a circle. **Can the same player win in two different ways?**

## Simulation, management, city

**The promise:** I built this, and it works.

1. **Chains that are seen.** What enters, what leaves, where it is stuck. The player must find the cause by looking, before opening a graph.
2. **One problem leads to another.** Solving creates the next one, one size larger.
3. **Time in the player's hand:** pause, normal, fast.
4. **Failure that can be recovered from.** Losing an hour of building to an invisible detail makes people quit.

**The simulation does not need the rhythm of the picture.** In Cities: Skylines, the movement of cars was calculated a few times per second and the drawing filled in between. Cars stuck for too long were teleported to where they had started: the jam stops growing, and its cause stays in sight. Players also took empty lanes for a defect: what is right in the model must **look** right.

**Prototype:** three buildings, one chain, one lack. **Do they lose track of time?** Leave them alone for 30 minutes.

## Scope traps

Multiplayer in real time, campaign with a story and free mode at once, many factions, balance of everything against everything, tutorials left for the end, saving a large world late.

## Test

What did they think was happening against what was? Which building or unit nobody uses? Time between two decisions. Speed used: always at the fastest means that something is missing.

Technology: `../../game-systems-3d/references/many-units.md`, `placement.md`, `procedural-gen`, `game-ai`. Interface: `art-ui-3d`.
