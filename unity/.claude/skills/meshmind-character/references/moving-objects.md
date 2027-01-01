# Objects with parts that move

[practice] throughout: the physics documentation of the engines was not checked.

**A rigid part does not need a bone.** Make it a separate object with the pivot where it turns, and the engine moves it. Bones are for a mesh that bends.

`meshmind:part_set_joint` puts the pivot, the parent and the limits, and writes the clip when `clip` is given. Parts with the same clip name move together. `pivot` takes the sides of the part: `"max_y min_z"` is the back lower edge, the hinge of a chest lid.

A lid hinged at the back opens with `axis: "x", min: -100, max: 0`: a positive turn would push it into the chest. The clip goes from the closed position to the limit that is farther. Everything that moves together is one part: the lock goes with the lid, and counts for the sides of `pivot`.

| Object | How | Pivot | Movement |
| :-- | :-- | :-- | :-- |
| Door, lid, visor | Separate part | On the line of the hinge | Turns on one axis, with minimum and maximum |
| Drawer, piston, sliding door | Separate part | At the closed position | Slides on one axis, with a length |
| Lever, pedal | Separate part | At the base | Turns between two angles |
| Wheel, gear, fan | Separate part | At the center | Turns without limit |
| Robot arm, crane | Separate parts, one inside the other | At each joint | Each on its own axis |
| Short chain | One part per link | Where links touch | Physics of the engine |
| Rope, long chain, hose, tentacle | One mesh with a row of bones | Start of the rope | Springs or physics |
| Bow, spring, bag | One mesh with a few bones, or a blend shape | Fixed end | Own clip |

## Naming and record

`SM_Chest_Lid`, `SM_Car_Wheel_FL`. The answer of the tool has `all_joints`: save it as `<asset>.joints.json` in `delivery/`, for the programmer.

```json
{"part": "SM_Chest_Lid", "type": "hinge", "axis": "X", "axes": "Blender: Z up, front -Y",
 "min_deg": -100, "max_deg": 0, "parent": "SM_Chest", "pivot": [0, 0.3, 0.5]}
```

Unity and glTF have Y up: the X axis stays, Y and Z change places. Run it after `asset_normalize_transforms`, which would move the pivot. A rope, a chain or a tentacle: `meshmind:rig_create` with `template: "chains"`.

## Check

- See it with `meshmind:clip_preview`, at its two ends. Nothing crosses, and what becomes visible (inside of a drawer, edge of a door) has faces and texture.
- The gap is real: 2 to 3 mm around a door or lid.
- Do not join the parts with `meshmind:mesh_join`.
- If clips are in the file, `meshmind:rig_inspect` lists the parts they move in `moving_parts`. A part missing there does not move.
