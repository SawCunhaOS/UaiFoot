# Effects, movement and marks in the world

## Effects

Write one page of rules, as for the pieces:

- **Hierarchy by importance.** Big damage and danger may shine and occupy space. Shots repeated a hundred times are small and short. Riot scales attention by damage, by what takes control from the player and by what can be dodged.
- **Main and support.** The main part of the effect is sharp, bright and defined. Smoke and sparks around it are darker, softer and more transparent.
- **What is seen is what hits.** The shape on the ground has the size of the real area. An effect larger than the hit is a lie; smaller, an injustice.
- **Timing:** warning, impact, end. The brightest point is in the impact, early, and the rest vanishes quickly. Nothing stays on top of the target after it ends.
- **Pure white only for an instant**, in the impact.
- **Color:** one main hue, by whom it belongs to or by the kind of damage. Never the enemy's color in an ally's effect.
- **In the style:** flat color asks for effects with solid shapes and few frames. Realistic smoke in a comic game looks like it came from another one.

## Movement

- **Choose how it moves**, the way you choose how it looks: smooth and heavy, snappy, or in poses held for some frames. Guilty Gear Xrd removes the interpolation between poses to look drawn. It costs more work, and the camera stays smooth.
- **Reading an attack:** warning pose, action, recovery. The warning is a different silhouette, visible in the game's camera.
- **Idle has personality**, and small. In a crowd, big idles become noise.
- **Weight:** what is heavy takes time to start and to stop.

## States

For each important piece, decide how it looks when: new, damaged, about to break, destroyed, disabled, selected, improved, carrying something. **A state changes the shape or the movement**, and not only the color. What was stolen appears: the item goes in sight, on the roof or in the hand.

What has been destroyed loses color and light: it stops competing with what is alive.

## Marks in the world

Range circle, place to build, health bar, arrow, icon:

- **They belong to the interface, not to the scenery:** flat color, no shadow, no fog, no tone mapping. How to draw them after the image effects in each engine: `art-ui-3d`. If they have to go through the effects, choose their color on a screenshot, not on the palette.
- **Size on the screen**, constant or within a minimum and a maximum.
- **Over any ground:** a line with a light and a dark border reads on everything.
- **Allowed or not** is said by color and by one more sign: shape, icon, dashed line.
- **Hidden behind something?** Decide: always on top, a faded version, or a silhouette through the wall.
- Few at a time. A health bar only appears in what has been damaged.

## Safety and options

- No more than three flashes in one second, above all in a large part of the screen and in red. A flash is a pair of opposite changes of brightness: up and down again. Record the strongest effect repeated in the fullest wave and pass the video through a tool: EA's IRIS (open source), PEAT or the Harding test.
- Shake, blur and strong sway have an option to reduce.
- Options worth having: thickness of the enemy's outline, presets for the colors of the roles, dimming of the scenery.
- Color is never the only sign.
- Text and signs need contrast with what is behind: 4.5 to 1 for normal text and 3 to 1 for large text is the usual reference. In the world, a border or a plate behind guarantees it on any ground.

## Test

Record 20 seconds of the fullest wave. Watch it without sound, then in a quarter of the size, then at half speed. Ask someone who does not know the game: who attacked, whom it hit, and what changed?

**To pass:** 5 people who do not know the game, or a fresh `game-reviewer`, look at the frozen screen for one second and say which are friends, enemies and items. 9 out of 10 answers right. It is a working number: write yours before testing.
