---
name: art-tools-2d
description: "Chooses, installs and operates free 2D art programs for games"
# full-description: Chooses, installs and operates free 2D art programs for games, including the ArtCraft suite (PhotoCraft, VectorCraft, AniCraft), Krita, Pixelorama, LibreSprite, Inkscape, Tiled and LDtk, also by command line and MCP. Use when the user mentions ArtCraft, Craft Apps, which program to use for sprites, installing a drawing program, batch export or connecting Claude to an art program. Not for visual rules (art-direction-2d) or importing into the engine (art-import-2d), or textures and materials for 3D (art-tools-3d).
---

# 2D art tools

**Single goal:** the right free program, installed, with the agent able to operate it when possible.

**Team:** references and program versions with `game-researcher` (Haiku). Independent pieces go to one `game-artist` each, after the style is approved, and `game-art-reviewer` looks at them. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before choosing

Craft Apps change every week. Check version and license on the official page before recommending one. `references/commands.md` records when the commands were last tested.

## "ArtCraft" means two things

- **Craft Apps**: real programs, open and free (MIT or Apache-2.0), for Windows, macOS, Linux and mostly also the browser. **These are the ones used here.**
- **ArtCraft**, the main application: creates images and video with AI. Do not use it unless the user asks, because it changes the art direction and the store declaration.

## Choose

Read `[art]` in the configuration first: what is filled there wins, and what the user chooses now is written there (`draw_2d`, `vector`). The approved colors go into the programs with `../art-tools-3d/scripts/textures.py palette`, in 2D too. Textures on a 3D model: `art-tools-3d`.

| Need | First | Alternative |
|---|---|---|
| Pixel art and frame-by-frame animation | **Pixelorama** | LibreSprite |
| Painting, scenery, hand-made art | **Krita** | PhotoCraft |
| Adjust, cut and compose layers, open PSD | **PhotoCraft** | Krita, GIMP |
| Vector: icon, logo, piece that changes size | **Inkscape** | VectorCraft |
| Animation by parts and interpolation | **AniCraft** | Unity itself, with bones |
| Building tile maps | **LDtk** | Tiled |
| Repeating textures, by nodes | Material Maker | MaterialCraft (`art-tools-3d`) |

**Mature or alpha?** Krita, Inkscape, Pixelorama, LibreSprite, Tiled and LDtk are stable. Craft Apps declare themselves alpha or in development: great to operate by command, but always keep a copy in an open format (PNG, SVG, ORA) and do not leave the only original of months of work in one of them.

Two programs are enough for a small game: one to draw and one for maps.

## Install

| Program | Linux | Windows and macOS |
|---|---|---|
| Craft Apps | Flatpak, `.deb` or AppImage at https://getartcraft.com/apps, or **ArtCraft Launcher**, which installs and updates all | Same page |
| Krita | Flatpak or AppImage at https://krita.org | Same page |
| Pixelorama | https://pixelorama.org, itch.io or Flatpak | Same page |
| Inkscape, Tiled | System package manager or Flatpak | Official page |
| LDtk | https://ldtk.io | Same page |

Get a yes before installing.

## By command line

What the agent can do without opening a window. Details and examples in `references/commands.md`:

| Program | Can |
|---|---|
| **AniCraft** (`anicraft-cli`) | Draw, animate and export a sprite sheet with JSON. Tested in this set |
| **PhotoCraft** (`photocraft-cli`) | Convert, batch process, open `.kra` and `.psd` |
| **VectorCraft** (`vectorcraft-cli`) | Edit and export vector |
| **Krita** | Export `.kra` to PNG and frame sequences |
| **Pixelorama** | Export sheets and GIF without a window |

## Connect to Claude through MCP

Craft Apps ship an MCP server. With locked folders, it reads and writes only where you say:

```bash
claude mcp add anicraft -- /path/anicraft-cli mcp --headless \
  --automation-read-root "$PWD/art" --automation-write-root "$PWD/art"
```

The programs are young and options change: confirm with `--help`.

To work in the open window, enable in the program's preferences the option that lets agents use it. Pixelorama has a **community** MCP that can run code inside the program: use it on a committed project.

## Folders

Follow the names the project already uses. Example:

```
art/                   editable originals (.pxo .kra .svg .anicraft .ldtk), in Git LFS
  characters/ scenery/ interface/ effects/
Assets/Art or Content/Art      only exported files
```

Never keep the original **only** in the engine. Lose the editable file and you lose the piece.

## Check

- The program opened, saved and exported a PNG with a transparent background.
- The PNG passed `sheet.py` from `art-import-2d`.
- The originals are under version control.

## What Claude does well and does not

Well: geometric pieces, icons, tiles, palettes, color variations, assembly, export, checks, animation by parts. Poorly: expressive faces, hands, lively poses, moody painting. For those it prepares size, palette, guide and layers, and **the user draws**. Always open the image before saying it is ready.
