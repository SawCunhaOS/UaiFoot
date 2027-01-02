---
name: gd-accessibility
description: "Makes a game playable for more people, choosing early the options with most"
# full-description: Makes a game playable for more people, choosing early the options with most effect for the effort, covering controls, vision, hearing, movement on screen, understanding, difficulty and time, with the tags each store asks for and tests with people. Use when the user mentions accessibility, color blindness, subtitles, remapping, one-handed play, deaf or blind players, motion sickness, photosensitivity, difficulty options, or the accessibility tags on Steam or Xbox. Not for measuring colors (partner color-check), text sizes (partner typography) or the difficulty curve (gd-difficulty).
---

# Accessibility

**Single goal:** nobody stops playing because of something the game could have offered.

**Team:** `game-tester` goes through the list in the running game. Only people with a disability say whether it works. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

**Decide it at the beginning.** Remapping, text that grows and subtitles cost little when the interface is born, and a lot in the end. It helps everyone: a baby in the lap, a broken arm, sun on the screen, an old television.

## Steps

1. **List the barriers of this game.** For each action of the loop: what does it ask of the hand, eye, ear, head and time? What happens to whoever cannot?
2. **Remove what is not the challenge.** The challenge is the core of the game; the barrier is what gets in the way. Holding a button for ten seconds is rarely the challenge.
3. **Do the base** below. Then choose 3 to 5 more, for the barriers of step 1.
4. **Build it into the pieces:** a settings screen from the first playable version (`game-systems-common`).
5. **Test** and declare only what is ready.

## The base

| Area | Do |
|---|---|
| **Hands** | Remap everything, keyboard and controller. Toggle instead of hold. No repeated pressing. Sensitivity, and inverting axes. Everything with only the keyboard, or only the mouse, if the genre allows it |
| **Vision** | Text of the size of `typography`, if installed, or of Xbox guideline 101 (subtitles: `../gd-dialogue/references/production.md`), that grows to 200%. Contrast of 4.5 to 1. No information only by color: shape, icon, pattern (`color-check`). Outline or color of enemies as an option |
| **Hearing** | Subtitles in all speech, with name, background and size. Important sounds with something on the screen, with direction. Separate volumes. Mono |
| **Movement on screen** | Turn off shake, blur, camera sway. Optional dot fixed in the center, against nausea. At most three flashes per second |
| **Understanding** | One thing at a time, reminder of the objective, tutorial that can be repeated, simple words, pause at any moment when alone, also in scenes (online, a safe place) |
| **Difficulty and time** | Separate options, and not only "easy": speed of the game, time of the wave, damage, aid in aiming. Change at any moment, without a joke about whoever does it. Leave at any moment without losing progress |
| **Start** | Subtitles and basic options before the first scene |

**Screen reader:** menus read aloud are worth it for games played without sight, or almost: cards, text, turns. Check the support of the engine and of the version before promising.

## Stores and law

- **Steam** has a list of accessibility features that you declare, in groups of gameplay, audio, visual and input. **Xbox** and others have their own tags. Copy the definition of each one and test against it: the tag is a promise.
- Xbox guidelines (101 to 123) are good practice, and not a requirement of approval. Read the number of the subject.
- **Law:** the European accessibility act does not name games, and reaches the store, payment and communication; very small companies have an exception. In other countries, it changes. This is not legal advice: ask when selling.

## Test

1. `game-tester`, a round for each: without sound; in gray; only with the keyboard; only with one hand; text at the maximum; everything slowed down.
2. Flashes: pass the video of the strongest moment through a tool, such as EA's IRIS, which is open.
3. **People with a disability, paid like any consultant.** One hour with each. Ask what they do in other games, let them configure it, and watch where they stop. Three people with different disabilities teach more than the list.

## Output: `docs/design/accessibility.md`

```markdown
Barriers of this game: | Action | Asks for | Who is left out | What we do |
Options: | Option | Default | Where it is | Tested by, date |
What it does not have, and why: / Tags declared by store:
```

## Pitfalls

- **A "color blind mode" with a filter** over everything. Better: roles that are already different, and a choice of color per role.
- **Hiding options** three menus down, after the first scene.
- **Declaring in the store** what works in half of the game.
- **Assuming what is easy for others.** Ask.

Sources, checked in December 2026: Xbox Accessibility Guidelines 3.2, Game Accessibility Guidelines (basic level), Steamworks page on accessibility features, tags of the Accessible Games Initiative (all official), Taylor Wessing on the European act (law firm, March 2025). The order of effect for effort is ours: no source with costs was found.
