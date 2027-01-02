# Character sheet

It extends the model sheet of the asset. Write it in the language of the user.

## Always ask

Nothing here has a silent default. Skip what the request or the project already answers.

| Subject | What has to be known | Suggest |
| :-- | :-- | :-- |
| **Creature** | Which animal, person or invention; adult or young; body like a person or like the animal | What the request hints at |
| **Pictures** | Which sides the user has: front, back, right, left. Same pose in all, arms open and hands away from the body | The front and the back. One file with several sides is fine: it is cut first. They make one model, never one per side |
| **Legs** | Stands on the whole foot, on the toes, or on four legs | Whole foot, when human clips will be used |
| **Style** | Realistic, half realistic or stylized. It changes fur, face and texture | The style of the other assets of the project |
| **Engine and platform** | Which engine and version, which render pipeline, PC, console or phone, weakest machine | What the project shows |
| **Camera and crowd** | Nearest, usual and farthest distance of the camera in meters, its vertical field of view, the height of the screen, and how many characters appear together. They decide the detail and where each LOD comes in | By the kind of game. Third person: 2, 5 and 30 m, 60°, 1080. Mark it as assumed |
| **Covering** | Fur, feathers, scales, skin or a mix, and how it looks: long, short, wet, dirty | Painted, with tufts only on the outline |
| **Clothes** | Which pieces, which can be swapped, which layers go together | Each piece separate, as in the example |
| **Fabrics** | Material of each piece, color, wear, and origin of the texture | Two options in words per piece |
| **Movement** | Clips needed, which loop, whether there is a library, and who animates | Idle, walk, run |
| **Face** | Talks, only blinks, or does not move; which moods; fangs or flat teeth | Blink, moods, and four mouths. The picture has the mouth closed and the eyes open |
| **Polygons** | See `budget.md`: a conversation, not a form field | A range, and what it buys |

"I do not know" is a good answer. Suggest the choice that is easiest to change later, and write it under "Assumed".

## Example

An example of a filled sheet, **not a standard**. Every value came from the answers of one imagined user.

```markdown
# Ficha: Raposa viajante (SK_Fox)

## O personagem

| | |
| :-- | :-- |
| **Criatura** | Raposa adulta, corpo de pessoa, cauda longa |
| **Pernas** | Apoia o pé inteiro, para usar animações humanas |
| **Estilo** | Semirrealista |
| **Engine** | Unity 6, URP, PC. Máquina mais fraca: RTX 5060 |
| **Câmera** | Terceira pessoa: 1 m do rosto nas conversas, 5 m no normal, 30 m no máximo. 60° na vertical, tela de 1080 (assumido). Até 6 personagens na tela |
| **Pelo** | Pintado, com tufos nas bochechas, no peito e na cauda |
| **Rosto** | Pisca, sorri e fala com 4 bocas |

## Polígonos combinados (LOD0)

Conversado em 31/12. O rosto recebeu mais por causa das conversas de perto; a capa saiu do limite do corpo.

| Peça | Combinado | Medido |
| :-- | :-- | :-- |
| `SK_Fox_Head` | 9.000 | |
| `SK_Fox_Torso` | 3.000 | |
| `SK_Fox_Tail` | 1.500 | |
| `SK_Fox_Coat` | 6.000 | |
| **Pior conjunto vestido** | 32.000 | |

## Roupas

| Peça | Camada | Troca? | Tecido | Esconde |
| :-- | :-- | :-- | :-- | :-- |
| `SK_Fox_Shirt` | 1 | Sim | Algodão cru | Tronco, menos a barra |
| `SK_Fox_Coat` | 2 | Sim | Lã batida verde | Tronco e braços |

## Esqueleto e movimento

| | |
| :-- | :-- |
| **Ossos** | Humanoide, 5 na cauda, 2 por orelha, mandíbula |
| **Cauda e orelhas** | Mola na engine; nenhum clipe humano mexe nelas |
| **Clipes em loop** | Idle, Walk, Run |
| **Clipes sem loop** | Jump, Sit |

## Assumido, sem resposta

- Mãos com 4 dedos: sugerido, ainda não confirmado
```
