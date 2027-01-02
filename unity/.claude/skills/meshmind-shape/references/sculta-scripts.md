# Sculta scripts

`npx -y sculta-3d spec` prints the whole language, and `spec --topic scene` or `patterns` go deeper. Read it instead of guessing the syntax.

## A script that arrives complete

```
units("m")
_board = box(1.10,0.60,0.04,z0=0.38) | bevel(all,0.004,segs=3)
top = _board | mat("M_WoodDark",color=(0.16,0.07,0.032),metallic=0,roughness=0.5) | smooth(35)
_leg = box(0.04,0.04,0.38,z0=0) | bevel(all,0.002,segs=3) | mat("M_MetalBrushed",color=(0.55,0.55,0.56),metallic=1,roughness=0.38)
legs = add([_leg | move(x,y,0) for (x,y) in [(0.5,0.25),(-0.5,0.25),(0.5,-0.25),(-0.5,-0.25)]])
```

- Every named part is exported. A name that starts with `_` is a helper and stays out.
- A **list** is not a part and is left out with a warning. Combine it with `add([...])` or `union([...])`.
- Short names such as `rad` may be taken by the language: use `radius_top`, not `rad`.
- `z0=0` rests a box on the ground. Colors in `mat` are linear, from 0 to 1.
- Bevel the edges the light will touch. A perfectly sharp edge gives a realistic prop away.
- Give materials to the parts here: Blender receives them. In the preview the color is only a hint, lighter in the `ISO` view and darker in the others. Judge it in the `lit` render.
- Leave out faces nobody will see, such as the ones between boards that touch. They take texture space from the visible ones.
- For a part that moves, `assert slide_clear(drawer, case, dir=(0,-1,0), dist=0.35)` proves that it opens without hitting anything. For a hinge, `assert swing_clear(lid, body, origin=(0,0.29,0.402), axis=(1,0,0), deg=-100)`: a lid hinged at the back (+Y) opens with a negative angle on X. Leave a gap of about 2 mm between the parts, or the assert fails where they touch. Give the part its pivot on the same axis: `| pivot((0,0.29,0.402))`, as the last step.

## Reading the answer of `sculta_preview`

- `FLOATING_SHELL` on four legs in one part is expected: they touch the top, not each other.
- `PART_INTERSECTION` is normal between fixed parts that fit into each other. It is a defect between a part that moves and anything else.
- `size=[...]` gives the measure of each part. Compare it with the model sheet.
- `strict` failing means a hole or a self-intersection. Fix the script; turning `strict` off moves the problem to Blender.
