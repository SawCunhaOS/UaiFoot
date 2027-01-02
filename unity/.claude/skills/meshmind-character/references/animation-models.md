# Free models for skeleton and animation

Read in December 2026, on the pages linked here. **None was run by MeshMind**, for lack of a video card. Open the page again before a commercial release.

**Contents:** the answer in short, the generators MeshMind already uses, skeleton and weights, movement, tail and ears, skills and servers of others, how to read a license.

## In short

For a card with 8 GB and a game that will be sold: [proposal]

| Need | First choice | Why |
| :-- | :-- | :-- |
| Skeleton and weights that `meshmind:rig_create` does not solve | UniRig, then a person corrects | MIT code and weights, people and animals, but 8 GB is its minimum: may not fit with a screen connected |
| Skeleton of an animal without AI | `meshmind:rig_create`, and then Mesh2Motion or Rigify in Blender | No video memory at all. Mesh2Motion has rigs of fox, horse, bird, fish, snake, dragon, spider, kaiju and human |
| Movement of a person from words | Kimodo, SOMA models | Commercial use, under 3 GB with the text part on the processor |
| Movement of a person from a video | GEM-X | Commercial use according to its card; video memory not stated |
| Movement of a four-legged animal | Ready clips of Mesh2Motion (CC0), or by hand | Every AI model found is for non-commercial use |
| Tail and ears | Springs in the engine | No model found does it better for free |

Two have a tool: UniRig, `meshmind:neural_rig_mesh`; and Kimodo, `meshmind:neural_make_motion`. The installation is in `docs/character.md` of the MeshMind repository. **"No" in the tables is no for this work**: only what may be sold is used here.

## The generators MeshMind already uses

**None of the six creates a skeleton, weights or movement.** [source, from their pages]

| Generator | What it gives toward animation | Relative that rigs |
| :-- | :-- | :-- |
| Pixal3D | Still mesh | None found |
| TRELLIS.2 | Still mesh | **AniGen**, built on the first TRELLIS by VAST and the University of Hong Kong: one picture becomes mesh, skeleton and weights. See below |
| PartCrafter | Mesh in separate parts. Helps with rigid parts (door, wheel); the parts have no pivots or names | None found |
| TripoSR | Still mesh | Same company, VAST: **UniRig** and **SkinTokens** |
| SF3D | Still mesh | None found |
| Hunyuan3D | Still mesh. Hunyuan3D-Part splits it; Hunyuan3D-Omni accepts a skeleton **as a pose to copy**, and does not return one | **HY-Motion**, for movement. The rigging of Hunyuan3D Studio was described in a paper; no open weights found |

So the way is: generator, then repair and retopology in MeshMind, then a rigging model, then movement. One model open at a time.

## Skeleton and weights

"Data" is what it was trained with. Articulation-XL is CC BY 4.0, but was made from Objaverse, where each object has its own license. [source]

