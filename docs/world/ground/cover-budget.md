# Ground cover: the budget (written before it was built, 2026-12-09)

The owner on the Underfall: "Visually there needs to be more intrigue. The shape of the terrain is good, but it needs
grass and bushes and trees and boulders. Real life is intricate." This is the grass, sedge, reed and flower layer of
that, **drawn only, nothing in `crates/sim`**. It is the most expensive thing yet asked of the picture, so what it may
cost is written here first and measured against afterwards (the measured table is at the bottom, filled in later).

## What the valley already had, and what is reused

| Found | Verdict |
| --- | --- |
| `arenas::scatter` (`crates/game/src/arenas/mod.rs`): tufts of 4 tubes and flowers on an arena's floor, one mesh a place | **Rejected as the layer, kept as a lesson.** Fixed 1.6 m^2 density, a hash and no field, tubes (3 sides, ~24 verts a blade), no distance bands or fade, no wind, and not run on a mapped place (`!mapped`), which the Underfall is. Its comment is the warning that matters: "Tall thin blades took the outline round every one and drew the meadow in ink". Blades here are broad and short, and the picture is checked for ink. |
| `forms::shore::reed`, `boulder` and `sim::underfall::cover::PROPS` | **Reused as placements**, not as grass: they are the stand-in for `growth`'s table (their footprints thin the grass, their feet thicken it, the reed beds seed my reeds). Their solid stalks stay as they are. |
| `look::strokes::place`, `splats.rs` | **Reused as the pattern**: place once per tile at stream-in, draw primitives, let depth resolve. Not reused as the grass itself: a stroke is a colour shift on a surface and cannot stand up out of it. They carry the *far* band's grass already (rigidity 0, size 2.4 on Grass). |
| `stream::land_tiles`, `land::ground_colour` | **Reused as the hook**: the cover is a child of the same root, streamed by the same tiles with the same pace, and the far band is the ground's own vertex colour (`look::cover::ground`). |
| `Paint` (`paint.rs`, `paint.wgsl`) | **Reused as the material**: one fragment stage for everything standing still, so grass is lit, shadowed, fogged exactly as the ground under it. Two new *vertex* variants (sway), nothing new in the fragment. |
| `grove.rs`, `forms::Kit` | Rejected: giants and arbitrary meshes, not thousands of tufts. |

## The bands

| Band | Distance | What | Where it lives |
| --- | --- | --- | --- |
| Near | 0 to 27 m (shrinks into the ground from 17) | real blades, 3 triangles each, 5 to 10 a tuft, a tuft every ~1.5 m^2 on average; sedge, reeds, flower heads | one mesh per tile within 30 m (kept to 40 m) |
| Mid | 13 to 118 m (grows in from 13, shrinks out from 92) | a tuft is three wide cards, one cell (1.7 m) of candidates | one mesh per tile within 122 m (kept to 132 m) |
| Far | beyond | **no geometry**: the ground's vertex colour carries the cover's value and hue, drifts and gaps, worn ground, damp | the land tile's own colours (`look::cover::ground`) and the brush's existing strokes |

