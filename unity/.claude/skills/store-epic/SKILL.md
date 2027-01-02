---
name: store-epic
description: "Conducts publishing a game on the Epic Games Store"
# full-description: Conducts publishing a game on the Epic Games Store, with the Developer Portal, fee, IARC rating, offers, build upload with the BuildPatch Tool, Dev, Stage and Live sandboxes, achievements, crossplay and final review. Use when the user mentions publishing on Epic, the Epic Games Store, EGS, Dev Portal, BuildPatchTool, artifact, an Epic sandbox or Epic First Run. Not for Epic's engine (unreal-editor skills), Steam (store-steam) or Xbox (store-xbox).
---

# Publishing on the Epic Games Store

**Single goal:** take the game from registration on the Developer Portal to launch on Epic.

Title, short and long description: written and checked with `gd-naming`, in `docs/design/naming.md`. If it exists, take them from there.

**Team:** check deadlines and rules with `game-researcher` (Haiku), one per subject. Accounts and submission belong to the user. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

It serves games made with any engine, not only Unreal.

## Research first

`references/rules.md` holds the rules with the date they were checked. Epic's documentation opens only in a browser: if automatic reading comes back empty, use a browser.

## What belongs to the user and to Claude

Account, contracts, payment, tax data and the final click belong to **the user**. The client secret (`ClientSecret`) lives in an environment variable, never in a project file or in the conversation.

## Two rules that change the project

Find out during the plan phase, not at launch:

1. **Multiplayer on other PC stores?** On Epic, people who bought there must be able to play with people who bought elsewhere. This affects the networking choice.
2. **Achievements on another PC store?** Then the game needs Epic achievements too.

So isolate the store behind a layer of your own in the code (`game-architecture`): achievements, cloud and identity in one place.

## Minimum schedule

| When | What | Epic's time |
|---|---|---|
| 60 days before | Account, organization, product, contracts, fee | Up to 10 business days |
| At announcement | Product page published | Review before going live |
| 30 days | Build submitted. **With multiplayer, 4 weeks is the minimum requested** | 3 to 5 business days per answer |
| 14 days | Final review | 3 to 5 business days |
| Day | Launch | |

## Steps

1. **Register** at dev.epicgames.com/portal: account, organization, product. Then contracts, the US$ 100 fee and payment data.
2. **Product settings**, regions and **age rating** through the IARC questionnaire, filled in on the portal.
3. **Base offer:** price and dates. A new price can go on promotion only after 30 days live.
4. **Page:** images, video, description, requirements, FAQ. Publish early to receive wishlists.
5. **Create the artifact** and download the BuildPatch Tool in *Artifacts and Binaries*.
6. **Upload the build** (Windows):

   ```bat
   BuildPatchTool.exe -mode=UploadBinary ^
     -OrganizationId="ORG" -ProductId="PRODUCT" -ArtifactId="ARTIFACT" ^
     -ClientId="CLIENT" -ClientSecretEnvVar="EPIC_BPT_SECRET" ^
     -BuildRoot="C:\builds\game" -CloudDir="C:\builds\epic-cache" ^
     -BuildVersion="1.0.0-win" -AppLaunch="Game.exe" -AppArgs=""
   ```

   `BuildRoot` and `CloudDir` must be different folders. A version never repeats, not even across systems. Check the names with `-mode=UploadBinary -help`, because they change between tool versions.
7. **Test in the Dev sandbox** with an access key generated on the portal, installing through the launcher.
8. **Move to Stage** and click *Submit for Review* (*Release Management*).
   - *Queued for Review*: it can still be withdrawn.
   - *In Review*: do not touch it, nothing can be sent to Stage.
   - Problems found: fix in **Dev**, move to Stage and submit again.
9. **Launch** with `game-release` and download from the store as a player.

## Check

- [ ] Installs, opens and closes through the launcher on a clean machine
- [ ] The page describes what the build does
- [ ] Rating filled in
- [ ] Achievements equal to those on other stores, if any
- [ ] Match tested across different stores, if multiplayer
- [ ] No text in the game mentions another store

## Pitfalls

- **Leaving Epic for after Steam** without having planned achievements and crossplay.
- **Exclusivity on impulse.** Epic First Run gives six months at 100% of revenue in exchange for not selling on another PC store. Compare with people already waiting for the game on Steam.
- **A secret in the repository.** If it leaked, generate another immediately.

## Skills to combine

`game-release`, `game-architecture`, `unity-build-pipeline`, `unreal-packaging`.
