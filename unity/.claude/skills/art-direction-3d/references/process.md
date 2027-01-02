# From the feeling to the locked direction

## Contents
- The order
- Pillars
- References
- The target picture
- The page and its examples
- The sheet of a piece
- States of a piece
- Bought packs
- Rights
- Changing the style

## The order

| Step | Leaves with | Proves |
|---|---|---|
| 1. Pillars | 3 sentences | Everyone talks about the same thing |
| 2. References | One board per subject | Where it comes from, and what is refused |
| 3. The gray scene in the engine | Camera, main light, tone mapping and exposure fixed, with gray blocks | That the options are compared under the same conditions |
| 4. Three directions | The same scene in 3 styles | The user chooses with their eyes |
| 5. Target picture | One picture of the game being played, as it will be | What "finished" is |
| 6. One-piece test | Character, enemy and scenery in the engine | That it can be made, and in how many hours |
| 7. The page | `art.md` with right and wrong | That another person gets it right alone |
| 8. The fullest scene | Measured budget | That it runs |

Color and blocks before step 6. Production of pieces only after 8. A direction may ask for another light: change it on purpose, and in the three pictures.

## Pillars

Three short sentences that refuse things. "Dry, worn, alive" with "so we will not have: clean metal, gray sky, abandoned street". A pillar that refuses nothing decides nothing.

## References

- One board per subject: light, form, material, color, wear, effects. A single board with everything only shows a mood.
- Each picture has a note: **what to take from it, and what not to**.
- At least half from outside games: photography, painting, theater, real places.
- Nobody copies a work: three sources for each decision, and none recognizable in the result.

## The target picture

It is not concept art: it shows the game **being played**, in the game's camera, with interface, enemies and effects. Built with simple forms, or painted over a screenshot. It is the measure for everything that comes later: beside it, does this piece fit?

## The page and its examples

`docs/design/art.md` has rules that someone can check. For each important rule, a pair: **right** and **wrong**, the wrong one being the mistake that really happens. "Vibrant colors" is not a rule. "Enemy red never appears in the scenery" is.

## The sheet of a piece

What is needed by whoever makes the model, whether a person, an agent or a studio:

- What it is for in the game, and what must be recognized first
- Front, side, back and top, in the same scale, with the 1.8 m doll beside it
- **One picture in the game's camera and real size**
- What moves, and around which point. What breaks, and in which order
- Colors by role, with the code. Materials, one word each
- Limits: triangles, materials, texture. Pivot and forward axis
- Two references for what is hard, with the note
- What may be invented freely

## States of a piece

`blocks` (right size and color) → `first version` (form and base material, already in the game) → `final` (details, wear, states) → `approved` (seen in the game's camera, in the shadow, in the fullest wave). Bring everything to the first version before finalizing the first piece: it is cheaper to change the direction with forty simple pieces than with ten finished ones.

Whoever made it does not approve it. Compare with the target picture and with the page, and point out the rule that was broken. "I do not like it" becomes "it is brighter than the enemy".

## Bought packs

- Choose the pack before the style, or do not use one. Bending three packs into one style costs more than it seems.
- What unifies: the same shader, the same palette, the same texture density, the same bevel, the same light. In this order.
- Test one piece of each pack side by side, in the game's scene, before paying for the rest.

## Rights

It is not legal advice. When in doubt about something that will be sold, ask a lawyer.

- **License of each piece, in writing:** author, address, license, date. CC0 allows everything. CC-BY requires credit. NC does not serve a sold game. Site by site: `references/libraries.md`. Each store has its own license: read the one of that piece.
- **Real cars, brands and logos:** a free model does not give the right to the brand. Make one that recalls the type, without copying front, logo and name.
- **Real buildings and monuments:** it changes by country. In Brazil, article 48 of Law 9.610 lets works that are permanently in public places be represented by paintings, drawings, photographs and audiovisual means. It does not mention 3D models or games: take that to a lawyer if the building has an author who died less than 70 years ago. The alternative is a building that recalls it, with other proportions.
- **Symbols and stereotypes:** before approving a character or a gang, ask what the outfit, the colors together and the pose recall. In a real case, a red armband on a dark coat recalled a Nazi uniform, and the reviewer did not see it: whoever coordinates looks too. Peoples and regions portrayed are shown to someone from there.
- **Generative AI:** Steam asks for a declaration, also when it came inside a pack.

## Changing the style

Until step 6, change freely. After that, through `game-change`, with the count: how many finished pieces are redone? What usually solves it without redoing: light, tone mapping, palette and shader, in this order.
