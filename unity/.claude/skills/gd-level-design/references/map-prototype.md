# Prototyping maps, terrain and the rest of the world

Each step answers one question with the cheapest thing that answers it. Do not go up without passing: what is drawn before being proven is defended instead of changed.

## Contents
- The ladder
- The names the industry uses
- Metrics room
- Map in gray
- Terrain
- Seen from above, strategy and tower defense
- Buildings, vehicles and props
- Map of a real place
- One finished corner
- How to test
- Record
- Sources

## The ladder

| Step | Question | Made of | Passes when |
|---|---|---|---|
| 1. Paper | Which decisions does the map create? | Drawing seen from above, with entrances, goal, routes, distances in meters | Two people explain the same plan by looking at it |
| 2. Metrics room | Do the measures work? | Flat floor, doll, each unit, each tower, ramps, gates | The table of measures is filled in with what was measured in the running game |
| 3. Map in gray | Is it good to play? | Boxes and planes, colors by function | Whoever does not know it finishes, and nobody gets lost for a reason that is not the game's |
| 4. Terrain | Does the relief help? | Plateaus and ramps, without erosion or grass | The same tests of step 3 still pass |
| 5. Landmarks | Does one know where one is? | Silhouette of each landmark, in gray | They say the place, or point to the base, without a map |
| 6. One finished corner | Can it be made with this look? | 20 to 30 meters with final art, light and sound | Approved in the game's camera, with the hours counted |
| 7. Whole map | | Art in the proven gray | The tests of step 3 repeated |

If the doubt is about a rule and not about space ("is it fun to collect wrecks?"), it is not a map: `prototype-fast`, with one flat map. If the game lives on mood and conversation, step 6 comes before 3.

## The names the industry uses

- **Gym, metrics room, zoo:** test scene for movement and measures; the zoo has every piece side by side.
- **Blockout, greybox, whitebox, blockmesh:** the same thing, steps 3 to 5.
- **First playable:** from the beginning to the end of one match, ugly.
- **Beautiful corner:** step 6. **Vertical slice:** a short stretch with everything at final quality, sound and interface included.

The sequence measures, gray, test and art appears in almost every source. The names and the doors between steps change from studio to studio. No survey was found that says which one is the most used: do not claim it.

## Metrics room

One scene, kept until the end of the project. In it: the 1.8 m doll, each unit and tower with its collision and range drawn, ramps of 10, 20, 30 and 45 degrees, gates of increasing width, curves of decreasing radius, and the game's camera at the ends of the zoom.

Measure and write down: speed of each unit, narrowest passage, tightest curve, steepest slope, range, time to cross the screen, height that hides a unit from the camera.

## Map in gray

1. Floor, limits, entrance and goal. **Play before the second box.**
2. Masses that block, then what divides the way, and only then details that decide something.
3. Measures always from the table. Judge playing, and never flying in the editor.
4. Colors by function, the same in the whole project: `unity-editor-blockout`, `unreal-editor-blockout`.
5. Build it in the engine. In a modeling program, each test costs an export.
6. Throw away without pity: two different maps teach more than one polished.

## Terrain

- **Ask whether it is needed.** Small map with a fixed camera: planes and blocks are simpler, and easier to change.
- **Flat first.** Sculpt with "set height": plateaus and terraces. Then ramps, and smooth only the passages. Do not smooth everything: it looks melted.
- **Erosion, noise and grass wait for step 7.** They hide errors and get in the way of changing. After eroding, set the height of plateaus and routes again.
- **Height has a job:** give view, slow down, separate, hide. Height without a job becomes a flat floor.
- Give ramps a landing at the top and at the bottom.
- Measure the slope with the slowest and the longest unit.
- **Tools that generate terrain** (Gaea, World Machine, World Creator, Houdini) serve large maps with a natural look, after the plan is proven. Rebuild the plateaus and routes on top of what they generate. For a small map, the engine's tools are enough.
- Setting it up: `unity-editor-terrain`, `unreal-editor-landscape`.

## Seen from above, strategy and tower defense

The measures that count are others:

| Measure | Why |
|---|---|
| Length of the route, in seconds of the slowest and of the fastest | It is the time towers have to shoot. More than size, it is what decides the difficulty |
| Meters of route within range, for each good place | It shows the best place of all. If there is only one, there is no choice |
| Curves | The inside of a curve covers more road |
| Where routes meet and split | Meeting gives focus, splitting gives a dilemma |
| Free area to build, and where it is not allowed | Without a limit, one builds in the same place on every map |
| What blocks the shot | It gives a reason to go up, or to move |
| What fits in one screen | If the player cannot see entrance and defense together, there must be a warning |

