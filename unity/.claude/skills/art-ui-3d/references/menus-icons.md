# Menus, item viewer and icons from models

## Contents
- Menu over a 3D scene
- Item viewer
- Icons made from the models
- Movement
- Focus and input

## Menu over a 3D scene

- **The scene is composed for the menu:** a camera of its own, a calm area where the text goes, light that points to the subject. It is a photograph with space for letters.
- The background moves slowly and never behind small text.
- **Choosing changes the scene:** selecting the city takes the camera there; selecting the car puts it on the platform. It is what a 3D game has that the others do not.
- Loading: the first menu opens light. A heavy scene enters behind when ready.
- In the pause, the frozen and darkened game is enough. Do not draw two scenes.
- Persona 5 builds the character of its menus from a 3D model in a pose, turned into a picture: the pose is chosen to serve the layout.

## Item viewer

- Neutral light that shows the volume, always the same, plus the one of the edge. Not the light of the map.
- Starts at the angle that identifies the piece, and not from the front by habit.
- Turns with the mouse, the stick and the finger, slowly, and goes back alone. Limits on the vertical.
- The size compares: the doll or the previous piece next to it.
- It draws only while open, and only that piece.

## Icons made from the models

They save drawing and keep everything consistent. They need **one recipe**, applied by a script or a scene made for it, never by hand one by one:

| Item | Lock |
|---|---|
| Camera | Same angle for every piece, long lens or orthographic. Weapons with the barrel always to the same side |
| Framing | The piece takes the same share of the square, by its largest measure. Very thin ones may turn a little |
| Light | Main one from the top left, or that of the game, always the same. Clean edge light |
| Materials | Those of the game, with less reflection and wear exaggerated: at 64 pixels, small detail is dirt |
| Background | Transparent. The frame, the color of the role and the level come from the interface |
| Border | Dark outline, thickness fixed in pixels of the **final** size |
| Output | Rendered 4 times larger and reduced. A name equal to that of the piece |

- **Test at the real size, side by side and in gray.** Two turrets of the same family look the same? Change the angle of both, or add a sign.
- What is an action or an idea (sell, speed, danger) has no model: draw it flat, in `art-ui-2d`, with the same line.
- When the model changes, the icon is made again. Leave the scene and the script in the project.

## Movement

- Short: the menu answers at once, and the animation never holds the input. As a start, up to 0.2 s for buttons and up to 0.3 s for screens. They are working numbers.
- Movement says where it came from: the panel comes out of the thing that was touched.
- It uses the time of the interface, not the time of the game: with the game paused or at double speed, the menu stays the same.
- An option to reduce it: fade instead of sliding, no shake.

## Focus and input

- **One focus, always visible**, with two signs besides color: border, size, a pointer.
- Mouse, controller and touch at the same time: show the buttons of the last one used, and do not lose the focus when changing.
- Touch: targets of at least 9 mm, nothing important under the thumbs.
- Order of the focus and return to the previous screen: `game-ui-ux`.
