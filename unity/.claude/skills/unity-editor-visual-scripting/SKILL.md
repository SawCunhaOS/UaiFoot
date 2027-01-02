---
name: unity-editor-visual-scripting
description: "Creates mechanic prototypes without writing C#, in the Unity 6 Editor"
# full-description: Creates mechanic prototypes without writing C#, in the Unity 6 Editor with Visual Scripting, using Script Graph, State Graph, variables, events and editing during Play. Use when the user mentions Visual Scripting, Bolt, Script Graph, State Graph, Script Machine, nodes in Unity or a prototype without programming. Not for behavior tree AI (unity-editor-ai-behavior), Shader Graph or final C# code (partner unity-csharp-scripting).
---

# Prototyping with Visual Scripting

**Single goal:** get a mechanic working fast, in a graph, to find out whether it is any good.

**Team:** one `game-programmer` (Sonnet) builds, only one at a time in the editor. Scripts the scene uses can go to another, at the same time. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before changing anything

1. **Version** of Unity and of `com.unity.visualscripting`. Unity 7 uses the 2.0 line, which may still be pre-release.
2. **How it works and is applied:** `references/research.md`.
3. **What is expected:** the hypothesis in `docs/design/loop.md`. Which result ends the prototype?

Ask once whether it makes sense: for a good programmer, a short C# script may be faster. Visual Scripting wins when a designer must change things alone or when editing with the game running is the main point.

## Prepare

1. *Edit > Project Settings > Visual Scripting > Initialize Visual Scripting*, only the first time.
2. To use project scripts and packages in nodes, add them under **Node Library** and **Type Options**, then **Regenerate Nodes**.

## Steps

1. **State the mechanic in one sentence with event, condition and effect:** "When I click the base, if I have 100 scrap, create a tower."
2. **Create the graph as an asset:** *Create > Visual Scripting > Script Graph*. Put a **Script Machine** on the object and link the graph. An asset graph (not *Embed*) keeps what changes during Play.
3. **Start from the event** (On Start, On Update, On Trigger Enter or an input event) and follow the flow.
4. **Choose the right variable scope:**

   | Scope | Use |
   |---|---|
   | Flow | Math within one execution |
   | Graph | Only this graph |
   | Object | This object; shows in the Inspector, good for tuning |
   | Scene | The level's score |
   | Application | Across scenes, until the game closes |
   | Saved | After closing |

5. **States become a State Graph:** with a **State Machine**, one box per state (prepare, wave, victory) and transitions by event.
6. **Separate:** beyond one screen, extract a subgraph. Use groups with titles and notes.
7. **Tune with the game running:** nodes and links can be added during Play.
8. **Decide its fate** once the question is answered: throw it away, or move it to C# with the mechanic's sheet as the specification.

## Check

- The mechanic runs for 5 minutes without a Console error.
- The numbers the designer changes are object variables, not fixed values in nodes.
- Someone who did not make the graph understands it from the group titles.
- The hypothesis was answered in writing in `gd-playtest`.

## Pitfalls

- **A graph embedded in the component loses changes made during Play.** Copy the nodes before leaving or use an asset.
- **A node missing from the search:** the library must be regenerated.
- **On Update with an object search** (Find) every frame is heavy. Store it in a variable on On Start.
- **Version conflicts in graphs** are hard to merge by hand. One person per graph.
- **A prototype that becomes the product without anyone deciding.**

## Code skills to combine

`prototype-fast`, `unity-csharp-scripting`, `unity-input-system`, `game-feel`.
