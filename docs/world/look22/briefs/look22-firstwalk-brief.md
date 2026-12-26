# The first walk: town, gate, yard, bridge, South Bank, to the bowl's standard

**The owner's goal** (docs/world/first-hour/direction.md, plan.md): out of the waterfall, choose a class,
appear in the town, a gradual tutorial, one small hunt. The player leaves the bowl, the best looking place
in the game, and lands in the plainest. **Bring that one walk, and only it, up to the bowl.**

The walk, about 13 s: Hearth's square, down the street, the valley gate, the new yard just outside it
beside the road, over the river by the footbridge, the South Bank (level strip, 110 by 40 m).
Today's pictures: `docs/world/first-hour/places/today_*.jpg` (Underfall's, claude/world-underfall 40b29d6e2):
a flat blue-green ground with no grass, a pink slab for a bridge, a black tunnel of a gate, flat blue water,
mountains with green smears, a muddy brown-green sky.
What to match: `docs/world/look22/joined/final_*.jpg`.

## In this order, a commit and a picture at each
1. **The light and air first**: it is cheap and does most. The bowl's day (sky, sun, fill, haze, shade) for
   Hearth, the Mouth and the South Bank, through `look::skies`; one air along the whole walk, no change of
   colour at a doorway. Check the neighbours still join.
2. **The ground**: the bowl's colours a face at a time (greens, dry gold, worn earth on the road, bare rock on
   the steep) for the valley land seen from the walk, its hills too. By rule from `bowl_ground`, made
   general, not copied; the bowl must not move by a pixel.
3. **The cover**: the bowl's grass, flowers and stones within reach of the walk, thin on the road, tall by the
   water, none on paving. Start dense, then measure and thin.
4. **The river**: the bowl's river (depth colour, moving surface, broken bank, stones) where the walk sees it.
5. **The footbridge** (agreed with Underfall, 26 Dec): their box is 3 m wide, 40 cm thick, its top level with
   the banks, about 1 m over the water, 1.5 m of landing at each end, turned toward the hunt; two posts
   at each end are boxes too. Draw planks worn in the middle, two beams under, kerbs up to 15 cm. No rope,
   no rail, nothing a player would walk through. Its kind is in their table. Until it lands, leave the pink slab alone.
6. **The gate**: light in the passage (two lamps with their glow; no new lamp types), stone that reads, the far
   end bright, the arch not a square hole. The town's own green gets the same cover at its edges.
7. **The trees** along it: the bowl's.

## Leave clear, and leave for later
- **The yard is for later** (Underfall, 17:30Z): it becomes a level field of about 60 by 30 m with walls,
  platforms and a tall post, built after the owner has played the first courses. Its place is not fixed. Do
  nothing special for it: the land outside the gate gets the common ground and cover, by rule, so that a
  field laid there later clears itself.
- Short turf only, nothing tall and no stones, 30 m across on the South Bank round (100, -42): the hunt.

## Rules
- Nothing in crates/sim, play or net. **Underfall owns the places**: boxes, marks, the yard's fence, post, rack,
  bench and straw. You draw what is there. If a box is in the way of the look, write it down for them.
- Colours only in crates/look. No empty meshes. No new uniform buffers on Paint. New material kinds in
  game::warm. No table built mid-play: ask while loading. Never raise a test's limit.
- **Measure**: triangles, meshes and frame time at the square, the gate, the bridge, the middle of the South Bank, before
  and after, on the desk and on the page (`--one-light --no-still` shows the page's light on the desk).
  Time to open the page too: it is 69 to 72 s here and must not grow by more than a few seconds.
- Move at the game's own pace at least once (`SHOT_REC` over a walked `SHOT_PATH`): stills wait for the
  scene to be built and hide land that comes late.
- Pictures from the fighter's camera, before and after, into docs/world/look22/firstwalk/.
- Builds one at a time through /home/user/video-game/target/look-queue.sh and ./scripts/cargo.sh.
  At most one game running. Commit at every step; do NOT push. Delete only what you made; stop only the
  programs you started, by id. If a permission is denied, stop and say so.
- Commits end with
  Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_018Vt8Z1XjTGPW9Qxo2SX8hh
