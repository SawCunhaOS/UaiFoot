# Partner skills: code and the rest of the game

Checked in the repositories on 2026-12-28. Confirm that a skill is installed before citing it; names can change.

## Contents
- Packages
- What to use by subject
- Limits of each package

## Packages

| Package | By | For | Installing it on its own in Claude Code |
|---|---|---|---|
| Official Unity plugin | Unity Technologies | Code, UI, physics, build and control of the open editor | `/plugin marketplace add Unity-Technologies/unity-agent-plugin` and `/plugin install unity@unity-agent-plugin` |
| Official Unreal plugin | Epic Games (MIT) | Control the open Unreal Editor through MCP | `/plugin install unreal-engine-skills-for-claude-code@claude-plugins-official` |
| unreal-engine-skills | quodsoler (MIT) | 31 C++ skills checked on UE 5.8 | `npx skills add quodsoler/unreal-engine-skills` |
| awesome-gamedev-agent-skills | gamedev-skills (Apache-2.0) | Genres, disciplines and engines | `npx skills add gamedev-skills/awesome-gamedev-agent-skills --skill NAME` |

Unity's and Epic's are **official**. The other two are from the community.

The installer puts these packages in the agent's skill folder. It also brings, at a fixed version and only the folders used, `dotnet/skills` (official, Microsoft), `meta-quest/agentic-tools` (official, Meta, VR and mixed reality) and community skills for C#, C++, testing and documentation. License, version and known mistakes are in `repositories.json`. Do not install a package both ways: each skill would appear twice.

Unity's plugin installs a single skill, `using-unity`, which is an index. Its inner skills (such as `create-ui`) are opened through it.

Epic's plugin needs the editor open with the ModelContextProtocol and AllToolsets plugins enabled and `ModelContextProtocol.StartServer` run in the console.

Both official plugins change the real project, and not everything can be undone in the editor. Commit first.

## What to use by subject

With a terminal, prefer `route.py search`: it returns only the line that matters.

| Subject | Unity | Unreal | Any engine |
|---|---|---|---|
| Gameplay code | `using-unity`, `unity-csharp-scripting` | `ue-cpp-foundations`, `ue-gameplay-framework`, `unreal-blueprints` | |
| Game data | `unity-scriptableobjects` | `ue-data-assets-tables` | |
| Input | `unity-input-system` | `ue-input-system`, `unreal-enhanced-input` | `input-systems` |
| Physics | `using-unity` (fix-3d-physics-collisions, create-2d-physics) | `ue-physics-collision` | `physics-tuning` |
| Navigation and AI | `unity-navmesh` | `ue-ai-navigation`, `ue-state-trees` | `game-ai` |
| UI | `using-unity` (create-ui) | `ue-ui-umg-slate` | `game-ui-ux` |
| Saving | | `ue-serialization-savegames` | `save-systems` |
| Animation | `unity-animation` | `ue-animation-system` | |
| Effects | `using-unity` (craft-game-floors) | `ue-niagara-effects`, `unreal-niagara` | `game-visuals` |
| Sound | `using-unity` (optimize-audio, route-audio-to-mixer-groups) | `ue-audio-system` | `audio-design` |
| Game feel | | | `game-feel` |
| Branching dialogue | | | `dialogue-systems` |
| 2D art | `unity-2d-animation`, `configure-2d-pixel-perfect`, `unity-tilemap-2d` | | `art-direction-2d` and the other `art-` skills (this set), Pixelorama skills |
| Colors and fonts | | | `color-palette`, `color-game`, `color-check`, `color-site`, `typography`, `font-maker` (package `cores`) |
| Story and 2D levels | | | `gd-story`, `gd-validate-story`, `gd-dialogue`, `gd-story-bible`, `gd-scene-script`, `gd-storyboard`, `gd-levels-2d` (this set) |
| Art and style | | | `create-game-assets` (careful: also covers AI generation) |
| Genre rules | | | `tower-defense`, `roguelike`, `platformer`, `puzzle`, `card-game`, `rpg`, `fps-shooter`, `survival-crafting`, `visual-novel` |
| Graphics | `graphics-raytracing`, `graphics-upscaling`, `graphics-directx12`, `graphics-vulkan` (this set) | same, plus `ue-profile-gpu` and, in engine code, the `integrate-dlss-` skills (NVIDIA) | |
| Code quality | `code-quality-csharp`, `unity-coder`, `csharp-refactoring` | `code-quality-cpp`, `coding-guidance-cpp` | |
| Crashes | `code-quality-csharp` (il2cpp.md, this set) | `code-quality-cpp` (crashes.md, this set), `ue-live-debugging` (Rider) | `windbg-user-exception-triage` (Windows) |
| Lean code | | | `ponytail` (the subagents load it), `ponytail-review`, `ponytail-audit`, `ponytail-debt` |
| Live testing | `game-test-rounds` (this set), `using-unity` (unity-cli) | `game-test-rounds` (this set), `unreal-mcp`, `ue-run` (Windows) | |
| Testing | `code-tests-unity`, `unity-tests-write`, `unity-testing` | `code-tests-unreal`, `ue-testing-debugging` | `cpp-testing` (outside the engine) |
| Performance | `using-unity` (analyze-profiler-captures), `unity-performance`, `unity-ecs-dots` | `ue-testing-debugging`, `ue-mass-entity` | `code-performance`, `performance-optimization`, `game-perf-profiling` |
| Code documentation | `csharp-docs` | | `code-documentation`, `documentation-and-adrs` |
| VR | `create-xr`, Meta's `hz-` skills | `hz-new-project-creation` | `xr-vr`, `hz-immersive-designer` |
| AR and mixed | `hz-unity-meta-mixed-reality-utility-kit` | | `xr-ar` |
| Making 3D | `meshmind-asset` (pieces), `meshmind-character` (characters, face, clothes, clips, moving parts), `meshmind-shape`, `meshmind-finish`, `meshmind-unity`, `meshmind-rig-check` | the same, without `meshmind-unity` | look and choice of who makes it: `art-direction-3d`, `art-tools-3d` |
| Build | `unity-build-pipeline` | `unreal-packaging` | |
| Store | `store-steam`, `store-epic`, `store-xbox`, `store-mobile` (this set) | same | `steam-publish` (upload), `itch-publish` |

## Limits of each package

- The `ue-*` skills target UE 5.8. On 5.9, read the release notes before trusting an API.
- The awesome-gamedev `unity-*` skills target Unity 6.7 and 6.3 LTS.
- `ponytail` was made for web and server code. Its notes on engine callbacks are in `repositories.json`. Only 4 of its 7 skills come: `ponytail-task-to-pr` pushes to GitHub and competes with this set's workflow, and the other two only show help and numbers.
- `meshmind-*` are installed only from MeshMind 0.5.0 on: missing, say that and offer a ready library or an artist. They need the MeshMind MCP server, connected by the installer, and Blender 5.2 LTS. They were not tested with a finished game character nor inside an engine: count on a round of corrections. The `neural_*` tools use AI and follow `art.generative_3d`. The joint with this set: `../../art-tools-3d/references/meshmind.md`.
- Do not copy text from these skills into this set: licenses differ (Unity's is the Unity Companion License).
