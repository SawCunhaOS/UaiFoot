# Face: mouth, teeth, tongue, eyelids and moods

**Contents:** before starting, steps, what it makes, moods, speech, teeth, what it does not do, sources.

A drawn mouth and drawn eyes are only color on a closed skin. `meshmind:face_create` cuts the mouth open, builds what is inside, and hides an eyelid under each brow. It works on a muzzle and on a flat face.

## Before starting

- **The pictures show the mouth closed and the eyes open.** An open mouth in the picture comes out as a fused lump of teeth and tongue.
- The body is closed, rebuilt if it came from an AI model, unwrapped, baked, and has its skeleton. No LODs yet, and the fur after.
- A head that is already hollow behind the lips is refused. Either it has a mouth, or the draft needs `meshmind:mesh_rebuild`.

## Steps

1. `meshmind:face_landmarks` without points. Open each picture at full size and read the pixel of every point: middle and corners of the mouth, and four points around each eye. Mark the corners from the side views, where they are seen.
2. Call it again with `picks`, and the same `center` and `size_m`. Every dot has to sit on its line. The orange line is the cut: where it leaves the lips, add `mouth_line_1`, `mouth_line_2`.
3. **Stop.** `meshmind:face_create` without `approved` changes nothing and returns the picture. Show it to the user and wait. A wrong cut means starting again from the file before.
4. After the yes, call it with the same points and `approved: true`. `teeth: "canine"` for meat eaters, `"flat"` for people.
5. Open the sheet with every expression. Look for teeth through the skin, an eyelid that shows while the eye is open, and a fold at the corner. `broken_edges` has to be 0.
6. Then `meshmind:fur_tufts`, clips, and the LODs, which keep every expression.

## What it makes

| | |
| :-- | :-- |
| **Bones** | `Jaw`, `Tongue`, `Eyelid_L`, `Eyelid_R`, `Eye_L`, `Eye_R`, all under the head |
| **Speech** | 4 mouths (`MouthOpen`, `MouthWide`, `MouthRound`, `MouthPressed`), or the 15 visemes with `speech: "15"` |
| **Eyes** | `Blink`, `Blink_L`, `Blink_R` |
| **Moods** | `Smile`, `MouthSad`, `LipsBack`, `Snarl`, `BrowUp`, `BrowInnerUp`, `BrowDown` |
| **Cost** | About 3,700 triangles on the wolf, and one more material, with a picture of 32 pixels [measured] |

Bones or shapes? Either. The jaw bone and the open mouth give the same face, and so do the eyelid bone and `Blink`. Use one at a time: both together open twice. An engine whose Humanoid ignores extra bones takes the shapes.

**A painted eye cannot look aside.** Its bones wait for real eyes, given in `eye_objects`.

## Moods

What tells confidence from fear in a wolf is the **corner of the mouth**, not the teeth: forward when it threatens, pulled back when it is afraid. Corners up are friendly; corners down are not. [source: 1] The brow in a V is a human sign: no source showed it in canids. These mixes are ours, tuned by eye. [proposal]

| Mood | Shapes, 0 to 1 |
| :-- | :-- |
| Happy | Smile 1, BrowUp .5, mouth open .2 |
| Sad | MouthSad 1, BrowInnerUp 1, Blink .2 |
| Afraid | LipsBack 1, BrowInnerUp 1, MouthSad .4, mouth open .25 |
| Angry | Snarl 1, BrowDown 1, mouth open .15 |
| Afraid and threatening | Snarl .8, LipsBack 1, MouthSad .5, mouth open .5 |
| Suspicious | Blink .4, BrowDown .6 |
| Surprised | BrowUp 1, mouth open .5 |

Ears say as much as the mouth: forward when alert, flat when afraid. [source: 1, 2] They move by their bones, in a clip.

## Speech

- P, B and M **must** close the lips. F and V bring the lower lip to the upper teeth. S and SH almost shut the jaw. L, N, T, D, K and G move the tongue and leave the lips. [source: 3]
- Each mouth comes in over about 120 ms and leaves over as much. The open mouth of a quiet voice is .1 to .2 of the full one, a normal one .3 to .6, a shout .7 to .9. [source: 3]
- A walk or an idle must not hold the face: the FBX leaves out of each clip the shapes that do not move in it.

## Teeth

Every tooth is measured against the upper fang. What is certain: the order from front to back with the mouth closed is third upper incisor, **lower fang, upper fang**. The upper incisors close in front of the lower ones. [source: 4] The fang is 1.7 times as tall as its base is long. [source: 5] The lower arch is narrower than the upper. [source: 6] The heights of the other teeth are a proposal: look at a picture of the animal.

Upper teeth go with the head, and lower teeth, tongue and lower gum with the jaw, without a mix.

## What it does not do

Wrinkles on the nose, eyelashes, cheeks that puff, a tongue that hangs out, whiskers, and the 52 shapes of face tracking. Close to the camera, expect a person to touch up the corners of the mouth.

Tested on one wolf and on the scan of one human head. Not seen in an engine.

## Sources

1. [UK Wolf Conservation Trust, ethogram](https://www.ukwct.org.uk/files/JBEthogram.pdf)
2. [Hobkirk, wolves and dogs with DogFACS](https://etheses.durham.ac.uk/id/eprint/13456/1/MScR_Thesis-Hobkirk-ER-v2-final_for_deposit.pdf)
3. [JALI, speech animation](https://dgp.toronto.edu/~elf/JALISIG16.pdf)
4. [Normal mouth of dogs and cats](https://www.dvm360.com/view/dental-and-oral-examination-normal-oral-cavity-dogs-and-cats-proceedings)
5. [Shape of the upper canine of the dog](https://pmc.ncbi.nlm.nih.gov/articles/PMC9947742/)
6. [Iberian wolf skulls](https://pmc.ncbi.nlm.nih.gov/articles/PMC7341320)

Not found: how far the upper lip covers the lower one, where the corner sits under the eye, and the angle of the jaw in speech. That is why these are points and numbers to correct, and not rules.
