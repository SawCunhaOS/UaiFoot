# Machines and vehicles, without a skeleton

Rigid parts, with the pivot on the axis, moved by code. Ask for them in the delivery sheet (`art-import-3d`): base, turret, barrel, wheels, doors, and an empty point at the muzzle. Made with MeshMind? `part_set_joint` puts each pivot and limit, and its `.joints.json` goes to whoever programs. The technology of the vehicle is in `../../game-systems-3d/references/vehicles.md`.

The numbers are starting points from practice, to test in the game.

| Part | Movement | Start with |
|---|---|---|
| Turret | Turns with a limited speed and brakes at the end. Shoots only when aligned | 90 to 270° per second; heavy, slower |
| Barrel | Jumps back at the shot and returns slowly | Back in 1 to 2 frames, returns in 0.15 to 0.4 s, always less than the interval between shots |
| Base | Leans against the shot | 1 to 3° |
| Charge | Warns before a strong shot: shakes, opens, lights up | 0.3 to 0.8 s |
| Idle turret | Sweeps slowly, starting at random | Pauses of 2 to 5 s |
| Wheel | Angle = distance ÷ radius | Fast, a blurred wheel |
| Car body | Dips when braking, leans outward in the curve | 2 to 6°, with a spring |
| Hit | The body rocks away from the blow and returns | 0.2 to 0.3 s |
| Damage | Loose part swings, smoke, limps | One sign per stage |

- **Only the picture moves.** Collision, target and damage stay in the rule.
- **The personality of each gang** is in the spring, the lean, the height and the loose load, and not in new clips: old truck, slow and swaying; small car, nervous.
- Springs count time, and not frames. Test at 30 and 120 frames, at double speed and in pause.
- Many copies: no Animator per car.
- **Exaggerate** until it is understood from the game's camera.

## If the cars look stiff, in this order

1. They start and stop all at once? Delay to start, and braking.
2. The body does not lean? Dip and lean, with a spring.
3. The wheel does not match the ground? Distance ÷ radius.
4. All alike? Start, height and spring vary a little per car.
5. Dust, brake light and engine sound by speed.