**Instanced, in the sense that matters**: one draw a tile a band, built once when the tile streams in, dropped with
it; nothing is built, moved, sorted or allocated in a frame. (Bevy's GPU instancing needs one mesh repeated; a tuft
varies in blade count, lean and colour per tuft, so the merged per-tile mesh is the same one-draw-per-tile and keeps
every tuft distinct. Bevy frustum-culls a tile's mesh by its own bounds, so a tile behind the camera costs nothing.)

**No pop**: the vertex stage (`cover.wgsl`) shrinks a blade into the ground over a stretch of distance (near: 17 to
27 m) and grows the mid band out of it (13 to 25 m), and the reverse at its far end (92 to 118 m). A blade shrunk to
nothing is sent off-screen. The bands overlap on purpose, so there is never a moment with neither.

**Wind**: in the vertex stage, from `MeshTag`, which `cover::sway` sets to the simulation's frame number. Not wall
time. A paused world holds still; a rollback rewinds the wind.

## Numbers, the worst view (target)

The worst view is a fighter on the dry bank, the camera behind, looking along the bank with the shore ahead.

| | Near | Mid | Total |
| --- | --- | --- | --- |
| Tufts built, resident | <= 4,500 | <= 4,000 | <= 8,500 |
| Triangles resident | <= 80,000 | <= 12,000 | <= 92,000 |
| Triangles drawn (in the frustum, not culled) | <= 30,000 | <= 6,000 | <= 36,000 |
| Draws | <= 25 | <= 120 | <= 145 (each twice: depth prepass and colour) |
| Vertex memory | <= 12 MB | <= 1 MB | <= 13 MB (48 bytes a vertex, CPU copy freed: `RENDER_WORLD`) |
| Build, one tile | <= 1 ms | <= 0.2 ms | inside the stream's 3 ms a frame pace |
| Added per frame on the CPU | 0 allocations; one `MeshTag` write a mesh when the sim frame changes | | |
| Pipelines | 2 vertex variants x (colour, prepass) = 4, warmed by `game::warm` | | |

Target cost against the bare ground, lavapipe, release, alternating medians of at least three runs each:

- the first frame (`SHOT_OPEN`): **<= +4 %** (it is mostly the mid band, seen from the Lip at 55 to 110 m);
- on the dry bank in a fight: **<= +12 %** (the near ring is all there is to see);
- on the far shore looking back: **<= +6 %**.

On lavapipe a triangle is cheap and a fragment is dear, and a blade pixel *replaces* a ground pixel rather than adding
one (the depth prepass settles which, and the cover is in the prepass), so the cost is the vertex stage twice over
(prepass and colour) for 92,000 triangles, plus the pixels the blades cover that have a longer path than ground.

## What a real GPU would need measured, and where the count would hurt

- **Vertex load on a tiled mobile or integrated GPU**: 276,000 vertices resident, ~110,000 drawn, run twice (the depth
  prepass is the cheapest pass there is, but it is a pass). The near band is the cost; the mid band is rounding.
- **Quad overdraw on thin blades**: a blade 2 cm wide at 20 m is under a pixel and shades a whole 2 x 2 quad for each
  pixel it touches. Hundreds of thousands of sub-pixel triangles is the classic way grass costs 3 ms on a card that
  draws the rest in 1. Watch `near` at 17 to 27 m (the stretch where it is smallest and still full height): the fade
  starts at 17 m for that reason.
- **The outline pass reads the depth that the blades write.** Where a blade is wider than the line's radius it is
  inked on its edge (illustrated, fine); where it is narrower the whole tuft goes to line (dark mush). The first
  pictures decide the width and height of a near blade.
- **WebGL2** has no depth prepass here (`platform::draws_outlines`): blades overdraw the ground in the colour pass,
  one shade each. Not measured; the near band's size is the knob (`look::cover::NEAR_FADE`).

## Measured (built, 2026-12-09)

Release, lavapipe, 1280 x 760, `--profile`, median of the readings after the first five of a 50 s run; alternating
before (92411203) and after, three runs each. The machine drifts (later runs are faster for both), so read the pairs.

| Scene | Before (ms) | After (ms) | Pairs |
| --- | --- | --- | --- |
| First frame (`SHOT_OPEN`, no `SHOT_AT`) | 279.8 | 286.5 | +9.0 %, +2.4 %, +1.8 % |
| Dry bank in a fight (`SHOT_AT=-6,88,100`, facing the herd) | 282.3 | 284.2 | +8.8 %, +0.7 %, +3.7 % |
| Far shore looking back (`SHOT_AT=40,300,100`, in the shallows 60 m off the dry shore) | 265.1 | 252.6 | -5.3 %, -4.7 %, -3.6 % |

The first pair of each scene is the cold one; the spread between runs of the *same* binary is +-8 %, so what these say
is **no cost that stands out of the noise**: +0 to +3 % at the first frame and on the bank, none at the far shore. The
budget's targets (<= +4 %, <= +12 %, <= +6 %) are met, but not by a margin the machine can resolve.

What is resident (from the log line `cover:` printed when the first view is built):

| View | Near (meshes, triangles) | Mid | Tufts built | Vertex memory | Build |
| --- | --- | --- | --- | --- | --- |
| Dry bank | 14, 37,935 | 80, 7,289 | 4,837 | 6.5 MB | 64 ms for the whole opening, 4 ms a tile at most |
| First frame | 0 | 47, 3,222 | 1,436 | 0.5 MB | 15 ms |
| Far shore | 0 | 40, 3,380 | 1,505 | 0.5 MB | 41 ms |

Against the budget: near 38 k of 80 k triangles, mid 7 k of 12 k, tufts 4.8 k of 8.5 k, memory 6.5 MB of 13 MB. Draws: 14 near
+ 80 mid = 94 of 145. Pipelines: 2 vertex variants x (colour, prepass) = 4, asked for by `Warm for Paint`'s key.

The field (`look::cover::Field`): 64 chunks (a 640 x 512 m map) in 22 ms release, 0.35 ms a chunk, worked out the first
time a tile or a far-land vertex in it asks.

**Not measured, and what it would take:** a real GPU (the lavapipe numbers above are a software rasteriser's, where a
triangle is cheap and a fragment dear); the browser (WebGL2, no depth prepass); a Mac (Metal, no per-pass times). The
sub-pixel blade stretch (17 to 27 m) is where a GPU would show it first; `look::cover::NEAR_FADE` is the knob.

## Revised 2026-12-09 (evening): after the growth table landed

**Mid band off.** Ground-coloured cards, inked by the outline pass (it reads depth and cannot skip a mesh), read as a field
of identical pyramids; past the near blades the meadow is the ground's tint plus the brush's strokes. The near band's fade
is now 20 to 32 m. **Reeds and sedge are the growth table's**; the cover places grass and flowers only, from the table's
damp, lee, trodden, rock and height and its tree, boulder, log and bush footprints (`look::cover::soil`, `footprints`).
The whole dry bank is `trodden` 1000 in the table, so grass there is a tenth of the density and short, not none.

Release, lavapipe, `--profile`, median of the readings after the first five, alternating, three runs each, one binary
with `--no-growth` and `--no-cover` (dev flags, `platform::flag`, listed in `profile.rs` and the manual):

| Scene | Bare | Growth (no cover) | Growth + cover |
| --- | --- | --- | --- |
| First frame | 289.7 | 358.4 (**+24 %**) | 354.7 (cover: -1 %) |
| Dry bank, fight | 306.5 | 352.4 (**+15 %**) | 336.7 (cover: -4 %, noise) |
| Lowest terrace | 302.5 | 347.9 (**+15 %**) | 348.0 (cover: 0 %) |

**The cover costs nothing that stands out of the noise on top of the growth; the growth itself costs 15 to 24 %.** The
cause is vertices: from `render/early prepass/vertex_shader_invocations`, 320,000 bare to 1,007,000 with growth (and
147,000 to 922,000 in the main pass); the prepass is 33 ms bare and 79 ms with growth. About 400,000 vertices of trees (to
420 m) and 515,000 of bushes and reeds are built at the bank. Tried and not kept: chunks 80 to 48 m and 32 to 24 m, the
5,000 stones and sticks only within 55 m, tree reach 420 to 330 m, low reach 130 to 85 m: **no measurable change**
(first frame 358 to 356), so the cost is in the forms' vertex counts, not in culling or reach. The fix is a level of
detail for the forms (a reed or sedge clump and a bush as a few cards beyond about 40 m, a tree as a cone and a ball beyond
about 150 m), which is the forms' to change and was not done.

## Growth level of detail (2026-12-09, night)

The Underfall lead handed `game/src/growth.rs` and `forms/growth.rs` over. Each entry now has two forms, and the chunks of
the two overlap by a band so nothing is missing at the hand-over (the near form until 110 m / 36 m, the far form from
90 m / 28 m; there is no shrink fade, the swap is in haze for trees and under 36 m for the low growth):

- far tree (`draw_far`): a thin trunk and two lumps (broadleaf, old, willow) or two cones (conifer), from the plant's own
  seed and variant, so crowns are ragged and no two alike: about 200 vertices against about 1,000;
- far bush: one lump; far reed or sedge clump: three stalks;
- stones, sticks and small wood only near; only the near trees cast into the sun's maps.

Vertices built at the first view: 46,700 near trees + 94,000 far trees + 127,000 near low + 97,500 far low = 365,000
(was 400,000 + 515,000 = 915,000 whole).

Release, lavapipe, `--profile`, median after the first five readings, alternating, three runs each:

| Scene | Bare | Growth (`--no-cover`) | Growth + cover |
| --- | --- | --- | --- |
| First frame | 321.0 | 336.3 (**+4.8 %**) | 347.1 (cover +3.2 % on growth) |
| Dry bank, fight | 321.4 | 341.1 (**+6.1 %**) | 328.7 (cover -3.6 %, noise) |
| Lowest terrace | 314.8 | 339.8 (**+7.9 %**) | 333.8 (cover -1.8 %, noise) |

Growth went from +15-24 % to +5-8 %; the spread between runs of one binary is about +-6 %. An earlier setting (far forms
from 150 m / 40 m, near fade of the cover to 40 m) left growth at +7-13 % and the cover at +9-14 % on the terrace, which is
why the bands are what they are and the cover's near fade is back at 32 m.

**The meadow past 32 m**: with default `plain` there are no strokes to carry it (`wash::style()` is `plain` unless
`--look` says otherwise: the brush's passes, splats and bends do not run). Under `--look brushed` the Underfall is a
white wash (terrace_brushed.png): the painted looks are not tuned for its light, so the strokes cannot be judged there.
The meadow past 32 m is the ground's tint alone.

**The bank's grass and `trodden`** (probe, `growth::*` at (x, z) metres): (-6, 88) trodden 1000, rock 1, damp 548, lee 373;
(14, 92) trodden 1000, rock 621; (30, 90) trodden 1000, rock 0; (-40, 90) trodden 979; (56, 90) trodden 0, rock 28. The
bare ground in front of the fighter is `trodden` (1000 at three of four points), not rock or slope.

## The hand-over is per plant (2026-12-09, late)

Review found the discrete far forms double-drew whole chunks (a chunk straddling 90 m was built in both forms at the same
spot: doubles_before.png, from `--no-growth-fade`, shows two crowns superimposed). Now **each vertex carries its plant's
centre** (uv) and the vertex stage (`cover.wgsl`, `Sway::TreeNear/TreeFar/LowNear/LowFar`, 4 materials, 8 pipelines, warmed by
the same key) sinks a plant's near form out of sight and raises its far form from 90 to 110 m (trees) and 28 to 36 m (the
low growth), by the plant's own distance, so it is in one form or the other (doubles_after.png). `--no-growth-fade` (a
dev flag) puts both forms whole, for the before. Stones and sticks have a far form too (`FineFar`, to 75 m; logs to 130 m).
Tree chunks are 32 m, low 24 m. Resident cover stats are decremented on despawn; the growth log line counts resident vertices.

