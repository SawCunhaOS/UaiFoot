# What to look for

Open the picture. A file that exists proves nothing.

**`culling_magenta`**: any magenta is a face turned inside out. Run `mesh_repair`; if it stays, the surface has a hole or a thickness of zero. On clothes and tufts of fur a little magenta is normal: inside a sleeve, a collar or a hem, and at the root of a tuft.

**`normals`**: colors change smoothly over curves and sharply at hard edges. A stain in the middle of a flat face is bad shading: add a bevel or triangulate.

**`lit`**

- Each material reads as what it is. Black metal or gray plastic means a wrong metallic or roughness.
- No seam, stretch or blurred area where the eye goes first.
- Dark halos where parts meet are ambient occlusion. A whole dark face is not: something was covering it during the bake.

Write down, for each defect: view, place and cause. "It looks strange" cannot be fixed.
