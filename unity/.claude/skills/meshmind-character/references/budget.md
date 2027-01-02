# Polygon budget: a conversation

There is no right number of triangles for "a character". It depends on the camera, on how many are on screen, on the machine and on what the player looks at. So this page helps to decide; it does not decide.

**Contents:** how to conduct it, what costs, starting ranges, games that published numbers, how the check uses it.

## How to conduct it

1. Ask for the camera, the number of characters together and the weakest machine.
2. Give a range and say what the extra buys: "with 15 thousand the fingers and the face are simple; with 30 thousand the mouth and hands bend well; with 60 thousand the clothes have real folds".
3. Let the user choose or say "you decide". In the second case, take the middle and write it as **assumed**.
4. Split by part. Count **the heaviest outfit**, with the hidden skin removed: that is what the player sees.
5. Make one part, measure it, and come back: "the head needed 11 thousand for the muzzle. Take from the coat, or raise the total?" A budget changes during the work. What does not happen is changing it in silence.

Write the agreed values and the reason in the sheet.

## What costs besides triangles

- Each skinned mesh and each material is drawn separately. Five clothes with five materials can cost more than twice the triangles in one. [practice]
- Unity advises one skinned mesh per character, and says that a second one may nearly double the drawing time. [source] It conflicts with clothes that swap, so join the pieces when the outfit changes, or accept the cost: `engines.md`.
- Bones cost on the processor for every character. [source]
- Transparent fur is expensive because the same pixel is painted many times. [practice]
- A 4096 texture weighs more in memory than a few thousand triangles. [practice]

Measuring in the engine, with the real number of characters, beats every table here.

## Starting ranges

[proposal] Triangles of LOD0 for a clothed anthropomorphic animal. Not a limit, not a recommendation of a source.

| Part | Light, about 15k | Medium, about 30k | Close-up, about 60k |
| :-- | :-- | :-- | :-- |
| Clothes | 4,500 | 9,000 | 20,000 |
| Head | 4,500 | 8,000 | 14,000 |
| Fur tufts and cards | 1,500 | 4,800 | 12,000 |
| Hands | 2,000 | 3,600 | 6,000 |
| Visible body and feet | 1,800 | 3,400 | 6,000 |
| Tail | 700 | 1,200 | 2,000 |

Shift it to the case: no clothes, give theirs to body and fur; a helmet, take from the head; seen from above, take from the face; four legs, take from the hands.

## Games that published numbers

| Game | Character | LOD0 | Last LOD |
| :-- | :-- | :-- | :-- |
| Hunt: Showdown | Main | 35,000 to 70,000 | 5,000 to 8,000 |
| Hunt: Showdown | Common enemy | 25,000 to 35,000 | 4,000 to 5,000 |
| Hunt: Showdown | Boss | 25,000 to 45,000 | 4,000 to 7,000 |

[source] A first-person game for PC and console. For phones, or crowds, these are too high.

## LODs

- Reducing **after** the weights are done works: half the triangles moved the surface 0.01% of the height, a quarter 0.04%. [measured]
- An automatic reducer keeps the shape but not the loops: only 8% to 10% of the vertices stayed regular. Fine for LOD1 on, bad for the LOD0 of a face or elbow. [measured]
- **Where each level comes in is measured, not guessed:** `meshmind:lod_compare` with the camera of the sheet. In a wolf with fur, 24,800 triangles could become 12,400 at 157 px on the screen (10.6 m, 60°), and 6,200 at 91 px (18.2 m). [measured]
- What counts is the size on the screen, not the distance: a zoom or a narrower field of view brings the near level back. [source]
- Fur is what gives a far level away: with fewer tufts, each one is larger and the outline gets spiky. [measured]
- Reduce hidden and flat areas first; keep the loops of joints and mouth longest. [practice]

## How the check uses it

`meshmind:asset_validate` with category `character` or `boss`:

- Without `tris_max`, the number of the profile is **a suggestion**: going over it is a warning.
- With `tris_max`, it is the limit the user agreed to, and going over it is an error.
- `part_limits` takes the parts of the sheet and warns about each one above its share.

Report it as a comparison, "agreed 9,000, measured 10,400", and ask what to do.
