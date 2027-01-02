---
paths:
  - "**/*.blend"
  - "**/*.glb"
  - "**/*.fbx"
  - "**/*.sculta"
  - "**/*.provenance.json"
  - "**/*.joints.json"
---

# 3D models

- Look and budget: `art-direction-3d`. Who makes it, and the path to the game: `art-tools-3d`. Arriving: `art-import-3d`.
- With MeshMind: `meshmind-asset` for pieces, `meshmind-character` for what bends, wears clothes or has moving parts.
- Binary: change it with the tools, never as text. `.provenance.json` is not edited by hand: export again with the license.
- The number of triangles is agreed with the user. Over it? Say so and ask, without raising it to pass.
- Body, texture, skeleton, poses, face, clothes, fur, clips, far versions: each copies the one before. Look at the picture of each step. The cut of the mouth waits for the yes of the user.
- One AI model at a time on the video card, and only as `art.generative_3d` allows.
- Ready is when it was seen in the game's camera, and not when the export ended.
