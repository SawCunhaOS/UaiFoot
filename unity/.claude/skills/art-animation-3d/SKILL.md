---
name: art-animation-3d
description: "Plans and judges 3D animation for games without modeling or keyframing"
# full-description: Plans and judges 3D animation for games without modeling or keyframing, from the list of clips each character needs and where to get them, to the weight of a hit, response time, transitions, feet that do not slide and performance. Use when the user mentions 3D character animation, walk or attack animation, Mixamo, mocap, retargeting, root motion, blend tree, a hit without weight, sliding feet or stiff movement in 3D. Not for sprites (art-animation-2d), camera and film scenes (gd-storyboard), making a skeleton, weights or clips in the file (partner meshmind-character), or wiring the Animator or Anim Blueprint (partners unity-animation, ue-animation-system).
---

# 3D animation

**Single goal:** the character obeys the button at once, and still seems to weigh something.

**Team:** `game-artist` chooses, `game-programmer` wires, `game-art-reviewer` judges in the running game. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

This skill does not model or keyframe. It decides what is needed, finds it, tunes it in the engine and says what is wrong. Skeleton, weights and clips in the file are made with `meshmind-character`, if installed: `../art-tools-3d/references/meshmind.md`.

## 1. Does it need a skeleton?

The cheapest that works, from first to last: move and tilt by code (cars, towers, boxes, birds far away); a few poses exchanged in steps, which is also a style; **ready clips**; clips ordered from an animator. A tower defense with cars may need none of the last ones: go to `references/machines.md`, and write each moving part in the list with source `code`.

## 2. The list

Only what the player will **see from the game's camera**. One line per clip in `docs/design/animation.md`:

```markdown
| Clip | Who | Loops | Seconds | Hits at | Can leave at | Source, license | State |
```

| Character | Starts with | Comes later |
|---|---|---|
| Player on foot | idle, walk, run, main action, hit, death | turn, stop, fall and land, idle variations |
| Enemy | move, **warning**, attack, hit, death | second attack, getting up |
| Extra in the scene | one loop, started at a random point | another loop |

From nothing to a lot: machines, 0 to 5 clips; extras, 2 to 4; enemy on foot, 5 to 8; player on foot, 15 to 40; fighting game, 60 or more, per character.

**Name:** `who_action_variant_direction` (`guard_hit_heavy_left`), with `_loop`, `_add` (adds over another) or `_rm` (root motion) at the end. Events with few fixed names: `hit`, `step`, `can_leave`, `sound`.

**One skeleton for all humans.** Each new skeleton multiplies the list. Decide it before the second character.

## 3. Where to get it

`references/sources.md` has addresses and licenses of **movements**, and which cannot be in a sold game. Then: humanoid **retargeting** in the engine, same pack for the same character (mixed packs look like different people), and the license written in the row. Ordering from someone: send the list, the camera, a reference video and the seconds (`game-business`).

With MeshMind installed, in this order:

| The list asks for | Way |
|---|---|
| A common human movement | Ready clip, retargeted in the engine. Creature with another skeleton: `clip_import` |
| Tail, ears, wings, four legs, idle with personality | `clip_create` from a few poses. Springs in the engine for what only swings |
| One step out of a long recording | `clip_import` with `cycle: true` |
| A very specific human movement | `neural_make_motion`, which is AI: only as `art.generative_3d` allows |

A human clip never moves tail and ears: write in the list who moves them, **springs or the clip, and never both**. Look at each one with `clip_preview` before importing, and write its license in the row.

## 4. Response and weight

Every action has three parts: **preparation**, **contact**, **recovery**.

| Whose | Preparation | Why |
|---|---|---|
| Player | Very short: 2 to 5 frames in 60 | The wait between the button and the result is felt as delay |
| Player's heavy blow | 8 to 15, already moving from the first | Weight, if the risk is part of the choice |
| Enemy | 20 to 50 (0.3 to 0.8 s), with a clear pose | It is the warning. The player needs time to answer |

- **Weight is after.** Follow-through, body that takes time to return, foot that settles. Leave it long, and **allow the player to leave it early**: mark "can leave at" in the clip.
- **At the contact:** stopped frames: 2 to 4 in a common hit, 6 to 9 in a big one, 8 to 16 in a fighting game. **With many hits per second, as in a tower defense, none**: only in the big events. Then, reaction of who was hit in the direction of the blow, sound, particle and a small camera shake. The animation alone never gives weight. `game-feel` guide and `audio-direction` have the rest.
- **Who decides the hit?** The player's own blow, by an event in the clip. Towers, crowds, network and double speed: **the rule's clock decides, and the clip is fitted to it**, because a clip off the screen may not run, and its event is lost.
- **Who is light** starts and stops at once. **Who is heavy** takes time to do both, and the head arrives late.

## 5. Movement

- **Feet do not slide:** speed of the character = distance of the stride ÷ time of the cycle. Adjust the playback speed, within about 20%, or use the clip whose speed is right.
- **Root motion** (the clip moves the character) for blows, climbing and scenes. **Movement by code** for what the player drives. Choose per action, and write it.
- **Transitions:** 0.1 to 0.2 s. For urgent actions (dodge, hit), near zero. If two clips do not join, make one leave on the same foot the other starts with.
- **Layers:** with a mask, one replaces part of the body (legs walk, the torso aims). Additive, one adds over any other (breathing, recoil, light hit).
- Feet on slopes and look at the target (IK) last, and only if it is seen.

## 6. Judge

1. **Black silhouette**, at the size of the game: can each action be told apart in a stopped image?
2. **Slow**, at a quarter of the speed, and then normal, 20 times in a row.
3. **With the button in the hand**, and not watching the clip. Film the hand and the screen together to count frames.
4. In three passes: poses, timing in the game still with boxes, finish. Each note says clip, frame, what is seen and what was expected.
5. All together: 20 enemies not walking in step (random start and small speed variation).

## 7. Cost

Few bones for whoever is far, and updated less often. For crowds, animation baked in texture (`../game-systems-3d/references/many-units.md`).

- **Unity:** *Culling Mode: Cull Completely* and *Update When Offscreen* off for whoever only decorates; no scale curves; compression *Optimal*, looking at feet and hands afterwards.
- **Unreal:** the *Animation Budget Allocator* plugin keeps the total within a time limit.

Measure with `code-performance`.

## Check

- [ ] The list has no clip that the camera never shows
- [ ] Every clip has a source and a license
- [ ] Something visible happens within 0.1 s of the button, and better at 0.05. The contact may come later
- [ ] The enemy's warning is understood with the sound off
- [ ] Feet do not slide at any speed the game uses, double speed included
- [ ] With camera shake and sway at zero, every action is still understood
- [ ] The skeleton passed `rig_inspect` and its poses were looked at, if it was made here (`meshmind-character`)

## Pitfalls

- **Beautiful clip, dead control.** The start is cut without mercy.
- **State machine with everything connected to everything.** Draw it before.
- **Animating before the mechanic is approved** in the prototype with boxes.

## Next

`art-direction-3d`, `audio-direction`, `game-task`.

Sources, checked in December 2026. Principles: Jonathan Cooper's chapter on the 12 principles in games. Delay and warning: GameDeveloper's article on enemy attacks in Dark Souls 3. Stopped frames: tables of fighting games. Accessibility: Xbox's guideline 117. The remaining numbers (preparation, transitions, clips per character) are starting points from practice, without a source: test them with the control in hand.
