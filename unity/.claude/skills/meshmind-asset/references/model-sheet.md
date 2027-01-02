# Model sheet

One page that says what will be made. The user fills the gaps, the shape and the finish follow it, and the review compares the result with it. Write it in the language of the user and save it as `<name>.sheet.md` beside the asset.

## Always ask

These subjects, whenever the request does not answer them. **Never fill them with a default in silence**, not even when the user said to go straight to the end: a wrong guess here means doing the model again.

| Subject | What has to be known | Suggest |
| :-- | :-- | :-- |
| **Use** | Engine, kind of game, and the nearest and farthest the camera gets, in words or meters: in the hand, across the room, far away. They decide the texture and the LODs | What the request hints at |
| **Look** | Realistic or stylized, new or worn, real size or what it has to fit | A picture of reference, if the user has one |
| **Picture**, when one is sent | Whose it is and its license, and whether it is the model to copy or only an idea, and which sides it shows: several sides make one model | "Did you make it?" A picture from the web without a license leaves the asset out of commercial use |
| **Texture** | Each material by name, and where its texture comes from: files of the user, a CC0 set to be found, a procedural one, or flat color | Two or three options per material, in words: "old gray-brown boards" or "clean dark oak" |
| **Separation** | Which parts move, come off or are changed in the game, how (turns, slides, comes off), and whether somebody else will animate | The usual parts of the object: the lid of a chest, the drawer of a table |

Send one message with everything that is missing, numbered, each with a suggested answer, so that the user can reply "1 yes, 2 the oak". Use the question tool of the agent when there is one. Do not ask what the request already says, nor what the project shows (its engine, its other assets).

Nobody there to answer, as in a scheduled run? Use the suggestions, mark each as **assumed** in the sheet, and put them at the top of the delivery.

## Decide and write down

The rest has a default. Put it in the sheet, where the user can see and change it.

| Item | Default |
| :-- | :-- |
| Parts | The usual parts of the object |
| Category | From the table below |
| Texture size | The smallest listed for the category; the next one when the camera gets close |
| Format | FBX for Unity or Unreal, GLB otherwise |
| Name | `SM_` and the object in English: `SM_Chest` |

| Category | Triangles (LOD0) | Materials | Textures |
| :-- | :-- | :-- | :-- |
| `prop_small` (mug, book) | 100 to 1,500 | 1 | 512, 1024 |
| `prop_medium` (chair, crate, chest, door) | 1,000 to 6,000 | 2 | 1024, 2048 |
| `environment_large` (wall, stairs) | 2,000 to 15,000 | 3 | 1024, 2048 |
| `hero_prop` (weapon, key object) | 5,000 to 20,000 | 2 | 2048, 4096 |
| `character` | 8,000 to 30,000 | 3 | 2048, 4096 |
| `boss` | 20,000 to 60,000 | 3 | 2048, 4096 |

These are copies of the profile, for planning. `meshmind:profile_get` has the values in force.

For `character` and `boss` the triangles are only a suggestion: talk with the user about camera, number on screen and machine, write the agreed number in the sheet and pass it in `tris_max`. For any other category, the user may also agree on another limit.

Below the minimum is a warning, not an error: a table made of five boxes does not need 1,000 triangles. Spend triangles on the silhouette and on rounded edges, never on flat faces.

## The sheet

```markdown
# Ficha: Baú de madeira (SM_Chest)

## Onde está

**Etapa 2 de 5, Forma: esperando você aprovar a rodada 2.**

| Etapa | Situação | Quem | Resultado |
| :-- | :-- | :-- | :-- |
| 1. Ficha | aprovada | você | |
| 2. Forma | esperando você | asset-shaper, asset-reviewer | `SM_Chest_r2.png` |
| 3. Acabamento | não começou | asset-finisher, asset-reviewer | |
| 4. Unity | não começou | | |
| 5. Entrega | não começou | | |

## O modelo

| | |
| :-- | :-- |
| **Onde vai ser usado** | Unity 6 (URP), RPG em primeira pessoa. O jogador abre de perto, e vê de até 15 m |
| **Aparência** | Realista, gasto pelo tempo |
| **Tamanho** | 0,90 x 0,55 x 0,60 m |
| **Categoria e limite** | `prop_medium`, até 6.000 triângulos no LOD0 |
| **Como a forma é feita** | Sculta |
| **Entrega** | Um FBX por peça, com LODs, e texturas de 2048 |

## Materiais

| Material | Onde | Textura | Origem e licença |
| :-- | :-- | :-- | :-- |
| `M_WoodDark` | Corpo e tampa | Tábuas velhas marrom-acinzentadas | Poly Haven, CC0 |
| `M_Iron` | Cintas, cantos e fecho | Ferro escuro, pouco polido | ambientCG, CC0 |

## Peças

| Peça | Se move? | Como | Eixo |
| :-- | :-- | :-- | :-- |
| `SM_Chest` | Não | | Base |
| `SM_Chest_Lid` | Sim, animada por outra pessoa | Gira até 100 graus | Dobradiça de trás |

O interior aparece quando a tampa abre: precisa de textura.

## Assumido, sem resposta

Nada.

## Histórico

- 31/12 14:02, ficha: respondida pelo usuário
- 31/12 14:10, asset-shaper: rodada 1, 2.190 triângulos. Decidiu sozinho: folga de 2 mm entre corpo e tampa
- 31/12 14:12, asset-reviewer: aprovada com ajuste, cantos finos demais
- 31/12 14:15, asset-shaper: rodada 2, cantos com 5,5 cm
```

"Onde está" comes first in the file, because it is what anyone opens the sheet for. Use one of: não começou, **em andamento**, esperando você, refazendo, aprovada, pulada (and why). Update it whenever a stage starts, stops or comes back.

## Folders

One folder per asset, made by `meshmind:asset_folder`. The root holds only the sheet, so that whoever opens it knows where to go:

```text
SM_Chest/
├── SM_Chest.sheet.md
├── delivery/     what goes into the game: FBX or GLB, .provenance.json, and textures/ with the maps
├── source/       what is edited: .sculta, .blend, the picture sent by the user
├── textures/     downloaded or created sets, one folder each, with the .json of the license
├── preview/      what the user looks at: SM_Chest.html, with every round to turn, and one picture per round
└── work/         everything else: GLB of each round, test renders, logs. Can be thrown away
```

- `delivery/` has only final files. The bake writes in `delivery/textures/`; failed attempts go to `work/`.
- Something loose in the root? `meshmind:asset_folder` with `tidy: true` moves it by type and says what it did not recognize. It deletes nothing.
- A set of several assets has one folder like this for each.
- The project already has its own folders for models? Follow them for `delivery/`, and keep the rest here.

Leave out a line that does not apply. A change asked later goes into the sheet first, and then into the model.
