# Light and shadow

## Contents
- The light rule
- Baked, mixed or real time
- Five shadows, five jobs
- The color of the shadow
- Hard or soft
- When the shadow gets in the way
- Color by place and hour
- The color that arrives on the screen
- Fog and image effects
- Setting it up: Unity
- Setting it up: Unreal
- Test

## The light rule

Write it as if explaining to someone who will light a scene without you:

- **Main light:** direction in relation to the camera, height, color, strength. One per scene.
- **Direction and reading:** light coming from the side shows form. From behind the camera, it flattens. From behind the piece, it draws the outline and darkens the front.
- **Height is identity.** Low sun, long shadow, warm: end of the day. High sun, short shadow, hard: noon. In a game seen from above, very long shadows cross lanes and hide units.
- **Fill:** color and strength of the light from the sky. It decides how dark the shadow gets.
- **Edge light:** separates the piece from the background. It may be a light, or part of the material, which works in any scene. Team Fortress 2 separates characters with bright edges instead of dark lines.
- **Minimum:** the important piece never goes below a brightness. Give it a little light of its own.
- **Extra lights** have a job: attract, warn, tell a place apart. Lamp without a job is decoration that costs.

## Baked, mixed or real time

One question decides: **does the light move, or does something large appear, fall or get built?**

| Way | Good when | Loses |
|---|---|---|
| Baked | Fixed light and fixed scenery, weak machine, phone | Each change bakes again. What moves needs probes |
| Mixed | Fixed sun, pieces that move and cast shadow | Two kinds of shadow must agree where they meet |
| Real time | Day that passes, building, destruction | Time per frame. Bounced light costs apart |

Bounced light: in Unity, Adaptive Probe Volumes for what is baked. Real-time bounce in URP is recent: read its state in the project's version. In Unreal, Lumen, or baked light when the machine cannot take it. Setting it up: `unity-editor-lighting` or `unreal-editor-lighting`.

## Five shadows, five jobs

| Shadow | What it tells | Decide |
|---|---|---|
| Of the form (the dark side of the piece) | Volume | How many tones, where it cuts, which color |
| Cast on the ground | Where the light comes from, how high something is | Length, hardness, who casts |
| Of contact (dark where it touches the ground) | That it is resting, not floating | Always present in pieces that touch the ground |
| Ambient occlusion (corners) | Weight, age, dirt | How strong. In flat color styles, little or none: it turns into dirt |
| Blob (a painted spot under it) | Position of something that jumps or flies | Prefer it when knowing where it falls matters more than realism |

A thing that flies or jumps needs the shadow on the ground right below it, even with a low sun: it is how the player measures. Then use a blob, or a second mark.

**Who does not cast:** grass, small debris, particles, thin wires, interface in the world. Each one costs, and together they make noise.

## The color of the shadow

- **Never pure black.** Black kills the color of the piece and hides what matters.
- **It has a hue, not only less light.** Warm light with cool shadow, or the reverse. In Team Fortress 2, shadow goes to cool colors, and saturation goes up at the border between light and dark.
- **Same family in the whole game**, even when the light changes: it is what makes different places look like the same game.
- **Skin, cloth and metal may have their own tint.** Guilty Gear Xrd uses its own shadow color per material, and skin goes to red.

## Hard or soft

| | Hard edge | Soft edge |
|---|---|---|
| Says | Strong sun, graphic, comic | Cloudy, calm, realistic |
| Good with | Flat color, toon, outline | PBR, painted |
| Fails when | Resolution is low and the edge becomes stairs | Everything becomes a blur and the piece floats |

The border of the form shadow and that of the cast shadow should agree. Hard tones on the character with a blurry shadow on the ground look like two games.

**Toon:** the engine's light does not always fall well on the face. Guilty Gear Xrd gives each character its own light and corrects normals by hand. It is art work per character: count it in the hours, or keep faces simple.

## When the shadow gets in the way

- What the player needs to see (enemy, trap, item, range circle) is tested **inside the shadow**.
- The shadow of a building over a lane: lower the building, turn the sun or lighten the shadow. Start with the first: it changes one place only. The sun and the strength of the shadow change the whole game.
- Shadow as a clue (something hidden that only its shadow gives away) needs to be taught once, in a safe place.
- Moving sun: decide the hours at which the game must be readable, and test the worst one.

- **Contact shadow in Unity:** in URP, ambient occlusion with a small radius, or a blob. HDRP has its own contact shadows.

## Color by place and hour

**One sheet per place**, with the same fields: main light (direction, height, color, strength), fill, fog, sky, exposure, and a screenshot. The next place starts from a copy.

