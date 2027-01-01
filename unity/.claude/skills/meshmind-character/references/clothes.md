# Clothes that can be swapped

## One piece

1. `meshmind:garment_from_body` with the bones it covers and the `cuts` where hems and cuffs end. It pushes the skin outward, smooths it, and gives an edge and weights.

   | Piece | `bones` | `offset_m` |
   | :-- | :-- | :-- |
   | T-shirt | UpperLeg, Hips, Spine, Chest, Neck, Shoulder, UpperArm. Cuts: z min at the hem, Neck at 0.25, UpperArm at 0.75 | 0.018 |
   | Trousers | Spine, Hips, UpperLeg, LowerLeg. Cuts: z max at the waist, LowerLeg at 0.85 | 0.01 |
   | Glove | Hand, and the fingers | 0.004 |
   | Coat over a shirt | As the shirt, plus LowerArm | 0.03, `loosen` 25, `layer` 2 |

   [proposal] for a character of 1.8 m.

   - **Name one bone past each cut.** The cut is a straight edge; where the bones end, the edge follows the weights and comes out uneven. That is why the shirt lists `UpperLeg`.
   - **Limbs and neck are cut by bone,** `{"bone": "Neck", "at": 0.25}`. In T-pose a cut in z at the neck also slices the top of the shoulders and leaves a hole there.
   - A shirt over trousers goes a few centimeters below the waist, with an offset about 0.008 larger than theirs.
2. `meshmind:rig_pose_test` with `body`. Skin through the cloth? A larger `offset_m`, or more of the skin hidden.
3. A hole for the tail comes from leaving `Tail` out of `bones`. Look at its edge.
4. What changes the outline is modeled after, by a person: collar, pockets, belt, big folds, a skirt. Seams and small wrinkles go in the normal map: `fabric.md`.
5. A piece made elsewhere, already in place over the body: `meshmind:rig_transfer_weights`, with `rigid: true` for buttons and buckles.
6. Its own UV and texture, as any mesh.

Because it comes from the body, it is as detailed as the body: a body of 9,000 triangles gave a T-shirt of 2,000. [measured]

## Swapping

- **Every piece uses the same skeleton**, same names and same rest pose. Exporting a piece with a cut skeleton is the most common reason it does not follow the body.
- **Layers:** skin, shirt, coat. A piece is made to go over the layer below it. Do not promise that any coat fits over any shirt: list the pairs that were looked at.
- **Hide, do not shrink:** what is covered is turned off, with a strip left under the hem. `meshmind:body_hide_covered` makes `<body>_Hidden`: the game shows it when the outfit comes off. Pieces that come off one by one need one call each, with its own `hidden_name`. LODs keep the border closed.
- **Record** beside each file, for the programmer:

```json
{
  "piece": "SK_Fox_Coat",
  "layer": 2,
  "skeleton": "SK_Fox",
  "hides_skin": ["torso", "arms"],
  "hides_fur": ["chest", "elbows"],
  "tested_over": ["SK_Fox_Shirt"]
}
```

## Two ways to deliver

| | Separate pieces | Joined outfit |
| :-- | :-- | :-- |
| Good for | Free combinations, equipment | Characters whose clothes do not change, crowds |
| Cost | One more draw for each piece and material | One mesh, one atlas |
| Hidden skin | Turned off in the game | Deleted from the file |

They can be used together: separate for the player, joined for the others.

## Cloth that moves

| Piece | How |
| :-- | :-- |
| Shirt, trousers, tight coat | Only the weights |
| Skirt, scarf, long ears, tail | A chain of bones with springs |
| Cape, long dress | Cloth simulation of the engine, only on the loose part |
| Buckle, armor, bag | Rigid: attached to one bone, or to a socket |

## Triangles

Clothes usually replace skin, so count the dressed character with the hidden skin off. In one character of a commercial game, clothes were about half the total: a secondary source, for scale only.
