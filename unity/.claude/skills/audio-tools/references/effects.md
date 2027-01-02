# How each kind of sound is built

Read the category you are going to make. Checked in December 2026. **(S)** comes from the studio that made the game, **(P)** from a professional, **(L)** from Farnell's book. Without a mark, it is a working rule of this set.

## Contents
- What holds for all
- Shots, explosions, impacts, debris
- Vehicles
- Cables, machines, building
- Steps, clothes, creatures
- Energy, fire, water, wind
- Interface and radio

## What holds for all

- **Attack, body, detail, tail,** each one in a file. Varying the **layers** gives more than varying the finished sound: 4 bodies, 3 details and 4 tails are 48.
- **Another object does the job.** The mechs of *War Robots* came from screwdrivers, coffee makers and printers (S).
- **Scrap kit first**, for a game of sheet metal: hit, rattle, scrape, creak and fall, each one light, medium and heavy. It feeds impacts, vehicles, building and debris.
- **Many at the same time:** in *Factorio*, whatever passes a limit is lowered or cut, and what the player does ranks higher (S). In *Battlefield 6*, destruction in sequence is grouped, and what does not threaten is lowered (S).

| Make | Record | Library |
|---|---|---|
| Low weight, electricity, fire, wind, interface tones | Sheet metal, tools, creaks, car suspension, household appliances | Real gunshots, large explosions, engines under load |

## Shots, explosions, impacts, debris

- **Shot:** close body, mechanism, tail, and a low punch. For whoever is not the player, only body and distance (P). Start the layers some milliseconds apart (P). What aims at the player sounds louder (S).
- **Explosion:** attack of one and tail of another, tearing metal at the start, debris at the end. Far away, less metal and debris (P). Debris delayed 200 to 500 ms (P).
- **Impact:** metal, things dropped on each other (S). Wood, a dropped pile. Glass, shards and pane separate. The **size** of the damage is heard.
- **Weight:** a short movement before, a tiny silence, and the low layer (P).
- **Debris:** a sequence, and not everything at once (S). The ratio of dry blow to long tail decides whether a crash is fun or a punishment (S).

## Vehicles

- **Engine by loops:** idle and 3 or 4 rotations, crossed by the rotation. Cheap. Each loop close to its own rotation: far from it, it sounds like a toy (P).
- **Start all the loops at the same instant and never stop them**, with speed = rotation ÷ rotation of the loop, and an equal-power crossfade. In our simulated test, started out of step they left a hole of about 7 dB; together, they stayed within 3 dB. Not tested in an engine.
- By grains: natural, asks for a good ramp and brings artifacts. *Mad Max* and *Forza* use it (S); *Battlefield 6* left it (S). Not for a first version.
- **The same volume forever is tiring.** *Mad Max* lowers the engine with time, until something happens (S).
- **Old car:** a layer of loose things, louder at low rotation (P).
- **Suspension:** rock a parked car, engine off, and record creaks (S). Easy at home.
- **Many cars:** full engine only for the closest 4 to 6, and one bed of traffic for the rest.
- Horn, skid and gear are single sounds.

## Cables, machines, building

- **Creak:** a dry rope turned on a wooden rod in a frame, with more or less force. It serves for door, chair and floor (P). In synthesis, it is sticking and slipping: pulses that get closer together (L), as in `assets/strain.jsonl`.
- **Winch:** motor loop that lowers under load, clicks of the ratchet, creak that rises, snap at the release.
- **Machine:** a base loop and accents tied to the frames of the animation. A foundry in *Factorio* has 1 and 12 (S). Working, idle and jammed sound different.
- **Placing a building:** the material falls, something fixes it (ratchet, weld, bolt) and a short tone confirms. Not allowed: the refusal sound of the interface.

## Steps, clothes, creatures

- **Step:** heel, sole and scrape, on trays of gravel, wood and tile. Several takes, never one repeated. With a high camera, one sound for the group, and not one per foot.
- **Clothes:** a recording of their own, low.
- **Creature:** objects and voices, changed. By state: calm, alert, attack, pain, death.

## Energy, fire, water, wind

- **Electricity:** two saw waves a little out of tune, filter, and random sparks (L).
- **Fire:** crackles, hiss and a low roar that breathes (L).
- **Wind:** noise commanded by **one** curve of speed: first the body, then the howl, then the leaves (L). `starters.py make wind`.
- **Rain:** many short pulses, a bed of noise and drops on materials (L). `starters.py make rain`, only for the background.

## Interface and radio

- Family: **one instrument**, and the notes change. Accept goes up, refuse goes down. Short. What happens all the time is almost silent, or has no sound (P).
- **Little** variation: here the same meaning needs the same sound (P).
- Warning: quick attack, and energy from 1 to 5 kHz (P). Lower the others if it still disappears.
- **Radio:** narrow band, strong compression, distortion and noise that lowers when someone speaks (P). `starters.py radio`. **Megaphone:** the same, `--dirt 0.8`, and an echo of the street. Always with a subtitle.

**Main sources:** A Sound Effect (interviews on *Battlefield 6*, *Forza Horizon 5*, *Mad Max*, *Mortal Kombat 1*), Factorio's blog (FFF-396), Game Developer (*War Robots*), Audiokinetic (engines, interface), Splice, Sound on Sound, Boom Box Post, Farnell's *Designing Sound* (pages of code). **Without a good source:** winch, harpoon, horn, megaphone, placing a building, recording glass.
