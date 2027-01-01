---
name: pixelorama-tileset
title: Build a tileset
description: "Design seamless tiles and autotile sets, or rebuild a hand-painted mockup"
# full-description: Design seamless tiles and autotile sets, or rebuild a hand-painted mockup as a reusable grid, then export for Tiled or Godot. Use for level art, terrain and anything that repeats.
---

> **Note from skills-jogo, not from the author:** made for Pixelorama with the community Pixelorama-MCP, which can run code inside the program. Without it, use only the drawing rules in '../pixelorama-regras/rules'. Skip the 'concept' step, which asks an AI for an image.

# Build a tileset

Pixelorama-MCP has a tile-grid canvas, a seam checker, a live tile preview, and
tileset exporters. It does **not** have an automatic mockup packer or a
blob47/wangset exporter. This workflow uses what exists and is honest about the
manual part.

## Decide the grid before anything else

The tile size is the one decision everything else depends on, and it belongs to
the game, not to the art. Ask if you do not know it. 16×16 and 32×32 are the
common answers.

Create the grid:

```text
create_tileset_canvas(tile_size: 16, columns: 8, rows: 8, name: "terrain")
```

The canvas is `columns × tile_size` wide and `rows × tile_size` tall. Each tile
occupies a fixed cell; keep a map of cell `(col, row)` → tile name, because the
export is a plain atlas and does not carry names.

## Seamless tiles

A tile is seamless when its right edge continues into its own left edge, and its
bottom into its own top.

Method that works:

1. Draw the tile's interior first, ignoring edges.
2. Draw the edge pattern on one side.
3. `get_region` the first and last columns and make them continue into each
   other. This is exact work; do it in the hex matrix, not by eye.
4. Same for the top and bottom rows.
5. Turn on `set_tile_mode(mode: "both")` and inspect the 3×3 live preview. Seams
   show up immediately when tiled; they are invisible in isolation.
6. Run `check_seamless_tile(tile_width: 16, tile_height: 16)` and fix what it
   reports. `fix_seams: true` can blend a border automatically, but inspect the
   result: an automatic blend can soften a deliberately hard edge.

**Avoid a repeating feature.** A distinctive rock in the middle of a grass tile
becomes a visible grid the moment it repeats. Keep repeating tiles low-contrast
and put the distinctive elements in occasional variant tiles.

## Autotiling

Pixelorama-MCP exports a plain PNG atlas plus JSON metadata
(`export_tileset`). It does not write a Tiled wangset or a Godot terrain set.

If the user needs blob47 autotiling:

1. Author the 47 tiles in canonical order — the 47 distinct neighbour masks in
   ascending numeric order — in a grid the external tool expects.
2. Keep tile index 0 reserved for the empty tile if the target engine expects
   it.
3. Export the atlas with `export_tileset`, then build the wangset in Tiled or
   the engine's tileset editor. Say that this last step is outside the MCP.

Do not promise an autotile export the server cannot produce.

## From a painted mockup

Pixelorama-MCP has no `pack` operation. A mockup becomes a tileset by rebuilding
it on the grid:

1. Paint the mockup on a normal layer, on a canvas that is a whole number of
   tiles in each direction. This is the design reference, not the export.
2. Create the tileset canvas next to it (`create_tileset_canvas`).
3. For each distinct tile, `get_region` the mockup cell, then write it into the
   matching tileset cell with `draw_pixels_fast`. Copy only non-transparent
   cells; a tile is a complete little image, not a crop with holes.
4. Reuse a cell when the mockup repeats exactly. Near-identical cells are a
   judgement call: merging them changes the art. Keep variants when the
   difference is visible at 1×.
5. Hide the mockup and `capture_canvas_image` the tileset. Check for accidental
   cross-cell bleed and seams.

This is slower than an automatic packer, but it is the only honest route with
this MCP. A 400-cell mockup that yields 300 unique tiles was painted without
regard to the grid; say so and redraw with the grid visible rather than
accepting the mush.

## Export

```text
export_tileset(export_path: "…/terrain.png", tile_size: 16, generate_metadata: true)
```

Writes the atlas PNG plus a JSON metadata file with tile coordinates and IDs.

For Godot 4:

```text
export_godot_tileset(target_dir: "…/assets/tilesets/", tileset_name: "terrain", tile_size: 16)
```

Writes the PNG and a native `TileSet` `.tres` with a `TileSetAtlasSource`.

The atlas index convention is the grid's row-major order. State it in your
report, because the JSON metadata and the engine importer are what actually
consume it. There is no reserved empty tile in the Pixelorama exporter; if the
target engine reserves index 0, document the offset when wiring it up.

## Related

[Rules: outlines and edges](../pixelorama-regras/rules/04-outlines-and-edges.md) for edge
consistency, [tiles and autotiling](../pixelorama-regras/rules/66-tiles-and-autotiling.md) for
layouts and transitions, [ground, rocks, grass](../pixelorama-regras/rules/65-ground-rocks-grass.md)
and [architecture and interiors](../pixelorama-regras/rules/67-architecture-and-interiors.md) for
the tiles themselves, [isometric](../pixelorama-regras/rules/71-isometric.md) for iso sets.
Tool recipes: [compatibility guide](../pixelorama-regras/README.md#pixelorama-mcp-compatibility-guide).
