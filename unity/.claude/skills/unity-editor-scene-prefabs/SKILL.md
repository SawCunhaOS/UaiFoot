---
name: unity-editor-scene-prefabs
description: "Organizes scenes, prefabs, variants, folders, names and additive scenes"
# full-description: Organizes scenes, prefabs, variants, folders, names and additive scenes in the Unity 6 Editor, and builds reusable modular kits. Use when the user mentions a Prefab, Prefab Variant, nested prefab, override, a messy Hierarchy, a test scene (gym or zoo), modular kit, folder structure or several people in the same scene. Not for modeling shapes (unity-editor-blockout) or data in ScriptableObjects (partner unity-scriptableobjects).
---

# Scenes and prefabs in Unity

**Single goal:** keep pieces and scenes organized so that one change is made in one place only.

**Team:** one `game-programmer` (Sonnet) builds, only one at a time in the editor. Scripts the scene uses can go to another, at the same time. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before changing anything

1. **Version:** read `ProjectSettings/ProjectVersion.txt` and open that version's manual at `docs.unity.com/en-us/engine/[version]/manual/`.
2. **How it works and is applied:** `references/research.md`.
3. **What is expected:** look at the pattern the project already follows. It outranks this skill's.

## How to act

If the Editor is connected through the official plugin (`using-unity`, with `unity-cli` or `unity-pipeline`), execute and check with a screenshot. If not, deliver a step-by-step with exact menu paths. Never edit `.unity` or `.prefab` by hand without version control: they are YAML with references by identifier, and one mistake breaks links silently.

## Steps

1. **Folders by game subject**, not by file type, once the project grows: `Assets/_Jogo/Torres/`, `Inimigos/`, `Niveis/`, `Compartilhado/` (use the project's language). Third-party packages stay outside.
2. **Names that state type and measure:** `P_Wall_200x300` for a prefab, `M_` material, `T_` texture, `SO_` data. In a blockout, the measure in the name avoids opening the piece.
3. **Create the base prefab** by dragging from the Hierarchy to the Project window. Empty root with scale 1, visuals in a child. Art can then be swapped without touching collider and script.
4. **Create variants** for "the same, but": right-click the prefab, *Create > Prefab Variant*. A change in the base reaches the variants, except for what each one overrode.
5. **Nest** what repeats inside others (a torch inside the wall).
6. **Treat overrides as debt.** In the instance's Inspector, open *Overrides* and decide: *Apply* (valid for all) or *Revert*. A difference that must stay in many instances calls for a variant.
7. **Pivot and grid:** pivot at the corner or center of the base, always the same within the kit, and measures in multiples of one unit.
8. **Split the scene:** one scene for systems (camera, light, interface) and content scenes loaded additively. Two people in different scenes do not conflict. Ambient light, sky and fog come from the **active** scene: decide which one it is, and set it by code after loading (`SceneManager.SetActiveScene`).
9. **Build two support scenes:** a gym (to measure movement) and a zoo (all pieces side by side, with floating names).

## Check

- On an instance, *Overrides* shows only position and what is intentional.
- Changing the base changes the variants: test with a color.
- Kit pieces fit without gaps with Grid Snapping on.
- The Console shows no "Missing Prefab" or "Missing Script".
- The `.meta` files are under version control.

## Pitfalls

- **Moving files outside the Editor** loses the `.meta` and breaks references. Move them in the Project window.
- **A variant of a variant of a variant.** Beyond two levels, nobody knows where a value comes from.
- **Non-uniform scale at the root** deforms colliders and children.
- **Unpack Prefab** cuts the link with the original. Use it only to become something else.

## Code skills to combine

`unity-csharp-scripting`, `unity-scriptableobjects`, `using-unity` (generate-editor-search-query to find uses).
