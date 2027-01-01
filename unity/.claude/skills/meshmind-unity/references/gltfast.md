# GLB with glTFast

Package `com.unity.cloud.gltfast`. Checked in December 2026.

- It imports in the editor and loads while the game runs, in URP, HDRP and Built-in, with shaders of its own that read the glTF ORM as it is. Do **not** convert to Mask Map unless you replace the materials.
- Draco, KTX and meshopt files need extra packages. MeshMind does not use them by default.
- There is no LOD Group: `MSFT_lod` is not supported. Build it by hand, or use FBX.
- Blend shape weights go from 0 to 1.
- Humanoid Avatars are not covered by the package. For a character with retargeting, use FBX.
- In a build, include the shader variants the package asks for. Pink only in the build is this.
