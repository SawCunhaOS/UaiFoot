---
name: game-release
description: Prepares and publishes a version of the game, the first or an update, with content freeze, clean-machine check, version number, notes, rollback plan and follow-up. Use when the user mentions launching, publishing, a release, version 1.0, an update, a patch, release notes, changelog, a demo or early access. Not for each store's registration, page and rules (store-steam, store-epic, store-xbox, store-mobile) or configuring the build (partners unity-build-pipeline, unreal-packaging).
---

# Releasing a version

**Single goal:** put a version in players' hands without surprises, and then know whether it went well.

**Team:** reading and research with `game-researcher` (Haiku), one per subject, at the same time. Anything that becomes code follows `game-task`. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

It serves 1.0 and every update. What changes is the size of the list.

## Research before writing

1. **How it works:** the store's current rules (approval time, images, age rating, AI use disclosure). They change: read the official page today.
2. **How it is applied:** the store pages of 3 neighboring games that did well.
3. **What is expected:** what would be a good result in 7 days? Write it before publishing.

## Which stores

Choose during the plan phase. Each store is a skill and a task with its own deadline.

| | `store-steam` | `store-epic` | `store-xbox` | `itch-publish` |
|---|---|---|---|---|
| Fee per game | US$ 100 | US$ 100 | None at registration | None |
| Share of sales | 30% up to US$ 10M | 0% up to US$ 1M per year, then 12% | 12% on PC, 30% on console | You choose |
| Start ahead by | 75 days | 60 days | 4 months | Same day |
| Main delay | 21 days after the fee, 14 of public page, build review | Contracts, crossplay | Certification | Nothing |
| Upload machine | Any | Windows or Mac | Windows | Any |

**Phone:** `store-mobile`. New personal account on Google: 12 testers for 14 days, so 8 weeks ahead.

**For a first release, one store.** Launching on three the same day triples reviews and defects. An order that usually works: itch.io to test, Steam to launch, Epic and Xbox once 1.0 is stable.

With several: the release date is that of the **slowest**, the build comes from the same commit, and achievements, cloud and input sit behind a single layer in the code.

## Version number

`major.minor.patch`, for example 1.2.1:

- **patch**: fixes only.
- **minor**: something new, and old saves still open.
- **major**: truly changes the game or does not open old saves.

## Steps

1. **Freeze the content.** From here on, only `blocker` or `high` fixes enter. Last-minute changes are the largest source of new defects.
2. **Create** `release.md` in the folder of the current version, from the template below. If the number changed along the way: `uv run ../game-maestro/scripts/project.py version v1.0.0 --rename --root .`
3. **Make the final build** from a tagged commit. Test **that file**, not the editor's, in a `release` round (`game-test-rounds`). Without a round that passed, do not go on. Here everything runs, fast and slow: `uv run ../game-maestro/scripts/testruns.py due --moment release --root .`
4. **Test on a clean machine**, without the engine, with a new account. This is where a forgotten dependency shows up.
5. **Go through the list** and tick only what was seen.
6. **Write the notes** for players: what they gained, what was fixed. No class names or ids.
7. **Prepare the way back:** how to restore the previous version and what happens to saves.
8. **Publish** with the store's skill: `store-steam`, `store-epic`, `store-xbox`, `store-mobile` or the partner `itch-publish`. Publishing is the user's decision: show the summary and wait for a yes.
9. **Download it from the store and play**, like any player.
10. **Record:** `status: published`, a git tag (`v1.0.0`), `published_version` in `STATUS.md`, and the next-version section of `CHANGELOG.md` gets a number and date.
11. **Open the next version** when work on it starts: `uv run ../game-maestro/scripts/project.py version v1.1.0 --root .`. What is done stays in the closed folder, with a `summary.md`; what is open moves along. Remove from `improvements.md` what was done or refused.
12. **Follow up:** in the first 48 hours, look at reports and crashes daily. **One contact channel** that someone reads, an answer even if short, and each report of a defect goes to `game-fix`. Do not launch on a Friday night if nobody will be around on Saturday.

## Output: `docs/versions/vX.Y.Z/release.md`

```markdown
---
status: preparing
---
# vX.Y.Z
Goal of this version: / Good result in 7 days:
## Always
- [ ] Start to finish in the final build
- [ ] Clean machine and new account
- [ ] Save, close, open, continue
- [ ] Save from the previous version opens
- [ ] No open `blocker` or `high` fix
- [ ] Performance on the weakest machine promised
- [ ] Version number visible in the game
- [ ] Easy way to report a problem
- [ ] How to roll back: ___
## First release only
- [ ] Store page: text, images, video, requirements
- [ ] Age rating and store declarations
- [ ] Options: volume, screen, controls, language
- [ ] Credits and licenses for everything that is not yours
- [ ] Privacy, if any data is collected
- [ ] Approval time of each store checked
- [ ] "Check" list from each store's skill
## Notes for players
## After publishing
| Date | What was seen | Became |
```

## Early access and extra content

- **Early access** only if the game is already good and there is money to finish without it: it is a launch, with the attention of a launch. The page says what is playable **today**, what is missing, and what changes at 1.0. Promise no date that depends on sales.
- **DLC** after the base game is stable, never something taken out of it. Its own page and review; test with and without it, and the save when it is missing. Price: `gd-economy`.

## Check

- Every ticked item was done on this build. An item that does not apply is struck through, with the reason.
- The published file is the same one that was tested.
- Someone other than the author installed and played it.

## Pitfalls

- **Launching to learn what a playtest would teach.** The first impression on a store happens once.
- **Asset and font licenses** discovered late. Check them in the list, not from memory.
- **The perfect 1.0 that never ships.** If the conditions are met, the rest goes to `docs/improvements.md`.

## Next

Phase `live` and `game-improve`.
