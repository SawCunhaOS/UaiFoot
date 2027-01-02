# Textures: where they come from and how to apply them

| The user wants | Source |
| :-- | :-- |
| Real wood, stone, rust, fabric | A CC0 site: "Download" below |
| Wood, metal, stone or fabric in a color and wear of their choice | ArtCraft: "Create" below |
| A stylized look | Flat colors with good bevels, no texture |
| Relief that follows the shape (a carved emblem) | A dense mesh: `surface-detail.md` |
| Paint that depends on the place (a scratch near the lock) | A person painting in TextureCraft, ArmorPaint or Krita, after the UV |

No generative model is used for textures.

## Download

```
uv run scripts/fetch_texture.py search polyhaven "brown planks"
uv run scripts/fetch_texture.py get polyhaven weathered_brown_planks --res 1k --out textures
```

It writes the maps and a `.json` with the arguments for the tool: files, size, license and page. `search` and `get` also take `ambientcg`. Tell the user which texture was chosen and from where.

| Site | License of the files | By script? |
| :-- | :-- | :-- |
| [Poly Haven](https://polyhaven.com/license) | CC0 | Yes, by its API, crediting it: the script prints the line. A tool that calls the API has to show it; the files need no credit |
| [ambientCG](https://docs.ambientcg.com/license/) | CC0 | Yes, by its API, which promises no stability |
| [3DTextures.me](https://3dtextures.me/about) | CC0 | By hand |
| [TextureCan](https://www.texturecan.com/terms/) | CC0 | By hand: the terms do not mention scripts |
| [ShareTextures](https://www.sharetextures.com/p/license) | CC0 with restrictions of its own | **No.** Bots are forbidden, and so is passing the files on in plugins or collections |
| [Textures.com](https://www.textures.com/terms-of-use) | Proprietary | **No.** Scripts and AI agents are forbidden |
| [FreePBR](https://freepbr.com) | Free only for non-commercial use | No |

Read in December 2026. Terms change: for a site outside the first two rows, open its page before using it. Never go around a refusal; ask the user to download the file and pass the paths.

## Create

`meshmind:texture_create` makes the set with **MaterialCraft**, from ArtCraft (free, MIT or Apache-2.0, no AI), and returns the arguments of `material_from_textures`:

| `material` | What it is |
| :-- | :-- |
| `wood` | Five old boards with grain, knots and joints |
| `metal` | Hammered metal. Without `color`, dark iron; `#b08a3e` with `wear: 0.1` is brass, `#8f9499` is steel |
| `stone` | Rough rock with cracks and, with more `wear`, lichen. No blocks: model the joints |
| `fabric` | Plain weave, like burlap or linen |
| Clothes, realistic | `denim`, `knit`, `leather`, `velvet`, `brocade` |
| Clothes, cartoon | `toon_cloth`, `toon_knit`, `toon_leather` |
| Clothes, wild | `galaxy` and `magma`, which glow, `op_art`, `holo_scales`, `patchwork` |

- **Not installed?** The error brings the command. Say what it is and its size, and run it only after the user agrees.
- `color` is the mean color of the result. Agree on it with the user, in words and in hex.
- Show the `preview` at `size: 512`, about a minute, before the final 1024. While it answers `running`, call it again with the same arguments.
- Look at the color map as a 2x2 mosaic: a knot that catches the eye gives the repetition away. Another `seed` draws another one.
- **The user has a material made in MaterialCraft?** Pass the `.sbs` or `.mcmat` in `graph_path`, with `graph_inputs` for its sliders. Ask who made it before writing `license_id`, and which normal it writes.
- The `.sbs` stays beside the maps and opens in MaterialCraft, for whoever wants to adjust it by hand.

**TextureCraft**, from the same family, puts materials on a GLB that already has UVs, by hand or with its CLI (`--help`). Use it for painting and masks; `meshmind:material_from_textures` is the shorter way for a whole material.

**Material Maker** (free, MIT) comes with ready materials and exports from the command line, but we did not test it without a screen. **Krita** (free) retouches any of the maps. Do not install a program without asking the user.

## Apply

After `mesh_repair` and before the UV, once per material:

`meshmind:material_from_textures` with `object_name`, `material_name` (the name the part already has), `textures`, `tile_size_m`, `license_id` and `source_url`.

- **Look at the image first.** If the grain or the boards run up and down in it, pass `texture_direction: "vertical"`. On the object, the grain follows the longest side of each piece; `along` changes that.
- **Size:** start from the real size in the `.json`. Count the boards in the render: a chest 0.4 m high shows three or four, not twelve.
- **Modeled joints** beside the ones in the image look doubled: move the image with `offset_m`, or choose a texture without boards. Another size for one part needs another `material_name`.
- **Normal map:** OpenGL. For a DirectX file, `normal_convention: "directx"`; files named `nor_dx` or `NormalDX` are DirectX.
- **Metal** needs a metallic map, or `metallic: 1`. A photograph of metal without it looks like gray plastic.
- Give `license_id: "own-work"` when the user made the texture. Without a license the export is recorded as not cleared, even if the mesh is.

Then go on with the UV and the bake: the bake puts everything in the atlas of the asset. Use 2048 when the boards and the nails have to read up close.

Known limits: on a curved surface the image is projected from the nearest axis, so it stretches a little near 45 degrees. The occlusion and height maps of the set are not used.
