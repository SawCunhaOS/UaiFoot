---
paths:
  - "**/*.shader"
  - "**/*.hlsl"
  - "**/*.cginc"
  - "**/*.shadergraph"
  - "**/*.usf"
  - "**/*.ush"
---

# Shaders

- The look is decided in `docs/design/art.md`. Load `shader-programming`, and `art-direction-3d` for line, tones, shine and shadow.
- One shader for almost everything, with variation by parameter. A new one needs a reason.
- The color of the role still reads in the shadow and at the farthest zoom.
- Test in motion, with the anti-aliasing and the upscaler that ship, and measure on the weakest machine.
- A `.shadergraph` is changed in the editor, not as text.