Release, lavapipe, `--profile`, median after the first five readings, alternating, three runs each (the machine drifted
slower over the evening: bare reads 318 to 351; the order bare, growth, growth + cover is fixed, so "growth" is always
second after a cold-ish bare):

| Scene | Bare | Growth (`--no-cover`) | Growth + cover |
| --- | --- | --- | --- |
| First frame | 338.3 | 376.4 (+11 %) | 358.5 (+6 %) |
| Dry bank, fight | 351.0 | 362.7 (+3 %) | 368.9 (+5 %) |
| Lowest terrace | 344.6 | 381.0 (+11 %) | 364.4 (+6 %) |

Everything shipped (growth + cover) is +5 to +6 % of bare at all three places; growth alone reads 3 to 11 %, inside the
run-to-run spread (+-8 %), and cover on top of it reads lower than growth alone twice, which is that spread. The earlier
discrete far forms (no per-plant fade) read +5 to +8 %; the per-plant fade costs about the same in the shipped config and
removes the doubling. Tried and slower: a shrink by plant height (a second uv, +9 to +16 %).

## Dense near band (2026-12-09, night)

On the line head (e2a609eb, with the `trodden` fix) the bank was thin tufts on flat green (bank_line.png, terrace_line.png,
feet_line.png). Now a tile within 14 m of the camera (kept to 20 m) is built **dense** (`Band::Dense`): grass cells 0.3 m
not 0.46, drift gaps floored at 0.55, clumps of 8-14 *single-triangle* blades (not 3-triangle ones: a third of the triangles
for a clump that reads as a mat); clover rosettes in patches, seed heads, more flowers; leaf litter and moss under a tree's
crown (`Footprint::crown`, from the table's trees), moss at a stone's foot where it is sheltered and damp, pebbles on the dry
edge of the water (damp over 0.85). All from the table's damp, lee, trodden and rock. Not done: moss and lichen on terraces.
The ground's own colour (`look::cover::ground`, at every distance, per vertex of `land::area_mesh`) has three scales of
noise (26 m, 4.5 m, a 40 m hue wander), damp darker and greener, lee cooler, rock grey, trodden worn warm. Near it reads;
past 30 m the meadow is still mostly one mint green under the haze (meadow_after.png).

Release, lavapipe, `--profile`, median after the first five readings, alternating bare (line binary, `--no-growth
--no-cover`), line (as shipped), dense; three runs each (spread about +-8 %):

| Scene | Bare | Line head | Dense |
| --- | --- | --- | --- |
| First frame | 352.7 | 368.6 (+4.5 %) | 399.6 (+13 % of bare, +8 % of line) |
| Dry bank, fight | 371.4 | 396.8 (+6.8 %) | 395.4 (+6.5 %, level with line) |
| Lowest terrace | 355.8 | 384.9 (+8.2 %) | 410.4 (+15 % of bare, +7 % of line) |

**Dense costs 0 to +8 % on top of the line head** (total 7 to 15 % over bare ground). Resident near triangles at the first
view: 124,000 (line), 176,000 (dense), 15,300 tufts, 25 MB of vertices. Everything inside 14 m is built dense whether or not
it is on screen; it was not pre-thinned.
