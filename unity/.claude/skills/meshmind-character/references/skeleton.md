# Skeleton and weights

## Making it

1. `meshmind:rig_landmarks` draws the joints it guessed inside the body, from the front and from the side. The guess comes from the outline, so it is often wrong at the neck, the hips and the paws.
2. **Open the picture and correct.** A joint goes in the middle of the limb, where it bends. Elbow slightly back, knee slightly forward. Pass only the points that change, for the left side.
3. Tail, ears, jaw, fingers, wings, skirt: `chains`, each with its points from base to tip.
4. `meshmind:rig_create` with the same landmarks and chains. Eyes, teeth, horns and hard props go in `rigid`.
5. `meshmind:rig_pose_test`, and look.

```json
{"template": "biped",
 "landmarks": {"ankle_l": [0.11, 0.06, 0.24]},
 "chains": [
   {"name": "Tail", "points": [[0, 0.12, 0.93], [0, 0.4, 0.8], [0, 0.76, 0.95]], "bones": 5, "parent": "Hips"},
   {"name": "Ear", "points": [[0.08, 0.02, 1.7], [0.12, 0.03, 1.88]], "bones": 2, "parent": "Head", "mirror": true},
   {"name": "Index", "points": [[0.74, 0, 1.19], [0.82, 0, 1.17]], "bones": 3, "parent": "Hand_L", "mirror": true}]}
```

`weights` in the answer says how each mesh was done. `distance` means that the usual method refused it, which happens with open or crossed parts: repair the mesh and try again before accepting it.

**A creature that no template fits:** `chains` alone, or UniRig by `meshmind:neural_rig_mesh`. Its bones come with names that mean nothing: list them with `meshmind:rig_rename_bones` and an empty `names`, and rename by position.

## Bones

Numbers are a [proposal]. Take away what the game does not show.

| Group | Bones | Notes |
| :-- | :-- | :-- |
| Human body | 19, with chest, neck and shoulders | Unity Humanoid asks for at least 15 [source] |
| Fingers | 3 each | 1 each, or none, for a distant camera |
| Toes | 1 per foot | |
| Twist | 1 or 2 per forearm, arm and thigh | Only if the wrist shrinks when it turns |
| Tail | 4 to 6; 8 if long | Moved by spring, or by its own clips |
| Ears | 1 or 2 each | Same |
| Jaw, eyes | 1 and 2 | |
| Muzzle, tongue | 0 or 1, 0 to 3 | |
| Wings | Shoulder, elbow, wrist, and 1 per group of feathers | Not researched: treat as a start |

**Face:** about 8 blend shapes do a lot: blink on each side, smile, anger, and four mouths. A full set is 15 mouths for speech, or 52 for face tracking. `meshmind:face_create` makes the first two sets, with the bones: `face.md`.

**Every bone costs.** Unity measured about 50% more for 15 extra bones on a 30-bone Generic rig. [source]

## Rules for any engine

- One root at the origin, one hierarchy, scale 1 on every bone.
- A name used once, with the side always written the same way: `UpperArm_L` and `UpperArm_R`.
- Every left bone has its right one.
- **At most 4 bones per vertex**, weights adding up to 1, and no vertex without weight.
- Controls and IK helpers stay out of the export.

`meshmind:rig_inspect` checks all of these in the GLB, except the leftover helpers: look for them in `bones_without_weight`.

## Weights

- Automatic weights are a start. Against the weights of an artist, the worst point was 8% of the height away on a person and 13% on a fox. Shoulders, hips and the base of the tail need a hand. [measured]
- **Clothes copy the weights of the body**, from the nearest point, so that both move together. `meshmind:rig_transfer_weights` does it, and fills smoothly what has no skin near. The idea of filling, and the limits of 5% of the size and 35 degrees, come from Robust Skin Weights Transfer. [source] The code is ours.
- Buttons, buckles and tufts take **one weight for the whole piece**, or they stretch: `rigid: true`. [practice]
- Limit to 4 and normalize after any transfer.

## Poses to test

Weights cannot be judged at rest. `meshmind:rig_pose_test` bends the character and gives a sheet: arms up, arms crossed, elbows, squat, long step, twist, fist, and the chains up and to the side. Then:

- **Look at each pose**, and render the doubtful ones again with other `angles_deg`. Look for a joint that gets thin, a shoulder that folds in the wrong place, skin through cloth, a hem that opens.
- **Read the numbers as a pointer.** Torn edges: above 2% of those that move. Volume: a loss above 15%, only for a closed mesh. Cloth under the skin: above 1%. The limits are a [proposal].
- Add the poses of the game: riding, aiming, sleeping. Write them with `meshmind:clip_create` and see them with `meshmind:clip_preview`.
