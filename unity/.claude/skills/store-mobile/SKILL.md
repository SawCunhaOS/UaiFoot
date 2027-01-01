---
name: store-mobile
description: "Conducts publishing a game on Google Play and on the App Store"
# full-description: Conducts publishing a game on Google Play and on the App Store, from the account to the release button, with fees, mandatory tests, signing, privacy forms, age rating, page, review, gradual release and a schedule with the minimum deadlines. Use when the user mentions Google Play, Play Store, Play Console, App Store, TestFlight, Android or iPhone release, app bundle, provisioning, an app rejected in review, or how much it costs to publish on mobile. Not for designing for touch and short sessions (gd-mobile), selling inside the game (gd-economy) or configuring the build (partners unity-build-pipeline, unreal-packaging).
---

# Publishing on mobile

**Single goal:** reach the two mobile stores without discovering a mandatory step in the last week.

**Team:** `game-researcher` opens each rule on the official page on the day. Account, contract, bank, signing keys and the final click belong to the **user**. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

Values, limits and links: `references/rules.md`, with the date they were read. These stores change several times a year.

## What each one asks for

| | Google Play | App Store |
|---|---|---|
| Account | US$ 25, once | US$ 99 a year. If it is not renewed, the game leaves |
| What becomes public | Personal account: your name, and **your home address if the game earns money**. A company shows its own | The name of the account |
| Machine | Any | A Mac with the current Xcode, or a build service in the cloud |
| Share of sales, in Brazil | 15% up to US$ 1 million a year, 30% above | 21%, or 10% for small companies who ask, plus 5% if Apple processes the payment |
| **What takes long** | **New personal account: closed test with at least 12 people for 14 days in a row**, and then a request. Company accounts do not go through it | Review of each version, usually in one or two days |
| File | App bundle (`.aab`), aimed at a recent Android: API 36 since August 2026 | Uploaded by Xcode or Transporter |
| Testing | Internal, closed and open tracks | TestFlight, up to 10 thousand outside testers |

**Start with one.** Android is cheaper and does not ask for a Mac. Which one your players use: `gd-mobile`.

## Minimum schedule, backwards

| When | What |
|---|---|
| 8 weeks | Accounts, with documents verified. Look for the 12 testers, and look for 20: some leave, and 12 have to remain the whole time |
| 5 weeks | Closed test on Google, TestFlight on Apple |
| 3 weeks | Request for production on Google, with answers about what the test taught |
| 2 weeks | Page, forms and rating complete in both |
| 1 week | Version for review. Choose **manual release** after approval |
| Day | The **first** version goes to everyone. To limit the risk: open test before, or fewer countries first |
| Updates | Gradual, looking at crashes at each step: free percentages on Google, 7 fixed days on Apple |

## Steps

0. **Personal or company account?** The user decides before opening it, knowing what becomes public. `game-business`.
1. **Fixed name:** the identifier (`com.studio.game`) never changes after publishing. Decide it with `gd-naming`.
2. **Signing keys.** On Google, use the store's key management and keep the upload key in two safe places outside git. The installer only stops the AI from editing `*.keystore`, `*.jks` and `*.p12`: **git still accepts them**. Put the three and `*.p8` in `.gitignore`, and check: `git check-ignore -v user.keystore`. Never ask for a password in the conversation.
3. **Version:** a number that rises at every upload (`versionCode`, build), besides the one the player sees. **Upload something early**, to the internal test: it is when refused plugins, 16 KB pages, size and Xcode version appear.
4. **Privacy.** A page with the policy, and both forms saying what is collected, **including by each library** (ads, analytics, engine): `game-telemetry`. If the game creates accounts, it deletes them, in the game and on a web page. Minors may play it? `references/rules.md`, "Minors in Brazil".
5. **Age rating:** questionnaire in the store. Google uses IARC, which also gives the Brazilian rating. `game-business`, "Age rating".
6. **Page:** icon that works small, first two screenshots with the game being played, first line of the description. `game-marketing`, `gd-naming`.
7. **Purchases** go through the store's own system, which is the simplest; Brazil already has other ways on Apple. With a button to restore what was bought. In Brazil, paid loot boxes are forbidden in games aimed at minors **or likely to be accessed by them**, and saying "not for children" is not enough: `../gd-economy/references/monetization.md`.
8. **Test the file from the store**, and not the one from the cable, on a cheap phone and on an old one.
9. **Release** with `game-release`.

## Output

The schedule, the account chosen, the texts and the list go in `release.md` of the current version (template in `game-release`), and the weakest device in `docs/design/game.md` or `mobile.md` (`gd-mobile`).

## If it is refused

Read the item of the rule they quote, reply in the same place with what changed, and ask when it is not clear. Usual reasons: it closes on opening, empty or test page, privacy form different from what the game does, a login without an account for the reviewer, name or icon that recalls another game, permission without a use.

## Check

- [ ] Installed from the store on two real devices
- [ ] Opens without a network, with a call in the middle, and coming back after an hour
- [ ] Privacy forms match what the network monitor shows
- [ ] Keys in two places, and somebody else knows where
- [ ] Contact e-mail that someone reads

## Pitfalls

- **Buying testers.** The store asks what they found. Use the community and friends, and take the opportunity to learn.
- **Launching on a Friday**, or in every country, without having had an open test.
- **Leaving Apple's membership to expire.**

## Next

`game-release`, `game-telemetry` for crashes, `game-improve`.

Sources in `references/rules.md`. The weeks of the schedule are working rules.
