# Pixelorama skill pack

Agent workflows for drawing pixel art in **Pixelorama** through the installed
Pixelorama MCP server. This is a Pixelorama adaptation of
[`with-pebbly/aseprite-ai-artist`](https://github.com/with-pebbly/aseprite-ai-artist);
the original craft rules are vendored under `rules/`.

Each skill is a procedure, not a description. They are ordered so mistakes are
caught while they are still cheap.

## Contents

- [Requirements](#requirements)
- [Install](#install)
- [Skills](#skills)
- [Before the first tool call](#before-the-first-tool-call)
- [Pixelorama MCP compatibility guide](#pixelorama-mcp-compatibility-guide)
- [Layout](#layout)
- [Attribution](#attribution)
- [License](#license)

## Requirements

1. **Pixelorama** installed and running (1.1.10 or newer; 1.2+ is supported by
   Pixelorama-MCP), with the PixMcpBridge extension enabled.
2. **Pixelorama-MCP** installed and connected:
   <https://github.com/abidoo22/Pixelorama-MCP>. It provides the toolset these
   skills call.
3. **Node.js 18+** for the MCP server.
4. **An agent that supports Agent Skills** (`SKILL.md`) — OpenCode, Claude
   Code, Codex CLI, Gemini CLI, Cursor, Windsurf, GitHub Copilot, Cline, Amp,
   or another client using the same open format. Fallback instructions for
   agents without native support are in [Install](#install).
5. **Git** or a ZIP download of this skill pack.

There is no headless mode: every action happens in the connected Pixelorama
window. The skill pack calls `list_canvases` first; if that fails, stop and fix
the bridge — do not edit files on disk as a fallback.

## Install

Skills follow the **Agent Skills** standard (`SKILL.md`), so a single copy of
the folder works across many agents. There is no build step and no package
manager: a skill is just a folder containing `SKILL.md` plus supporting files.

The method used here is **copying into the project's skills folder**.

### MCP and skills are two separate things

Skills govern **how the agent works**; the MCP provides the **Pixelorama tools**
the skills call. Both must be ready.

- Pixelorama must be open.
- The PixMcpBridge extension must be enabled.
- The `pixelorama` MCP server must be registered and connected in the agent.
- These skills call `list_canvases` first; if it fails, the agent stops and
  asks for the connection to be fixed.

Registering the MCP differs per agent. Follow the Pixelorama-MCP README, then
adapt it to your agent's config format. Example for OpenCode:

```jsonc
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "servers": {
      "pixelorama": {
        "type": "local",
        "command": [
          "node",
          "/path/to/Pixelorama-MCP/mcp-server/dist/index.js"
        ],
        "protocol": "legacy"
      }
    }
  }
}
```

The example above is only a generic shape. Paths, flags and options may differ
depending on the Pixelorama-MCP version and the agent. Always check the agent's
documentation for the correct MCP format.

### Correct structure

Copy the **contents** of the skill pack into the agent's skills folder, not just
one or two skill folders. The resulting structure:

```text
<skills-dir>/
├── animate/SKILL.md
├── brief/SKILL.md
├── concept/SKILL.md
├── draw/SKILL.md
├── export/SKILL.md
├── fix/SKILL.md
├── new/SKILL.md
├── palette/SKILL.md
├── review/SKILL.md
├── rig/SKILL.md
├── shade/SKILL.md
├── studio/SKILL.md
├── tileset/SKILL.md
├── rules/
└── README.md
```

Why it must be this way:

- Every skill references `../rules/` and `../README.md` (the compatibility
  guide). If only the `draw/` folder is copied, those links break.
- Some agents only scan one level below the skills folder. Nesting skills
  inside an extra wrapper folder can make them undetectable.
- The last folder name containing `SKILL.md` becomes the skill ID: `studio`,
  `draw`, `review`, and so on.

### Copy into a project

#### Linux / macOS

From the project root:

```bash
mkdir -p <skills-dir>

rsync -a \
  --exclude .git \
  --exclude LICENSE \
  /path/to/pixelorama-skill-pack/ \
  <skills-dir>/
```

Replace `<skills-dir>` according to your agent (see the table below). Example
for Claude Code:

```bash
mkdir -p .claude/skills
rsync -a --exclude .git --exclude LICENSE \
  /path/to/pixelorama-skill-pack/ .claude/skills/
```

Alternative without `rsync`:

```bash
mkdir -p <skills-dir>
cp -R /path/to/pixelorama-skill-pack/{animate,brief,concept,draw,export,fix,new,palette,review,rig,shade,studio,tileset,rules} <skills-dir>/
cp /path/to/pixelorama-skill-pack/README.md <skills-dir>/
```

#### Windows PowerShell

From the project root:

```powershell
$src = "C:\path\to\pixelorama-skill-pack"
$dst = ".claude\skills"   # change to match your agent

New-Item -ItemType Directory -Force $dst | Out-Null
Get-ChildItem $src -Force |
  Where-Object { $_.Name -notin @(".git", "LICENSE") } |
  Copy-Item -Destination $dst -Recurse -Force
```

### Skills folder per agent

| Agent | Project skills dir | Global/user dir | Invoke | Notes |
|---|---|---|---|---|
| **OpenCode** | `.opencode/skills/` | `~/.config/opencode/skills/` | `@studio` or a plain request | Run `/reload`; see <https://opencode.ai/docs/skills> |
| **Claude Code** | `.claude/skills/` | `~/.claude/skills/` | `/studio` | Start a new session if the skill does not appear; see <https://code.claude.com/docs/en/skills> |
| **Codex CLI** | `.agents/skills/` | `~/.agents/skills/` | `$studio` or `/skills` | `SKILL.md` must have `name` and `description`; see <https://learn.chatgpt.com/docs/build-skills> |
| **Gemini CLI** | `.agents/skills/` or `.gemini/skills/` | `~/.gemini/skills/` | `/skills list`, `/skills reload` | Skills must sit exactly one level below the skills folder; the workspace must be trusted |
| **Cursor** | `.cursor/skills/` or `.agents/skills/` | `~/.cursor/skills/` | `/` then pick the skill | Also reads `.claude/skills/`; see <https://cursor.com/docs/skills> |
| **Windsurf** | `.windsurf/skills/` | `~/.codeium/windsurf/skills/` | Cascade → Customizations → Skills | Also reads `.agents/skills/`; see <https://docs.windsurf.com/windsurf/cascade/skills> |
| **GitHub Copilot** | `.github/skills/` | `~/.copilot/skills/` | `/skills` | You may need to enable `chat.useAgentSkills`; see the VS Code/Copilot docs |
| **Cline** | `.cline/skills/` | `~/.cline/skills/` | `/` then pick the skill | Also reads `.claude/skills/` and `.clinerules/skills/` |
| **Amp** | `.agents/skills/` | `~/.config/agents/skills/` or `~/.agents/skills/` | A plain request; Amp picks by `description` | See <https://ampcode.com/docs/customize/skills> |

Paths and command names can change between versions. This table is a summary;
the agent's official documentation remains the primary source.

### Verify

After copying, reload/restart the agent as usual, then check the skill:

| Agent | Check |
|---|---|
| OpenCode | `/reload`, then `@studio` |
| Claude Code | start a new session, then `/studio` |
| Codex CLI | `/skills`, then `$studio` |
| Gemini CLI | `/skills reload`, then `/skills list` |
| Cursor | restart Cursor, then type `/` and look for `studio` |
| Windsurf | Cascade → Customizations → Skills |
| GitHub Copilot | `/skills` |
| Cline | type `/` then pick the skill |
| Amp | ask the agent to use a skill; restart if it is still not visible |

Test the Pixelorama connection with a safe request:

```text
use the studio skill to check which Pixelorama canvas is currently open
```

The agent should call `list_canvases` and report the open canvas.

### Invoking a skill

The skill ID is the folder name:

- `studio` — entry point for every request
- `brief` — plan a sprite before drawing
- `concept` — concept sheet / storyboard
- `new` — create a new `.pxo` document
- `palette` — choose and repair palettes
- `draw` — draw
- `shade` — shading
- `rig` — split layers for animation
- `animate` — build a cycle
- `tileset` — tilesets
- `review` — review before finishing
- `fix` — edit existing art
- `export` — export to a game engine

Invocation differs: `/studio` in Claude Code/Cursor, `$studio` in Codex,
`@studio` in OpenCode, or a plain request letting the agent pick by
`description`.

### Update

Copy again with the same command, then reload/restart the agent. `rsync`
overwrites old files. If you use `cp`, delete the old skill folders first so
they do not get mixed up.

### Uninstall

Remove the 13 skill folders, `rules/`, and `README.md` from the agent's skills
folder. Do not delete other files in that folder.

```bash
cd <skills-dir>
rm -rf animate brief concept draw export fix new palette review rig shade studio tileset rules README.md
```

If that skills folder is shared with other projects, do not delete `README.md`
before confirming it really is this pack's README.

This does not remove Pixelorama-MCP, the MCP config, or any Pixelorama project.

### Troubleshooting

| Symptom | Common cause | Fix |
|---|---|---|
| Skill does not appear | Wrong path, file is not `SKILL.md`, or no `description` | Make sure `<skills-dir>/<name>/SKILL.md` exists and the frontmatter has a `description` |
| Skill does not appear in Gemini | Skill is wrapped in an extra folder | Put the 13 skill folders directly in `.agents/skills/` |
| Skill loads but the content is wrong | Another skill has the same ID | The ID is the last folder name; check for duplicates in the project and global folders |
| `../rules/` links are broken | Only the skill folders were copied | Copy `rules/` and `README.md` too |
| `list_canvases` fails | Pixelorama is closed, PixMcpBridge is off, or the MCP is not connected | Open Pixelorama, enable the extension, check the MCP status in the agent |
| Tool not recognised | Pixelorama-MCP version is too old | Update the MCP and the skill pack |
| Changes not picked up | Agent has not reloaded | Reload/restart the agent |

### Fallback for agents without `SKILL.md` support

If the agent does not read Agent Skills, the pack still works as plain
instructions:

1. Keep the pack inside the project, for example
   `tools/pixelorama-skill-pack/`.
2. Add an instruction to `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, or that agent's
   rules file:

   ```text
   For pixel art work with Pixelorama, read
   tools/pixelorama-skill-pack/README.md first.
   For drawing tasks, read and follow
   tools/pixelorama-skill-pack/draw/SKILL.md.
   For review, read tools/pixelorama-skill-pack/review/SKILL.md.
   ```

3. Make sure the `pixelorama` MCP is still registered with that agent.

This fallback is not as strong as native progressive disclosure, but every
procedure and rule remains usable.

### Installation references

- OpenCode: <https://opencode.ai/docs/skills>
- Claude Code: <https://code.claude.com/docs/en/skills>
- Codex: <https://learn.chatgpt.com/docs/build-skills>
- Cursor: <https://cursor.com/docs/skills>
- Windsurf: <https://docs.windsurf.com/windsurf/cascade/skills>
- Amp: <https://ampcode.com/docs/customize/skills>
- Pixelorama-MCP: <https://github.com/abidoo22/Pixelorama-MCP>

## Skills

| Skill | Use when |
|-------|----------|
| `pixelorama:studio` | Any request — picks, orders and runs the others; the default entry point |
| `pixelorama:brief` | The request is open-ended and needs decisions before drawing |
| `pixelorama:concept` | Anything new: art spec → image-model prompt for a concept sheet or storyboard → import it as a reference |
| `pixelorama:new` | Starting a fresh `.pxo` document |
| `pixelorama:palette` | Choosing, building or repairing colours |
| `pixelorama:draw` | The main drawing work |
| `pixelorama:shade` | Flat art needs volume |
| `pixelorama:rig` | A character needs to be animatable |
| `pixelorama:animate` | Building a cycle |
| `pixelorama:tileset` | Level art and anything that repeats |
| `pixelorama:review` | Before saying anything is finished |
| `pixelorama:fix` | Editing art that already exists |
| `pixelorama:export` | Handing files to a game engine |

`submit` is intentionally absent: the Aseprite gallery contract requires
`.aseprite` sources and an Aseprite plugin version, so it cannot accept a
Pixelorama project. Save the `.pxo` and export the files instead.

The skill ID is the folder name: `studio`, `draw`, `review`, and so on.
Invocation syntax depends on the agent — `@studio` in OpenCode, `/studio` in
Claude Code, `$studio` in Codex, or a picker in Cursor/Windsurf. The
`pixelorama:` prefix in this table is documentation only, not part of the ID.

## Before the first tool call

The compatibility guide below is the authoritative tool reference: connection
check, 0-based indices, `.pxo` paths, palette semantics, the grid →
`draw_pixels_fast` recipe, preview/readback/diff/compare recipes, validation,
export, and the list of features the MCP does not provide.

The short version:

- **0-based** frames, layers and tags.
- **`.pxo`**, not `.aseprite`.
- Palettes are references, not locks; run `remap_to_palette` and
  `validate_sprite`.
- Most draw tools do not honour a selection mask; scope by layer and exact
  coordinates.
- One `batch_commands` or `draw_pixels_fast` call is one undo step.
- `capture_canvas_image` is how you look at the result. A tool result saying
  pixels changed is not evidence the sprite is right.

## Pixelorama MCP compatibility guide

This pack drives **Pixelorama** through the installed `pixelorama` MCP server
([Pixelorama-MCP](https://github.com/abidoo22/Pixelorama-MCP)).
It does not use Aseprite, headless Aseprite, `.aseprite` documents, or the
Aseprite gallery contract.

All tool names below are MCP tool names. Depending on the client, they may be
exposed as `pixelorama.create_canvas`, `pixelorama_create_canvas`, or simply
`create_canvas`; use whatever prefix your client shows. Every tool below is
part of the server's catalog — if a name is not here, do not invent it.

### Before anything: connect and read

```text
list_canvases
get_canvas_info
```

`list_canvases` is the health check: if it fails, Pixelorama is not running,
the bridge extension is disabled, or the MCP server cannot reach it. Stop and
tell the user what to fix. There is **no headless mode** in this MCP.

Then read what already exists:

```text
describe_canvas
get_layers
get_frames
get_animation_tags
list_palettes
get_palette_colors
```

Never assume layer names, frame counts, or palette contents. Drawing into the
wrong layer is the most common way an agent damages a user's file.

### Non-negotiable differences from Aseprite

| Topic | Pixelorama MCP |
|---|---|
| Frame / layer / tag indices | **0-based everywhere** |
| Project file | `.pxo` via `save_project` |
| Colour mode | Always RGBA; no indexed mode |
| Palette | A reference, not a drawing lock. Snap afterwards with `remap_to_palette`; verify with `validate_sprite` |
| One undo step | One `batch_commands` call or one `draw_pixels_fast` call |
| Selection | Some tools honour it (`transform_selection`, `apply_gradient`, `apply_dithering`), most draw tools do not. Scope edits by **layer + coordinates** |
| Groups | `create_layer_group` exists, but there is no MCP tool to move an existing layer into a group. Use flat, uniquely named layers for rigs |
| Animation timing | `set_fps` plus `set_frame_duration` multipliers, not milliseconds |
| Tags | `add_animation_tag` has from/to only; no direction or loop flag |

### Canonical recipes

#### Create, save, open

```text
create_canvas(width: 32, height: 32, name: "knight")
save_project(path: "/home/user/art/knight.pxo")
open_project(path: "/home/user/art/knight.pxo")
```

`create_canvas` opens a new tab. `save_project` without a path saves a project
that already has one. Save before exporting: export tools do not save the
document.

#### Target a layer and frame

Most drawing tools accept `layer` and `frame` directly. This is safer than
switching the active cel first:

```text
draw_rect(x: 8, y: 8, width: 16, height: 16, color: "#5f574f", layer: "base", frame: 0)
```

Layer handles may be an index, a stable ID, or a name. Prefer the name. If two
layers share a name, use the stable ID returned by `get_layers`.

#### The grid loop: ASCII rows to pixels

There is no grid drawing operation. The equivalent is a flat
`[x, y, "#hex", ...]` array for `draw_pixels_fast`.

```js
// rows are top-to-bottom; every row must have the same width
const rows = [
  "....OOOO....",
  "..OOOOOOOO..",
  ".OOOOOOOOOO.",
  "OOOOOOOOOOOO",
  "OOOOOOOOOOOO",
  ".OOOOOOOOOO.",
];
const legend = { O: "#5f574f", ".": "#00000000" };
const origin = { x: 8, y: 10 };

const data = [];
rows.forEach((row, dy) => {
  [...row].forEach((ch, dx) => {
    const color = legend[ch];
    if (color === undefined) throw new Error(`unknown glyph ${ch}`);
    data.push(origin.x + dx, origin.y + dy, color);
  });
});

// send data to draw_pixels_fast with the target layer/frame
```

Important:

- Every row must be the same length. Reject ragged input instead of guessing.
- A `.` cell is sent as `#00000000` **when the edit should erase**. If you
  only want to add pixels over existing art, omit transparent cells from
  `data` instead.
- `draw_pixels_fast` is a single undo step. For a large canvas, chunk the
  array at roughly 15,000 pixels per call.
- To read a region back in the same shape, use `get_region`; it returns a 2D
  matrix of hex colours. `get_canvas_snapshot` returns an indexed grid plus a
  colour table if you prefer indices.

#### Batch shapes and text

`batch_commands` runs up to 200 Pixelorama tool calls in order in one round
trip. It is the replacement for a multi-op `draw` call:

```json
{
  "operations": [
    { "tool": "draw_rect", "params": { "x": 11, "y": 12, "width": 10, "height": 10, "color": "#5f574f", "layer": "base" } },
    { "tool": "draw_ellipse", "params": { "cx": 16, "cy": 7, "rx": 4, "ry": 4, "color": "#5f574f", "layer": "base" } },
    { "tool": "draw_text", "params": { "text": "LV 3", "x": 8, "y": 2, "scale": 1, "color": "#ffffff", "layer": "ui" } }
  ]
}
```

`batch_commands` does not allow nested `batch_commands` or `eval_gdscript`.
`draw_text` returns a `bounding_box` in its response; use it to centre text.

#### Preview and inspect

```text
capture_canvas_image(scale: 4)
fit_viewport
```

`capture_canvas_image` returns a real image artifact of the composited visible
layers. Use `scale: 1` for the honest read and `scale: 4` or `8` for pixel
inspection. `fit_viewport` is for the user's editor; call it when finished.

For exact pixels:

```text
get_region(x: 8, y: 10, width: 12, height: 6, layer: "base", frame: 0)
get_canvas_snapshot(x: 0, y: 0, width: 32, height: 32)
```

#### Diff an edit

There is no native diff tool. Snapshot the layer before editing, then compare
the edited cel against the snapshot with `eval_gdscript`:

```text
duplicate_layer(index: "base")
# get_layers now shows the duplicate; use its stable ID or new name
set_layer_name(index: "<duplicate id or name>", name: "snapshot-base")
set_layer_visibility(index: "snapshot-base", visible: false)
```

Make the edit. Then:

```gdscript
func run(api, image: Image, project, params: Dictionary) -> Dictionary:
    var other: Image = api.get_layer_image(params.get("snapshot", "snapshot-base"))
    var min_x: int = 1 << 30
    var min_y: int = 1 << 30
    var max_x: int = -1
    var max_y: int = -1
    var changed: int = 0
    for y in range(image.get_height()):
        for x in range(image.get_width()):
            if image.get_pixel(x, y) != other.get_pixel(x, y):
                changed += 1
                min_x = mini(min_x, x)
                min_y = mini(min_y, y)
                max_x = maxi(max_x, x)
                max_y = maxi(max_y, y)
    if changed == 0:
        return { "changed": 0 }
    return {
        "changed": changed,
        "bounds": { "x": min_x, "y": min_y, "width": max_x - min_x + 1, "height": max_y - min_y + 1 }
    }
```

Pass `{ "snapshot": "snapshot-base" }` as `params`, and target the edited layer
with `layer`. Delete `snapshot-base` when done. If the bounds span the whole
sprite after a hand edit, something else moved.

#### Compare against a reference

There is no side-by-side `compare` tool. The reliable recipe:

1. Add a reference layer: `add_layer(name: "reference")`.
2. `import_image(file_path: "...", create_new_canvas: false)` with the reference
   layer active.
3. Set its opacity to about 0.4 and capture; toggle it to compare.
4. Draw on the art layer, not the reference layer.
5. Hide or delete the reference layer before export.

For a storyboard with one panel per frame, `import_spritesheet` is better: give
it the panel width/height and it imports each panel as a sequential frame. It
slices but does not rescale, so pre-scale the panels to the canvas size first.

#### Filmstrip and onion skin

`capture_canvas_image` captures one frame. For a filmstrip:

```text
export_animation(mode: "spritesheet", prefix: "walk", columns: 8, exact_path: "/tmp/walk-strip.png")
```

Then read the PNG. For onion skin, `set_onion_skinning(enabled: true,
past_frames: 1, future_frames: 1)` turns on the editor overlay; a subsequent
`capture_canvas_image` may or may not include that overlay. If it does not,
inspect neighbours with `get_region` on each frame instead.

#### Palettes and ramps

```text
suggest_palette(theme: "PICO-8")
create_palette(name: "knight", colors: ["#1d2b53", "#7e2553", "..."])
switch_palette(name: "knight")
generate_color_ramp(base_color: "#c04030")
add_palette_color(colors: ["#...", "#..."])
get_palette_usage(top: 32)
validate_sprite(palette: "knight", all_layers: true)
```

There is no `sample_palette` from an image. Import the reference, then read its
colours with `get_palette_usage`. There is no ΔE near-duplicate analyzer; list
colours and judge them by eye or with `validate_sprite`.

To snap existing art onto a palette:

```text
remap_to_palette(palette_colors: ["#1d2b53", "#7e2553", "..."], layer: "base")
```

`remap_to_palette` works on a whole cel, not a selection.

#### Frames, tags, cels, timing

```text
add_frame(after_frame: 0, count: 7)
duplicate_frame(index: 0, count: 1)
delete_frame(index: 3)
copy_cel(src_frame: 0, dst_frame: 2, src_layer: "arm-near")
transform_cel(dx: 2, dy: -1, layer: "arm-near", frame: 2)
tween_cel(src_frame: 0, dst_frame: 4, layer: "cape", dx: 0, dy: 3)
clear_cel(frame: 3, layer: "base")
set_fps(fps: 12)
set_frame_duration(frames: [0, 1, 2, 3], duration: 1.5)
add_animation_tag(name: "walk", from_frame: 0, to_frame: 7)
get_frames
get_animation_tags
```

`set_frame_duration` sets a **multiplier** relative to `1/fps`. At 12 fps a
multiplier of 1 is 83 ms; 1.5 is 125 ms. There is no `oscillate`; use
`tween_cel` or a small `eval_gdscript` pass.

#### Validate

```text
validate_sprite(all_layers: true, all_frames: true, palette: "active")
```

It reports enclosed holes, orphan pixels, unique colour count, bounding boxes,
and palette compliance. It does **not** have `expect`, `layerFrames`, or
`mustNotOverlap`. For overlap checks, use `get_layer_markers` on each layer and
compare the coordinate sets for the same frame.

#### Export

| Target | Call |
|---|---|
| Single PNG | `export_image(path, frame, scale)` |
| Per-frame PNGs | `export_animation(path, prefix, mode: "frames")` |
| Spritesheet | `export_animation(path, prefix, mode: "spritesheet", columns, tag, exact_path)` |
| Aseprite-compatible atlas JSON | `export_aseprite_json(target_dir, base_name)` |
| Animated GIF / APNG | `export_gif(path, scale, tag)` / `export_apng(...)` |
| Godot `SpriteFrames` | `export_godot_spriteframes(target_dir, sprite_name, animation_name, fps, loop)` |
| Tileset PNG + JSON | `export_tileset(export_path, tile_size, generate_metadata)` |
| Godot `TileSet` | `export_godot_tileset(target_dir, tileset_name, tile_size)` |
| Editable source | `save_project(path)` — the `.pxo` is the asset |

There is no `byTag` split, `padding`, slice/9-patch export, or wangset/blob47
export. Export each tag as its own spritesheet with `export_animation(tag: …)`.

### What the MCP does not do

| Missing | Workaround |
|---|---|
| Headless / detached mode | Work only against the live Pixelorama instance; if the bridge is down, stop |
| `preflight` | `list_canvases` / `get_canvas_info` |
| `look diff` | Snapshot layer + `eval_gdscript` |
| `look compare` | Hidden reference layer + `capture_canvas_image` |
| `look filmstrip` | `export_animation(mode: "spritesheet")` |
| `look onion` capture | `set_onion_skinning` + capture, or inspect each frame |
| `validate expect` | `validate_sprite` + `get_layer_markers` |
| Tileset packing / dedupe / autotile | `create_tileset_canvas`, `check_seamless_tile`, `export_tileset`; author tiles manually |
| Slices / 9-patch / atlas padding | Export per tag; keep the `.pxo` as the source |
| `sample_palette` from an image | `import_image` + `get_palette_usage` |
| 2,000 Lospec palettes | `suggest_palette` + your own `create_palette` |
| Gallery submission | Removed from this pack; save `.pxo` and export |

## Layout

```
README.md              this file: install, skills, and MCP compatibility guide
LICENSE                MIT licence text
rules/                 62 craft rules, adapted and vendored
brief/SKILL.md
concept/SKILL.md
new/SKILL.md
palette/SKILL.md
draw/SKILL.md
shade/SKILL.md
rig/SKILL.md
animate/SKILL.md
tileset/SKILL.md
review/SKILL.md
fix/SKILL.md
export/SKILL.md
studio/SKILL.md
```

Skills reference `rules/` rather than restating craft, so a rule has exactly
one place to be wrong. Tool references use the Pixelorama MCP names; if your
client prefixes them, use the prefixed form it shows.

## Attribution

This skill pack is a Pixelorama-MCP adaptation of
[`with-pebbly/aseprite-ai-artist`](https://github.com/with-pebbly/aseprite-ai-artist).

The original skill texts and the 62 files under `rules/` are © 2026
with-pebbly and contributors, released under the MIT License. The full license
text is in `LICENSE`.

Pixelorama-MCP is an independent open-source project:
[`abidoo22/Pixelorama-MCP`](https://github.com/abidoo22/Pixelorama-MCP), also
MIT licensed. This pack is not affiliated with or endorsed by Orama Interactive
(Pixelorama) or by with-pebbly.

Pixelorama is a trademark of Orama Interactive. Aseprite is a trademark of
Igara Studio S.A. This project is not affiliated with either.

## License

MIT. See [LICENSE](LICENSE) for the full text.
