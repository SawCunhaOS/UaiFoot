# Commands of the 3D art programs

Tested by this set on Linux, on 2026-12-31, except where it says otherwise. The programs change: confirm with `--help`.

## Contents
- What was tested
- TextureCraft
- MaterialCraft
- MCP
- Material Maker
- Krita
- Sources

## What was tested

| Program | Version | What was done |
|---|---|---|
| TextureCraft | 0.7.4, compiled from source (MIT or Apache-2.0) | Model dressed with three layers and masks, maps exported for Unity URP, picture taken, MCP answered with 23 tools. Without a video card, 30 s per small model |
| MaterialCraft | 0.5.1, compiled from source (MIT or Apache-2.0) | New material, six maps exported, loaded as a layer in TextureCraft, MCP answered with 21 tools |
| Krita | 5.2.2 | PNG to `.kra` and back, by command |
| Material Maker, ArmorPaint | Not tested | Documentation and articles only |

Compiling needs Rust and takes some minutes: `cargo build --release --locked -p texturecraft-cli`. The ready packages are at https://getartcraft.com/apps.

## TextureCraft

```bash
texturecraft-cli info car.glb                       # materials, triangles and problems in the unwrapping
texturecraft-cli commands --filter mask --json      # what each command accepts
texturecraft-cli run builtin:crate mask.smart.list  # ready masks
texturecraft-cli batch recipe.json
texturecraft-cli export car.tcraft out/ --preset "Unity URP Lit (Metallic Smoothness)" --format png --size 1024
texturecraft-cli render car.tcraft car.png --size 900x700 --view 3d --yaw 35 --pitch 30
```

A recipe is `{"open": ..., "steps": [{"id", "params"}], "save": ...}`. `textures.py paint` writes one beside each project: a good start for your own.

- **A layer is born only in the active texture set.** A model with body, glass and tires has three. The others stay gray, and no error appears. Select each one (`textureSet.select`, by number, in the order of `info`), or repeat the layer in all with `layer.instantiateAll`.
- **Bake before the masks** (`bake.run` with `"ts": "all"`): edge wear and dirt come from the baked maps.
- Useful masks: `edge_wear`, `edge_chipped`, `paint_chips`, `rust_leaks`, `ground_dirt`, `dust_top`, `scratches`, `sun_faded`, `water_stains`.
- Hard edge: `effect.add.levels` in the mask, with `inLow` 0.42 and `inHigh` 0.5.
- Presets: Unity URP, HDRP and Standard, Unreal (packed), Godot, separate maps.
- `--no-prefs` ignores what the person changed in the window: the result is the same on every machine.
- To load a `.mcraft` material, `materialcraft-cli` has to be in the `PATH`.

## MaterialCraft

```bash
materialcraft-cli run sample graph.templates          # starting points
materialcraft-cli new layered ground.mcraft --size 1024
materialcraft-cli nodes                               # every node, with inputs and parameters
materialcraft-cli batch script.json
materialcraft-cli export ground.mcraft out/ --format png
materialcraft-cli render ground.mcraft ground.png
```

The maps come out separate (color, metal, roughness, height, normal, occlusion). For Unity's packing, load the material in TextureCraft and export from there.

## MCP

The installer of this set does this for Claude Code (`.mcp.json`), OpenCode (`opencode.json`) and Antigravity (`.agents/mcp_config.json`). The key `mcp.artcraft` says which programs, and each one costs about 4 thousand tokens where the agent loads every tool at the start: leave only what is in use. By hand:

```bash
claude mcp add texturecraft -- texturecraft-cli mcp --headless --read-root "$PWD/art" --write-root "$PWD/art"
claude mcp add materialcraft -- materialcraft-cli mcp --headless --automation-read-root "$PWD/art" --automation-write-root "$PWD/art"
```

- With the folders locked, it reads and writes only there.
- To work **in the open window**, the person turns on *Edit > Settings > AI Agents* in the program, and `--headless` goes away.
- Each server puts its tools in every conversation. Working only by command, do not connect it.

## Material Maker

Free on itch.io, paid on Steam, MIT. By the documentation, not tested here:

```bash
material_maker --export-material --target Unity -o Assets/Art/Materials ground.ptex
```

The Unity target writes the PNGs and a ready `.mat`; Unreal gets a script. It needs a video card.

## Krita

```bash
krita sign.kra --export --export-filename sign.png
xvfb-run -a krita sign.kra --export --export-filename sign.png    # Linux server, without a screen
```

Without a screen and without `xvfb-run`, it closes with an error.

## Sources

- https://github.com/storytold/texturecraft and https://github.com/storytold/materialcraft (documentation in `docs/control-protocol.md`)
- https://rodzill4.github.io/material-maker/doc/command_line.html and `export.html`
- https://armorpaint.org/download
