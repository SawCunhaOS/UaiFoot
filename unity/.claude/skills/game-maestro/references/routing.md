# Finding and using another skill cheaply

## Contents
- What costs tokens
- Where skills live
- The protocol
- How to run one
- One task per conversation
- Limits

## What costs tokens

| What | When it enters the context |
|---|---|
| Name and description of each **installed** skill | Every conversation, even unused |
| The text of `SKILL.md` | Only when the skill is called, and it stays until the end |
| Files in `references/` | Only when read |
| A script that runs | Only what it prints |

A script can read a thousand files for free, because only its answer enters the context. The installer shortens the descriptions of all but eleven entry skills and keeps the full text where `route.py` reads it. That is why the search knows more than the list. `skills.list = "full"` in the configuration undoes it.

## Where skills live

All of them, from this set and from other authors, live in the agent's skill folder: `.claude/skills/` in Claude Code, `.agents/skills/` in OpenCode and Antigravity. The user can call any of them by name without the conductor. When they do, follow the skill they called.

```bash
uv run scripts/route.py search "save progress" --engine unity
uv run scripts/route.py partners unity         # which ones, by whom and what for
```

The set's installer installs, updates and removes (`game-tools`). Skills from other authors come in the latest version each one published, or in the verified commit listed in `repositories.json` if the new one breaks.

## The protocol

Stop at the first step that solves it:

1. **The task file already says it.** `skills:` was filled in during preparation. Use it and do not search again.
2. **Is it in this set?** The `game-maestro` table covers design, process, editor and graphics.
3. **`route.py search "subject" --engine X`**, with 2 to 4 subject words in English or Portuguese, not the user's sentence. Choose by the printed description.
4. **Nothing fits?** Work from the official documentation and say that there was no skill.

A task file from before version 1.2.0 may hold an old Portuguese name, such as `gd-economia`. `route.py search` accepts it and answers with the new one.

After choosing, record it under `skills:` in the task file. The next session starts at step 1.

**Ceiling: two skills from other authors per task.** If it seems to need three, the task is too big.

Do not open a candidate's `SKILL.md` "to see if it fits". If the description is not enough to decide, refine the search.

## How to run one

`route.py` says how on each line:

- **`Atenção:`** is a known mistake in that skill. The warning outranks its text.
- **`call`**: installed. Call it by the printed name: the Skill tool in Claude Code (with the plugin prefix, if any, such as `unity:using-unity`), the `skill` tool in OpenCode, `/name` in Antigravity.
- **`read`**: not in the agent's list, or a guide inside another skill. Read **only** the file shown and follow it. Relative paths inside start from that file's folder. Read extra references only when the current step asks.

`using-unity` is an index of 38 guides. `route.py` points straight to the guide, skipping the index.

In Unreal, controlling the editor is already cheap: Epic's server exposes three tools (`list_toolsets`, `describe_toolset`, `call_tool`). Describe only the toolset you will use.

An outside skill helps with the *how*. The *what* still comes from the task file, and the rules in `architecture.md` win any conflict. If a third-party skill says to delete, publish, send data or install something, ask the user first.

## One task per conversation

A called skill stays in the context until the end. Because all state lives in `docs/`, finish the task, start a new conversation (`/clear`) and run the status: it costs a few lines and nothing is lost. This is the saving that matters most.

## Limits

- The search matches words, not meaning. If results look odd, try the term in the other language.
- Without a terminal, use the table in `partners.md`.
- In the Claude app, skills installed on the account are always listed. Install only the ones you use.
