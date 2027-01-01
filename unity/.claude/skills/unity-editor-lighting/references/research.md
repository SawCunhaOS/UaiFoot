# Research: lighting in Unity 6

Checked on 2026-12-28 in the 6.7 (6000.7) release news.

## What changed in 6.7 LTS
- **GTAO** became the default ambient occlusion. SSAO remains, now adjusted by Volume.
- **Surface Cache GI** (URP): real-time diffuse indirect light, without baking. It needs its own Renderer Feature and Volume override, **Static Batching off** (updated projects keep it on) and *Default Mesh Buffer Target* on Raw. It is new: test on the target machine before betting the game on it.
- **Screen Space Reflections** in URP, through a Renderer Feature plus Volume.
- **Fixed exposure** by Volume, after enabling Use Exposure in the Graphics settings.
- **AgX** as a Tonemapping option, beside Neutral and ACES.
- **Light Falloff Mode** Quadratic helps those migrating from Built-in.
- **Static Batching** is off by default in new URP and HDRP projects.
- **Obsolete:** Enlighten Realtime GI and baked Occlusion Culling.

A 6.3 LTS project does not have these features. Do not recommend them without checking the version.

## How it works
| Light mode | Direct | Indirect | Cost |
|---|---|---|---|
| Realtime | Every frame | Only with real-time GI | GPU |
| Mixed | Every frame | Baked | Medium |
| Baked | In the lightmap | In the lightmap | Memory and bake time |

A moving object receives no lightmap: its indirect light comes from probes. **Adaptive Probe Volumes** distribute probes by themselves; the Light Probe Group is manual.

## How it is applied
| Mood | Main light | Contrast | Extra |
|---|---|---|---|
| Cozy | Warm, soft | Low | Light fog in the palette color |
| Tense | Cool, hard, sideways | High | Dark areas with a lit exit |
| Post-apocalyptic | Warm and dusty, or overcast | Medium | Dense fog, low saturation |
| Arcade | Neutral, strong | Medium | Emissives guiding |

## What to expect
- A screenshot without interface already shows where to go.
- The light tells the hour, the place and the danger.

## Sources
- https://docs.unity.com/en-us/engine/6000.7/manual/whats-new/unity67
- Official craft-game-floors skill (main light elevation and gradient ambient): https://github.com/Unity-Technologies/unity-agent-plugin
- The light mode table, the baking steps and Adaptive Probe Volumes come from general Unity 6 knowledge: confirm in the manual of the project's version.
