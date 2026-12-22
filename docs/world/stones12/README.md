# The jump course's stones, drawn as what they are (Look developer, 2026-12-20)

Four rounds of blind walkers reached the foot of the Underfall's course and none stepped onto it
(`docs/world/playtests/round11/README.md`): the first step did not read from the apron, and a swimmer
took the shore plates for lily pads. Much of that was the drawing. Every round or turned rock of the
Underfall under 12 m was one worn drum (`forms::shore::boulder`, `forms::shore::slab`): a step, a plate,
a hung stone and a rubble boulder looked alike, flat tops sat in the shade darker than the faces under
them, and the undersides of the hung stones were near black.

Nothing in `crates/sim`, `crates/play` or `crates/net` changed, and no collision. Changed:
`crates/game/src/forms/stone.rs` (new), `crates/look/src/stone.rs` (new: every colour and the light a
stone is lent), the two arms of `arenas::solid_mesh` that call them, and `stream::box_look`
(the course's stones are `lod` forms: built near and far).

## How the game knows which stone is which

The game can tell, because the simulation says so. `sim::underfall::course::course()` is the
course's own table (stand, `Sort`, shore index); `forms::stone::kind_of` reads each collision box
against it (the same box `Stand::solids()` makes, matched to the raw fixed-point bounds), and the rubble's
boulders against `layout::RUBBLE_STONES`. Nothing is guessed from size. What is not in the table (the
spires, the pillar, the shore's boulders, the stems, the lid's) is drawn exactly as before.
`forms::stone::tests::the_table_names_the_courses_stones` holds the counts to the table.

| `Sort` (course.rs) | `Kind` | solids |
| --- | --- | --- |
| `Boulder` | `Step` (the first steps, the braid, the ramps) | round, from the bed |
| `Float` in `Course::shore` | `Plate` | round, 0.9 m thick, a hand over the lake |
| other `Float`, `Bare` | `Float` | round, hung |
| `Rest`, `Shelf`, `Lookout` | `Slab` | turned, rock |
| `Root` | `Root` | turned, wood |
| `layout::RUBBLE_STONES` | `Broken` | round, on the heap |

## What each kind is now

All are built **inside the solid the simulation stands on** (`tests::every_stone_stays_in_its_solid_with_its_top_at_its_top`
checks every vertex of every stone of the Underfall's atlas, near and far: none past the box, none above the top, a
flat cap at exactly the top's height). One lathe builds the first five (`forms::stone::body`): rows of a
section, a crease and a bevel where a foot goes, a colour a function of what each vertex is.

- **Step.** A boulder: lumpy, pulled in by a noise that never goes out of the cone; **a flat top, pale bone,
  mottled, its rim a little mossed, with a lit lip round it** (a bevel 16 cm wide, the palest colour on any stone
  and lent the most light), over a face a step darker, and darker still for the first 40 cm under the lip (the dark a
  ledge leaves), and a wet band at the waterline.
- **Plate.** The same stone: a bean-shaped outline inside its circle, a thick lit lip, the face (the 35 to
  69 cm that stands out of the lake) wet and greened at the waterline. It was a thin dished disc.
- **Hung stone.** The same flat lit top over **a rough, tapering underside** that narrows inside the collision cone
  to a blunt point a little off the middle, rows moved up and down, pulled in by lumps, cool grey and lent the
  ambient light of a hung thing's underside (below), so it reads from under.
- **Slab** (rests, shelves, the lookout). The hung stone, long: a squared outline (a superellipse the box
  contains), a shallow rough keel.
- **Root.** A board of grey-brown wood: ridged, a pale worn top, a rounded belly and **five rootlets hanging**.
  It was a dark faceted log.
- **Broken stone** (the rubble, 72). Angular: eight corners turned off one another ring to ring, each face
  two triangles of their own plane and tone, about a third of them pale fresh breaks, a flat top where it
  stands. It was the same worn drum as the shore's boulders.

## Light: decided in `crates/look`, not a new light

`look::stone` holds the colours (a ladder: lip over top over face over wet band over underside, lit by
`palette::lit`; a test holds the order) and **`look::stone::lent`**, the shade's light a stone is lent
(`Palette::bounce`'s ambient lift in the vertex alpha). The stock lift gave a flat top the *least* of any
face (the fill is meant to reach it) and in the cave there is no fill, so a top came out the darkest face of its
stone: the thing a foot goes on was the thing that did not read. A top is lent more than a face, a lip most, an
underside a floor of its own (`UNDER_BOOST`) -- no new light, no new material, no new mesh layout (position,
normal, colour, indices as `Kit` makes them), so nothing is added to `game::warm`. Every channel is at or under 1
(`every_stone_colour_is_an_albedo`).

## Pictures

All `game --underfall --novice`, `WGPU_BACKEND=vulkan DEMO=0`, Xvfb 1280x760, lavapipe, release, the fighter's own
camera. `*_before` is the binary of 4c4e62f1, `*_after` this branch.

| | exact environment | what to look at |
| --- | --- | --- |
| a | `SHOT_IDLE=a.png SHOT_IDLE_EXTRA=60 SHOT_AT=1.2,533.5 SHOT_FACE=90 SHOT_PITCH=0.12` | the apron looking north at the foot |
| b | `SHOT_IDLE=b.png SHOT_IDLE_EXTRA=60 SHOT_AT=-30,548,0 SHOT_FACE=0 SHOT_PITCH=0.05` | swimming up from the west, a shore plate |
| c | `SHOT_IDLE=c.png SHOT_IDLE_EXTRA=60 SHOT_AT=-99,590,0 SHOT_FACE=90 SHOT_PITCH=0.12` | the rubble, close |
| d | `SHOT_OPEN=d.png` | the wake spot: the course a long way off |
| e | `SHOT_IDLE=e.png SHOT_IDLE_EXTRA=60 SHOT_AT=3.5,552,24.2 SHOT_FACE=60 SHOT_PITCH=0.45` | from the lookout, up the line: hung stones, a slab, roots |

`a_before.png`, `a_after.png`, and so on; e is the extra.

## Cost, at the wake spot (`--profile --novice`, no `SHOT_*`, 170 s a run, the later half's median of each run)

The course's stones were each one mesh, the same near and far (`shore::boulder` took no `near`). They are now `lod` forms
(`stream::box_look`): near a stone is the lathe above; a far block (`merged_parts`) takes the far form, **about a fifth of
the vertices** (`tests::a_far_stone_is_cheap` holds it to a third): 8 to 14 sides, the waterline's one ring, a fan for a cap.
Three alternating runs of the old binary (4c4e62f1) and the new, the old first.

| | before | after | change |
| --- | --- | --- | --- |
| vertices shaded a frame (`early prepass` and `main_opaque_pass_3d` `vertex_shader_invocations`, each) | 1 192 072 | 1 171 456 | **-20 616 (-1.73 %)** |
| the transparent pass's | 141 026 | 141 026 | 0 |
| triangles in view (the profiler's census, 1 333 meshes either way) | 1 236 159 | 1 199 267 | **-36 892 (-2.98 %)** |
| mesh memory on the GPU, MB | 128.6 | 127.4 | -1.2 |
| frame time, ms, per run (1, 2, 3), median | 593.8, 448.9, 565.6 (565.6) | 565.4, 550.2, 501.7 (550.2) | **inside the noise** |
| GPU main opaque pass, ms, per run, median | 221.1, 168.9, 210.7 (210.7) | 208.4, 213.9, 184.8 (208.4) | inside the noise |
| GPU early prepass, ms, per run, median | 148.5, 125.8, 141.9 (141.9) | 142.7, 133.9, 122.3 (133.9) | inside the noise |

The counts are exact (they are the same every run; the three runs agree to the vertex). **The machine was loaded**: load average
4 to 7 on four cores the whole time (another developer's builds and renders, and, for the first runs, none of mine), under lavapipe
at about 0.5 s a frame, so the milliseconds above are a range of 450 to 590 on the *same* binary and say only that the
change did not cost a frame; the vertex and triangle counts are the measure. **The brief's figure was +4.7 % of the vertices
for the course against a 5 % allowance; this takes 1.73 points of that back** (the same fraction of the total): the course is now
about +3.0 %, if the 4.7 was of the same total. Per stone (`forms::stone::tests::a_far_stone_is_cheap`, a 2.5 m stone): a step 308 vertices near, **66 far**, against the old
drum's 290 (the same near or far); a hung stone 222 near, **51 far**, against 226; a plate 182 near, **58 far**, against 194. Near
the cost is the old cost (a step 6 % over, the others 2 and 6 % under), so nothing is paid close up; the saving is the far ones
(a fifth to a quarter), and at the wake spot nearly the whole course is far.

## Pixel diffs against the old binary

`--arena waterfall` and `--arena pinewood`, render frame 150 (`SHOT_RENDER=150 SHOT_OUT=...`, `--open`; pinewood `SHOT_AT=772,-4`;
waterfall `SHOT_PITCH=0.3`), 1280x760 = 972 800 pixels, the old binary twice and the new once:

| arena | old against old (the noise) | old against new |
| --- | --- | --- |
| waterfall | 0 pixels | 0 and 0 |
| pinewood | 14 655 pixels (something in it moves) | 18 791 and 17 394 |

Waterfall is pixel-identical. Pinewood moves between two runs of the *same* binary by 14 655 pixels, and new against old is
17 to 19 thousand: the same order, nothing distinguishable from the noise; and nothing in the change can reach it
(every arm is guarded by `look.id == ArenaId::UNDERFALL`, and `kind_of` is true only of the course's boxes and the rubble's). No other
arena changes.

## Checks

`cargo fmt --all`; `cargo clippy --release -p game -p look --all-targets`; `cargo test --release -p game -p look -p manual`;
`cargo check -p game --target wasm32-unknown-unknown`. New tests: `look::stone::tests` (every colour an albedo; the ladder reads lit),
`forms::stone::tests` (the table names the course's stones to the count; every stone is inside its solid with its top at its top, near
and far; a far stone is a third of a near one or less).
All passed: game 179 tests (and `tests/warm.rs`, `one_platform.rs`), look 82, manual, wasm32 check. **`cargo test -p view` does
not compile at 4c4e62f1** (`crates/view/tests/presentation.rs:744`: `PoseInput` has no `swimming` in the initializer); that is the
Engine's, not touched; every other view test target (`--lib` and the other fourteen `--test`s) passes.
clippy's remaining warnings are `sim`, `hunt` and `beast.rs`, all older than this branch.

## Still wrong

- **The first step is not where the eye goes.** From the apron the broad first step (8 m across, 1.2 m up) is at the picture's
  right edge, and the pillar, which is not a stone of this table and is drawn as it was (the olive, mossed stem), is the thing in the middle
  of the screen. The camera is 0.5 m over the step's top, so the top is seen edge-on: what reads is a pale lip and a dark face. It reads as a
  block with a platform on it, but it is a drawing fix only up to a point; the rest is where the course puts the way.
- The pillar, the spires and the shore's boulders are the old drum, and now look unlike the steps beside them.
- Roots are a little orange for grey wood; the rubble's pale breaks are harsh at a distance.
- Not looked at: a stone in a sun shaft (the lift is the ambient's alone, so it should not burn, but I did not see one), the
  bobbing stones close (they come through the same arm; none was in frame), and the underwater halves.
- The plates are 35 to 69 cm high at the surface: seen from a swimmer's own eye level the top is a line and a lip. They read as a ledge
  at the waterline now, not a pad, but only the lip and the wet face say so.
