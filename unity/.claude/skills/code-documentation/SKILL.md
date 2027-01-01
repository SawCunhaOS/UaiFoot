---
name: code-documentation
description: "Documents C# or C++ game code only where it helps"
# full-description: Documents C# or C++ game code only where it helps, with XML comments or Epic-style headers, README, decision records (ADR) and a DocFX or Doxygen site. Use when the user mentions documenting code, XML comments, summary, docstring, Doxygen, DocFX, the project README, ADR or a system nobody understands. Not for design documents (gd- skills), release notes (game-release) or mapping an inherited project (game-adopt).
---

# Code documentation

**Language and amount** come from `[code]` in `.skills-jogo/config.toml`, if it exists: by default, comments and diagrams in English and only the why.

**Single goal:** whoever opens the project six months from now, including its author, understands what is not in the code.

**Team:** `game-programmer` (Sonnet) writes, following a plan from `game-planner` (Opus). Work that splits goes to several at the same time. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before writing

1. **How it works:** the language's format, below.
2. **How it is applied:** what the project already uses.
3. **What is expected:** who will read it? Only the author, a team, or people who buy the package?

## What to document

| Write | Do not write |
|---|---|
| **Why** it is this way, and what was tried | What the line does |
| Unit and range: seconds, degrees, 0 to 1 | "Gets the health" on `GetHealth` |
| What is forbidden: "call only on the server" | File history: that is git |
| Surprising effects | A comment promising to fix it later, without a task file |

If it takes a paragraph to explain **what** it does, improve the name or split the function first.

## Where each thing lives

| Subject | Place |
|---|---|
| How to run, engine version, how to build | `README.md` at the root, one screen |
| Systems and code rules | `docs/technical/architecture.md` |
| A decision that is hard to undo | `docs/technical/decisions/0001-title.md` |
| A class's contract | In the code |
| What changed | `CHANGELOG.md`, through `game-task` |

One piece of information, one place. The others point to it.

## C# in Unity

```csharp
/// <summary>Decides whom the tower attacks. Separate from the tower so it can be tested without a scene.</summary>
public interface ITargetSelector
{
    /// <summary>Picks the target, or returns null if no enemy is in range.</summary>
    /// <param name="range">In meters, greater than zero.</param>
    Enemy Pick(IReadOnlyList<Enemy> enemies, float range);
}
```

- Inspector field: `[Tooltip("Seconds between shots")]`. Whoever tunes it does not open the code.
- Only what is public across asmdefs needs an XML comment.

## C++ in Unreal

A method's comment appears **once**, at the public declaration:

```cpp
/**
 * Decides whom the tower attacks. Separate from the actor so it can be tested without a world.
 */
class FTargetSelector
{
public:
    /**
     * Picks the nearest target, or nullptr if no enemy is in range.
     * @param RangeCm  In centimeters, greater than zero.
     */
    AEnemy* Pick(TConstArrayView<AEnemy*> Enemies, float RangeCm) const;
};
```

- The class comment says which **problem** it solves.
- Drop `@return` if the main sentence already says it.
- A comment above `UPROPERTY` and `UFUNCTION` becomes a tooltip in the editor and Blueprint: write it for the level designer.

## Decision record

Only for what is expensive to undo: networking, saving, ECS, store. Half a page:

```markdown
# 0003 Saves in JSON with a version
Date: / Status: accepted (or replaced by 0007)
## Situation
## Decision
## What was rejected, and why
## Consequences, good and bad
```

Do not edit an old decision. Write another that replaces it.

## Reference site

DocFX (C#) or Doxygen (C++) **only** if other people use the code as a package. For the game itself nobody reads it, and it becomes one more thing to maintain.

## Check

- Someone runs the project following only the README.
- Every command cited was executed today.
- No comment contradicts the code beside it. If one does, fix or delete it.

## Skills to combine

`csharp-docs`, `documentation-and-adrs`, `game-architecture`.

Sources in `references/research.md`.
