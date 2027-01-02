# Marks in the world

Bars, numbers, names, circles, arrows, placement ghosts. They live in the space of the game, and they are read as interface.

## Contents
- Rules for all
- Health bar
- Damage numbers
- Range and area
- Placing something
- Off the screen
- Behind a wall
- Test

## Rules for all

- **Size on the screen**, with a minimum and a maximum. Scaled freely by distance, they vanish far away and cover everything up close.
- **They face the camera**, except what is on the ground.
- **Two borders**, a dark and a light one, read on any ground.
- **No light, no shadow, no fog, no tone mapping:** `engine.md`.
- **They know how to give way.** When many overlap: first the selected one, then the damaged one, then the closest. The rest fades, joins or disappears.
- **They follow without shaking.** Attached to a fixed point of the piece, never to a bone that moves. In whole pixels when they stop.

## Health bar

- **Only on what was hurt**, on the selected and on what is special. A boss has its own, on the screen.
- Two or three colors at most, and the length says the same without color.
- What was just lost stays lighter for an instant: it shows the size of the blow.
- Divisions, if each one means something (a shot, a level of armor).
- Width by kind of piece: larger enemies, longer bar. The eye compares alone.
- With dozens together, prefer the state in the piece: smoke, a crooked hood, less color.

## Damage numbers

They serve whoever is learning and comparing. In a game of many shots per second, they become rain. Add up the shots of an instant into one number, limit how many are visible, and offer to turn off. A resisted hit changes shape or word, not only color.

## Range and area

- The drawing is the **real area** of the rule. It follows the ground: on a slope, a flat circle lies.
- Strong line, weak filling. The filled one hides what is happening inside.
- Areas of several towers: join the filling, or show only the borders.
- Height that changes range has to appear in the drawing while placing.
- Friend and danger differ in the pattern of the line too: continuous, dashed, arrows.

## Placing something

1. The ghost has the real shape, size and direction of the piece.
2. Allowed or not: color, **and** a sign or shape, **and** the reason in a few words.
3. The ground shows where it fits as soon as the piece is chosen, not only under the pointer.
4. What it will reach is visible before paying: range, and what is blocked by walls.
5. It works without a mouse: with the controller the ghost jumps between valid places, or the center of the screen is the pointer.

## Off the screen

- A sign at the edge, inside the safe area, on the line between the center and the target.
- It says **what** and **how far**, by shape and size. Distance in number only if it is used for something.
- Behind the camera, the direction must not flip: test turning slowly around.
- Several from the same side become one, with a count.
- When the target enters the screen, the sign goes to it, instead of disappearing and appearing.

## Behind a wall

Decide for each kind: always on top, faded, or hidden. Always on top lies about distance: use it for the objective and for the selected thing. Enemies that the character does not see do not have a mark, or the wall loses its meaning.

## Test

1. The fullest moment: how many marks at the same time? If more than about ten call for attention, there is no hierarchy.
2. The two ends of the zoom, and the camera moving.
3. Over the lightest and the darkest ground.
4. `color-check`, command `vision`, with one point on each mark and one on the ground beside it.
