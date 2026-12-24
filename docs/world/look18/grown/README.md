# The grown body in the game: the first kind

Follows [`PLAN.md`](PLAN.md). One bred kind of the Underfall is now drawn as one skinned body
over the boxes a blow is tested against; the other kinds are still boxes. The simulation is
unchanged.

## Which kind, and why

**Row 29**: large (5.4 m long, 3.4 m high), four legs with paws, horns, a tail, a head that can
be found, and land-going, so its legs are not under water. Its home is (-90, 96), about 100 m
from the wake ledge, on the way out over the basin. Nearer kinds are tiny (rows 2 and 11) or a
plank on stubs (row 3).

`kinds_offline_before.jpg` is the Underfall's kinds grown offline (a plain software render, not the
game). What is wrong with the others, and so what a next batch should not ship unmended:

- rows 1, 10, 12, 17, 21, 22: feet are balls ("lollipops"): a walking limb with no claw grows
  a knob where the box ends;
- rows 2, 10: a comb of tubes, no body; row 9 and 16: a lump with no head to find;
- rows 3, 17, 24, 25, 28: trunks and necks are ribbed pipes ending in a flat disc;
- rows 7, 13, 14, 15: the frill is a paddle; rows 15 and 24 have no face at all;
- rows 30, 31, 32: the school's marking is louder than the animal;
- rows 4, 6, 26: come out well, and are the obvious next three.

## How

`crates/game/src/bredskin.rs`, `crates/view/src/bred.rs`. The growing is
`bred::anatomy_of` over the body the simulation poses at rest. One joint a **part** (not a
bone), moved from the part's box at rest to its box now, so the skin goes where the boxes go. A
vertex is carried by the nearest boxes that share a joint. Colour is `look::brood::paint` at
each vertex, the boxes' own rule; creases darkened a little. Stone parts stay boxes, with their
windup glow. Three grids (150, 76, 44 cells), coarser past 14 m and 60 m (further for a long
body), no shadow past 40 m. Six bodies can be drawn (four live, two for carcasses to come).

**Bake:** `./scripts/bake-bred.sh` (the kinds in `bredskin::BAKED`), `./scripts/bake-bred.sh 4 6`,
or `all`. It works for all 64 rows (71 s for all, 42 MB, 0.2 to 3.6 s a kind). A new kind is
added to `BAKED` and baked; a test fails for a listed kind whose genome or rest body changed
(a change to the growing alone does not fail it: raise `VERSION` or bake again).

## Second head: feet, heads and the marking

`kinds_offline_after.jpg` is the same sheet after three rules in `bred::fleshed` (only the bake
calls it, so no hand-made body changes by construction; `bodies_digest` was not run). The sheet
was drawn one step before the last: since then the muzzle is wider.

- **Feet:** a walking limb with no claw, a shin too thin for a paw, or a body under 1.5 m, ends
  in a flat pad, or a point on a many-legged kind. Rows 2, 10 and 13 still end in knobs.
- **Heads:** a skull narrowing to a muzzle, a jaw, brows, a dark mouth line and eye sockets, all
  inside the head's box; necks taper. A head can now be found on most rows. The socket shade
  reads as a dark blotch on rows 23 and 28. Rows 9, 15 and 13 still have no face to speak of.
- **Marking:** stripes with a dark edge in place of the blanket. A school's own parts (rows 30,
  32) are still wholly its colour and too loud, and so is the head of 29.
- **Back and flanks within 0.25 m: not done** (0.47 m standing on 29). Filling the box across
  made it no better and was taken out.

Would put in front of the owner: **29** and **4** (both baked). Next, after mending: 6 (a box
face on a striking part 0.10 m bare on a 1.2 m body, over the 5 % limit), 26 (its feelers are
drawn 1.25 m outside its boxes, where nothing hits). Not the rest. **The new bodies of 29 and 4
have not been looked at in the game**: the game pictures below are of the first head's 29.

## Pictures

From the game, `--underfall --novice`, `SHOT_AT=-30,81,20 SHOT_FACE=90 SHOT_YAW=1.5708`,
`SHOT_BARE=1`, `SHOT_BRED=<metres>,6,29`. New hooks: `SHOT_BRED_MOVE=Gore,14` (or `dead,0`),
`SHOT_BOXES=1` (the boxes as lines), `--box-bred` (bred creatures as boxes).

| picture | what | what is still wrong in it |
| --- | --- | --- |
| `grown_5m.jpg` | the whole frame, 5 m | the yellow marking is a smooth blanket with a blurred edge, louder than the animal; the hide has no detail; the two rear pairs of legs crowd each other and read as a tangle |
| `distances.jpg` | left boxes, right grown; 5, 15, 25 m | at 25 m the horns are nearly gone and the grown one reads less crisply than the boxes' hard edges; the grass hides the feet; the far birds differ between columns only because the left was taken with `--box-creatures`, which also boxes the Lakestilts |
| `moves_boxes.jpg` | gore windup, gore strike, rear slam, boxes overlaid | the back and flanks are drawn inside their boxes (up to 0.5 m), so a blow can land just off the skin; in the slam the legs bunch into one mass; the eye is a stuck-on disc |
| `carcass.jpg` | dead | stands where it died, darkened, as the boxes did; no fall yet |

Not looked at: motion (a walk in the running game), a live fight, the far grid past 60 m, the
waterfall and pinewood before and after (nothing of this is loaded outside a place that keeps
creatures, and only kind 29's file, an Underfall row, exists; 288 empty joint transforms are
spawned everywhere).

## Drawn against solid

