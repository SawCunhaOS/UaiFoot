# FBX in the Unity editor

Checked in the Unity 6 manual in December 2026. Names of options may change between versions: if one is missing, search the manual of the project's version.

**Model tab**

- Scale Factor 1, Convert Units on, Bake Axis Conversion on.
- Read/Write off, unless a script reads the mesh. It doubles the memory.
- Mesh Compression off for close objects. It moves vertices.
- Normals: Import. Tangents: Calculate Mikktspace, the same basis as the bake.
- Generate Lightmap UVs on for static objects with baked light, unless the file brings its own second map. The gap between islands has to be about 2 texels **of the lightmap**, not of the texture.

**LODs** ([manual](https://docs.unity3d.com/Manual/lod-group-configure.html))

- Names end in `_LOD0`, `_LOD1`, ... with 0 as the most detailed. Unity creates the LOD Group on import, with up to 8 levels.
- The values that Unity puts in the LOD Group are only a start. `meshmind:lod_compare` measures them: `screen_height` is the percentage where the level before ends. They hold for a **LOD Bias** of 1, in Project Settings > Quality; with 2, multiply them by 2.

**Moving parts** (a drawer, a door)

- Each part is its own object with its own `_LODn` set. Export one FBX per part with `object_names`, so each gets its own LOD Group.
- In Unity, put the parts under one empty parent and animate the root of the part, not its LODs.

**Rig tab**: see `characters.md`. A static prop uses Animation Type: None.

**Materials tab**

- Extract the materials, or map them to the ones of the project. The embedded copies cannot be edited.
- The FBX brings base color and normal. Metallic, smoothness and occlusion come from the Mask Map, by hand.
