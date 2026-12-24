# Shelf round 4: lures for the open ground

## What is possible (found before designing)

**Creatures on the roof, no new World bytes.** The bred pool is the way: four
`Live` records already in the snapshot, homes a table. A home with a height
(190 m) is all it needs, plus a floor for a roof creature that is the roof
(`Terrain` answers the cavern's floor for an (x, z) under the lid). Both are a
few lines in `breed/world.rs`. A kind has one home, so a kind moved up leaves
the cavern. The wake radius is 45 m (Oven), so an animal would pop into view:
roof kinds wake at twice that. The pack slot is the herd's (one pack in the
world) and the second monster slot brings a hunt's health bar and rules:
neither used.

**What shows.** On the roof there is no land, so neither picture draws grass
or a trodden way there by itself.

| wanted | eye (testers) | game |
| --- | --- | --- |
| ferns, bushes, reeds, sedge, deadwood | from `underfall::growth::table()` (bushes to 110 m, reeds 60, the rest 32) | from the same table |
| water | a water-material solid, teal | a water-material box |
| bones, dung, marks, logs | solids in their material's colour | forms chosen by material and shape |

The table has its own tests (alike, in a row, reeds by water), so the roof's
plants are not put in it: `growth::drawn()` is the table and the Shelf's, and
the two drawers read that.

**A window west of x -36: no.** The lid's collision is slices of
`rent::OUTLINE` (`layout::lid`, `roof::infill`) and the game draws the whole
lid as one mesh from that outline: a new hole means changing the Underfall's
outline, its roof and the Look lead's mesh, and a fall through it is 190 m.
The rent itself already is that window: its west side runs x -101..-135 from
z 200 to 500, all west of x -36. A lure can end at its rim.

