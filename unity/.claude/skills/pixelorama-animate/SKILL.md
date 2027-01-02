---
name: pixelorama-animate
title: Animate a cycle
description: "Build an idle, walk, run or attack cycle from key poses"
# full-description: Build an idle, walk, run or attack cycle from key poses, set timing that reads as motion rather than a metronome, tag it, and review it as a filmstrip. Use when a rigged sprite needs to move.
---

> **Note from skills-jogo, not from the author:** made for Pixelorama with the community Pixelorama-MCP, which can run code inside the program. Without it, use only the drawing rules in '../pixelorama-regras/rules'. Skip the 'concept' step, which asks an AI for an image.

# Animate a cycle

Pixelorama uses **0-based** frame, layer and tag indices. A four-frame cycle is
frames `0..3`, and a tag is `from_frame: 0, to_frame: 3`.

## Before you start

The sprite must be rigged onto named layers — see `pixelorama:rig`. Animating a
flattened sprite means redrawing every frame by hand.

## Procedure

### 0. With a storyboard

If `pixelorama:concept` delivered a storyboard with one panel per frame, import
it after the frames exist:

```text
add_frame(after_frame: 0, count: 3)
import_spritesheet(path: "…/walk-panels.png", frame_width: W, frame_height: H, start_frame: 0)
```

`import_spritesheet` slices the image into equal frames, so the storyboard must
be a single row of equal panels, already scaled to the canvas size — it slices
but does not rescale. Each frame then has its own reference, and
`capture_canvas_image(frame: i)` checks that frame against its panel. The
PixelSpec's per-frame notes and deviations still decide what survives at this
size: a storyboard can suggest a 4px jump the timing cannot carry.

### 1. Plan the key poses

Write them out before touching a frame. For a walk:

1. **Contact** — front foot lands, back foot pushing. Widest stance.
2. **Down** — weight on the front leg, body **lowest**.
3. **Pass** — legs together, body **highest**. The frame everyone forgets, and
   its absence is why a walk looks like sliding.
4. **Up** — pushing off, rising.

Then mirror for the other leg: 8 frames. A 4-frame walk uses contact and pass
per leg.

Idle: 2–4 frames, a breath — chest rises a pixel, shoulders follow one frame
later. Attack: anticipation, strike, hold, recover.

### 2. Create the frames

```text
add_frame(after_frame: 0, count: 7)
```

Already done if a storyboard was imported. Frames are inserted after the given
index; check `get_frames` afterward.

### 3. Block the key poses

Move limbs by moving cels, not by redrawing:

```text
copy_cel(src_frame: 0, dst_frame: 2, src_layer: "arm-near")
transform_cel(dx: 2, dy: -1, layer: "arm-near", frame: 2)
```

Redraw only where a part genuinely changes shape — a foreshortened arm, a
bending knee. Do that redraw from a readback: `get_region` on the part in the
previous key, edit the hex matrix into the new shape, and send only the changed
cells back with `draw_pixels_fast` at the same origin. Copying the rows first
keeps the part's volume from drifting, because every pixel you did not change
stays exactly where it was.

### 4. Look at the keys before adding in-betweens

```text
export_animation(mode: "spritesheet", prefix: "walk", columns: 8, exact_path: "/tmp/walk-strip.png")
```

A vision model reads only the first frame of a GIF, so the filmstrip is the only
way to actually see the motion. Read the PNG, then check volume and height
consistency here, while there are four frames to fix rather than eight.

### 5. Add in-betweens

Only once the keys read. Spacing is your easing: poses close together read slow,
far apart read fast.

```text
tween_cel(src_frame: 0, dst_frame: 4, layer: "cape", dx: 0, dy: 3)
```

`tween_cel` interpolates position across intermediate frames. For secondary
motion — a bob, a breath, a float — use `tween_cel` for a simple drift, or a
small `eval_gdscript` pass for a sine/oscillation. There is no `oscillate` tool.

**Caveat:** offsets round to the nearest pixel, and on small amplitudes (1–2px)
that rounding can make two adjacent frames land on the same value and then jump
— a stutter, not a stumble. Prefer hand keys for primary motion (the walk, the
strike); reach for `tween_cel` for motion nobody is meant to consciously notice.

**Something that grows or shrinks on screen** — a wagon coming down a road, a
bird flying away — is drawn at three or four sizes by hand (far, middle, near),
each a complete little sprite with all its parts, and every frame uses the
nearest one. Do not compute it from a formula and re-rasterise it at each size:
below about 12 px a scaled shape loses or merges its parts, and it changes shape
from frame to frame.

### 6. Set timing

```text
set_fps(fps: 12)
set_frame_duration(frames: [0, 3], duration: 1.5)
set_frame_duration(frames: [1, 2], duration: 1)
```

`set_frame_duration` takes a **multiplier** relative to `1/fps`, not
milliseconds. At 12 fps, `1.0` is 83 ms and `1.5` is 125 ms. Hold contact poses
longer than pass poses. Uniform timing reads mechanical no matter how good the
drawings are. Typical ranges are in
[rules/05-animation.md](../pixelorama-regras/rules/05-animation.md).

### 7. Tag it

```text
add_animation_tag(name: "walk", from_frame: 0, to_frame: 7, color: "#ff5500")
```

Untagged frames are unusable by a game engine. Pixelorama tags have no direction
or loop flag; the game engine decides looping. `get_animation_tags` lists what
exists, and `delete_animation_tag` removes a tag by name or index.

There is no automatic "untagged frames" validation. Check `get_frames` against
`get_animation_tags` and say which frames are uncovered.

### 8. Review

Export the filmstrip again, then run through the animation checks in
[rules/07-review-checklist.md](../pixelorama-regras/rules/07-review-checklist.md): consistent
volume, consistent height, clean loop, anticipation before strong actions,
light that does not move.

For onion skin, `set_onion_skinning(enabled: true, past_frames: 1,
future_frames: 1)` turns on the editor overlay. A subsequent
`capture_canvas_image` may or may not include that overlay; if it does not,
inspect each frame with `get_region` instead.

Run `validate_sprite` across the tag:

```text
validate_sprite(all_layers: true, tag: "walk", palette: "active")
```

There is no `expect` / `layerFrames` / `mustNotOverlap` check. For overlap, use
`get_layer_markers` on each layer and compare coordinate sets for the same
frame.

## Related

[Rules: animation](../pixelorama-regras/rules/05-animation.md),
[layers and rigging](../pixelorama-regras/rules/06-layers-and-rigging.md),
[timing and spacing](../pixelorama-regras/rules/40-timing-and-spacing.md).
For the cycle itself: [idle and breathing](../pixelorama-regras/rules/41-idle-and-breathing.md),
[walk and run](../pixelorama-regras/rules/42-walk-and-run.md),
[jump, fall, land](../pixelorama-regras/rules/43-jump-fall-land.md),
[attacks and impacts](../pixelorama-regras/rules/44-attacks-and-impacts.md),
[secondary motion](../pixelorama-regras/rules/45-secondary-motion.md),
[subpixel animation](../pixelorama-regras/rules/46-subpixel-animation.md),
[top-down animation](../pixelorama-regras/rules/47-top-down-animation.md); animals:
[animal gaits](../pixelorama-regras/rules/51-animal-gaits.md),
[birds and flight](../pixelorama-regras/rules/52-birds-and-flight.md).
Tool recipes: [compatibility guide](../pixelorama-regras/README.md#pixelorama-mcp-compatibility-guide).
