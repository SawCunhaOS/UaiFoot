# Fabric

A thread is smaller than a pixel of the character texture. At 10 px per cm, a thread of cotton does not fit. So fabric uses **two layers**:

1. **Unique map** of the piece: color, dirt, seams, large folds, contact shadow.
2. **Weave**: a small texture that repeats over it, as a detail map in the engine.

Without a detail map in the engine, choose a larger weave than the real one. It reads better than noise.

## Starting values

Size of the repetition. [proposal], except where marked.

| Fabric | Repeats every | What makes it recognizable |
| :-- | :-- | :-- |
| Cotton | 5 cm | Plain weave, matte |
| Denim | 10 cm | Diagonal lines, light thread crossing a dark one, worn at seams. Real 14 oz denim has 55 to 64 by 38 to 42 threads per inch [source] |
| Knit | 10 cm | Rows of "V", edges that curl |
| Wool felt | 10 cm | No weave, soft fuzz |
| Leather | 20 cm | Irregular grain, shiny where it is touched |
| Silk, satin | 5 cm | Stretched highlight that follows the thread |
| Velvet | 10 cm | Bright at the edges, dark in front |
| Lace | 5 to 10 cm | Holes, cut out with alpha |

Match style as well as fabric: in a stylized game, a flat color with good seams often beats a real weave.

## Making it

- `meshmind:texture_create` makes 13 fabrics for clothes in three styles, realistic, cartoon and wild, and a plain weave (`fabric`). Read `fabric-styles.md` to choose, size and keep them readable from far.
- Felt, silk, lace and others: a CC0 set from ambientCG or Poly Haven, applied with `meshmind:material_from_textures` and the `tile_size_m` of the table. The user can also bring a graph from MaterialCraft.
- **Direction matters:** threads follow the length of the sleeve and of the leg. Turn the UV of each panel, not the texture.
- Hide UV seams where a real garment has them: side, inner sleeve, shoulder.
- Stitches, buttonholes and zippers go in the normal map of the unique layer. Above 3 mm, or on the outline, model them.
- Look at it at the distance of the game. A weave that shimmers needs to be larger or weaker.

## Velvet, felt and silk in the engine

They need a term called sheen, or a stretched highlight. The fabric material of HDRP and the cloth model of Unreal have it, and glTF has `KHR_materials_sheen`. [source] For URP it was not confirmed: check, or paint the bright edge into the color.

The GLB from MeshMind carries color, normal, roughness, metal and occlusion. Sheen is turned on by hand in the engine: write its value in the delivery.