`the_skin_stays_by_the_boxes_it_is_hit_as` poses standing, four walk phases and every damaging
move at four points, on the fine grid. Worst measured, and the limit held (share of 5.4 m):

| | worst | limit |
| --- | --- | --- |
| 99 in 100 of the skin outside every box | 0.30 m | 7 % |
| furthest skin outside | 0.68 m (rear slam) | 14 % |
| a box face's middle with no skin by it (torso) | 0.75 m (inflate), 0.47 m standing | 15 % |
| the same on head, horns, tail, limbs | 0.20 m | 5 % |

## Cost

- **Vertices:** 18,328 near, 5,647 middle, 2,765 far. File 881,029 bytes.
- **Loading:** ready 2 drawn frames after the place was, in both runs that said
  (`--profile`); until then it is boxes. Not measured in a browser, where a fetch takes longer.
- **Frame:** four of kind 29 on screen at about 11 m, runs boxes, grown, grown, boxes, 110 s
  each, medians of the readings after the first 16 s: boxes 465 and 378 ms, grown 451 and
  449 ms. The two box runs differ by more than boxes differ from grown: **no difference can be
  told here** (load 5 to 6, software rasteriser).
- Vertex shader invocations 1.31 M boxes, 1.32 M grown (+0.6 %). Meshes in view 2,493 to 2,369,
  casting shadows 196 to 72. GPU mesh memory 191.0 to 193.7 MB.
- **Pipelines:** 103 asked for in both, all in the first 4 s: none new.

A real graphics card must still measure: frame time with four awake near, the shadow passes'
share of skinned bodies, the browser on an ordinary laptop, and the hitch (if any) when the
file arrives.

## Not done

The fall and carcass (waits on the Creature lead's states), sleeping kinds, swarm members,
other kinds, grown eyes, the web page load (`web-smoke.sh` not run; the wasm type-check is
clean and `build-game.sh` copies `assets/bred/`).

The plan held, with one change: skinning is by part, not by the growing's bones, because the
simulation poses boxes and has no bone frames to give.

## After the joins of 2026-12-23 (gated head 5f2b17c8)

- `joined_dead.jpg`: kind 29, 200 frames after death, held for the picture: on its side, in its own
  colours. Wrong in it: the legs stay stiff and stacked, the yellow blanket is the first thing seen.
  The fall in motion has not been watched. (Taken with a throwaway edit: `SHOT_BRED_MOVE=dead,<frame>`
  ignores its frame; in `shot_bred` set `l.act_a` from it.)
- `joined_asleep.jpg`: asleep at its home (-90, 96), seen from 56 m, front on, middle of the picture
  over the fighter's head: drawn as its grown body. Wrong in it: small, and it stands, as every
  resting body does, rather than lying down.
- `grown18b.patch` (feet, heads, markings) is **confirmed failing** its drawn-against-solid test: kind
  29, `Inflate 12`, a striking face 0.28 m from any skin. Widening the muzzle did not change the
  number; which face it is has not been found.

## Thirteen kinds (2026-12-24)

Baked and by the solid test: **2, 3, 4, 5, 7, 13, 15, 16, 22, 24, 25, 29, 31** of 33. 8.8 MB
(all 33 would be about 21 MB at the same grid). Pictures: [`../../look19/grown/`](../../look19/grown/).

Worth showing: **29, 4, 31**. **24 and 25** are a modest gain. The other eight are grown but
read much as their boxes did: thin chitin legs and very small bodies.

What was wrong, and the general rules that mend it (`grown.rs`, on `Anatomy::slim`, which only
`bred::fleshed` sets; `bodies_digest` is the same for all 154 bodies before and after those):

- the `Inflate 12` face: a middle limb carried off the floor was hidden and given a pad. A pad
  is now only for a foot near the lowest foot; a box held up keeps its own, blunt;
- a sinew was at least `blend` thick (a share of the whole body), so a thin limb was drawn at
  three times its box; now no fatter than the part;
- jaw, muscle and the like joined by a fixed 0.15 m and the grid had 0.3 m of empty room each
  side, which fattened small bodies and lost their thin parts;
- thin tails are held to the grid; a shell is capped by the body's length;
- the game did not build at 63d1d7c2 (`bake` had lost its `cfg(test)`).

Not in, by what fails (limits as before): 0, 1, 6, 8, 19, 21, 27 a small head or tail just over
5 %; 9, 10, 11, 12, 18, 20, 26, 28 skin standing outside the boxes; 14, 30, 32 a face bare in
an inflate or a slam; 17 its tail lies inside its abdomen at rest, so has no skin of its own
when it swings out; **11 has moves with 36 boxes against 32 at rest**: a grown body has no joint
for the extra four, which would be struck and not drawn.

Seen in the game: 29 and 4 at 5, 15, 25 m, a move held twice with the boxes over, falling and
lying; 29 asleep, walking (eight frames, 8 apart) and in a fight begun by the demo inputs. No
tear or pinch seen. Sliding feet cannot be judged: the grass hides them. The other eleven have
been seen standing only. Not done: frame cost with many in sight, the web page load.

### The lead's choice, 2026-12-24 01:50Z: three shipped, not thirteen
4, 29 and 31 are in the game (2.4 MB). The other ten pass every test and are left out: beside their
boxes a player sees no difference (25 loses its round abdomen), and each is a file to fetch. They are
one line in `BAKED` and one `./scripts/bake-bred.sh` away. What holds them back is the boxes: thin
tubes of one width, which a skin held to them can only round. Asked of the Creature lead: tapered
legs with a haunch, a trunk with a deep end, a neck that narrows, a head with a jaw of its own.