Make a strip with one small picture per place or moment, in order. It is the color script. In it one sees whether the game tires, repeats, or saves the strongest color for the right moment.

- **Gameplay colors do not change** with place or hour: friend, enemy, danger and item are recognized in every one. Test the four against each light.
- What changes: sky, fog, fill, ground, vegetation.
- **Night is told by hue and contrast, not by darkness.** Blue is the common choice, not the only one: green, violet and warm city light work, as long as it is one. Lower the brightness of the scenery before that of the pieces, and use lights that point to what matters.
- **A day that passes** is made of 3 or 4 key hours, each approved as a place. Between them, color, strength, fill and fog are interpolated, and exposure is not left to chance. Each role has a minimum brightness that holds in all.

## The color that arrives on the screen

The color chosen in the palette goes through light, exposure and tone mapping. **It never arrives the same.** Choose the tone mapping before the palette, and check with an eyedropper on a screenshot.

- **Unity:** *Neutral* changes hue and saturation little; *ACES* gives contrast and changes both. Recent versions of URP also offer AgX: compare the three on the same screenshot. For stylized with an approved palette, start with Neutral or none.
- **Unreal:** the filmic curve is on by default and changes strong colors. Adjust it once for the project, not per scene (*Slope*, *Toe*, *Shoulder*, *Black Clip*, *White Clip* in the post process volume), and correct exposure with exposure compensation, not with gain.
- **Glowing colors turn white** as strength goes up. The hue of a laser is in the glow around it, not in the center.
- **Fixed exposure** in games with a fixed camera or with a color code: automatic exposure, which Unreal and HDRP use, changes the meaning of the colors when something bright enters.
- **Interface** is drawn after the effects, so that its color does not change. Whether that happens depends on how it is drawn: `art-ui-3d`.
- **HDR screens** show another curve. If the game offers HDR, approve the palette there too.
- Linear color space. Changing it in the middle of the project changes everything.

## Fog and image effects

Each one enters with a job, and leaves if it does not do it:

| Effect | Good for | Harms when |
|---|---|---|
| Fog | Depth, hiding the end of the map, climate | It erases the silhouette of who is coming |
| Bloom | Saying that something shines | Everything shines |
| Vignette | Closing the scene in a cutscene | It darkens the border where enemies enter |
| Depth of field | Menu, photo, dialogue | During play, it blurs what matters |
| Motion blur, shake, grain, chromatic aberration | A short moment | Always on. Give the option to turn off |

## Setting it up: Unity

- **Fill and color of the shadow:** Lighting window, Environment tab: skybox, gradient of three colors or one color. It is the simplest way to tint the shadow in URP. *Realtime Shadow Color* only works in the Subtractive lighting mode.
- **Shadow tone by image:** *Shadows Midtones Highlights* in the volume. It dyes everything that is dark, not only shadows.
- **Sharpness in URP:** the shadow map is spread over *Max Distance*. **Lower the distance before raising the resolution.** With a fixed camera from above, the distance is known: use just over what the camera reaches. Then resolution, cascades, soft shadows and their quality. With a camera far from everything, one or two cascades may be enough: compare in the Rendering Debugger.
- **Striped surface** (acne): raise the bias a little. **Shadow detached from the piece:** the bias is too high. Move one at a time.
- **Shadow that appears and vanishes:** too many lights with shadow in view.
- **HDRP:** distance and cascades are in the volume, and resolution in each light.

## Setting it up: Unreal

- **Fill:** Sky Light. **Look of the shadow:** its color and strength, and the source angle of the directional light, which softens the edge.
- **Virtual shadow maps** were made for Nanite. Geometry without Nanite costs much more in them, and light that moves, or pieces with wind, throw the stored part away on every frame.
- **Contact shadows** are for small detail in maps without virtual shadows. With them, they are usually unnecessary.
- **Lumen** wants closed walls of some thickness (Epic says at least 10 cm, for software tracing). Thin plates leak light. It does not serve phones or VR.

Names and defaults change: confirm in the documentation of the project's version.

## Test

1. **Gray sphere, white sphere and one finished piece**, in every light of the game. If the spheres look wrong, the piece is not to blame.
2. The important pieces in the lightest and in the darkest point of the map.
3. The sheet of `scripts/screens.py`: how much of the screen is almost black? Is there something important there?
4. The camera moving and at the two ends of the zoom: does the shadow shake or change in jumps?
5. With shadows turned off: what was lost? What nobody misses may be cut on the weak machine.
