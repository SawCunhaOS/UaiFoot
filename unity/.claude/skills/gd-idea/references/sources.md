# Where to search, and how

Checked on 2026-12-28.

## Contents
- A real example
- With the script
- On the web
- State of a GitHub project
- Estimating size
- Sources

## A real example

Idea: losing on purpose to a spoiled king without him noticing.

| Term | Brought |
|---|---|
| `let the king win` | Nothing useful. Games with "king" in the name |
| `jester king` | Court jesters: same theme, different mechanic |
| `you are the boss, let the hero win, convincing` | **Impress The Hero**, from GMTK Game Jam 2023: a villain who must lose convincingly |

The closest relative has no king, no court and appears in no search by theme. Only searching by the **mechanic** found it.

## With the script

| Source | How it answers | Limit |
|---|---|---|
| Steam | Searches by name. Brings released, upcoming and number of reviews. The positive percentage is only on the page | A query not documented by Valve: it can change |
| GitHub | Name, description and topics | 10 searches per minute without an account, 30 with `GITHUB_TOKEN` |
| App Store | Apple's public query | iPhone and iPad only |

## On the web

| Source | Type in the search | Look at |
|---|---|---|
| itch.io | `itch.io` + mechanic in English | Date, comments, whether it is still in development. The site refuses scripts |
| GMTK Game Jam, Ludum Dare | `game jam` + mechanic. Each year's theme helps: GMTK 2023 was "roles reversed" | Ratings and comments |
| Steam, upcoming | `steam coming soon` + mechanic; tag page by date | "More like this" on the closest relative is excellent |
| SteamDB | The game's page | Followers are public; wishlists are not. Common rule: about 10 per follower, with large variation |
| Google Play | `site:play.google.com` + mechanic | Last update |
| Consoles | The relative's name + `Switch` or `Xbox` | Exclusives |
| Reddit | `r/IndieDev`, `r/gamedev`, `r/tipofmyjoystick` + description | The last finds games described by people who forgot the name |
| YouTube and X | `devlog` + mechanic | Date of the last video |
| Kickstarter | mechanic + `kickstarter game` | Did it deliver or stop? |
| BoardGameGeek | mechanic + `board game` | The tabletop version often came first |
| Old Flash | `flash game` + mechanic, Newgrounds, Kongregate | Short mechanics almost always passed through there |

## State of a GitHub project

| Sign | Reading |
|---|---|
| Change in the last 6 months | Active |
| Over a year without change, or archived | Stopped |
| Few commits in few days | Jam prototype or coursework |
| No license file | The code may be read, not used |

## Estimating size

- Steam reviews times 30 to 80 gives a sales range. The multiplier varies with price, year and genre.
- Choose games comparable also in team size and marketing. The success of a game with a publisher is no prediction.
- Go through the last three years by date, not only the best sellers: those that sold little are the ones that teach.

## Sources
- https://itch.io/jam/gmtk-2023/rate/2154981 (Impress The Hero)
- https://docs.github.com/en/rest/search/search
- https://www.steampageanalyzer.com/blog/steam-comparable-games
- https://indiewolverine.com/steam-wishlists-guide/
- https://skillmd.com/skills/alterlab-ieu/game-market-research (range of 30 to 80)
- "Stop after two repeated terms", 20 searches and the 6 months for "active" are this set's criteria.
