# Research: ProBuilder 6 and blockout

Checked on 2026-12-28 in the documentation of package 6.1.4.

## How it works
ProBuilder edits meshes inside the Scene view. Version 6 replaced the window with **tool contexts**:

| I want | Where it is in version 6 |
|---|---|
| Create a shape | Overlay Tools > New Shape, or Tools > ProBuilder > Editors > New Shape |
| Draw an outline | Overlay Tools > New PolyShape |
| Edit vertex, edge or face | Overlay Tools: ProBuilder context; mode in the Tool Settings overlay |
| Selection actions | Right-click in the Scene view |
| Whole-object actions | Right-click, ProBuilder category |
| Redo a shape's measures | Overlay Tools > Edit ProBuilder Shape |
| Material | Tools > ProBuilder > Editors > Open Material Editor; Ctrl+Shift+click applies the Quick Material |
| Vertex color | Tools > ProBuilder > Editors > Open Vertex Color Editor |
| Smoothing | Tools > ProBuilder > Editors > Open Smoothing Editor |
| Lightmap UV | Tools > ProBuilder > Editors > Open Lightmap UV Editor |
| Convert an ordinary mesh | Tools > ProBuilder > Object > Pro Builderize |
| Overlay menu | The ` key in the Scene view |
| Shortcuts | Edit > Shortcuts, search ProBuilder |

Holding **Ctrl** while drawing also snaps to the grid.

A Poly Shape stays editable after extruding: outline points can be moved and created.

## How it is applied
According to the page of Unity's e-book:
- Simple shapes to test layout, without art or lighting.
- Names with measures on the pieces.
- Material or color separates interactive from static, playable from non-playable, breakable from unbreakable.
- 3D art only after the design is approved. The artist can paint over blockout screenshots.
- Ready-made prototype packs and **kitbashing** (combining pieces of different origins) speed up visualization.

## What to expect
- Within a day there is something playable from start to finish.
- Changing the level takes minutes.
- The team discusses the level while walking in it.

## Sources
- Manual: https://docs.unity3d.com/Packages/com.unity.probuilder@6.0/manual/index.html
- E-book: https://unity.com/pt/blog/games/e-book-for-level-designers
- FBX Exporter: https://docs.unity3d.com/Packages/com.unity.formats.fbx@5.1/manual/index.html
- The color code in the table is this set's proposal.
