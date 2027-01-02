# Physics and the character in 3D

The how-to of each engine is in the partners. Here is the choice, and what they do not cover.

## Contents
- Is physics needed?
- Which engine of physics
- The character
- Jitter and going through
- Falling bodies
- Cloth, hair and faces
- Same result every time
- Test

## Is physics needed?

| It is a rule | It is a picture |
|---|---|
| Ball that decides the match, box that is pushed, vehicle that is driven | Debris, falling wreck, swinging sign |
| Few bodies, tuned and tested | Few seconds, no collision with the rule, and it disappears |

What follows a route, always hits or moves on a grid does **not** need physics. Asking "is anything here?" (ray, sphere, box) is cheap and does not need a body that moves.

## Which engine of physics

- **Unity:** PhysX for common 3D objects; *Unity Physics* for ECS. Havok is a separate product: check license and price. Guides: `unity-physics`, `physics-tuning`, `fix-3d-physics-collisions` (inside `using-unity`), `unity-ecs-dots`.
- **Unreal:** Chaos. Guides: `ue-physics-collision`, `physics-tuning`.

Decide **layers or channels first**, in a table: who collides with whom. Most strange defects and cost come from there.

## The character

| | Unity | Unreal |
|---|---|---|
| Common | *CharacterController*: moves and slides. Slope limit and step height are fields of it. Gravity, sliding down what is too steep and pushing are yours | *CharacterMovement*: complete, with network. Start here |
| By force | *Rigidbody* with rotation locked: pushes and is pushed; more work to be precise | Physics on the capsule: rarely |
| New | *Character Controller* for ECS | *Mover*: still experimental in the 5.9 documentation. Epic intends it to succeed CharacterMovement, without a date found |

What to decide on any of them:

- Maximum slope to climb, and what happens above it: slide, not enter.
- Height of the step it climbs by itself.
- Platform that moves: carry it along.
- Forgiveness: jump a little after the edge, button a little before the ground (`../../gd-genres/references/action.md`).
- Capsule narrower than the picture. Doors by the capsule.
- Movement relative to the camera. Turn: instantaneous (responds) or with a radius (weight).

## Jitter and going through

| It is seen | Usual cause |
|---|---|
| Shakes when the camera follows | Body moved at the step of the physics and camera at that of the picture: in Unity, *Interpolate* on the Rigidbody; in Unreal, substepping or async physics |
| Shakes when touching the wall | Position changed by hand, against the physics. Move through the body |
| Goes through the wall | Fast or thin: continuous detection, thicker wall, or a ray for shots |
| Explodes on being created | Born inside another. Check the place before |
| Pile that dances | Very different masses, scale different from 1, very small objects |
| Different at 30 and at 144 frames | Unity: force outside `FixedUpdate`. Unreal: movement that ignores `DeltaSeconds`, or physics without substepping |

## Falling bodies

A **ragdoll** is a set of bodies joined by joints, one per large bone (11 to 15). Turn off the animation and turn it on with the speed the character had. Without that, it falls as if it had been unplugged. In Unity, the ragdoll assistant creates colliders and joints; in Unreal, the *Physics Asset*. After two or three seconds, freeze, sink or remove. Seen from above, a good falling animation costs less and reads better.

## Cloth, hair and faces

Each costs time, and appears only up close. From the cheapest: movement in the material, two or three bones with simple physics (cape, ponytail, antenna), simulated cloth, strands. For the first two no special technology is needed, and they cover almost every game. The bones for them come with the model: `chains` in `rig_create` of MeshMind (`meshmind-character`). Exchange of clothes in each engine: `../../art-import-3d/references/unity.md` and `unreal.md`, "Skeleton".

Faces: change of texture (eyes and mouth drawn), shapes mixed by the model (*blend shapes*, *morph targets*), bones. Cartoon with a far camera: the first. Shapes for speech, blinking and moods are made by `face_create` of MeshMind (`meshmind-character`): turn on the jaw bone or the open mouth, never both. The realistic tools of each engine, *MetaHuman* and *Groom* for example, ask for a strong machine and time: research the state and license with `game-researcher` before promising.

## Same result every time

Physics does not guarantee the same result on different machines, and even between two runs it may differ. Replay, competition by time, lockstep and saving in the middle of a fall need a rule of your own, with a fixed step and, if possible, whole numbers. The physics stays in the picture.

## Test

The fastest unit against the thinnest wall; the steepest slope; ten bodies in a corner; 30 and 144 frames; double speed; pause in the middle of a fall.
