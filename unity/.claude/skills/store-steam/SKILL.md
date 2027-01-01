---
name: store-steam
description: "Conducts publishing a game on Steam from registration to the launch button"
# full-description: Conducts publishing a game on Steam from registration to the launch button, with fee, verification, page, images, Coming Soon, reviews, price, demo and a schedule with the minimum deadlines. Use when the user mentions publishing on Steam, Steamworks, Steam Direct, a Steam page, Coming Soon, wishlists, Steam Playtest or how far ahead to start. Not for building depots and uploading with steamcmd (partner steam-publish), Epic (store-epic) or Xbox (store-xbox).
---

# Publishing on Steam

**Single goal:** take the game to launch on Steam without discovering a mandatory deadline too late.

Title, short and long description: written and checked with `gd-naming`, in `docs/design/naming.md`. If it exists, take them from there.

**Team:** check deadlines and rules with `game-researcher` (Haiku), one per subject. Accounts and submission belong to the user. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research first

`references/rules.md` holds the rules with the date they were checked. Check each item's official page before promising a date: Valve changes things without long notice.

## What belongs to the user and to Claude

Account, contract, bank, tax, payment and the final click belong to **the user**. Claude prepares texts, lists, correctly sized images, configuration and checks. Never ask for passwords, bank data or documents in the conversation.

## Minimum schedule

Count backwards from the desired date:

| When | What | Why |
|---|---|---|
| 6 months or more before | Page in Coming Soon | Gather wishlists. The earlier the better |
| 75 days at the latest, and before the page | Account, contract, fee paid, verification | The tax check may take up to 30 days, and there are 21 mandatory days between paying and launching, for the first games |
| 45 days | Page submitted for review | Valve asks for 7 business days at least |
| **30 days** | Build submitted for review | The goal is 3 to 5 business days, but it has already reached 12. Refused, it goes back to the line |
| **14 days** | Page **public** | Mandatory minimum. The date also locks here |
| Day | Press the button | Nothing launches by itself |

## Steps

1. **Register** on Steamworks: contract, US$ 100 fee per game, bank and tax data, identity. The legal name must equal the bank's. Outside the United States there is a specific form and possible withholding: an accountant is worthwhile.
2. **Page.** Name, short description, long description, tags, requirements, languages, images and video. The first five things seen are capsule, video, first images, short description and tags: spend the time there.
3. **Content questionnaire**, including the use of generative AI in the game and on the page. For sound, `audio.py credits` of `audio-direction` lists it. For 3D made with MeshMind, `check_model.py --origins` of `art-import-3d`. Answer truthfully: omitting it can take the page down.
4. **Price** with the suggested regional values, reviewing the one for the user's country. The price goes through the same review as the page.
5. **Mark as ready for review.** Once approved it does **not** become public by itself: click *Post as Coming Soon*.
6. **Build.** Depots, packages and upload with the partner `steam-publish`. First upload to a test branch, install through Steam and play.
7. **Build review.** Before sending: installed on a machine that never had it, **played for 5 minutes with Steam's Play button** in the last 7 days, redistributables chosen (DirectX, Visual C++), Release build on the default branch, every ticked language and achievement working, 5 images marked as gameplay. It must have what the page promises. Updates can continue during and after it.
8. **Extras, only what the game uses:** achievements, Cloud, controller, cards, demo, Steam Playtest. Achievements and cloud saves are usually worth the effort.
9. **Launch** with `game-release`. The account needs the permissions *Publish app changes to Steam* and *Manage pricing and discounts*.

## Check

- [ ] Page public for 14 days or more
- [ ] 21 days since the fee was paid
- [ ] Build approved and installed through Steam on a clean machine
- [ ] The game opens with Steam closed, or explains clearly
- [ ] Every feature ticked on the page exists in the game
- [ ] Linux or Steam Deck ticked only if tested
- [ ] Launch on a business day, with someone available for the next 48 hours

## Pitfalls

- **Paying the fee the day before.** The 21 days have no shortcut, and neither does the tax check.
- **A fake date** to fill the field: within 14 days of it, only Valve can change it.
- **Store images with text, awards or scores.** Screenshots must show the game.

## Skills to combine

`steam-publish`, `game-release`, `unity-build-pipeline`, `unreal-packaging`.