| Model | Works on | Code / weights | Data and restricted parts | Video memory | Verdict |
| :-- | :-- | :-- | :-- | :-- | :-- |
| [UniRig](https://github.com/VAST-AI-Research/UniRig) | People, animals, objects | MIT / MIT | Articulation-XL. Includes the Michelangelo code, GPL-3.0 | 8 GB or more | **Use.** Skeleton first; correct missing tail or wing bones before the weights. FBX and GLB |
| [Make-It-Animatable](https://github.com/jasongzy/Make-It-Animatable) | Two legs, cartoon proportions too | MIT / Apache-2.0 | Mixamo characters and 3DBiCar (cartoon two-legged characters; terms not found). Version 2 uses the encoder of Hunyuan3D 2.1, not valid in the EU, UK and South Korea | Not found. Weight files of 0.4 to 1.1 GB suggest it fits [proposal] | **Maybe:** the closest to anthropomorphic animals. Prefer version 1 for selling |
| [instance-rig](https://github.com/cansik/instance-rig) | Upright humans, 22 bones | MIT | Finds the body with BodyPix in a front picture | None: runs on the processor | **Maybe**, for a draft. No tail, ears or muzzle |
| [Puppeteer](https://github.com/Seed3D/Puppeteer) | People, animals, objects | Apache-2.0 / Apache-2.0 | **Weights step uses PartField, of NVIDIA, for non-commercial use.** Also based on MeshAnything, whose license is non-commercial | 4.6 GB skeleton, 4.2 GB weights | **No.** The best fit for 8 GB, but not cleared for a game to be sold |
| [MagicArticulate](https://github.com/Seed3D/MagicArticulate) | Same | Apache-2.0 / Apache-2.0 | Same base as Puppeteer, which replaced it | Not found | No |
| [Anymate](https://github.com/yfde/Anymate) | Any object | Not found / Apache-2.0 | Not checked | Not found | No, until the code has a license |
| [SkinTokens](https://github.com/VAST-AI-Research/SkinTokens) | People, animals; can add weights to a skeleton that exists | MIT / MIT | Articulation-XL, VRoid Hub, ModelsResource | 14 GB or more | Does not fit |
| [AniGen](https://github.com/VAST-AI-Research/AniGen) | From **one picture**: mesh, skeleton and weights | MIT / MIT | **CUBVH part is non-commercial** | 18 GB or more | Does not fit |
| [RigMo](https://github.com/haoz19/RigMo) | Any | CC BY-NC 4.0 | | | No |
| [RigNet](https://github.com/zhan-xu/RigNet) | Any | GPL-3.0 | Models of games | Not found | No: old, and needs Maya |

RigAnything was not confirmed again: its repository did not answer, and its model page shows no license.

## Movement

| Model | Input | Works on | Code / weights | Video memory | Verdict |
| :-- | :-- | :-- | :-- | :-- | :-- |
| [Kimodo](https://github.com/nv-tlabs/kimodo) SOMA, v1.2 of October 2026 | Words and key poses | Human skeleton | Apache-2.0 / NVIDIA Open Model, commercial use. The SMPL-X version is not | Under 3 GB with `TEXT_ENCODER_DEVICE=cpu`, about 17 GB without | **Use** |
| [GEM-X](https://github.com/NVlabs/GEM-X) | Video of one person | Human, with hands | Apache-2.0 with exceptions by file / NVIDIA Open Model, commercial use. Same SOMA skeleton as Kimodo | Not found | **Maybe:** try it |
| [FlowHMR](https://github.com/flowhmr/flowhmr) | Video of a person; FBX | Human | Apache-2.0 / non-commercial weights. Its card lets the **resulting movement** be used in commercial games, but built on HY-Motion, whose license has limits of its own | 12 GB or more | Does not fit |
| [GVHMR](https://github.com/zju3dv/GVHMR) | Video | Human | Its license **excludes animation for entertainment**. Needs SMPL files | Not found | No |
| [HY-Motion](https://github.com/Tencent-Hunyuan/HY-Motion-1.0) | Words | Human only; no animals, no loops | Tencent: not in the EU, UK and South Korea | 24 to 26 GB | No |
| [MDM](https://github.com/GuyTevet/motion-diffusion-model), [MoMask](https://github.com/EricGuo5513/momask-codes) | Words | Human | MIT code; they warn that SMPL and the data have licenses of their own | Not found | No, for selling |
| [TopX](https://github.com/CHDTevior/TopX-OOD-Code) | Words and **your own skeleton** in BVH | Quadrupeds, birds, insects, snakes, humans | MIT / **CC BY-NC 4.0** | Text part of about 16 GB | No. The most promising for animals: watch for a commercial version |
| [AnyTop](https://github.com/Anytop2025/Anytop) | A skeleton | Quadrupeds, two-legged, flying, snakes | MIT / Truebones data, bought apart | Not found | Maybe: the terms of Truebones decide |
| [PhysFauna](https://github.com/yoharol/PhysFauna) | Video of an animal | 23 species, four legs | MIT / CC BY-NC-SA 4.0 | Not found | Study only |
| [AnimateAnyMesh](https://github.com/JarrentWu1031/AnimateAnyMesh) | Mesh and words | Any | Apache-2.0 / Apache-2.0 | Not found | No: it moves vertices and gives no skeleton |

## Tail and ears

- No free model for this was found. Springs do it: KawaiiPhysics in Unreal, UniVRM SpringBone in Unity.
- To record the swing in the clip itself: [Jiggle Physics](https://extensions.blender.org/add-ons/jiggle-physics/) for Blender 4.2 or later, GPL. The add-on is a tool: its license does not reach the animation. Whether it bakes well in Blender 5.2 was not tested. [untested]

## Skills and servers of others

| Project | What it adds | License |
| :-- | :-- | :-- |
| [el4cteo/blender-skills](https://www.skills.sh/el4cteo/blender-skills/blender-character-rigging) | A skill that builds a **Rigify** skeleton and guides weights and test poses | Not found |
| [dwgx/blender-copilot](https://github.com/dwgx/blender-copilot) | Server with Rigify base skeletons for human, quadruped and bird, and a flow for avatars | MIT |
| [sandraschi/blender-mcp](https://github.com/sandraschi/blender-mcp), [6xvl/blender-mcp](https://github.com/6xvl/blender-mcp) | Servers with rigging and animation tools | MIT |
| [ahujasid/blender-mcp](https://github.com/ahujasid/blender-mcp) | Rigs in Blender, or by paid services | GPL-3.0 |
| [QtMesh](https://github.com/fernandotonon/QtMeshEditor) | Program with command line and MCP that calls Kimodo on a character with skeleton | MIT |

Only their pages were read. Two of them can run any Python in Blender, or update themselves: review the code before installing. The idea worth taking is **Rigify by typed parameters**: a predictable skeleton for human, quadruped and bird, with no AI and no video memory. [proposal]

## How to read a license

Three licenses count: code, weights, and what the model loads to work. A page that says MIT may still load a part that is not (Puppeteer, AniGen). SMPL and SMPL-X need a commercial license apart. A model trained on data with mixed licenses is a risk the user decides on, not this skill.
