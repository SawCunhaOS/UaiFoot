---
name: game-platforms
description: "Decides whether a game goes to the browser, Mac, Linux"
# full-description: Decides whether a game goes to the browser, Mac, Linux, Steam Deck or consoles, and prepares it for each one, with limits, signing, tests and what depends on a contract. Use when the user mentions a browser or web game, WebGL, HTML5, macOS, notarization, Gatekeeper, Linux, Proton, Steam Deck, Steam Machine, porting, multiplatform, Nintendo Switch or PlayStation. Not for phones (gd-mobile, store-mobile), Xbox (store-xbox), the page on itch.io (partner itch-publish) or build settings in the engine (partners unity-build-pipeline, optimize-web, unreal-packaging).
---

# Other platforms

**Single goal:** choose the next platform by what it costs to test and keep, and not by the button that exports.

**Team:** `game-researcher` confirms the rules on the day, `game-tester` on **real equipment**. Accounts, contracts and certificates belong to the **user**. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## 1. Is it worth it?

For each one: how many players of similar games are there, who has the device to test, what the game loses, how much it costs per year, and **who tests each update**. Every platform is forever. One well made, then the next.

| Platform | Effort for a game already on Windows | Good for |
|---|---|---|
| **Steam Deck** | Low: usually the Windows build through Proton | Any game with a controller |
| **Browser** | Medium, large in 3D | Small game, demo, jam, prototype for tests |
| **Linux** | Low to build, medium to support | When Proton is not enough |
| **Mac** | Medium: Mac, US$ 99 a year, notarization | Public that asks for it |
| **Consoles** | High: contract, equipment, certification | Game already proven |

## 2. Browser

- **Size is everything:** the goal is to play in up to 10 seconds. Load the rest later.
- **Unity:** C# threads do not work; `System.Net` and sockets neither (use web requests and WebSocket); sound only after the first click; a single tab limits memory. Desktop browsers with WebGL 2; mobile ones since Safari 15 and Chrome 58, but test: old phones close the tab. Check the `optimize-web` guide.
- **WebGPU** as an extra: not every browser has it. WebGL 2 is the base.
- **Unreal** has no web export of its own. Do not promise it.
- **Save:** the browser can erase it. Offer to export, and test in a private window.
- Compressed files need the server to announce the compression, or the option that decompresses in the page. The error appears only on the real site: test there, and not only in the engine's preview.
- Keys used by the page (space, arrows, Ctrl+W, Esc) and loss of focus: the game pauses.

## 3. Mac

- Outside the App Store, including Steam and itch.io: sign with a **Developer ID** and **notarize**. Without it, the system scares or blocks the player. Unity's service can do this without a Mac at hand.
- Build **universal**. The system released in 2026 (macOS 27) runs only on Apple processors and is the last to run Intel programs in full: an Intel-only build has its days counted. Libraries from others also have to be universal.
- Test by **downloading** the game on another Mac: the block appears only in downloaded files.

## 4. Steam Deck and Linux

- Valve reviews on its own and gives the result. Asking for a new review is not open to every partner yet. A game **Verified** on Deck is also Verified on Steam Machine.
- For Verified: everything reachable by the default controller setup, without adjusting anything; drawings of the buttons that match the control in use; on-screen keyboard when there is text to write; 1280×800 or 1280×720; letters of at least 9 px, with 12 recommended; default settings that hold 30 frames (1280×800 on Deck, 1080p on Steam Machine); a launcher only if the controller works in all of it, and better none. Steam Frame, the headset, has a review of its own.
- Anti-cheat and video players are the usual reasons for failing in Proton.
- Native Linux only if someone on the team uses Linux. Upper and lower case in file names matters there.

## 5. Consoles

The technical rules are under **contract**: no skill or public page can teach them, and whoever has access cannot paste them here. What is public:

| Console | Door | Notes |
|---|---|---|
| Xbox | ID@Xbox | `store-xbox` |
| Nintendo | Nintendo Developer Portal | Free registration, individuals accepted. Access to each console is requested separately |
| PlayStation | PlayStation Partners | Asks for proof of business, an e-mail of your own domain and a game proposal. Articles say that an individual without a company does not enter: confirm |

Prepare **before** the contract: everything with a controller, readable from 3 metres, saving that survives being turned off, pause when the controller disconnects, stable frames, no text fixed in the image. A company that ports is an option: `game-business`.

## Output

Fast track: `docs/design/game.md`, "Platforms". Full track: `docs/technical/architecture.md`, "Platforms". What: which, in which order, minimum equipment, who tests, and **what was refused and why**.

## Check

- [ ] Tested on real equipment, downloaded the way the player downloads
- [ ] Saves pass from one platform to the other, or the page says that they do not
- [ ] Every update has someone to test each platform

## Pitfalls

- **"The engine exports."** Exporting is a day. Supporting is years.
- **All on the same day.** Problems from five platforms with one person.

## Next

`game-release`, `store-steam`, `code-performance`.

Sources, checked in December 2026: Steamworks on Deck and Steam Machine compatibility, Unity's manual on Web and macOS notarization, Apple's Developer ID page, PlayStation Partners' registration page, and articles of 2026 on Nintendo and on macOS. Seconds and efforts are working estimates.
