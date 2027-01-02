# Sky, ground, plants, interiors and characters

Decisions of look for what fills the world. Each one goes to `art.md` in one or two sentences. Without a source, they are working rules: test them in your scene.

## Contents
- Sky and horizon
- Ground and terrain
- Decals
- Vegetation
- Interiors
- Characters
- Real places
- Test

## Sky and horizon

- **Choose one kind:** gradient, painted picture or physical sky. Flat styles go with the first two.
- **The camera decides the work.** Seen from above, the sky almost does not appear, but it still gives the color of the fill and of the reflections. Its color matters, its clouds do not.
- **Fog ends in the color of the horizon.** If not, the end of the map shows as a cut.
- Clouds follow the rule of form and of shadow of the rest. Their shadow on the ground hides units: weak, or none in play.

## Ground and terrain

- **The ground is the background of everything.** Give it a band of value and keep it there: nothing on it, mark or texture, leaves that band. Then the pieces choose another.
- **Few layers, one message each:** where one walks, where one does not, where one builds.
- **Mix by height, not only by transparency:** sand enters between the stones instead of fading over them.
- **Rock by slope, dust on the flat.** A rule applied by the material keeps the map consistent when the relief changes.
- What matters to play (road, edge, build area) is read in gray, without texture, and again with it.
- Tiling seen from far away: `materials-textures.md`, "Repetition". To build it: `unity-editor-terrain`, `unreal-editor-landscape`.

## Decals

Signs, cracks, oil, tire marks, dirt at the foot of a wall.

- In the same style of surface and line as what is below.
- They do not climb on characters and vehicles: use the layer or channel that excludes them.
- On steep faces they stretch: limit the depth of the box and the angle.
- Which one is on top is a rule written down, or two marks will blink.
- **Marks left by play** have a maximum number, a time and a fade. Without it, the floor of a long match becomes noise and weighs.

## Vegetation

- **Mass first:** a tree is one clump of light and one of dark, not a thousand leaves. Solid clumps for flat color, cards with cut-out leaves for the painted and realistic.
- **Light it as a volume:** take the normals from a rounded shape around the crown, or each leaf shines on its own and the whole becomes noise.
- **Cut-out, not transparent.** Transparency in leaves costs more and sorts badly.
- Leaves against the light glow a little. It is what gives life to a low sun.
- **One wind** for grass, trees, cloth and smoke: same direction and rhythm. Movement in the scenery stays weaker than that of units.
- **It gives way to play:** low and sparse near lanes and build areas, and darker or duller than the pieces.
- The far version keeps the color of the mass.

## Interiors

- **Say where the light comes from:** window, lamp, screen. Without a visible source, the room looks unlit or lit by magic.
- **Inside against outside:** decide the difference in brightness and what happens to the window (white, or with a view). Walking through the door cannot blind for seconds.
- The entrance is the brightest or the most framed point seen from outside.
- Light leaking at the corners: thicker walls, or closed volumes.
- **Seen from above, the roof goes away.** Decide how (cut, fade, only the room one is in), what is seen at the cut of the wall, and whether the removed roof still casts its shadow. If it does, the room is dark for no visible reason.

## Characters

- **Proportion:** how many heads tall. Seen from far away, larger head, hands and weapon. Hold the character at its real height in pixels before deciding.
- **Three blocks of value:** head, torso, legs. The strongest contrast goes where the player must look.
- **Skin in every light of the game and over every ground.** Test the darkest and the lightest tone of the cast: both need to separate from the background, and one recipe of light rarely serves both.
- **Hair is a mass** with one highlight, and not strands.
- **Eyes** only exist from about 200 pixels of height on. Before that, the expression is in the pose.
- **Cloth:** what moves is chosen (cape, scarf), and helps to read direction. The rest is still.
- **What gets its own mesh** is decided here: which clothes are swapped, what flies off, what is only painted. Fur: painted, with tufts only on the outline. Each separate piece costs a draw and hours.
- **Made with MeshMind**, a character is several tasks, from the still body to the clothes: `../../art-tools-3d/references/meshmind.md`.
- Who they are, clothes and object come from `docs/design/story/bible.md`.

## Real places

A city becomes recognizable by **one landmark in silhouette, the relief and the materials**, not by the exact map. Enlarge the landmark, shrink the distances, and keep the order of what one sees. Rights over buildings: `process.md`. Prototype of the map: `../../gd-level-design/references/map-prototype.md`.

## Test

1. The map without pieces, in gray: can one see where to walk and where to build?
2. The same with the pieces: does any texture, plant or decal have more contrast than a unit?
3. Someone from the region looks at the map without a name: which place is it?
