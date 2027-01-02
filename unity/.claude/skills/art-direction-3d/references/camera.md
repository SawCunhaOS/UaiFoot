# Camera, silhouette and reading order

## Contents
- What the camera decides
- By kind of camera
- Reading order
- Value and rest
- Crowded screens
- Field of view and screen shape
- The looks

## What the camera decides

Everything is approved in the game's camera, never in a turntable. Keep one saved camera per typical view and photograph every piece from it.

- **Detail goes only where the camera reaches.** Seen from above, the underside and the ceilings do not need drawing. A camera the player turns needs everything.
- **The farther the camera, the bigger the shapes.** StarCraft II lowered the amount of small detail and worked the silhouettes from the game's own angle. Fine relief disappears; one exaggerated feature stays.
- **Occlusion is art too.** High walls and roofs hide units. Decide before building the scenery: low walls, roof that vanishes, transparency, or a silhouette drawn through the wall.
- **Perspective or orthographic.** Orthographic keeps size equal across the screen, and distances are easy to compare. Perspective gives depth, and the same piece changes size. A long lens (small field of view, camera far away) stays in the middle. There is no published right number: put both in the test scene. Write the number with its axis: "Field of view and screen shape".

## By kind of camera

| Camera | The mark goes | Most detail on | Risk |
|---|---|---|---|
| From above, isometric, strategy | Top: hood, roof, hat, shoulders, weapon from above | The piece, not the ground | Everything the same size; walls that hide |
| Third person | Back and upper body: it is what is seen most | Character's back, middle distance | Beautiful front that nobody sees |
| First person | Hands and weapon; enemies by the shape far away | Objects at reach | Weapon with another texture density than the world |
| From the side | Profile, and the line of the ground | Plane where one plays | Background that competes |
| Fixed, composed | Wherever the frame leads the eye | The frame's focal point | Works from one place only |

## Reading order

Write what must be understood first, second and third. In Team Fortress 2 the order was team, class, weapon, and each had its own channel: color for team, body shape for class, light and contrast in the chest where the weapon is.

1. **Friend or enemy:** color, and one more sign that is not color.
2. **What it is:** silhouette. One large shape per type. Variations and skins keep the silhouette and the direction it faces.
3. **What it is doing:** pose and movement, before the effect.
4. **State:** damaged, disabled, carrying something.

Two types that only differ in color or in texture are one type for the player.

## Value and rest

- **The strongest contrast between light and dark goes on what matters most.** Characters that go from dark at the feet to light at the top separate from the ground and pull the eye up.
- **Piece and ground in different value bands.** Decide: light pieces on medium ground, for example. Write the bands.
- **Rest areas.** A large calm surface makes the detail next to it visible. Detail everywhere is noise.
- **Saturation is a budget.** The strongest goes to what one plays with. Ground and scenery, lower.

## Crowded screens

- Test with the fullest wave, not with one unit.
- Units of the same type do not move in unison: vary the start of the cycle.
- Leave negative space between limbs and body, and between one lane and another.
- **Overlap is the normal case.** Pile five units and the effects on the busiest point of the map. Is each one still counted? If not: smaller bodies, a rim or line in the role's color, or a minimum distance between units, in this order.
- Effects are short and tight: `effects-motion.md`.

## Field of view and screen shape

- **Say the axis.** Unity's camera uses the vertical angle by default, and Unreal's the horizontal. The same number gives two different pictures.
- **Test three shapes:** 16:9, 16:10 (Steam Deck) and 21:9. With the vertical angle fixed, a wide screen shows more to the sides: decide whether that is an advantage in the game, and whether the map has scenery there.
- What must be seen (entrance of enemies, base) fits in the narrowest shape.

## The looks

`scripts/screens.py` makes the sheet from a screenshot of the game. Look at each one and answer:

| Look | Question |
|---|---|
| Grayscale | Do the pieces separate from the ground without color? |
| Blur (squinting) | What is the first thing I see? Is it what matters? |
| Three tones | Do the masses of light and dark make sense, or is it camouflage? |
| Small | In a quarter of the size, can I tell the types apart? |
| Color strength | Where are the strong colors: on what matters, or on the ground? |
| Original | Is there calm around what matters? |

With `--spot`, it measures each piece, and `--against ground` compares every one with the ground. A difference between light and dark under 25, in 255, is the warning. It is a working number, not a standard: if a piece passes by the eye with less, write the exception in `art.md`.

One more is the silhouette in flat black, made in the engine by switching the material of the pieces.
