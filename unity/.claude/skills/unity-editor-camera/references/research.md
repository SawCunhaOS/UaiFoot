# Research: Cinemachine 3

Checked on 2026-12-28 in the documentation of package 3.1.8.

## How it works
Cinemachine Cameras are markers: they describe position, aim and lens. The Brain chooses one, or a blend, and applies it to the only real camera. That is why creating many is cheap, although disabling unused ones helps in heavy scenes.

| Concept | What it does |
|---|---|
| Position Control | Where the camera sits (Follow, Orbital Follow, Position Composer, Third Person Follow, Spline Dolly) |
| Rotation Control | Where it looks (Rotation Composer, Pan Tilt) |
| Extensions | Corrections after the calculation (Deoccluder, Confiner, Group Framing, Impulse Listener) |
| Screen Position | The target's place on screen: 0 is the center, −0.5 and 0.5 are the edges |
| Dead Zone | Area where the target moves without the camera reacting |
| Hard Limits | Area the target never leaves |
| Damping | Small responds fast, large responds slowly |
| Lookahead Time | Anticipates position, in seconds |

**Deoccluder** strategies: pull forward, keep height, keep distance. Raise **Camera Radius** if it sees inside the wall.

**Third Person Aim** is locked to the target and does not read input: rotate the target, usually an invisible child of the character. For the player to rotate the camera, use FreeLook.

**Confiner 2D**: an object with Composite Collider 2D in Polygons mode, Is Trigger on, Rigidbody 2D Static, and children with colliders set to Merge.

**Save During Play** does not keep structural changes, such as adding a component.

## How it is applied
One camera per intention: explore, aim, talk, boss. A camera change tells the player the situation changed.

## What to expect
- Testers do not comment on the camera.
- No death caused by something off screen without warning.

## Sources
- https://docs.unity3d.com/Packages/com.unity.cinemachine@3.1/manual/index.html
