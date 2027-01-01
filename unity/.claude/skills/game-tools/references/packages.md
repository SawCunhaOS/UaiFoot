# Packages and plugins by skill

Checked on 2026-12-28 in the official sources.

## Contents
- Unity (Package Manager)
- Unreal (.uproject)
- Graphics debugging
- Sources

## Unity (Package Manager)

| Package | Used by |
|---|---|
| `com.unity.pipeline` | All, for Claude to act in the editor |
| `com.unity.probuilder` | `unity-editor-blockout` |
| `com.unity.cinemachine` | `unity-editor-camera`, `unity-editor-timeline` |
| `com.unity.timeline` | `unity-editor-timeline` |
| `com.unity.terrain-tools` | `unity-editor-terrain` |
| `com.unity.behavior` | `unity-editor-ai-behavior` |
| `com.unity.visualscripting` | `unity-editor-visual-scripting` |
| `com.unity.formats.fbx` | Handing the blockout to art |
| `com.unity.ai.navigation` | Enemy navigation |
| `com.unity.inputsystem` | Input |
| `com.unity.xr.openxr`, `com.unity.xr.interaction.toolkit`, `com.unity.xr.hands` | `xr-vr` |
| `com.unity.xr.arfoundation`, with ARCore and ARKit | `xr-ar` |
| `com.unity.2d.aseprite`, `com.unity.2d.psdimporter`, `com.unity.2d.animation`, `com.unity.2d.tilemap.extras` | `art-import-2d`, `art-background-2d` |
| `com.unity.splines` | Camera rails, paths |

NVIDIA and AMD upscaling packages are built in: enable them in *Package Manager > Built-in*.

## Unreal (.uproject)

| Plugin | Used by |
|---|---|
| `ModelContextProtocol`, `AllToolsets` | All, for Claude to act in the editor |
| `PCG` and its Geometry Script Interop | `unreal-editor-pcg` |
| `ModelingToolsEditorMode` | `unreal-editor-blockout` |
| `MovieRenderPipeline` | Video in `unreal-editor-sequencer` |

World Partition, Landscape, Sequencer and Data Tables already ship in the editor.

### Starting the MCP server automatically

In `Saved/Config/<Platform>Editor/EditorPerProjectUserSettings.ini`:

```ini
[/Script/ModelContextProtocolEngine.ModelContextProtocolSettings]
bAutoStartServer=True
```

Port taken: `ServerPortNumber=8001` in the same section, then generate `.mcp.json` again. With an engine built from source, `.mcp.json` lands at the repository root, beside `Engine/`, not next to the `.uproject`.

## Graphics debugging

| Tool | For |
|---|---|
| RenderDoc | Vulkan and DirectX, Linux and Windows |
| PIX | DirectX 12, Windows only |
| NVIDIA Nsight Graphics | NVIDIA GPUs |
| Vulkan SDK | Validation layers and `vulkaninfo` |
| Unity Profiler and Frame Debugger | Inside Unity |
| Unreal Insights, `stat gpu` | Inside Unreal |

## Sources
- Unity CLI and Pipeline: https://github.com/Unity-Technologies/unity-agent-plugin
- Unreal MCP: https://github.com/EpicGames/unreal-engine-skills-for-claude-code-plugin
- uv: https://docs.astral.sh/uv/
- Unreal plugin names beyond the two MCP ones, git settings and Linux notes come from general knowledge: confirm them in your version.
