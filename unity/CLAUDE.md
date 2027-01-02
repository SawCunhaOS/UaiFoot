<!-- skills-jogo:inicio -->
## Game skills
**Using these skills is mandatory** for any work on this game: idea, design, code, editor, art, test, fix, release. Before the first action, load `game-maestro`, and before each subject, the skill for it. Your own knowledge completes a skill and does not replace it. Only the user can waive this, by saying so. A question or a chat needs no skill. If none exists for the subject, say so and go on.
The project state is in `docs/`. **Read `docs/INDEX.md` first** and open only the files, or the sections, that the task needs: `uv run .claude/skills/game-maestro/scripts/docs.py read FILE "Section"`, `... find "words"`. After changing `docs/`, `... docs.py index`.
Development always uses subagents: `game-researcher` researches, `game-planner` writes the plan, `game-programmer`
builds each package (several at once), `game-reviewer` reviews and `game-tester` tests the running game. Story, lines, art (`game-artist`, `game-art-reviewer`) and prototypes too: **whoever makes it does not check it**. Not using a subagent where the skill asks for one? Say so before starting, in one line, with the reason, and record it with `uv run .claude/skills/game-maestro/scripts/work.py add`. How: `.claude/skills/game-maestro/references/team.md`.
Unsure which skill to use: `uv run .claude/skills/game-maestro/scripts/route.py search "subject" --engine unity`.
The skill list shows shortened descriptions, so search when a name looks close.

How to reason, reply, document and write code comes from the configuration below. `config.user.toml` wins over `config.toml`, and what the user asks in the conversation wins over both.
@.skills-jogo/config.toml
@.skills-jogo/config.user.toml
Meaning of each key: `.claude/skills/game-maestro/references/configuration.md`. File names, frontmatter keys and states are always in English, as the skills show. In `docs/versions/`, read only the current version (`working_version` in `docs/STATUS.md`): `project.py search` looks into earlier ones when needed.
<!-- skills-jogo:fim -->
