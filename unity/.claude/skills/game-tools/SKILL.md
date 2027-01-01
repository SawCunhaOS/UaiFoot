---
name: game-tools
description: Checks and prepares the computer and the project for Unity or Unreal development with an AI agent, covering uv, git, Unity CLI, Pipeline, Unreal MCP, packages and editor plugins. Use when the user mentions installing, setting up the environment, what they need to have, connecting Claude to the editor, MCP, Unity CLI, a plugin that does not work or preparing a new machine. Not for choosing a skill (game-maestro) or making the build (partners unity-build-pipeline, unreal-packaging).
---

# Tools

**Single goal:** leave the computer and the project ready, with the agent able to act inside the editor.

## Install the set in a project

In the game folder, the installer handles uv, Python and the skills, for Claude Code, OpenCode and Antigravity (`agy`):

```bash
curl -fsSL https://github.com/SawCunha/game-production-skills/releases/latest/download/install.sh | sh
```

On Windows: `irm https://github.com/SawCunha/game-production-skills/releases/latest/download/install.ps1 | iex`. If it answers 404, the repository is private: `gh release download --repo SawCunha/game-production-skills --pattern install.sh --output - | sh`, with the GitHub CLI logged in. It always installs the latest published version. Running it again updates. With `| sh -s -- --conferir`, it reports what is wrong without changing anything.

"Claude" below means the agent in use. "Other agents" lists what differs.

## First, check

```bash
uv run scripts/tools.py --root GAME_FOLDER
```

The script only reads. It shows what exists, what is missing, what it is for and the install command. Without `uv`, install it first: https://docs.astral.sh/uv/

Install **only what the next phase uses**, and get a yes before installing a program or changing the project.

## What each one is

| Tool | By | For | Required? |
|---|---|---|---|
| **uv** | Astral | Runs this set's scripts with the right Python | Yes |
| **git** and **git-lfs** | Open source | Point of return; LFS for textures, sound and models | Yes |
| **Unity CLI** (`unity`) | Unity, official | Installs editors, opens projects, tests, builds and controls the open editor | In Unity, for Claude to act |
| **Pipeline** (`com.unity.pipeline`) | Unity, official | The editor side that receives CLI commands | Together with the CLI |
| **Unity plugin for Claude** | Unity, official | 38 guides on code and editor | Recommended |
| **ModelContextProtocol** and **AllToolsets** | Epic, official | Turn the Unreal editor into tools for Claude | In Unreal, for Claude to act |
| **Epic plugin for Claude** | Epic, official | Teaches Claude to use the MCP safely | Recommended |
| **Blender 5.2 LTS** | Blender Foundation | Makes 3D models with the MeshMind server, which the installer turns on | Only to make 3D here |
| **Rider, Visual Studio or VS Code** | Various | Write and debug code | One of them |

**Unity: CLI or MCP?** Both exist. With a terminal, use the CLI: Unity itself says it reaches further than the MCP server. The MCP is for programs without a terminal.

## Unity

1. CLI. Linux and macOS: `curl -fsSL https://unity.com/install.sh | bash`. Windows: `irm https://unity.com/install.ps1 | iex`. Open a new terminal and check with `unity --version`.
2. Inside the project folder: `unity pipeline install`. Then click the editor window, because the package loads only when it regains focus.
3. Check the connection: `unity status --until-ready`.
4. Packages used by this set's skills: `references/packages.md`. Install each when its skill is used.

An editor in **Safe Mode** (compile error on opening) does not answer the CLI. Fix the errors first.

## Unreal

1. In the `.uproject`, enable `ModelContextProtocol` and `AllToolsets`. The first alone starts a server with no tools.
2. Open the editor and run `ModelContextProtocol.StartServer` in the console.
3. In the same console: `ModelContextProtocol.GenerateClientConfig ClaudeCode`, which writes `.mcp.json`.
4. In Claude Code, `/mcp` should show `unreal-mcp`. Test: "list the actors in the level".

To start it automatically, see `references/packages.md`.

The server listens only on the local computer, port 8000, and can run Python inside the editor. Do not open that port to the network and do not use it on a shared machine.

## Other agents

The Unity and Epic plugins for Claude do not install in other agents, but the installer already brings their skills (`using-unity` and `unreal-mcp`). The Unity CLI works the same in all of them, because it is only a terminal.

The Unreal MCP listens at `http://127.0.0.1:8000/mcp`. If `GenerateClientConfig` does not support the agent, write:

| Agent | File | Content |
|---|---|---|
| OpenCode | `opencode.json` | `{"mcp": {"servers": {"unreal-mcp": {"type": "remote", "url": "http://127.0.0.1:8000/mcp"}}}}`. In version 1, without the `servers` level |
| Antigravity | `.agents/mcp_config.json` | `{"mcpServers": {"unreal-mcp": {"serverUrl": "http://127.0.0.1:8000/mcp"}}}` |

The format changes between agent versions. Check its documentation before writing, and merge with what the file already has.

## Linux

- **Unity**: the editor runs. If windows or shortcuts fail on Wayland, try an X11 session. iOS builds require macOS.
- **Unreal**: download the Linux version or compile it. On native Linux the editor uses Vulkan, so DirectX 12, PIX and some upscaling plugins can only be tested on Windows. See `graphics-vulkan` and `graphics-upscaling`.

## Git for games

1. The engine's `.gitignore`. Keep out `Library/`, `Temp/`, `Logs/` in Unity and `Binaries/`, `Intermediate/`, `Saved/`, `DerivedDataCache/` in Unreal.
2. LFS **before** the first commit of a large file: `git lfs install` and `git lfs track "*.psd" "*.fbx" "*.wav" "*.uasset" "*.umap"`, plus the originals of the art programs in use (`"*.kra"`, `"*.tcraft"`, `"*.mcraft"`). Correcting it later rewrites history.
3. Unity: *Edit > Project Settings > Editor*, text serialization and visible `.meta` files, always committed.
4. Unreal: `.uasset` conflicts cannot be merged. Use LFS locking or agree on who touches what.

Two people, backup tested, scene conflicts and automatic build: `game-teamwork`.

## New to the engine

Coming from Java or C# at work, and never having made a game:

- **Two official tutorials, and no more, before your own prototype:** Unity Learn's *Essentials* and a small complete game, or Epic's *First Hour*. The rest is learned by task.
- **What surprises:** the engine creates the objects and calls your methods (`Awake`, `Update`), so there is no constructor or `main`; composition of components, and not inheritance; everything runs in one thread and 60 times per second, where creating objects in each frame costs; much of the "code" is configuration in scenes and prefabs.
- **What does not come along:** layers, dependency injection and interfaces for everything. What comes: data separated from the rule, tests of the rule, small commits.

## Check

- The script shows nothing required as missing.
- Claude performed **one read** in the editor (listing objects) before any change.
- A clean commit exists before the first change made through the editor.

## Pitfalls

- **Installing everything on day one.** Unused packages slow down opening and updating.
- **Two controllers for the same editor** (a community MCP and the official one) compete and confuse. Keep the official one.
- **Upgrading the engine at the same time.** Preparing tools is not the moment to change versions.