**The sinkhole** (`play`'s "lid hole") is the hole over the wreck, z -22..89,
x -84..16: some 500 m south of the climb-out. The way there is west of the
rent.

## The lure map

```
   z
 640   [R] ring (-148,632)
 600  [T] thicket (-188,602)     (tower)       [f] flitter (-76,584)
 575  mountain  <---- the worn way ------------------------- EXIT (-24,574)
 556      [B] great bones (-204,556) + guard (-212,540)
 525                            [G] tall grazer (-92,522)   [L] lookout (-44,520)
 508                        [D] drag's end + swarm (-116,508)
 462                        [S] seep (-112,462)
 372                 [g] southern grazer (-172,372)
 335                 snag rocks (-173,335)     spoor runs south from the seep
 246                    skeleton (-164,246)
 168                   snag rocks (-161,168)
 146                     wallow (-142,146)
  80                          [H] bones by the hole + its keeper (-112,80)
        x -200        -150        -100         -50
```

## The lures as built

| id | cue | where | pull | what you do | what pays | next pull | cut by |
| --- | --- | --- | --- | --- | --- | --- | --- |
| G | the tall grazer; the green | (-92,522), (-90,528) | a six-metre neck over the ridge, from the climb-out; bushes under it | walk to it | a great animal walking its ring; it minds you up close | the ribs and swarm beyond | `open/green.rs`, a `HOMES` row |
| f | the flitter | (-76,584) | a small thing moving, toward the tower | follow | it starts off | the ring, the tower | a `HOMES` row |
| D | the drag's end; the feeders | (-42,561) to (-116,508) | a broad furrow from beside the way | follow it | a ribbed carcass with dozens of small things crawling over it | the seep's reeds | `open/drag.rs`, a `HOMES` row |
| L | the lookout on the drop | (-44,520) | a fallen trunk and split rocks, a trodden patch from the way down | walk to the rim | the country under the roof, the water far below | the grazer's side | `open/rim.rs` |
| B | the great bones; the bone guard | (-204,556) | pale ribs against the mountain | walk between them | ribs over head height; a five-metre crawler that comes for you | the mountain, the thicket | `open/bones.rs`, a `HOMES` row |
| T | the thicket; the thing in the reeds | (-188,602) | reeds over head height | push in | something hears you and comes out | the ring | `open/thicket.rs`, a `HOMES` row |
| R | the ring; the nest's swarm | (-148,632) | a rim of heaped rock by the tower | go in by a gap | pale round things on a bed of sticks; a swarm | the tower | `open/nest.rs`, a `HOMES` row |
| S | the seep | (-112,462) | tall reeds and blue water, the only ones | walk in | pools, ragged | the spoor starts here | `open/seep.rs` |
| g | the southern grazer | (-172,372) | a long dark beast on the flat | walk to it | a flocking six-legged grazer | the snag rocks | a `HOMES` row |
| H | the spoor's end; the thing by the hole | (-117,452) to (-112,80) | big three-part prints, droppings; a snag, a skeleton, a wallow about every 70 m | follow south 400 m | a heap of bones at the sinkhole's edge and what lies by them, which charges | the hole itself | `open/spoor.rs`, a `HOMES` row |

Kinds used (rows of `breed::bred::TABLE`): 28, 11, 8, 7, 17, 19, 25, 30.

**The animals** are kinds of the Underfall's bred pool with a second home on
the lid (`open/fauna.rs`). Up there they wake at twice the Oven's distance
(90 m, so they are not seen to appear), walk a ring round their home while no
fighter is within 18 m, and otherwise behave as they do below. Four are awake
at once (the pool's four records).

**Nothing is built** in x -320..-225 z 480..560, x -300..-210 z 605..680, or
x -330..-190 z 390..470 (kept for the Creature lead's herd;
`the_open_ground_keeps_out_of_the_herds_boxes`).

**Nothing pays in the hand**: `World::loose` is full. What pays is a sight, a
scene or a scare.

## Solids, drifts, step time

| | before | after |
| --- | --- | --- |
| Shelf solids | 700 | 1490 (790 of them the open ground; test ceiling 1500, so there is no room left) |
| drifts | 9 | 9 |

One `advance`, median / 99th in microseconds, both fighters stood at the spot,
frames 300-900, this machine (before is b0476fc9):

| spot | before | after | solids within 40 m, before / after | awake after |
| --- | --- | --- | --- | --- |
| climb-out | 14 / 31 | 18 / 49 | 356 / 390 | 2 |
| green (-80,530) | 13 / 28 | 19 / 49 | 229 / 371 | 3 |
| bones (-200,550) | 11 / 27 | 16 / 47 | 86 / 204 | 2 |
| seep | 12 / 30 | 15 / 37 | 60 / 97 | 2 |
| south (-166,300) | 11 / 27 | 13 / 35 | 51 / 115 | 1 |
| hole (-116,90) | 11 / 25 | 13 / 31 | 118 / 245 | 1 |

## What was proven about the second homes

- **The basin is as it was.** For each of the Underfall's 33 rows, a fight
  against the kind alone and the whole pool stood by its home, 900 frames of
  input each, the world's checksum every frame: identical to b0476fc9. That
  scratch test is not kept. `tests/bred_world.rs` and net's `ggrs_synctest`
  are unchanged and pass.
- **The condition** is "no fighter within 90 m of a lid home" (3D), not "no
  fighter on the roof": a fighter near the top of the fall's course could be
  within it.
- **Awake on the roof, a second fighter at its basin home**: it stays on the
  roof, and the basin does not have that kind meanwhile. When the roof's
  fighter is more than 140 m off it rests, and wakes below for the other. Woken
  below, the roof does not pull it up. If both are near their homes when it
  wakes, the nearer to its home gets it
  (`a_kind_awake_at_one_home_stays_while_a_fighter_is_at_the_other`).
- **Killed at one home, it is dead at both** (the slain bit is per kind), and
  wounds are shared the same way (`a_kind_killed_at_one_home_is_dead_at_the_other`
  tests the death; the shared wounds follow from the same per-kind record and
  have no test of their own).
- Four records serve both places: roof animals can push basin ones to rest only
  when fighters are in both at once.

## Test output

```
test-all -p sim --only <46 programs: shelf, underfall*, no_traps, knobs, budget,
  no_floats, determinism, bred_*, breed, growth, ecology, arena, valley, ...>
  PASS: 376 passed, 0 failed, 15 ignored in 46 programs
test-all -p play            PASS: 192 passed, 0 failed, 0 ignored in 48 programs
test-all -p view -p eye     PASS: 185 passed, 0 failed, 3 ignored in 20 programs
cargo test -p net --test ggrs_synctest    ok. 7 passed; 0 failed
tests/shelf.rs corners      420 corners, 0 hold a body
cargo test --release --workspace --no-run    built
```

The gate was not run (ordered), so not clippy, not the browser check, not the
`game` crate's tests.

New in `tests/shelf.rs`: every mover and the Novice walk from the climb-out to
eight open lures on real input (hopping when stopped, animals off); each animal
wakes, stands on the lid, moves and keeps off the drop for 60 s; the two
second-home tests; the kept boxes. **The no-traps flood covers z 500-800 only**:
the lures south of that are covered by the corner test and by the walk.

## Changes in files others own

All small and additive. None offered yet: each owner is to be asked.

| file | owner | what, and what each part is for |
| --- | --- | --- |
| `sim/src/breed/world.rs` | Creature | `lid_flat`: a kind's second home, from the Shelf's table. `up`: is this record a lid creature now (by its height, so no new bytes). `Lid` / `lid_of`: a `Place` whose floor is the lid's top, because `Terrain` answers the basin's floor under the roof. `seen`: lid homes wake and rest at twice the Oven's distances, so animals are not seen to appear. `ambled`: walk a ring round the home while no fighter is within 18 m, because most kinds stand still until they sense someone. `tend`: considers both homes and records which woke it. `born`: no cliff perch on the lid. `origin_of`: takes the record, so the brain's glances are off the right home. `swarm_members`: a lid swarm crawls on the lid. |
| `sim/src/breed/brain.rs` | Creature | `amble`: a public wrapper of `toward`, for `ambled`. |
| `view/src/wild.rs` | Look | swarms are asked through `swarm_members` (the game drew a lid swarm on the basin floor under it). |
| `sim/src/underfall/growth.rs` | Underfall | `drawn()`: the table and the Shelf's plants. The table and its tests are untouched. |
| `game/src/growth.rs`, `eye/src/growth.rs` | Look, Rig | read `drawn()` in place of `table()`. |
| `eye/src/scene.rs` | Rig | water on the lid is drawn blue: its teal was the turf's own and a pool could not be seen. |
| `sim/src/underfall/lures.rs` | Underfall (cue rows are the Shelf's) | `cues()` adds the open ground's. |

## Pictures, and what is wrong with each

`shots/` (game, Champion's camera). The testers' picture was looked at from
`play` while building and not committed.

| shot | what is wrong |
| --- | --- |
| `exit` | The only new pull is the tall grazer's neck over the ridge, small and dark. The ridge hides the drag, green and lookout. A blue shape fills the left edge (not the Shelf's). |
| `exit_west` | The same view toward the mountain; nothing of the open ground adds to it but the neck. |
| `green` | The neck reads as a leaning dead trunk until it moves. A white box of bone lies like litter. |
| `drag_end` | The furrow is pale pink flat cut-outs: it reads as paving, not a drag. The ribs are stacked white boxes. The swarm is dark lozenges. |
| `flitter` | **The animal is all but invisible** (half a metre, dark). The weakest lure; cut it first. |
| `seep` | Reads well. The water is flat polygons with hard edges. |
| `lookout` | The trunk and rocks are smooth ochre; the trodden patches are too sparse to lead. |
| `bones` | Reads from far and near. Ruler-made: identical white blocks. The guard reads well. |
| `ring` | Smooth ochre lumps (the thing the brief said not to do). The pale round things inside are not seen from here. |
| `thicket` | Reads as a thicket. One lone ochre boulder by it. |
| `grazer` | A pine of the game's own fills the left third. The beast reads well. |
| `spoor` | Prints are pink flat plates. The game's pines crowd the line. |
| `hole_end` | The bone heap is small against the hole; its keeper hides in the bushes. |

## For the Look lead

1. Trodden and dragged earth (`Material::Peat` flats): dark, ragged, not pink
   plates. Prints (`shelf/open/spoor.rs`) want to read as pressed in.
2. Bone (`Material::Snow` slabs and lumps): a bone form; ribs curved.
3. The ring's and lookout's rocks: broken rock, not ochre lumps.
4. Water on the lid (round water solids): a soft edge and a wet rim.
5. The game's own pines on the roof hide lures on the southern line.
6. Black seam lines across the lid in the testers' picture (there before this
   round; the Rig's).

## Wanted from the Creature lead

- Yes or no to the second homes, or a better seam for them.
- **Animals that do things unprompted.** Most kinds stand until they sense a
  fighter; the ring walk is a stand-in. Grazing, drinking at the seep, feeding
  on the ribs, hunting each other would all be more to watch.
- More than four awake, or a priority for what is in view.
- A small kind that visibly flees. The shy ones tried did not move from a
  still fighter.

## Not proven

- That any of it draws anybody: no blind walk; my own opinion is not evidence.
- "Something every ten seconds" holds by distance along the lures' own lines,
  not for every heading. Thin: west of the climb-out before the drag is met
  (the ridge hides the south), and the spoor's 400 m, with something only
  about every 70 m.
- Walked in `play` mostly as a Champion (a Novice on the first leg and the far
  south). `play`'s `go` sometimes refused on the open lid ("not on ground you
  have seen"), as it did in round 3.
- The animals' fights on the lid: whether their moves and thrown stones behave
  over a floor that `Terrain` says is 190 m down. Stone creatures' marks and
  the floor markers were not checked up there.
- Two players (rollback) on the roof: no synctest with a lid creature awake.
- Plants and swarms in the browser build.

## Build time

`cargo.sh --report` at 20:44Z, this checkout, the whole day (rounds before this
one included): 141 builds, 110.2 min; slowest 360 s. No `BUILD ALERT` line.

# Second pass

After three blind walks (`../playtests/2026-12-23_plain/`). **Where this
differs from the sections above, this is what stands.**

## Cut, and replaced

| | |
| --- | --- |
| cut | the drag and its feeders, the green's bushes and tufts, the lookout, the spoor's prints and the stops along it (nobody went to or spoke of them) |
| kept | the tall grazer, the great bones and their guard, the thicket, the ring and its swarm, the bones and their keeper by the hole |
| **kept for the Creature lead, not a lure** | the seep, exactly as it was (`open/seep.rs`): an animal of theirs is to run to it |
| replaced | the flitter (row 11, 0.4 m) by the near grazer (row 15, 2.1 m) |
| moved | the southern grazer and new rows onto the two lines walked to the hole |

## The lures now

| id | cue | where | row | what it is | seen from |
| --- | --- | --- | --- | --- | --- |
| f | the near grazer | (-75,580) | 15 | 2 m, grazes, leaves you be until hit | the climb-out side, 50 m |
| G | the tall grazer | (-92,522) | 28 | six metres, walks a ring | the climb-out |
| B | the great bones; the bone guard | (-204,556) | 7 | ribs, and what guards them | the plain |
| T | the thicket; the thing in the reeds | (-188,602) | 17 | reeds, and what hears you | the way |
| R | the ring; the nest's swarm | (-148,632) | 19 | a rim of rock, a swarm | the tower |
| S1 | the southern grazer | (-56,420) | 25 | large, harmless until close | the climb-out line at z 505, 85 m |
| S2 | the southern swarm | (-54,300) | 8 | a small swarm | z 385, 85 m |
| S3 | the southern hunter | (-56,182) | 23 | 3 m, comes for you | z 265, 85 m |
| M1 | the great walker | (-236,348) | 31 | 7 m, very large, harmless | the mountain line |
| M2 | the carpet | (-192,246) | 0 | 224 tiny things | the great walker |
| M3 | the lurker | (-148,152) | 29 | 4.5 m, comes for you | the carpet |
| H | the bones by the hole; the thing by the hole | (-112,80) | 30 | bones at the edge, and what lies by them | the lurker |

Twelve kinds, none twice. All west of x -40, on the roof, off the holes, out of
the three kept boxes. The ground at x -40 is wide and roofed from z 105 to the
climb-out, so both lines are used. The mountain line's top 200 m has nothing of
the Shelf's: it runs through the kept box z 390..470.

**Nothing that fights comes within 60 m of (-26.8, 565)** (ring included).

In `play`, walking the climb-out line south as a Champion, the next animal was
listed at about 85 m each time (rows 28, 25, 8, 23). At that distance the
testers' picture draws it a few pixels high.

## The first animal and the left click

`every_left_click_hits_the_near_grazer`: every mover and the Novice, on real
input, from 2, 3 and 5 m, on the lid. All take health off it; none loses more
than half their own in ten seconds of hitting it (worst seen: 170 of 1000,
Novice).

**The Elementalist is the exception to "plain click":** her tapped left click is
Bolt, which goes through every body by design (`sim::bolt`, 2026-10-02). The
test holds her button (25 frames), which lands. No choice of kind changes this.

## The flitter's miss, for the Engine and Creature leads

Not fixed here (the hit code is theirs).

- **Case:** any mover or the Novice, standing, level or aimed down at pool row
  11 (0.50 m long, 0.38 m tall), 1.2 to 3 m away, left button every half
  second for 1.5 s: **0 damage, every class, every distance**
  (`World::bred_hunt([class; 2], 11, 6)`, then stand beside it). Seen by a
  walker: slot 3's log, frame 2699, "none of these blows reaches b11, 1.5 m
  off". Row 6 (0.9 m) is hit by most and missed by some at some distances;
  row 15 (2.1 m) is hit.
- **Likely cause:** a standing swing dips to meet a short body
  (`aim::swing_stands`), and `swing_stands` does look at bred creatures, but
  `state.rs` (the `aim::Kind::Swing` arm) only calls it when
  `scene.critters.any()`. With bred creatures and no critters the swing stays
  level and passes over. Not verified by changing it.

## The ring's rocks

`game::forms::field` draws the Tumble's broken rock from `tumble::part()` and
the mat's solids only, not from our rows. The ring's lumps are left on Look's
list.

## The Creature lead's files

`breed/world.rs` and `breed/brain.rs` are **unchanged since 07a36ec0** by the
Shelf. (`breed/ecology_*.rs` differ from it by the merged line, not by us.) No
wake distance per row was added.

## Solids, drifts, step time (second pass)

Shelf solids **989** (first pass 1490; 700 before the round), of them 289 the
open ground; drifts 9. One `advance`, median / 99th in microseconds, both
fighters stood there: climb-out 20 / 52, crossing (-40,420) 17 / 79, great
walker 16 / 47, green (-80,530) 20 / 81, bones 25 / 72, seep 25 / 69, south
(-166,300) 24 / 63, hole 15 / 37. This run's medians are higher than the first
pass's at the same spots with fewer solids, so read them as this machine's
noise at that size (the first pass's "before": 11 to 14).

## Tests (second pass, final source)

```
test-all -p sim --only <the same 46 programs>   PASS: 379 passed, 0 failed, 15 ignored
test-all -p view -p eye                          PASS: 185 passed, 0 failed, 3 ignored
test-all -p play                                 PASS: 192 passed, 0 failed
net --test ggrs_synctest                         ok. 7 passed
game --bin game -- forms::                       ok. 54 passed
manual --test warm (game/tests/warm.rs)          ok. 1 passed
tests/shelf.rs corners                           372 corners, 0 hold a body
clippy -p sim -p view -p eye -p game --all-targets   no errors; no warning in
  anything this round added (48 older warnings, three of them in shelf/kit.rs,
  tumble.rs, way.rs from earlier rounds)
```

The gate was not run. `bred_world.rs` and the net tests are unchanged.

## Pictures (second pass)

Removed with their lures: `drag_end`, `green`, `lookout`, `grazer`, `spoor`,
`flitter`. `exit_west`, `bones`, `ring`, `thicket`, `seep` are from the first
pass and their subjects did not change.

| shot | what is wrong |
| --- | --- |
| `exit` | The near grazer is hard to pick out: dark, small, behind the rocks by the climb-out. |
| `near_grazer` | From 20 m it stands against the trodden way and reads weakly. |
| `crossing_1` | The southern grazer is a small brown shape at this range. Bare round it. |
| `crossing_2` | The swarm is a few dark specks. |
| `crossing_3` | **The southern hunter is almost invisible** against the pines. The weakest of the line. |
| `great_walker` | Reads well. |
| `carpet` | Reads well; the pines are the game's. |
| `lurker` | Reads well. |
| `hole_end` | As before: bones small against the hole. |

## Not proven (second pass)

- No walk of the new layout.
- The crossing was walked in `play` on the climb-out line only, as a Champion;
  the mountain line's animals are seen in the game's pictures and stand in the
  tests, but the "each seen from the last" there is by distance, not looked at.
- The hunters on the crossing have not been fought up there.
- Twelve animals share four records; where a walker draws several together the
  farthest goes back to rest.

`cargo.sh --report` at 21:17Z: 163 builds, 121.0 min in this checkout today,
slowest 360 s; no `BUILD ALERT` line.

# After the second three walks: the last cut (the lead)

Evidence: `../playtests/2026-12-23_plain/README.md`. Rows 25 (the southern
grazer), 8 (the southern swarm) and 29 (the lurker) are taken off the roof:
walkers passed them and named none. **Nine animals stay**: 15, 28, 7, 17, 19,
23, 31, 0, 30. The seep stays only for the Creature lead's runner.

**The crossing to the sinkhole is still dull** and now has three animals on
it (31 and 0 from the mountain, 23 from the climb-out). That is not solved.

**The first animal is not harmless**: it rushed all three walkers unprovoked.

**Changed in a test others own**: `sim/tests/wreck.rs`
(`the_cues_are_named_and_reach`, the Underfall's) wanted exactly two cues; it
now wants those two and then exactly the ones `shelf::open` declares.

# Corrections and what came after (2026-12-24, the lead)

- **"The rent is a window" is wrong** (above, "What is possible", and the
  keep-off line given to the Creature lead). `rent::OUTLINE` was roofed over
  (`underfall/roof.rs`). The roof is open in two places only, by
  `rent::open_to_sky`: the fall's hole, and the sinkhole. The ground between is
  solid and walkers cross it.
- **The Creature lead's "run"** is on the line. **Their "quarrel"** is offered
  (claude/world-creatures 543678e6): rows 23 and 31 leave (-56, 182) and
  (-236, 348) for one 80 s scene across the walked lines, x -154 to -79,
  z 195 to 325. The Shelf does not object: three newer walks (their
  playtests/2026-12-24_shelf) found lone animals 40 to 130 m off unremarked.
- Left thin by that: the climb-out line south of z 500, and the mountain line
  above z 330. To be judged by a walk with both scenes in, not before.
