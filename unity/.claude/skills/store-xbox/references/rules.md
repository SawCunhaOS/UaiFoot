# Xbox rules checked on 2026-12-28

## What changed on 2026-12-02
- No prior concept approval, which saves up to 14 business days according to Xbox.
- Still there: identity, legal and security verification, and certification.
- An ID@Xbox member can activate a retail console as a devkit (XRAD), using the GDKX. It has fewer features than a dedicated devkit.
- Playtest: up to 10 thousand people, PC and console, without certification or a full page.
- **Xbox CLI**, in preview: automates parts of Partner Center. https://github.com/xbox/cli

A statement from Xbox leadership mentioned approval within one day in most cases, not the end of the stage. In practice, follow what the portal asks.

## Money
- Registration has no fee.
- The store keeps 12% of PC game sales and 30% of console sales, according to recent guides. Confirm in the contract.
- Unity on console requires a Pro or Enterprise license.

## Certification

| Submission | Business days |
|---|---|
| Digital game, final version | 4 |
| Digital update | 2 |
| Disc | 5 |
| Store page | About 1 |
| Price | About 5 |

The console and PC *Xbox Requirements* apply. The list marks what applies to each and changes during the year.

## Packaging for PC from the command line

In the GDK prompt, on Windows:

```bat
makepkg genmap /f layout.xml /d C:\build\game
makepkg pack /f layout.xml /d C:\build\game /pc /pd C:\out
wdapp install C:\out\game.msixvc
```

- `MicrosoftGame.config` and the icons sit at the root of the game folder.
- Remove PDB files and references to other stores.
- The test PC needs developer mode.
- To submit, package with a key: `makepkg genkey` and then `pack ... /lk key.lekb`. Send the package and the `.ekb`.
- The original page was archived and points to docs.xbox.com. Check whether your GDK uses MSIXVC2.

## Sources
- https://news.xbox.com/en-us/2026/12/02/making-easier-build-and-ship-games-xbox/
- https://docs.xbox.com/publishing/game-publishing/concepts/certification/certification-guide
- https://docs.xbox.com/publishing/certification/console-cert-tested-requirements
- https://docs.xbox.com/publishing/game-publishing/tutorial-xbox-managed/how-to-certify-a-game
- https://devdocs.xbox.com/home/onboarding (October copy, with the old process)
- https://developer.microsoft.com/en-us/games/articles/2026/06/building-xbox-games-with-unreal-engines-new-gdk-plug-ins/
- https://support.unity.com/hc/en-us/articles/115005327866-How-do-I-develop-to-Xbox-platforms
- https://learn.microsoft.com/en-us/gaming/gdk/docs/features/common/packaging/overviews/packaging-getting-started-for-pc
- The check list and the schedule slack are this set's guidance. The official source is the Xbox Requirements.