- **Paint the coverage:** a screenshot from above with the range at each candidate place. Overlap shows the obvious place.
- **At least three plans have to win**, or almost. Try it with a script that plays by itself, with a fixed defense, a divided one and one that moves.
- Scenery does not hide a unit: tall things to the side opposite the camera, or they fade.
- The rule of the genre and the numbers of waves: partner `tower-defense` and `gd-balancing`.

## Buildings, vehicles and props

Each kind has its own cheap test, before any detail:

| Kind | Gray version | Question |
|---|---|---|
| Building | Box with the height and the roof right | Does it hide the game? Does it block where it should? |
| Landmark | Only the silhouette, enlarged | Can it be recognized in the game's camera? |
| Vehicle, unit | Two or three boxes, with the color of its role | Can I tell the types apart in motion? |
| Tower | Base, turning part and muzzle | Where is it aiming? Does it fit the place? |
| Trap, item | One flat shape | Is it seen on this ground? |
| Prop | None | Does it decide something? If not, it waits for the art |

Put them all in the zoo, at their real height on the screen, and only then ask for models: `../../art-direction-3d/references/process.md` and `../../art-import-3d/references/delivery.md`.

## Map of a real place

1. **Real data is a reference, not the map.** At real scale, a city is too big and empty to play. Keep the landmark, the direction of the relief and the order of things, and shrink the rest.
2. Height: **Copernicus GLO-30** and **SRTM**, points about 30 meters apart. It serves mountains on the horizon and large valleys. In a map of 200 meters there would be about seven points per side: draw it by hand, from photographs. **They measure the surface, with roofs and trees:** in a city, blocks become hills. Flatten by hand.
   The file comes as GeoTIFF. With GDAL, reproject it to meters and convert (`MIN` and `MAX` are the lowest and highest height, from `gdalinfo -stats`):

   ```bash
   gdalwarp -t_srs EPSG:31983 -r bilinear area.tif meters.tif          # SIRGAS 2000, UTM zone 23S: most of Minas. Choose the zone of the place
   gdal_translate -of ENVI -ot UInt16 -scale MIN MAX 0 65535 -outsize 1025 1025 meters.tif height.raw   # Unity. Unreal: -of PNG and a size from its table
   ```

   Cut a square, or the relief comes out stretched: `gdalwarp ... -te XMIN YMIN XMAX YMAX`, in meters, inside the area so that no empty corner enters.

   Height of the terrain in the engine: `MAX - MIN` in meters. In Unity, byte order Windows; if it comes out mirrored, flip it on import.
3. Streets: **OpenStreetMap**, to understand the drawing of the blocks.
4. **Licenses.** Copernicus allows adapting and selling, and requires its credit text. OpenStreetMap requires credit and, for data derived from it, sharing under the same license: use it to look at, and ask a lawyer before converting it into the game's map. For SRTM, credit NASA and the USGS. Maps and satellite pictures of commercial services usually do not allow copying: read the terms.
5. Exaggerate the height a little, and look in the game's camera. Too much turns a mountain into a needle.
6. **Test with people from there**, without the name on the screen.

## One finished corner

Choose the hardest stretch, not the prettiest: ground, road, building, plant, enemy, tower and interface together. It proves style, time and cost at the same time. If it takes three days for 30 meters, the map takes how long?

## How to test

- **You, every day.** Someone from the team at each step. People from outside at 3 and at 6.
- Do not explain, do not help, and write down what they did, not only what they said.
- One suggestion is a symptom. The same place in three people is a problem.
- Collect alone: time of each route, where it was built, where it was lost. The points over a screenshot already make a heat map.
- `gd-playtest` for the script, `game-test-rounds` for the round.

## Record

In `docs/design/levels/[name].md`: step, question, date, who played, result, what changed. The prototype has a `BRIEF.md` (`prototype-fast`). A screenshot of each step in `.skills-jogo/evidence/`, and only the approved one in `docs/`.

## Sources

Checked in December 2026. *The Level Design Book*: blockout, landscape, metrics, playtesting (practice of professionals; it is where flat first, no erosion, landings and "not in a modeling program" come from). USGS (SRTM), Copernicus license, OpenStreetMap copyright page (official). Without a source, as a working rule: the pass lines of the ladder, the measures for tower defense, the size of the finished corner, three plans.
