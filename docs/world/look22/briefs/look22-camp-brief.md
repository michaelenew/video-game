# The hunters' camp under Harrowgate's wall, drawn

**The owner**: the courses stand in "a camp outside city walls so we don't have to build an entire city, but not hearth, and
not the valley". Testers will meet it first. It is drawn to the bowl's standard (docs/world/look22/joined/final_*.jpg).
Underfall's plan and sketch: docs/world/first-hour/harrow/ (eyes.jpg). Their tables, a kind on every row: `sim::harrow`
(`camp`, `wall`, `land`, `trees`) and the yard's `ROWS`. `--course sword` opens it.
Branch look22/camp (the light and the sky are in: `skies::of(YARD)`, `CAMP_SUN`, the bowl's shade).
Pictures from four places: scratchpad `lead/camp/shot.sh`.

**Underfall is changing now, do not draw yet**: the ridges' height, the buttresses, the gate's opening and
forecourt, the camp's things, the fence. Their next hash comes about 21:00Z; merge it when told.

## In this order, a commit and the four pictures at each
1. **The land** (worst first: smeared blue mountains, flat mint floor). `bowl_ground`, `bowl_grass` and `bowl_trees` know
   only the bowl: `atlas.upper`, a floor at 190 m, its trail, river and holes. Take out what is the bowl's own into one
   small description (how high the land is at a point; its floor's height; where the paths, water and torn earth are;
   its sun), and give the camp one. The bowl must not change by a pixel: compare pictures and a hash of its meshes.
   Then the camp's floor: meadow, dry gold, worn grass where people walk, packed earth in the yard,
   a dull, dark grey-brown (NOT red or orange: the left click's board is orange, and pale straw and
   yellow boards stand on it too), so every board stands out; the road earth, rutted. The ridges: the bowl's rock and grass.
2. **Grass, flowers, bushes**, tall on the rises and by the stream, none in the yard, trodden short in the camp.
3. **Trees**: crowns on Underfall's trunks, by the bowl's pines and broadleaves.
4. **The stream and the fall**, by the bowl's river, small.
5. **The wall's stone**: courses of large blocks, bigger at the foot, a stretch in another stone where it is a later build,
   stains under the battlements, moss low down, ivy in one place. It must read as 27 m: the blocks, a door, a slit,
   a hanging rope and a man-high ledge give the size. Not a grid of equal bricks.
6. **Above the wall**, no boxes: battlements, hoardings on the mended tower, slits (some lit), banners of one colour that
   hang and stir, roofs crowding behind, one tall spire, two or three smokes, birds. Somewhere worth getting into.
7. After Underfall's next hash: the gate (arch, great doors, iron, light over them), the buttresses, the forecourt's paving,
   then tents, fire, racks, table, crates, the fence, screens, stages, the mast, the board, and light tops on every platform.

## Limits
- 700,000 triangles in view at the start line. Give the count at each step.
- **It must open on the page about as fast as the bare yard did** (measure `--course sword` at Systems' d8bd3fc4 on the page
  first, once). Draw the first view cheap; what is far, fine or small comes after the first picture, a few ms a frame.
  Look at it once at the game's own pace too (`SHOT_REC` over a walk): stills hide what comes late.
- Behind the targets, seen from the start line: hills and sky, quiet, nothing round, nothing bright, nothing moving.
- Eye at 12 m always, 30 m now and then: look down from both; no edge of the world seen.
- Nothing in crates/sim, play or net. Colours only in crates/look. No empty meshes, no new uniform buffers on
  Paint, new material kinds in game::warm, no table built mid-play, no test's limit raised.
- rustfmt only the files you edit. Builds one at a time through /home/user/video-game/target/look-queue.sh and
  ./scripts/cargo.sh; one game at a time. Commit at every step; do NOT push. Delete only what you made; stop only
  what you started, by id. If a permission is denied, stop and say so.
- Commits end with
  Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_018Vt8Z1XjTGPW9Qxo2SX8hh
