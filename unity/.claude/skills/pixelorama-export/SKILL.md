---
name: pixelorama-export
title: Export game-ready assets
description: "Produce the files an engine actually consumes — spritesheets with atlases"
# full-description: Produce the files an engine actually consumes — spritesheets with atlases, GIFs, scaled PNGs — with the tags and layout the target needs. Use when work is finished and needs to leave Pixelorama.
---

> **Note from skills-jogo, not from the author:** made for Pixelorama with the community Pixelorama-MCP, which can run code inside the program. Without it, use only the drawing rules in '../pixelorama-regras/rules'. Skip the 'concept' step, which asks an AI for an image.

# Export game-ready assets

## Ask what consumes it

The target decides the format, and guessing produces files someone has to
re-export. If you do not know, ask — it is one question.

| Target | Wants | Pixelorama tool |
|--------|-------|-----------------|
| Unity | Spritesheet PNG + JSON atlas | `export_aseprite_json` |
| Godot 4 (animated sprite) | Frame PNGs + `SpriteFrames` `.tres` | `export_godot_spriteframes` |
| Godot 4 (tiles) | Tileset PNG + `TileSet` `.tres` | `export_godot_tileset` |
| Web / canvas / Phaser | Spritesheet PNG + JSON | `export_animation(mode: "spritesheet")` + `export_aseprite_json` |
| Tiled / custom engine | Tileset PNG + JSON | `export_tileset` |
| Preview for a human | GIF or APNG | `export_gif` / `export_apng` |
| Print / social | PNG at 4–8× | `export_image(scale: 4…)` |
| Editable source | `.pxo` | `save_project` |

There is no `byTag` split, no `padding` parameter, no slice/9-patch export, and
no wangset export. For per-tag sheets, call `export_animation` once per tag with
its `tag` and `exact_path`.

## Before exporting

Run `pixelorama:review`. Exporting broken art just distributes it.

Then check specifically:

- **Tags exist and are named the way the engine expects** — `idle`, `walk`,
  `attack`. `get_animation_tags` lists them; `get_frames` shows the durations.
  Pixelorama does not error on untagged frames, so check coverage yourself.
- **The reference layer is hidden or deleted**, and so is the sketch layer.
  `set_layer_visibility` or `delete_layer`.
- **Frame durations are set.** GIF, APNG and most engines read timing from the
  file. `get_fps` and `get_frames` confirm them.
- **The document is saved.** Export does not save the `.pxo`.

## Exporting

**Spritesheet** — what an engine usually wants:

```text
export_animation(mode: "spritesheet", prefix: "knight", columns: 8, scale: 1,
                 exact_path: "…/knight.png")
```

Set `columns` to the layout you want; omit it to pack every exported frame in
one row. Use `tag: "walk"` to export one tag. There is no padding option, so
leave a transparent cell of space in the art itself if the engine bleeds at
non-integer zoom.

**Atlas JSON** — for Unity, Phaser, Bevy and similar:

```text
export_aseprite_json(target_dir: "…/export/", base_name: "knight")
```

Writes a spritesheet plus Aseprite-compatible `.json` metadata.

**Animation preview for a human:**

```text
export_gif(path: "…/walk.gif", scale: 4, tag: "walk")
```

`export_apng` is available when GIF's 256-colour palette is not enough.

**Scaled PNG** — for a store page or a README:

```text
export_image(path: "…/knight@8x.png", frame: 0, scale: 8)
```

Integer scale only. Nearest-neighbour. Any other kind of resize destroys the
thing you made.

**Godot 4:**

```text
export_godot_spriteframes(target_dir: "…/assets/characters/", sprite_name: "knight",
                          animation_name: "walk", fps: 12, loop: true)
export_godot_tileset(target_dir: "…/assets/tilesets/", tileset_name: "terrain", tile_size: 16)
```

These write native `.tres` resources as well as the PNGs.

## Save the source

Exporting does not save the working document.

```text
save_project(path: "…/knight.pxo")
```

The `.pxo` file is the asset. The PNGs, GIFs and `.tres` files are build
artifacts. Keep the `.pxo` in version control or next to the game project.

## Report

List the files you wrote, their dimensions, the frame count and the tags. State
the atlas index convention (row-major, frame order) and the tag ranges. That is
what the person wiring them into the engine needs.

## Related

[Rules: review checklist](../pixelorama-regras/rules/07-review-checklist.md),
[animation](../pixelorama-regras/rules/05-animation.md).
Tool recipes: [compatibility guide](../pixelorama-regras/README.md#pixelorama-mcp-compatibility-guide).
