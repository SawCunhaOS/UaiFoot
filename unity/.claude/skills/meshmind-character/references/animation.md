# Animation

Three ways to a clip, all in the same file as the character:

| Way | Tool |
| :-- | :-- |
| A ready clip, of any skeleton, in BVH, GLB or FBX | `meshmind:clip_import` |
| Written by hand, from a few poses | `meshmind:clip_create` |
| Described in words, by AI | `meshmind:neural_make_motion`, which also passes it to the character |

## Where clips come from

| Source | Good for | Terms |
| :-- | :-- | :-- |
| Universal Animation Library, Quaternius | People and two-legged animals; over 120 clips, part of them free | CC0 |
| Mixamo | Two legs only | Free in games; the raw files may not be passed on |
| Kimodo, NVIDIA | A **specific movement described in words** | SOMA and G1 models allow commercial use; the SMPL-X one does not. Under 3 GB of video memory with the text part on the processor, about 17 GB otherwise |
| By hand in Blender | Tail, ears, wings, four legs, and anything with personality | Yours |

[source] for the terms, read in December 2026. Open the page again before a commercial release.

From a video, or for animals: `animation-models.md`.

The model was not run here, for lack of a video card. Movements that its authors publish were passed to a clothed fox, and worked. [measured]

**A prompt for Kimodo** is one sentence in English about one person, with how and in which direction: "A tired person walks forward slowly, dragging the left foot". No animals, no two people, no objects.

## Moving a clip to another skeleton

`meshmind:clip_import` matches the bones by what they are, copies the turns, scales the steps by the height of the hips and puts the feet on the ground. Read in the answer:

- `mapped_bones`: is each one right? Correct with `bone_map`.
- `foot_slide_cm`: how far a foot on the ground slips in one frame, at worst. Above 3, look at it. There is no foot IK here: the engine or a person corrects it.
- `follow_through`: tail, ears and other chains swing behind the body. Turn it off when the engine has springs for them, or they swing twice.

**One step out of a long recording:** `cycle: true` finds the two steps that repeat best, straightens the path and loops them. `start` and `end` cut a stretch, in seconds. Read the warning about how well it closes, and look at the clip: worked on a walk of 10 seconds and on a run before a jump. [measured]

`foot_slide_cm` is empty with `in_place`, where the feet have to slide. `in_place: true` when the code of the game moves the character. `loop: true` blends the end into the start: choose a clip whose ends are already close, such as whole steps of a walk.

Unity (Humanoid) and Unreal (IK Retargeter) do it inside the engine. When the game uses one of them, prefer that.

**A human clip never moves a tail, ears, wings or muzzle.** Give them follow-through, springs in the engine, or their own clips. Without any, they look like wood.

Correct by hand: arms that cross a wide body, hands that miss the muzzle, a tail through the chair.

## Clips

- **By hand**, for idles, tails, ears and creatures with no ready clips. Turns are in degrees about the axes of the world:

  ```json
  {"name": "Idle", "loop": true, "keys": [
    {"time": 0, "turns": {"Tail01": [0, 0, 15]}},
    {"time": 1.2, "turns": {"Chest": [2, 0, 0], "Tail01": [0, 0, -15]}, "moves": {"Hips": [0, 0, -0.008]}},
    {"time": 2.4}],
   "base": {"UpperArm_L": [0, 65, 0], "UpperArm_R": [0, -65, 0]}}
  ```

  `base` is in every key: here, the arms down for a character made in T-pose. Without it, an idle stands like a cross.

- One action per clip, with a name: `Idle`, `Walk`, `Run_Fast`.
- **Loops:** the last frame equals the first. `meshmind:rig_inspect` compares them for the names in `looping_clips`; without it, for names such as Idle, Walk and Run. A difference in the hips can be the character advancing: ask whether the game moves it (in place) or the clip does (root motion).
- No scale on bones for a Humanoid.
- 30 frames per second is the usual choice. [practice]

Look at `meshmind:clip_preview` from the side and from the front before saying it is ready, and tell the user that it was seen in still pictures. Numbers do not show a movement that looks wrong.
