---
name: store-xbox
description: "Conducts publishing a game on Xbox, on console and Xbox on PC"
# full-description: Conducts publishing a game on Xbox, on console and Xbox on PC, with ID@Xbox, Partner Center, GDK, a retail console as devkit, MSIXVC package, Xbox Requirements and certification. Use when the user mentions publishing on Xbox, ID@Xbox, Partner Center, GDK, GDKX, MicrosoftGame.config, devkit, certification, XR (Xbox Requirements), Game Pass or the Microsoft Store. Not for Steam (store-steam), Epic (store-epic) or DirectX (graphics-directx12).
---

# Publishing on Xbox

**Single goal:** take the game from ID@Xbox registration to certification and launch, on PC, console or both.

Title, short and long description: written and checked with `gd-naming`, in `docs/design/naming.md`. If it exists, take them from there.

**Team:** check deadlines and rules with `game-researcher` (Haiku), one per subject. Accounts and submission belong to the user. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research first

`references/rules.md` holds the rules with the date they were checked. The process changed at the end of 2026: prior concept approval ended and a retail console can become a devkit. Several guides, and even Microsoft pages, still describe the old process. What Partner Center shows is what counts.

Part of the console documentation is under NDA. Claude works with what is public. Do not paste confidential material anywhere the contract does not allow.

## First decision: PC or console?

| | Xbox on PC | Console |
|---|---|---|
| Kit | GDK, public | GDKX, for ID@Xbox members |
| Test on | Your own Windows PC | Activated retail console or devkit |
| Effort | Package, account and services | Also memory, suspend and resume, fixed performance |
| Unity | Public GDK packages | Xbox module, with a **Pro or Enterprise** license |
| Unreal | Public GDK plugins since **5.8** | Platform extensions, requested from Epic |

For a small team, PC is the natural first step: it teaches Partner Center and the services without the console's cost.

Packaging requires **Windows**. On Linux, reserve a Windows machine or build server.

## Minimum schedule

| When | What | Time |
|---|---|---|
| 4 months before | Partner registration and NDA | Minutes to 3 business days |
| | Partner Center verification | 3 to 5 business days |
| | ID@Xbox, contracts, tax data | Count weeks |
| 3 months | First package running on the target | |
| 6 weeks | Private playtest, up to 10 thousand people, without certification | |
| 4 weeks | Submit to certification | 4 business days per round for a digital game |
| Reserve | **Count on one failure** | Another round |

## Steps

1. **Register** (user): a **new** Microsoft account with two-step verification, legal name, address. No fee.
2. **Partner Center:** accept the contract and keep the *Seller ID*. Then *Apply to ID@Xbox*.
3. **Create the game** in Partner Center and mark the devices: PC, console or both.
4. **Note the identity** (*Game Setup > Identity*) for `MicrosoftGame.config`.
5. **Integrate through the engine:**
   - **Unity:** *Microsoft GDK API* and *Tools* packages. Console requires the Xbox module unlocked.
   - **Unreal 5.8:** enable the *Microsoft GDK* plugins and fill in *Project Settings > MS Gaming (PC GDK)*. The editor makes the package. 5.8 was announced with support up to the April 2026 GDK.
6. **Services:** sign-in, achievements, cloud saves, presence. Check in the Xbox Requirements what is mandatory for this type of game.
7. **Package.** Outside the engine's flow, on PC: `references/rules.md` has the commands.
8. **Playtest** before certifying.
9. **Fill in everything:** packages, properties, age rating, pages, price, game data, certification questionnaire.
10. **Certify** packages, pages and price. All three are mandatory.
11. **Publish** in the RETAIL sandbox with `game-release`.

## Check before submitting

- [ ] Submission Validator without errors
- [ ] Suspend, resume and switch games without losing progress
- [ ] Controller disconnected mid-match: pauses and returns
- [ ] Switch accounts and sign out
- [ ] No internet, and internet dropping midway
- [ ] Save storage full, corrupted and coming from another device
- [ ] On-screen buttons are Xbox ones
- [ ] Text readable from afar, on TV
- [ ] No reference to another store or console
- [ ] Frame target met on the weakest console promised

## Pitfalls

- **Treating certification as a formality.** Suspend and resume, controller and sign-in are the most common failures on a first port. Design for them.
- **Activating the main console as a devkit** without reading the consequences. Returning to normal use was not publicly documented.
- **Counting on Game Pass.** It is a separate negotiation, not a publishing stage.

## Skills to combine

`game-release`, `game-tools`, `graphics-directx12`, `unity-build-pipeline`, `unreal-packaging`.
