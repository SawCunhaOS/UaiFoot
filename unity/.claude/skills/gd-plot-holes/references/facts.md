# The sheet of facts

`docs/design/story/facts.csv`. One row per fact, in the order of the scenes. It is made for the script and for the AI: short words, always the same for the same thing.

## Contents
- Columns
- Kinds of row
- Example
- The question that finds most
- What goes in
- What the script answers
- Free order and choices

## Columns

`scene,kind,who,what,value,why,note`

| Column | Holds |
|---|---|
| `scene` | The id of the scene table: `S3`, `E2-S1`. `0` for what happened before the story |
| `kind` | One of those below |
| `who` | The character or thing it is about, with the name of the character table |
| `what` | The fact or the property, in two or three words |
| `value` | The state. Not used in `learns` and `knows` |
| `why` | **Only** for a change: what caused it, in the story. It is what silences the warning. `flashback` for a scene out of time |
| `note` | The passage, short, and `inferred` if the text does not say it |

## Kinds of row

| Kind | Means | Example |
|---|---|---|
| `is` | From here on, this is so | `S1,is,Gate,state,closed` |
| `needs` | The scene only works if this is so | `S4,needs,Gate,state,open` |
| `learns` | This character starts to know | `S2,learns,Ana,who sank the boat` |
| `knows` | They speak or act already knowing | `S3,knows,Rui,who sank the boat` |
| `time` | When the scene happens, in days or hours, always in the same unit | `S3,time,,day,12` |
| `rule` | Rule of the world, for whoever reads. The script only lists it | `0,rule,Radio,range,does not cross mountains` |

- **`status`** is a special property: with the value `dead`, `gone` or `jailed`, the character cannot appear in a later scene, in the table or in the script of the scene, until another `is` says `back`.
- **When it changes, say why** in `why`. A change without a reason is what most reveals a mistake.
- **Inside a scene, the order of the rows is the order of what happens.** A `needs` before the `is` looks at how the thing arrived in the scene; after it, at how it became.
- `facts.py create` already brings who knew each fact from the start (`F1`, `F2`... of `bible.md`), and the day and what each one learns and uses from the scripts in `scenes/`. Those, `book.py` checks too. Copy the rest.

## Example

```csv
scene,kind,who,what,value,why,note
0,is,Bridge,state,standing,,
0,learns,Rui,who sank the boat,,,he saw it
S1,time,,day,1,,
S1,is,Bridge,state,fallen,the storm took it,
S2,learns,Ana,the bridge fell,,,Rui tells her
S3,time,,day,3,,
S3,knows,Ana,who sank the boat,,,"she says: it was your father"
S4,needs,Bridge,state,standing,,the truck crosses it
```

The script answers: in S3, Ana knows who sank the boat without having learned it. In S4, the bridge is fallen since S1.

## The question that finds most

For each scene: **what has to be true for it to exist?** Someone guards the post, the road is open, the enemy had time to arrive. Write each answer as `needs`, even if the text does not say it, with `inferred` in `note`. Then the script looks for who said the opposite, or whether nobody said anything. An inferred fact without an answer is a question for the author, and not yet a hole.

## What goes in

Not everything. What **another scene uses or could contradict**:

- What each one knows about the mystery, the plan and the past of the others. It is where most holes are.
- Where important things and people are, and in whose hands.
- State of places, vehicles, wounds, alliances.
- Numbers: ages, dates, distances, quantities, how many died.
- Kinship, name, job, and how one calls the other.
- What the player already has or knows how to do at that point in the game.
- Rules of the world, with their exceptions.

From 4 to 10 rows per scene are usually enough. A scene with none is either empty or was not read: the script lists it.

**The same thing has the same name.** `Gate` in one row and `Tollgate` in another are two things, and the script sees nothing. At the end, `facts.py list` shows the names in order: look for repeated ones.

## What the script answers

| Message | Usual cause |
|---|---|
| Knows without having learned | The scene that tells was cut, or the order changed. Or a row `learns` is missing |
| Needs X, and it is Y since S2 | Contradiction |
| Changed without a reason | Mistake, or a lack of explanation in the scene |
| Appears after dying or leaving | Contradiction, or the return is missing |
| Time goes backwards | Flashback without a mark, or a wrong date |
| Only on some paths | The player can arrive there without having gone through where it is told |

An error in the sheet and a hole in the story look the same. Go back to the passage before accusing.

## Free order and choices

If the story has episodes in free order (`After`) or choices (`From`), the script uses the same tables as `story.py`: it warns when there is **some** path on which the fact does not hold.
