# Example of a good plan

## Contents
- The plan
- Why it works

## The plan

`- key:` fields and the A1/P1 numbering are fixed: `plan.py` reads them. `plan.py new` writes the headings in English or Portuguese, following the project's document language, and reads both. Keep the ones it created.

````markdown
---
id: T012
created: 2026-12-29
---
# Plan T012 Tower shoots the nearest drone

## What will be developed
The tower picks the nearest drone in range and shoots until it is destroyed. The project gains drone health and automatic targeting.

## Current state
- `Assets/Scripts/Drone.cs:14`: moves along the route, has no health.
- `Assets/Scripts/DroneRegistry.cs:9`: static list `Active` with living drones.
- There is no tower script. `Assets/Prefabs/Tower.prefab` has only the model.

## How it will be
### Decisions
| Decision | Reason | Changes if |
|---|---|---|
| Search `DroneRegistry.Active` every 0.2 s, not every frame | 30 towers and 100 drones fit the budget | More than 100 towers |
| Damage lands instantly, no projectile | The task asks for the rule; the effect is another task | T015 adds projectiles |

### Diagram
```mermaid
sequenceDiagram
    Tower->>Targeting: Nearest(position, range, DroneRegistry.Active)
    Targeting-->>Tower: Drone or null
    Tower->>Drone: TakeDamage(damage)
    Drone-->>DroneRegistry: Died
```

### Contracts
- `Drone.TakeDamage(int amount)`: ignores amounts <= 0 and calls after death.
- `event Action<Drone> Drone.Died`: fires once, before the object is destroyed.
- `static Drone Targeting.Nearest(Vector3 origin, float range, IReadOnlyList<Drone> drones)`: meters; returns null with no target.

## Packages

### P1 Drone health
- status: backlog
- files: `Assets/Scripts/Drone.cs`, `Assets/Tests/DroneHealthTests.cs`
- depends on: none
- editor: no
- skills: code-tests-unity
- used:
- acceptance: A2, A3

**What:** the drone loses health and dies.

**How**
1. Serialized field `maxHealth`, default 10.
2. `TakeDamage` subtracts; at zero it fires `Died` and destroys the object.

**How to test:** EditMode. 10 health and 4 + 6 damage: `Died` fires once. Damage 0 or -5: health stays 10. Damage after death: `Died` does not fire again.

**Done when**
- [ ] The three cases pass.

**Watch out:** do not touch the movement in `Update`.

### P2 Targeting
- status: backlog
- files: `Assets/Scripts/Targeting.cs`, `Assets/Scripts/Tower.cs`, `Assets/Tests/TargetingTests.cs`
- depends on: none
- editor: no
- skills: code-tests-unity
- used:
- acceptance: A1, A3

**What:** the tower chooses a target and shoots.

**How**
1. `Targeting.Nearest` compares squared distance and skips destroyed drones.
2. `Tower` has `range` 6, `damage` 2, `interval` 0.5, all serialized, and calls `TakeDamage` as in the contract.

**How to test:** EditMode for `Nearest`: drones at 3 m and 5 m return the 3 m one; at 7 m with range 6, null; empty list, null.

**Done when**
- [ ] The cases pass, and `Tower` has no loose numbers in the code.

**Watch out:** the target can vanish between the search and the shot.

### P3 Tower prefab
- status: backlog
- files: `Assets/Prefabs/Tower.prefab`
- depends on: P1, P2
- editor: yes
- skills: unity-editor-scene-prefabs
- used:
- acceptance: A1

**What:** the prefab gets the `Tower` component.

**How**
1. Add `Tower` and keep the default values.

**How to test:** drag one into the test scene and press Play.

**Done when**
- [ ] It shoots without errors in the Console.

## How it will be tested
| Criterion | Type | How | Expected result |
|---|---|---|---|
| A1 | Playing | Two drones, at 3 m and 5 m from the tower | The 3 m one is hit first, within 0.5 s |
| A2 | Automatic | `DroneHealthTests` | 10 health disappears with 10 damage |
| A3 | Automatic and playing | Damage after death; destroy the target by hand mid-shot | `Died` fires once, no error in the Console |

At the end of each wave: EditMode tests with the project's usual command.

## Acceptance criteria
- [ ] A1: Given two drones in range, when the tower shoots, then it hits the nearest within 0.5 s
- [ ] A2: Given a drone with 10 health, when it takes 10 damage, then it disappears
- [ ] A3: Given a target that vanishes mid-shot, when the tower shoots, then nothing breaks and it picks another

## Risks
Physics is not used for the search. If drones start flying at different heights, distance must consider only the ground plane.

## Out of the plan
Projectile, sound, upgrade, selling.

## Questions
none
````

## Why it works

- P1 and P2 run together because the contract says exactly what one uses from the other.
- P3 waits, and it alone touches the editor.
- Every test has values going in and coming out. No criterion depends on opinion.
- The bad case (A3) is a criterion, not an afterthought.
- "Out of the plan" keeps the programmer from adding a projectile.
