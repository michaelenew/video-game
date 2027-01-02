---
status: decided
decided: 2026-09-10
---

# Architecture

Rust, one workspace (every crate is listed in [`docs/context/engine.md`](../context/engine.md)). The simulation is a pure function and knows nothing about
rendering or networking.

```
crates/sim    Deterministic simulation. Zero dependencies, no floating point.
crates/net    Rollback session (GGRS) + the headless soak binary.
crates/view   Presentation logic: interpolation, camera framing, posing. No engine.
crates/game   Bevy app. Rendering only -- it owns no gameplay state.
crates/hunt   A scripted player, and the report that measures the fight it plays.
crates/web    The browser: the playable page, and the frame-data tool.
```

The layering pays for itself again here. Because `game` owns no gameplay state
and `sim` has no dependencies, compiling the whole thing to WebAssembly needed no
gameplay code at all -- only a platform seam for the five things a page cannot
do, all of them about the world outside the fight. See [web.md](web.md).

`view` sitting between the simulation and Bevy is what keeps the engine choice
reversible, and it means the parts that must be *correct* rather than pretty --
interpolation, camera framing, posing -- are unit tested without a window.

## Toolchain

**Rust 1.85 or newer.** The floor is Bevy 0.16's declared MSRV, not our use of
edition 2024 -- dropping the workspace to edition 2021 would not lower it.

`rust-toolchain.toml` pins the channel and pulls in the wasm target, so
`rustup update` is all a stale install needs. The symptom of being behind is a
manifest parse error naming `edition2024`, which is misleading: the edition is
the first thing Cargo trips over, not the actual constraint.

**One system library, on Linux.** Since the game has sound
([sound.md](sound.md)), Bevy's audio reaches the card through ALSA and
`alsa-sys` needs its headers to compile: `libasound2-dev` on Debian and
Ubuntu, which `./scripts/setup-tools.sh desktop` installs. A build error
naming `alsa-sys` is that and nothing else. The browser build has no such
need; a page's audio is the browser's.

## What rollback actually demands

Three requirements, and they decide the engine question — not performance, and not
framework bloat:

1. **Bit-exact determinism.** Same inputs produce the same state on every machine.
2. **Cheap snapshot and restore.** Rolling back means reloading frame *N* and
   re-simulating forward.
3. **Simulation fully decoupled from rendering.** Eight simulation steps may run inside
   one rendered frame.

The third has a consequence worth stating early: **animation state must live inside the
simulation.** Anything the engine animates independently will pop when a rollback occurs.
Actions are frame-data state machines, not blend trees. That is how fighting games are
built anyway, but it removes one of the main reasons to reach for a large engine.

## The frame budget

Requirements 2 and 3 above are performance claims, so they get numbers and tests.

A rendered frame at 60 Hz is **16.7 ms**, and the simulation is the part of it that runs
more than once. A rollback restores a snapshot and re-simulates every frame since the peer
and this machine stopped agreeing — up to `net::MAX_ROLLBACK_FRAMES`, twelve (eight until
2026-10-22, when four friends' far inputs ran seven frames late against it) — taking a
fresh snapshot for each, all inside one frame that still has to draw a picture at the end.
So a cost that reads as harmless per frame arrives multiplied, and it arrives at the worst
possible moment: mid-rollback, which is to say while the connection is already struggling.

The frame is divided accordingly:

| Part | Budget | Why |
| --- | --- | --- |
| One rollback burst | ¼ frame | Twelve advances, twelve saves and a restore, worst case |
| One `World::advance` | ¹⁄₄₈ frame | The burst budget, shared across the window |
| One frame of `view` | ⅛ frame | Interpolation, camera and posing run once per picture |
| The renderer | The rest | It is the part that talks to the GPU |

Held by `sim/tests/budget.rs`, `view/tests/budget.rs` and `net/tests/budget.rs`.

**The tests that do not look at a clock are the load-bearing ones.** A wall clock on a
shared machine can only be trusted with a wide margin — the three timing budgets currently
run at roughly 10x, 40x and 5x the measured cost — so they are tripwires for a cost that has
changed *kind*: an accidental quadratic, an unbounded scan, a blocking call. They will not
notice a 50% regression, and are not meant to.

What catches drift is the pair of checks that give the same answer on every machine:

- **A simulation frame allocates nothing.** No dependencies, no I/O, no floating point, and
  no allocation either — the fourth member of that family and for the same reason. An
  allocator is shared mutable state with a lock and a tail, and it is the classic source of
  the one frame in a thousand that takes a millisecond. The path from snapshot to screen in
  `view` is held to the same rule.
- **A `World` stays under 27 KiB** (it was 26 KiB until 2026-12-28; `SNAPSHOT_CAP` in `crates/sim/tests/budget.rs` is what holds it). Rollback copies one every frame and keeps a ring of nine,
  so the snapshot is the one structure whose *size* is a running cost rather than a one-off.
  The cap keeps the ring inside L2. Raising it means every frame and every rollback got
  heavier, so it wants a reason the way an Oven exemption does. It was 4 KiB until four
  fighters (2026-10-14, §"Four fighters" below): two more fighters and everything they throw,
  and an effect pool of 128 where there were twelve. Nine copies are about 160 KiB, which is
  still inside the L2 of anything that runs the game. **21 KiB since 2026-10-18**, the
  owner's call: eggs, trophies and each seat's morph (`sim::keep`, about 640 bytes)
  arrived as the Blood mage's territory took the last of the room; nine copies are under
  190 KiB. **22 KiB since 2026-10-19**, the owner's call again: her territory's table went
  from 48 patches to 128 (1,280 bytes), because 48 was full within a minute of play and a
  long fight traded old ground for new on every touch. None of the snapshot is sent to a
  peer -- only inputs are -- so its cost is the copy; nine are under 200 KiB. **26 KiB since
  2026-10-26**, the owner's call (exploration 0029, NET-2: eight to a fight): eight fighter
  slots where there were four, 2,608 bytes, with the pools fighters fill -- effects, bolts,
  gusts, shards -- held at what four measured out at (`state::POOLED_FOR`) rather than
  doubling with the slots. Thirteen copies (the twelve-frame window and the one in hand) are
  about 330 KiB.

### Where the 20 KiB goes (measured 2026-10-14, with `size_of`)

| Piece | Bytes | |
| --- | --- | --- |
| Four fighters | 2,176 | 544 each |
| Effects (128, thirty-two a seat) | 11,264 | 88 each: a hit mask and a drink mask of 128 bits apiece, now words rather than `u128`s, which took sixteen-byte alignment with them |
| Debris, bolts, gusts | 1,584 | two of each per fighter |
| Two creature slots | 408 | 204 each; the second is the Pair's |
| Ten critters and their species | 564 | 56 a critter: a byte per fighter of what has cut it, a word of fighters that this swing has struck, a two-byte mount |
| The pack brain | 280 | a word per fighter for its species since the survey |
| **The hunt's lore**, and the rest | 724 | 40 cells of 16 bytes ([hazards.md](hazards.md)); frame, phase, arena, the courses' runs, who has left |
| **World** | **17,000** | **3,480 to spare** (measured again 2026-10-14, after §"Past four") |

Until 2026-10-14 the table was two fighters (952), twelve effects (768), 24 cells of lore
(388) and 3,912 bytes in all, 184 under a 4 KiB cap.

**The lore is the decision that made the cast fit.** Hazards, the noise ring, defended
things and every creature's own state (a Veilstalker's footfalls, a Siegeshell's falling
plates, a Pair's scar) are wanted by one fight each, and only one fight is ever loaded. So
rather than a field per feature summed across the cast, the `World` keeps one fixed region
sized to the largest fight, and the fight's species lays it out: so many cells of hazards,
of noises, of objectives, the rest its own. The largest itemised fights need 18 and 19
cells (the Mireback, the Siegeshell); 24 left each creature five or more to grow into, and
`tests/lore.rs` fails if a layout does not fit. **Forty since four fighters**: the Mantis
keeps a ring of glimpses and a list of deeds for every fighter, which is 33 cells for four. The region is hashed only when a cell is not
zero, so a fight that uses none of it hashes as it did before it existed.

### Where a rendered frame goes (measured 2026-10-06, `--profile`)

The renderer gets "the rest" of the frame, and until now nobody had looked at how it spent
it. `cargo run -p game --release -- --profile` prints, every two seconds, the frame time,
what is on screen, and what each render pass cost the GPU; `./scripts/profile.sh` runs it
headlessly under lavapipe, and a build with `--features bevy/trace_chrome,bevy/bevy_log`
writes a chrome trace of every system. Both were run on a Ridgeback hunt with the scripted
hunter playing (`DEMO=1`), at the window's 1280 x 760.

**The simulation is not where the time is.** Three scripted Ridgeback hunts, 128 seconds of
play, run in 120 ms in the headless harness: about 15 µs a frame, hunter included. In the
game, `tick_sim` with its two snapshot copies a tick is under 0.2 ms a frame and posing the
skeletons under 0.04 ms. Everything measurable is in the renderer, and most of that is not
geometry: an arena draws some six thousand triangles a pass, which no GPU notices. It is
**pixels**, and it is **passes**.

A frame draws the scene six times. Four shadow cascades (Bevy's default, each into a
2048 x 2048 map, out to 150 m), a depth prepass (so the outline can read depth, and so the
main pass shades each pixel once), and the main pass; then four passes over the finished
picture: the outline, FXAA, tonemapping and the blit to the window. Under lavapipe, where
the GPU's time is a CPU's and can be read exactly:

| Pass | Before | After | What changed |
| --- | --- | --- | --- |
| Four shadow cascades | 15.5 ms | 4.4 ms | **The floor no longer casts a shadow.** It is 8,192 triangles of subdivided plane (its gradient needs the vertices), it was two thirds of every cascade's primitives, and nothing is ever under it to be in its shadow. The regions lying on it and the drop plane under a course are the same. |
| Depth prepass | 3.3 ms | 3.2 ms | |
| Main opaque pass | 51.5 ms | 51.5 ms | 973,000 fragments, which is every pixel once: fill-bound, by the PBR shader with two directional lights, fog and a thirteen-tap shadow filter. |
| Main transparent pass | 13–19 ms | 13 ms | Half a screen of fragments for about sixty triangles: the telegraph discs under the creature's attacks, drawn on top of everything and blended. The cost is their area, which is the point of them. |
| The outline | — | ≈ 0 | Taking it off the camera (`--no-outline`) changes the frame time by less than the noise: nine depth taps a pixel is nothing next to the shading pass. |
| FXAA | — | 12.6 ms | Taking it off (`--no-fxaa`) is the one post-pass that shows, a ninth of the software frame. On a GPU a fullscreen pass of a dozen taps is a fraction of a millisecond; not worth its jaggies. |
| **Whole frame** | **124 ms** | **111 ms** | |

**The prepass earns its keep.** Without it (`--no-prepass`) the main pass goes from 51 ms
to 73 ms, because the shading runs on every fragment drawn rather than on the one that
wins each pixel. It was added so the outline could read depth; it would be worth having
anyway.

Two further options were measured and **not** taken, because each changes the picture;
they are what to reach for if a machine still cannot keep up, and `--profile` has a flag for
each so the trade can be looked at rather than argued:

- **Two cascades to 60 m** (`--cascades 2 --shadow-reach 60`): the shadow passes go from
  4.4 ms to 2.7 ms. Shadows past sixty metres go, and those between ten and sixty get half
  the resolution they have now.
- **A hard shadow edge** (`--shadow-filter hard`): the main pass goes from 51.5 ms to
  44 ms, a seventh of the frame's biggest pass, because the shader samples the shadow map
  once a pixel instead of thirteen times. The edge of every shadow becomes a stair. On a
  picture that is flat colour with an ink line round it, that may be a style rather than a
  loss; it wants a person to look.

**What the CPU does with a frame.** The chrome trace, per rendered frame, is Bevy's
machinery and almost none of the game's: the schedule executor, extracting the scene to the
render world, building bind groups. The game's own systems are a few hundred microseconds
together. Two things in them were churning, and are fixed:

- **Two materials were marked changed every frame.** The shield's was written every frame,
  for both fighters' shields, held or not, to a colour that is the same one almost always.
  One's own skin was worse, and subtler: the fade that takes the body out of the way of the
  camera *compared* the alpha before writing it, but reached the material through
  `Assets::get_mut` to do the comparing, and `get_mut` queues a Modified event whether or
  not anything is written. A material marked changed is one the renderer rebuilds its bind
  groups for: 0.65 ms a frame in `prepare_material_bind_groups`, every frame, for nothing.
  Both now look with `get` and reach for `get_mut` only when there is something to write,
  and the system is at 0.22 ms.
- **The HUD was re-laid-out every frame.** Four texts were rewritten every frame -- the
  class readouts, the score, the banner, the step readout, most of them empty or unchanged
  for seconds at a time -- and a `Text` written is a text re-shaped and re-measured, and
  the HUD laid out again behind it: 0.65 ms a frame across `text_system`,
  `measure_text_system` and `ui_layout_system`. They are written when they change now. The
  score used to carry the simulation frame as well, which changes sixty times a second and
  so cost the same on its own; it carries it while the simulation is stopped, which is when
  a screenshot is taken and the only time a person can read it. What is left of the cost,
  about half a millisecond under lavapipe's contention, is the frame-data line itself --
  `startup 3f`, `guard 12f` -- which changes every frame of every move because that is
  what it is for. It goes the day that readout is dev-only.

The rule both of these are instances of is already written in this file's "no allocation"
family: **the renderer must not touch what has not changed.** Bevy's change detection is
what makes a thousand pooled entities cheap -- the pools (1,115 meshes, about a hundred not
hidden in a hunt) cost under half a millisecond a frame in transform and visibility work --
and a write that is not conditional on a change opts that thing out of it.

### The valley's frame (measured 2026-10-09, `--profile`)

The valley -- where a run now starts -- came in at **437 ms** a frame under lavapipe, four
times the hunt above, and the passes said where: the four shadow cascades were **250 ms**
between them (the hunt's were 4.4 ms) and drew 2.3 million triangles. The census added to
`--profile` (the heaviest meshes in view and casting shadows, by triangles times copies)
said what: not the land, which casts no shadow, but **the boxes' forms** (`game::forms`) --
3.1 million triangles across the map's 500 boxes, every one of them a shadow caster.

| What | Before | After | Why |
| --- | --- | --- | --- |
| A stone in a dry-stone dyke | 1,024 triangles | 100 | It was built as finely as a boulder. A rock's facets now follow its size (`shapes::rock_facets`: about three bands a metre, five to sixteen). A 52 m dyke went from 192,000 triangles to 19,000. |
| A block of dressed stone | 12 | 10 near, 2 far | The face against the wall's core is never seen (`Kit::cube_against`); past 60 m a block is only its face (`atlas.md`, §Distance loading). |
| What a stone wall casts | every block | its core, 12 | The blocks stand five centimetres proud of a core that casts the same shadow (`forms::build_parts`). |
| The town's paving | in every cascade | in none | Thousands of slabs three centimetres thick, for a shadow nobody can see. |
| Shadow-casting triangles loaded at the town | 962,000 | 163,000 | |
| **Four shadow cascades** | **250 ms** | **32 ms** | |
| **Whole frame** | **437 ms** | **243 ms** | What is left is mostly the main pass shading every pixel, as in the hunt. |

The other thing it found is a **frame dropped every few steps**: the streamer built up to
24 tiles of land and 48 boxes on the frame the camera came within reach of them, and a tile
in full detail is half a millisecond (a wall in full relief more). Building now stops for
the frame at 3 ms, nearest first, and comes back on the next.

The rule: **a form's detail is paid for six times a frame** -- four cascades, the depth
prepass, the picture -- so a form built for how it looks close up has to say what it costs
from 150 m, and what of it needs to cast a shadow at all.

**What a pixel costs** (the same day). With the shadow passes down, the main pass was the
frame: 110 ms to shade 950,000 pixels once each. Everything that stands still carries its
colour in its vertices and sets nothing else, and the standard material reads everything
else for every pixel anyway -- metal, reflectance, emission, clearcoat, transmission, a
texture lookup for each -- so the obvious move was a material that only lights the vertex
colour: `game::paint`, Bevy's own diffuse and ambient terms, its shadow lookup, and its
fog and tonemapping by the same function, so the picture is the same picture
(`look::palette::lit` was measured off it). Then the pass was taken apart by subtraction:

| Main pass, under lavapipe | ms |
| --- | --- |
| Standard material | 110 |
| `paint` | 102 |
| `paint`, hard shadow edge (`--shadow-filter hard`) | 79 |
| `paint`, no shadow lookup | 78 |
| `paint`, no fog or tonemapping | 97 |
| Unlit: the vertex colour and nothing else | 55 |

So 55 ms of it is the software rasteriser's own floor, which no shader can lower, and of
the 55 ms of shading on top the **soft shadow edge is 24** -- thirteen reads of the shadow
map a pixel, against one -- the lighting maths 16, the fog and tonemapper 6, and all the
standard material's unused machinery 8. The flat material is kept because it is the right
shape -- the whole of what these surfaces need, in one file, and the place a toon ramp or
a cheaper edge goes -- not for the 8 ms. The lever is the shadow filter, and it is a
choice about the look, which is why it is still a flag and not a change.

A software renderer cannot say what a GPU does with the same pass: a GPU's floor is far
lower and its texture reads relatively dearer, so the shadow taps' share is if anything
larger there. The number that matters is `main_opaque_pass_3d/elapsed_gpu` from
`--profile` on the machine in question.

### The still world's shadow (measured 2026-10-17, `--profile`)

The grown giants (`game::grove`) undid the table above: 1.14 million triangles casting
shadows at the town where there had been 163,000, and a MacBook's whole desktop lagging
behind the game in the Great Wood. Under lavapipe, standing among the giants, the four
cascades were **423 ms of a 666 ms frame**, 4.5 million vertices; the giants alone were
416 ms of it. Taking things out of the cascades one at a time (`--casters no-giants`,
`--casters moving`, `--no-shadow-lookup`) said what each way of not drawing them every
frame could save, and the answer was the same for all of them in the wood: about 60%.

Almost nothing that casts in the valley moves, and the sun does not move within a place.
So **the still world's shadow is drawn once** (`game::still`): everything the stream
puts under the map's root, in the paint, comes out of Bevy's cascades and goes into one
depth map square to the sun, 400 m across round the camera, 20 cm a texel. It is drawn
again only when the camera has walked 40 m from its middle, the sun has turned a little
under a degree, or something still has come or gone inside it. The cascades keep the
fighters and creatures. The paint reads both; the fighters' skin (`still::SkinMaterial`)
takes the sun's share of its light away where the map says shade.

**A redraw never costs a frame.** Two maps: the one on screen is left alone while the
other is drawn by a camera that sees only the still world, one tile of sixteen a frame,
each tile a viewport writing only its own square; when the last is drawn they swap. The
alternative, the whole map in one frame, was measured as one 400 m cascade: a 176 ms
frame in the wood under lavapipe. Spread over sixteen, it is the cost below on each of
them, a quarter of a second, during which the old map is the one being read.

| Lavapipe, 1280x760 | Before (`--no-still`) | After | During a redraw |
| --- | --- | --- | --- |
| The Great Wood, among the giants | 680 ms | 294 ms | 321 ms |
| Hearth's square | 230 ms | 174 ms | 188 ms |
| Vertices drawn into shadow maps, the wood | 4.5 million | 20,000 | |

The map's camera writes a colour, not a depth -- a Bevy camera's picture is the only
thing that can be drawn into one tile at a time and left alone elsewhere -- so the paint
knows it is being drawn for the map by the view being orthographic (nothing else is), and
puts out its depth along the sun in two half-floats (`still.wgsl`, `encode`), because one
half-float holds a depth over the camera's two kilometres to a third of a metre. Read
back, four bilinear readings half a texel apart soften the edge over two texels; one
reading was a visible stair at 20 cm a texel.

What it costs: two maps of 16 MB each, and a camera's picture and depth (48 MB) only
while a map is being drawn. In a browser (`platform::bakes_shadows`) nothing changes:
the maps are a texel each and the cascades hold everything as they did.

**An arena fought on alone has it too** (2026-10-21). Its still world is its scenery
(`arenas::Scenery` and everything under it), in the world's own coordinates. Until then
every fight outside the valley kept its rim's trees, bushes and boulders in Bevy's
cascades every frame, and on the King of the Hill maps, whose rims are large, the two far
cascades alone were 70 ms of the frame:

| Lavapipe, 1280x760, the last readings of a 40 s `--profile` | Before | After |
| --- | --- | --- |
| The proving ground | 145 ms | 112 ms |
| The Quarry (King of the Hill) | 172 ms | 107 ms |
| The Henge (King of the Hill; also its stones as rock, not masonry) | 248 ms | 119 ms |
| The Anvil (a floating duel stage) | 182 ms | 131 ms |
| For scale: the valley, a hunt in the Commons | 176 ms, 150 ms | |

### The valley's simulation (measured 2026-10-14, callgrind)

The renderer was the valley's cost; the simulation's own budget (`sim/tests/budget.rs`)
was failing too, by then, and had been for a while: a frame of the Shadow Reaver on the
cliffs cost **644 µs** against 520. Under callgrind, **83%** of it was `Land::sample` -- the
height of the ground at a point, which walks every way, pad and rim near it and six
octaves of noise, about 24,000 instructions a time.

| What | Frame | Why |
| --- | --- | --- |
| The cliffs, before | 522 µs | A ground query asked of every box near a point whether it *hangs* -- a land sample under the box -- before the two comparisons that rule most of them out. |
| ...cheap tests first | **114 µs** | `ground_among`, `floor_below`, `ceiling_near`, `ceiling_over` and `fence` ask whether it hangs last. The same answers, asked of a handful of boxes rather than every one. |
| Eight Elementalists in the saddle, before | 843 µs | Every body on land samples it eight to twelve times a frame: its feet, its last step, the slope round it twice. |
| ...a sample remembered | 581 µs | Thread-local, keyed on the land's id and the exact point, as a creature's rig is: a pure function, so the memory changes how long, never what. |
| ...a rim's noise worked out once | 524 µs | A point far from a room's rim asked its height at two distances, and worked out the same five octaves of noise for each. |
| ...value noise without a 64-bit division | 520 µs | `(r · ONE) / (cell · ONE)` is `r / cell`. |

Each is exact -- every pinned hunt and every walked road held -- and four fighters are now
well inside the budget. Eight are at its edge, which is where the next step is: a body on
land costs what sampling the land costs, so the lever is the sample itself.

### Hitches: a pipeline compiled mid-fight (found 2026-10-16, a replay)

The complaint: since the painted look's first merge, the game seized for a moment at
random and got better the longer it was played. A replay of a quiet Bulwark mirror in
Hearth, played back headlessly with `--profile`, showed the game's own systems flat --
no frame of simulation, streaming or HUD anywhere near a hitch -- and the GPU being asked
for **new pipelines** 16, 73 and 77 seconds in. A pipeline is a mesh layout, a material
and a way of blending compiled together, and Bevy compiles one the first frame something
on screen needs it: the first parry flash, the first time the camera closes in and one's
own skin goes translucent (`fade_own_body` turns it from opaque to blended), the first box
of a layout not seen yet streaming in. With `--sync-pipelines` -- how a browser and macOS
always compile -- each of those blocked its frame for 35-150 ms here, and more in a
browser, whose own shader compiler runs behind naga's. "Better the longer you play" is the
pipeline cache filling. The flat paint (`game::paint`) made it worse without being wrong:
a second material type is a second set of pipelines for every layout.

**`game::warm`**: every mesh, the moment it is made -- the pooled effects hidden until they
are used included -- is checked against the combinations already asked for, and a new one
gets a primer, the same mesh and material as a speck no frustum culls, for three frames.
The standard material is primed opaque and blended both, for the fade. In the same
replay every pipeline is now asked for in the first three seconds and none after;
`--profile` prints each as it is asked for, so one that turns up mid-fight is one this
missed. `crates/game/tests/warm.rs` fails if a material type is drawn but never warmed.

### The simulation over its budget again (2026-10-16, callgrind)

`sim/tests/budget.rs` was failing on main: **862 µs** a frame for the Shadow Reaver beside
the Siegeshell, against 520, and 640-730 µs for her in any fight with a pack. Callgrind
said where, and every fix is exact -- the same answers, asked more cheaply:

| What | Frame (worst case) | Why |
| --- | --- | --- |
| Before | 862 µs | Her blades are slabs, and a slab asked of every critter slot found each one's closest point and a square root, about 1,650 instructions, for bodies metres away: 360 of them a frame. The same for every one of the Siegeshell's 44 parts, two matrix products each. |
| ...far on an axis, first | 526 µs (now the Elementalist in the Saddle) | `math::far_on_an_axis`: a body or a part further off on one axis than the blow's reach plus its own size cannot be touched, and saying so is three comparisons. Its slack is wider than any rounding in the exact test, so it never says no where that would have said yes. |
| ...a square root in six steps, not twenty-four | **256 µs** | `Fx::sqrt` took twenty-four Newton steps from 2^24 for every input, and `math::isqrt` forty from 2^31 -- a division each. Started just above the root, five or six reach the same answer, except one short of a perfect square, where the long way rocks between two answers and where it stops depends on the count; those inputs still take it. Checked against the long way for all 2^31 inputs (`tests/sqrt.rs` keeps a sample). |

Every class in every scenario is now under half the budget.

## Four fighters

**`MAX_PLAYERS` is four** (2026-10-14). Every fight seats one to four, and the seats past
those are not in it: `World::present` is how many bodies the fight has -- the seats, and in
versus never fewer than two, since one seat is somebody training against the dummy -- and
every fighter past it is **parked**: dead, still, under the middle of the floor, its inputs
discarded at the top of `World::advance`, its step skipped. A fight is built from as many
classes as it names (`World::with_classes([a, b])` is two, `[a, b, c, d]` four), and so is
a frame (`advance([input; N])`), so a two-fighter test is still a two-fighter test.

- **Versus with three or four is last one standing.** Every fighter's blow is tried against
  every other fighter, so a swing through two bodies lands on both; a thrown shield and a
  shoulder take the first body they reach. The round ends when one is left, or none.
- **A hunt takes up to four hunters**, and friendly fire is off as it always was.
- **The third and fourth stand beside the first two marks** (`arena::Mark::seat`), on the
  side away from the other mark, `SeatFlank` along (an Oven knob, two metres): no arena,
  seam or hunt table names more than two marks.
- **Everything packed a bit or a half-word a fighter was widened**, because two was baked
  into it: an effect's hit mask (a `u128`, twelve blades against five victims and the
  second creature), a critter's "what has cut it" (a byte a fighter) and "struck by this
  swing" (`Critter::swung`), the Gnawers' treed clocks, the Galewing's rake, the
  Veilstalker's glances, a class change on the wire (two bits of seat), a replay's frame
  line (version 3, four inputs; a version 2 tape still reads).
- **What still only knows two**: the Mantis's mailbox and its habit memory (a blow from the
  third or fourth fighter is struck back at but not remembered), and the sparring bot,
  which is a duel. One keyboard drives two seats; three and four are people on other
  machines.

Before any of it was pinned again, two-fighter play was compared frame by frame against the
code before the change -- every class, hunted and in versus, 2,400 frames: positions,
health, actions, the creature, every effect -- and was identical. The pins moved because
the snapshot holds four seats now, not because a fight did.

### Past four: everything is sized from the seats (2026-10-14)

Four was reached by widening each mask that had two baked into it, and a survey the same
day found that several of those had been widened to *four* -- and five more had never been
widened at all, and were already wrong with four seated. None of them failed; each was two
seats silently sharing one memory:

- the Dual mage's curse kept its caster's seat in **one bit**: a mage in seat two or three
  was recorded as seat nought or one, healed the wrong body and never built a stack;
- a gust's stone mask was **a byte**, with twelve stones: the last four shared the first
  four's bits;
- the Siegeshell's ring and legs kept **two bits** of struck fighters, and its cling, roost
  and straggle counters read "fighter nought low, anybody else high": fighters one to three
  were one counter;
- the Gnawers' pile-on bites (`who & 1`), the Hornback's trampled and seen-the-swing flags
  (`who % 2`) and the Mantis's turned-its-back clocks (the first fighter low, the rest high)
  paired seats up the same way;
- the valley's checksum hashed **two** fighters' cairns, so a desync in where seat two or
  three stood back up was invisible;
- the sound's cues and the replay report reached for `players[1 - i]`, which panics with a
  third fighter seated.

So the rule now is **sized from what it counts, never from the day's count**:

| What | How it is sized |
| --- | --- |
| A set of fighters | `state::Fighters`, a `bits::Bits` as many words as the seats need |
| A set of critters, of stones, of effect slots | `critter::CritterSet`, `gust::Pushed`, `effects::Drank` |
| An effect's hit mask | `effects::Struck`: every part against every fighter and creature slot |
| A species' per-fighter words | a run of `lore::per_fighter(bits)` words, read with `Lore::field` |
| A pack's per-fighter memory | `Pack::per`, a word a seat |
| The lore region | 40 cells, and eight more a seat past four (the Mantis's per-fighter memory) |
| The effect pool | 32 slots a seat (`MAX_EFFECTS`), a slot named in sixteen bits |
| A mount | sixteen bits: a byte of creature slot and a byte of part |
| A class change on the wire | the seat's low two bits where they were, the rest in a second byte |
| A third seat's mark onward | out along the flanks in ranks (`arena::Mark::seat`) |

Each keeps the bytes it wrote at four -- the pins held bit for bit through all of it -- and
`crates/sim/tests/seats.rs` writes something different for every seat into each one and
reads every seat back, which is how the next one is caught. **`MAX_PLAYERS` builds and
plays at eight**: every test passes there but three, all of which are decisions rather than
bugs -- the snapshot is 21.5 KiB of a 20 KiB cap, the pins hash every seat, and a test is
named for four. A small hard limit stays deliberately: a fighter's index is a byte beside
the creature's sentinel (`QUARRY`, 200), and an assertion keeps every seat under it.

**What still only knows two** is unchanged: the Mantis's mailbox and the sparring bot.

**A player who disconnects leaves the fight.** GGRS gives a seat up on the same frame on
every peer and then supplies a blank input for it, which the world used to play as a
fighter standing still, turned to face one way, a target for everybody. The glue now says
so on the wire (`Travel::LEFT`, written by `net::ggrs_glue` from `InputStatus::
Disconnected`), and the world parks that seat as it does an empty one (`World::away`, read
afresh every frame, so a trip or restart built inside the tick keeps them gone). A seat that
has left is not anybody still standing, so the one who stays in a duel is not handed a round
every few seconds. `net/tests/meet.rs` drops one of three mid-match and checks the two who
stay agree on the world without them to the last frame.

**Somebody who closes the game is let go at once** (2026-10-22). GGRS gives a silent seat
up after fifteen seconds -- long, on purpose, because a page is silent for seconds drawing
an arena for the first time -- and four friends sat frozen for all fifteen when one of them
left. But a player who has *left* closes their data channels, which is a different thing
from going quiet: the line reads `LineState::Failed` (a closed channel in a browser,
`ChannelClose` on a desktop), the mesh says so once through the post box
(`PostBox::line_closed`), and the game hands the seat to `disconnect_player` straight
away, which settles the frame with the others the way the timeout would.
`a_player_who_closes_the_game_is_let_go_at_once` holds it under two seconds with the real
timeout.

## Why not Unreal or Unity

Not because they are slow. Unreal is not slow, and frame time will not be the problem.

Because their networking model is **client-server replication, not rollback**, and their
core assumptions run against all three requirements above. Rollback games have shipped on
Unreal, by fighting it. You would carry the full complexity of the engine while bypassing
the parts you are paying for — including the animation pipeline, which rollback partly
disqualifies.

The useful version of the "frameworks are not worth it" instinct is narrower than the
general claim:

- **For the simulation, write it yourself.** Engines actively obstruct determinism.
- **For the renderer, do not.** Skeletal animation, asset pipelines, shadows and platform
  windowing are enormous, solved, and not where this game's value is. Writing a renderer
  from scratch is how solo projects die.

## The layering pays for itself

Because `sim` is a plain library with no engine dependency:

- **The renderer is swappable**, including to Unreal later as a pure view over simulation
  state, if fidelity ever demands it. The project is not a bet on an engine.
- **Rollback correctness is testable with zero graphics.** Run the simulation twice with
  identical inputs and compare checksums; inject artificial rollbacks and compare against
  ground truth. This is the hardest thing to retrofit and the cheapest thing to build first.
- **Determinism has exactly one home** — one crate, no dependencies — rather than being a
  property you hope the engine preserves.

## Determinism, concretely

### No floating point in the simulation

IEEE 754 basic operations are reproducible if you control rounding and contraction, but
**transcendentals are not standardised across libm implementations** — and peers will be on
Windows x86 and Apple Silicon ARM simultaneously.

`sim` uses 16.16 signed fixed point (`Fx`) throughout, with its own square root and a
quarter-wave trigonometry table built at compile time. Range is +/-32768 at a resolution of
1/65536, which is ample for an arena measured in metres.

**Overflow saturates rather than wrapping.** Both are deterministic; saturating degrades
into a stuck character instead of a teleport, which is far easier to notice. Division by
zero saturates too — a panic during rollback re-simulation is worse than a wrong number.

A guard test walks `sim/src` and fails on any `f32`, `f64` or float literal outside a line
marked `RENDER-ONLY`. It is the cheapest defence available against cross-platform desync,
and it has been verified to fire.

### No physics engine

This falls out of the game design and it is what makes the whole approach tractable. Arena
combat with capsule hitboxes: no ragdolls, no stacked rigid bodies, no general constraint
solving. What is needed is capsule-versus-capsule, capsule-versus-static-geometry, and
kinematic movement — on the order of one to two thousand lines.

That matters because **most physics engines are not deterministic across platforms.** PhysX,
Havok and default-configuration Bullet all fail here; Rapier claims cross-platform
determinism behind a feature flag, with caveats. Writing this ourselves removes the single
largest determinism risk in the project and is *less* work than validating someone else's.

### Zero dependencies in `sim`

Load-bearing, not incidental. Every dependency is a determinism risk: unstable iteration
order, hidden floating point, platform-conditional code paths. Adding one requires a
determinism argument.

### Rules for simulation code

- Pure function of `(state, inputs)`. No clocks, no ambient randomness, no I/O.
- Any randomness is seeded from state and advanced deterministically.
- No iteration over unordered collections. Fixed arrays and sorted vectors only.
- Everything affecting gameplay lives in `World`. Everything else lives in the renderer.

## Networking

**Peer to peer, rollback from day one.** No server of ours: two desktops connect directly
by IP, and browsers and desktops meet in a sealed room on a public message broker and then
connect directly over WebRTC. Both are the same meeting protocol (`crates/net/src/meet.rs`), which checks the
two clients agree on the build and the starting world and settles who is player one before
a frame is played; [web.md](web.md) §"Playing a friend from a link" has the design.

**GGRS is wired.** It is the Rust reimplementation of GGPO and handles input prediction,
rollback, and the periodic checksum exchange, which means **desync detection is largely
free**. `handle_requests` services its save / load / advance requests against the
simulation; that function is the entire integration.

GGRS's address type is `net::Peer` rather than a socket address, because a browser's peer
is at the end of a data channel and has none; every transport is a `meet::Line`, and a
match is one line to each other player behind one `meet::Mesh`, each named by the seat at
its far end (`Peer::Line(seat)`), so there is one session type for every way of meeting.

**Two to four players.** A room is for as many as its link says (`players=`, two by
default). When everybody is in, the lowest id posts the roster -- longest wait first, so
player one is whoever sent the link -- and every pair opens its own line, the lower id of
the two making the offer. A desktop's `--peer` reaches one address and stays two. If one
drops, GGRS gives their seat up on the same frame everywhere and the world takes their
fighter out of the fight (§"Past four"); the page says so.

**How far this goes, honestly.** Every player sends every other player their input every
frame, and a late input from any one of them rolls everybody back: the traffic grows as
the square of the players and the rollbacks with their number. That is comfortable for the
handful this is built for, and the simulation is ready for eight; it is not the shape for
dozens. The shape for dozens, and for any number, is [regions.md](regions.md) and
[exploration/0018](exploration/0018_crowds.md): one region's inputs and rollback for the
players near you, and a slow aggregate of everybody else, carried by the cells' own
leaders with no server -- built as far as one session reaches (2026-10-14), with the piece
that makes it matter, a peer running only its regions, next. **A match can be joined
once it has started** (2026-10-22, [versus.md](versus.md) §6): GGRS's player count is fixed
for a session, so a room runs one session per lineup -- the players agree on a frame through
their inputs (the host's carries the admission), the newcomer is sent that frame's snapshot,
and everybody starts a session one seat larger (`net::lobby`, `net::drop_in`).

GGRS requires its input type to be `serde`-serialisable, so the wire type `NetInput` lives
in `net` rather than putting a dependency on `sim` — whose zero-dependency status is a
guarantee, not an accident. The wire format is **eight bytes per player per frame**:
`NetInput` is a `u64` carrying the buttons, the yaw and the pitch.

**GGRS SyncTest is the strictest determinism check available.** It replays locally with
forced rollbacks and compares its own checksums across re-simulations. It runs in
`crates/net/tests/ggrs_synctest.rs` over 1200 frames and should be the first test to fail
if the simulation ever stops being a pure function.

`LocalSession` is a second, dependency-free harness that runs the same predict-and-rollback
loop against a simulated peer. It is kept because it is readable — when SyncTest reports a
desync, `LocalSession` is where you can watch one happen.

**Honest about "no server ever":** true of the match, never of the meeting. Two browsers
use public brokers to trade their two notes and public STUN servers to learn their own
outside addresses; neither carries a frame of play. Network pairs that refuse a direct
connection at all (often mobile data) need a TURN relay, which does carry the match and
is not free -- not built, and the page says so when it happens.

## Animation under rollback

**Pose is a pure function of simulation state.**

```text
pose = f(action, frames into it, distance walked, airtime, turn rate, health)
```

No accumulated animation time, no independently ticking player. Rollback
re-simulates past frames, so anything animating on its own clock pops and slides
every time a rollback happens. Every input above comes out of the snapshot --
including five fields in `Player` that exist purely for the renderer, because
**animation state belongs in the snapshot** and a walk cycle or a landing that
runs off the renderer's own clock slides every time a rollback happens.

One nuance keeps this from being painful: **gameplay-relevant pose must be pure;
cosmetic smoothing may be renderer-local and is allowed to pop.** A rollback is
one to eight frames -- 16 to 130 ms. A cross-fade that hiccups across that window
is imperceptible. Blend state does not belong in the snapshot.

A test replays a frame the way a rollback would and asserts the pose is identical.

The rest of it -- the skeleton, the sign conventions, how a clip is authored,
what every clip is held to, and the hub -- is in
[animation.md](animation.md). `crates/anim` generates motion offline and bakes it
into a table the game reads by index, so playback is an array lookup and
rollback is unaffected. The game links the crate for one reason: the hub re-runs
the solver on every edit so a change can be seen immediately.

## Render interpolation

The simulation is locked to 60 Hz; displays are not. `view::interp` keeps the
previous and current snapshots and draws at `lerp(prev, cur, alpha)`.

Without it a perfect 60 Hz simulation still looks choppy on a 144 Hz monitor, and
it reads to the player as "the game feels bad" rather than as a missing feature.

Only continuous quantities are blended. The action and its frame counter come
from the newer snapshot -- there is no meaningful halfway point between startup
frame 3 and startup frame 4. Movement beyond a threshold snaps rather than
slides, because blinks and swaps are real moves in several kits.

## The camera

Third-person, behind the fighter, and the player owns it. **Aim is the camera**: where you
look is where you are pointed, and where you are pointed is where your attacks go.

It used to be an auto-framing rig that sat perpendicular to the line between the two
fighters, keeping both in profile the way a 3D fighting game does. That was a good idea
under a control scheme where nothing needed mouse-look — but it was a *consequence* of that
scheme rather than an independent choice, and once attacks are aimed the premise is gone.
It also only ever worked for 1v1; "frame both fighters" means nothing in coop against four
monsters. It has been deleted rather than kept behind a flag. A lock-on camera is a
controller feature and can come back when there is a controller.

Three rules hold it together:

**Yaw and pitch are never smoothed.** They are the mouse. Any filtering between the hand and
the crosshair is felt immediately even when it cannot be named. Only the focus *position* is
smoothed, so the camera glides over the character's footsteps instead of jittering with them.

**The eye rides a sphere and the mouse walks it around at a steady rate.** Each zone of the
aim names a sphere — where it is centred on the fighter, how big it is, and how far the view
is tilted off the line to its centre — and the eye sits at `tilt - pitch` around it. The
framing comes from the tilt rather than from the position: the sphere is centred on whatever
is being framed, so the line to that centre is the radius the eye is standing on, and turning
the view a fixed angle off it puts that centre at a fixed place on the screen from anywhere
on the sphere. Nothing is solved, so nothing can fail to be solvable — which three earlier
versions of this rig all did, each ending with the eye parked against a limit where it
stopped answering the mouse.

**The camera's geometry is in the snapshot; the camera itself is not.** Where the eye *is*
(`sim::camera`) is simulation state, because the crosshair is the aim and the ray that
decides where an ability lands starts at the eye. What is *drawn* — the follow smoothing, the
floor clamp, the occlusion pull-in — stays in `view::camera` and is never rolled back. The
two differ only when the drawn eye is shoved off the geometric one, which is what makes the
crosshair an exact reference in the open and a close one with your back to a wall.

Field of view is a **setting**; the framing has its own. 58 degrees vertical is a starting
point, not an answer — Bevy's default is 45, a portrait lens pointed at an arena you are
meant to be moving around inside — but the *framing* is measured against a tuned field of
view rather than the player's, so widening your view shows more of the arena without moving
your aim. Camera distance is no longer a setting at all: it is the sphere's radius, and the
radius decides where the eye is, and the eye decides where your abilities land.

### The floor is not an obstacle to dodge, it is a surface to rest on

Look up far enough and the camera arm wants to swing below the ground. There are two ways to
refuse that, and only one of them feels like anything.

Shortening the arm is the wrong one. It hauls the camera in toward the fighter's head while
its height never changes, so the rig reads as a **pole of fixed length** with the camera
sliding down it — which is exactly what it felt like when the clamp compared the arm against
the ground without counting the eye lift, and so fired about three metres early. A ten-degree
glance upward pulled the camera halfway in.

The right one is to clamp the eye's *height* and leave the arm alone. The camera descends,
settles onto the ground, and rides along it at full distance. It still closes on the fighter
as you keep looking up — but only once it is actually on the ground with nowhere left to go,
which is the point at which closing in is the only thing left to do.

### The camera pulls in rather than turning away

Level geometry must never get between the camera and the fighter. The arm marches back from
the focus and stops short of anything solid. It does not swing around the obstruction,
because the angle is the player's and taking the mouse away to dodge a wall is worse than
briefly sitting close to the character's back. The minimum arm length is deliberately tiny:
an arm that refuses to shorten will happily hold the camera *inside* a wall when a fighter
stands against one. The floor gets its own clamp, since it is a plane the simulation handles
rather than an entry in `SOLIDS`.

Two things on the map that were true only of an arena alone (2026-10-20, from a replay of a
climb of the Needle). **The floor under the eye is the terrain's** -- `Terrain::floor_below`
at the fighter's feet, and a creature's back only where a part of it is there
(`Monster::top_under` is `None` elsewhere) -- never a plane at zero: zero is a place's own
floor in its own coordinates, and the roost's is the Needle's dome, so a fall off it left the
camera on the dome while the fighter fell to the town. And **a solid blocks the arm by its own
shape** (`Solid::covers_at`), not its box: the dome is rings ninety metres across, and a
fighter on a ledge in the corner of the top ring's box had the arm pulled to nothing whenever
it swung back over that corner. Both are `view/tests/needle.rs`.

### Pitch is two different cameras, blended

Looking down and looking up are not the same problem, and one arm length cannot serve both.

**Down is close.** Looking at the ground means looking at the ground *near you* — that is what
the gesture means.

The lever is the **orbit centre**: the point above the fighter that the camera swings around,
and therefore the point that sits at the middle of the screen. Put it at height `h`, pitch down
by `θ`, and the mark lands `h / tan(θ)` in front of the fighter. **The arm length cancels
out.** So lowering the orbit centre as pitch goes down walks the reticle in to the fighter's own
feet, and does it without touching how much of the fight you can see.

An earlier version hauled the camera *in* instead. It moved the mark, but only as a side effect
of trading away the view, and it read as the game zooming on you for pressing down. The arm is
the player's sense of the space they are fighting in; pitch has no business with it.

That the arm cancels has a second consequence worth having on purpose: **zooming does not change
where you are aiming.** Camera distance is a comfort setting — pull back to see more of a big
monster, push in for a small one — and a player who changes it has not also changed where their
attacks land. There is a test for it.

**Up runs out of third person.** The ordinary answer — walk the arm down toward the ground
behind the fighter — reads well for the first forty degrees and then stops working: the arm is
on the floor, the body is between you and the sky, and every bump in the terrain shoves the
view. Past `sky_start` the rig climbs into the fighter's own eyes, the floor and geometry
clamps fade out, and the body stops being drawn. You are panning the sky, which is what you
were trying to do. Hidden rather than faded, because these are untextured primitives and a
half-transparent one reads as a rendering fault rather than as your own body.

Both blends are smoothstepped rather than linear. The blend swaps the whole rig over, and a
linear handover makes the camera visibly change its mind at exactly the angles where the player
is holding the mouse still.

### Why the camera is in the checksum

Every magnitude in the *simulation* is an Oven knob and a test enforces it. The camera sat
outside that rule for a while, and then inside it but exempt from `oven::hash`, on the
reasoning that tuning values are folded into `World::checksum()` so mistuned peers desync
loudly — right for anything that decides what happens, wrong for anything that decides what
you see. Two people playing each other ought to be able to frame the fight differently.

**Revised 2026-09-12, and reversed.** The camera's numbers are hashed like every other number
that decides what happens.

What changed is the thing that made the exemption safe. Aiming used to be solved from the
fighter's own cast origin, so where the eye sat changed nothing about where anything landed.
But the crosshair is the aim — a grounded ability lands *exactly* where the reticle is — and
a reticle is the middle of the screen, which is a ray out of the eye. Tracing that ray means
knowing where the eye is, so the camera's geometry decides where abilities land, so it is a
gameplay number. Two peers framing the fight differently would place a fire pillar in
different spots and neither would be wrong, which is the quiet divergence the checksum exists
to turn into a loud one.

The cost is real and worth naming: **camera distance stopped being a personal setting**. It is
the sphere's radius now, shared and tuned. Field of view survives as a setting only because
the framing is measured against a tuned field of view of its own, so the player's choice
changes what is projected and never where the eye is.

### The crosshair is exactly at screen centre, and that is the aim

It is drawn at the exact middle of the screen, and nothing computes its position.

This section used to describe the opposite — a reticle projected from the point the fighter
was pointed at, drifting off centre while facing lagged aim — and that was wrong for a reason
worth keeping written down. **A reticle that moves reads as the aim slipping out of the
player's hands.** It is the one thing on screen they are deliberately holding still; making it
the honest indicator of a temporarily-wrong facing traded away the only fixed reference they
had.

So the middle of the screen is the look direction, by construction: the eye is placed by the
same two angles the aim is made of, and the camera points straight down them. Everything else
bends to keep that true. Where a move is aimed is locked when it starts (`Player::aim_at`), so
a committed attack can travel somewhere the reticle is no longer pointing — that is the
commitment doing its job, and it is shown by the fighter's own body and animation rather than
by moving the mark.


## Aim is an input, not a camera read

This is the part that makes camera-relative movement compatible with rollback.

Movement and attacks resolve relative to where the player looks. That makes the look angle
gameplay state, and every peer must agree on it bit-for-bit or the simulations diverge. There
were two ways to get that:

1. Make the camera deterministic and part of the snapshot.
2. Send the look angle as input.

The second is much cheaper and does not constrain the camera at all. Aim travels in the input
packet next to the buttons, so it is predicted and corrected by the machinery that already
exists, and the renderer stays free to do whatever it likes.

It is quantised to **1/65536 of a turn, as an integer**. Integer turns rather than radians for
three reasons: every `u16` is a valid angle, adding past a full turn wraps exactly and for
free, and because `Fx` is 16.16 the raw `u16` *is* the fractional part of a turn already — so
converting to the simulation's angle type is a widening cast with no rounding for two machines
to disagree about. Trigonometry goes through the existing `sin_turns` / `cos_turns` lookup
table, which is already determinism-safe.

**Pitch is sent too, and used to not be.** It was renderer-local on the grounds that it moved
the camera and changed nothing in the simulation. That stopped being true the moment abilities
started landing where the crosshair is: a crosshair is a line, a line needs two angles, and
where an ability lands is as much gameplay as where you walk. So pitch rides beside the yaw,
by the same path, predicted and corrected by the same machinery. Splitting inputs along "does
this decide anything?" still keeps the wire format honest -- it is just that pitch turned out
to be on the deciding side.

## Persistent effects

Until the classes were filled in, every attack was an instant: a hitbox that existed for a few
frames and was gone. Two moves are built on the opposite idea — a fire pillar that grows where
it was planted, and a drain field that punishes standing still. Those have to outlive the move
that made them, and that makes them simulation state.

`crates/sim/src/effects.rs` holds them in a **fixed array, not a `Vec`**. Effects are
snapshotted and restored on every rollback, so a heap allocation per re-simulated frame would
be the single most expensive thing in the tick. The cap also turns "what happens when you
spam it" into a decision rather than an emergent property: the oldest one goes.

Three rules follow from rollback and are worth stating because they are not obvious:

- **Growth is a function of `age`, never accumulated.** A pillar's radius is computed from how
  many frames it has existed, so replaying frame 90 twice produces the same pillar both times.
  An effect that grew by adding to itself each tick would drift with every rollback.
- **Effects act after both fighters have stepped.** Standing in a fire pillar costs you whether
  you walked in or were knocked in. Checking before movement would let someone walk through a
  pillar untouched on the frame they entered it.
- **An effect never hurts its owner.** A fire pillar you cannot stand beside is a fire pillar
  you cannot use.
- **Eviction reaches your own effects only.** A full board drops *your* oldest. Reaching across
  owners would let one fighter delete the other's setup by holding a button.

### The fire pillar is two volumes, not one

A wide base and a taller, only slightly wider column above it. They are different threats: the
base is what catches someone walking past, the column is what stops them jumping over. Growing
them together would collapse two decisions into one, and the pillar would end up either
useless against a jump or unavoidable on the ground. The base spreads **out** as it ages; the
column reaches **up**.

### Structures are deliberately *not* effects

The Elementalist's structures are a cap-of-three resource owned by her mechanic, with no clock.
They were briefly put in the effects array, which looked like reuse and was not. Two things
came with it, and both were bugs:

A **lifetime they never had.** The fire pillar used to be gated on having a structure out, so
ten seconds after raising one the class's own special stopped working, silently, with no way
to tell why. That gate is gone now — the pillar never needed a structure to exist, let alone
one still standing — but the structures still have no clock, on the same reasoning: a
cap-of-three resource is spent by raising a fourth, not by a timer nobody asked for.

A **second list to disagree with.** Being in the array meant the mechanic's slots and the array
both claimed to know what was standing, which needed a reconciliation pass every frame to keep
them honest — about eighty lines existing purely to paper over a decision that should not have
been made.

The rule that came out of it: **reuse storage only when the lifetimes match.** An effect expires
on a clock; a structure is spent by raising a fourth. Those are different rules, so they are
different homes. Structures render from a pool driven straight off the mechanic, which is the
only thing that owns them.

### The mechanic fires on the press, and the edge lives in the snapshot

Held, the mechanic button used to re-fire every frame, and every class was wrong in its own way:
the Champion's form became a function of how many frames you happened to hold it, the Reaver's
shadow toggled itself back off, the Bulwark's shield was pinned mid-throw and never planted, and
the Elementalist spent all three structures on one spot in three frames.

"Was it down last frame" is a **single bool on the fighter**, not a renderer-side `just_pressed`.
Rollback re-runs these frames, so the edge has to be recomputed from the snapshot; a flag kept
outside the simulation would report a press on every re-simulated frame and none of the above
would be fixed. It costs one bit in the checksum.

The attack buttons deliberately still repeat while held. Mashing a poke is normal for the genre
and the move's own recovery frames are the rate limit. The mechanic has no recovery frames,
which is why it needed the edge and they do not.

### A grab is a state, not a stun

`Action::Held` pins the victim to their captor at arm's length and moves them with him. It is
not hitstun with a longer timer: hitstun is something you recover from where you stand, and a
grab is something that takes you somewhere. That is what makes it worth beating guard with,
and what makes whiffing it a commitment for both fighters.

## The debug overlay draws what the rules use

**F1.** Hitboxes while they are out, hurtboxes always, guard arcs, facing, and wherever the
class mechanic is sitting.

The attack volume comes from `sim::state::hitbox`, which the hit test itself calls. That is
not tidiness — it is the difference between an overlay and a *second implementation of the
rules that can disagree with the first*. The previous version rebuilt the box from the move
table and so ignored the Champion's weapon form, which multiplies reach: it drew a spear as
though it were a sword. An overlay that can drift is worse than none, because it is
confidently wrong at the exact moment you are using it to work out why something missed.

Three things it has to get right, and did not before:

**It is a cylinder, not a sphere.** The hit test compares *flat* distance and says nothing
about height. You cannot duck under an attack or jump over one — whether an overhead beats a
crouch is a property of the move (`hits_crouching`), not of its geometry. A sphere would imply
a vertical extent the rules do not have.

**Hurtboxes are drawn too.** The test threshold is the attack radius *plus the defender's body
radius*, so drawing only the attack circle makes every hitbox look smaller than it acts. With
both cylinders drawn, "do these touch" is exactly "does this connect".

**Hue and brightness carry different facts.** Hue says what kind of attack it is — ordinary or
overhead. Brightness says whether it still has its hit. Folding the two together lost the
overhead signal the moment a move connected, which is precisely when you are stepping through
frames to see what happened. Worth knowing what the dim state actually shows: at point-blank
range a move connects on the very frame its box appears, so a landed hit is dim for every
frame you can see it. Bright means *out and still looking for someone* — a whiff.

## Help that cannot go stale

`./scripts/help.sh` — or `cargo run -p game -- --help` — prints every command, key, flag and
environment variable.

`crates/manual` holds the tables, and is **the source of truth rather than a document about
one**. The browser build's controls panel is generated from the same entries, and `--help`
returns before Bevy starts because the crate has no dependencies.

Help maintained separately from the thing it describes is wrong within a month, and wrong help
is worse than none: it sends you looking for a feature that moved. So four tests read the
game's own source and fail if it responds to anything the manual does not mention — every
`KeyCode`, every environment variable, every command-line flag, and every binary and script in
the repository. The browser page's controls are assembled from the entries for the same reason,
so there is nowhere for the two to disagree.

**There used to be a legend on screen as well, and it was removed rather than fixed.** It was
assembled from every section at once, so a Bulwark player read the Champion's three weapons, the
Dual mage's two autos and the Reaver's shadow — eleven lines under the crosshair, most of them
wrong for whoever was reading them. Generated-from-one-source kept it from drifting; it could
not make it *relevant*, which was the thing it needed to be. A per-class version would be worth
having; a per-everything one was worse than nothing.

The interesting failure was in the tests rather than the code. The first flag check scanned all
of `crates/game/src` and reported `--abbrev-ref` and `--cached` as undocumented features — they
are git's flags, passed through by the bake step. A completeness test has to know whose surface
it is describing.

## The Oven: tuning while it runs

**F7.** Every tuned number in the game — 639 of them — editable in a palette that floats over
the arena, with a **bake** button that writes them back to the repository and pushes.

Feel work is a loop: change a number, play it, change it again. The loop is only as fast as
its slowest step, and with the values compiled in that step is a rebuild — so in practice you
change one number, wait, and lose the comparison you were trying to make. Worse, a session of
tuning ends as something you have to remember and retype.

### One representation for three hundred numbers

Every knob is an **`i32`**. Fixed-point values are their raw 16.16 bits, frame counts are
frames, health is health, flags are 0 or 1. A `Unit` says how to read it back.

That uniformity is what makes the rest cheap: one store, one editor widget, one file format,
one search index. Three hundred parameters each needing their own would have been a UI project
rather than an afternoon.

### Two ways in, because three hundred needs both

**Families** group knobs the way you think about them — Movement, Air, Defence, Body, Match,
one per class's air stats, one per move. **Search** matches labels, families and identifiers
for when you already know the name. Either alone is unusable at this size: families with no
search means scrolling past two hundred things, search with no families means you can only find
what you can already name.

### `sim` stays float-free

The Oven lives inside `sim`, which has no floating point anywhere as a determinism guarantee.
An editor is not a good enough reason to put the first one in, so slider bounds are stored in
raw units and the baked file's human-readable comments are formatted with integer arithmetic.
The `f32` conversion for the sliders lives in the palette, on the renderer side of the line.

### Mistuned peers desync loudly

Tuning values are **rules, not state**: they never change during a frame, so rollback neither
saves nor restores them. But two peers running different rules would diverge silently and look
exactly like a netcode bug. The tuning hash is folded into `World::checksum`, so a mismatched
Oven is a desync on the first frame — an error message instead of a mystery.

### The Oven moves in a match (2026-10-25)

That made moving a slider in a match a desync: the knob changed on one machine on the frame
its player let go, and nowhere else. **A knob moved in a match is asked for on the wire**:
`Input::tune` names it (`oven::Knob::cell`, every knob in one flat numbering) and its value,
`NetInput`'s second word carries it, and the frame that carries it puts it in the world
(`World::edits`, `oven::Edits`, at most `oven::MATCH_EDITS` knobs). Before every frame,
`oven::adopt` lays the world's edits over the Oven the match began with -- which both
machines agreed on to start it -- so the rule changes on the same frame everywhere, and a
rollback to before the edit runs those frames on the old rule again. The checksum hashes the
edits with the world and the Oven *under* them (`oven::base_hash`): straight after a
rollback's load the live store is another world's. A tape writes an edit as
`@frame tune seat cell value` (format four), so a replay plays it too.

The palette sends rather than sets whenever the world is a match's or carries one's edits
(`palette::Moved`), one edit a tick, the slider showing where it was let go while the edit
is on its way. Training sets the store directly, as before, with no limit on how many knobs
move. *Revert* is off in a match (every knob at once is more than a match holds; each one's
↺ still works). `sim/tests/match_edits.rs` and `net/tests/synctest_edits.rs` hold it, each
alone in its file because the store is the process's.

### Creature health bars

Every creature that can be hurt has a bar over it that moves with it (2026-12-23, the owner:
"just give everything a health bar that lives in clear view and moves with the thing"):
monsters, each body of a pack or herd, each bred creature, and one over a swarm. It replaced
the fixed bar under the HUD. `view::bars` is the pure half -- which creatures, the point over
each crown, the fill, the layout -- and `game::bars` projects and paints it with egui's painter,
so it faces the camera, is the same size at any distance and is drawn over the body.

- **A hit shows**: the slice just lost stays pale (never under three pixels), holds, drains, and
  the bar flashes. The memory is fed by the simulation frame going forward, so frames run again
  by a rollback do not flash twice.
- **Not noise**: unhurt and not in a move, a small body's bar is thin and dim. Nothing beyond
  40 m unless it is after you. In a heap the struck and hurt are placed first and stacked; a thin
  bar that would lie on another is left out.
- **In view**: a crown off the top holds its bar at the screen's edge, clear of the player's own
  corner; a creature wholly off screen has none; one behind a wall or a hill has none
  (`aim::terrain_sight`, a few creatures a frame).
- A creature that can be knocked down has its poise as a thin second line. The far pictures of
  sleeping creatures and the Meadow's records cannot be hit and have none.

The numbers are constants at the top of `view::bars`: presentation only, so not in the Oven.

### Class pickers

A click-to-cycle button beside your health bar, showing your class. **F8**, and on
under `--dev`. It sits next to the health bar because that is where you are already looking,
and the button *is* the class name, so it labels itself.

There is one, not one per player (2026-10-20). The HUD used to mirror a second set -- health,
picker, class meters, frame readout -- on the right, for two people at one keyboard, which
nobody does. The other fighter (the dummy, the sparring bot, a person online) has one bar,
centred under the round counter. Its class, what it does (the sparring
bot's difficulty among it, five levels), and whether
it is in a hunt or the valley's peaceful places at all are the Esc menu's *Training dummy*
section (`menu::dummy`); a duel always has it. Online,
the top-left set is whichever seat is yours (`hud::seat`).

They need a free cursor, which is what the Oven gives you — and they route through the same
`UiFocus` the Oven does, so clicking one neither throws a poke nor re-grabs the mouse for the
camera. That is the third thing sharing the pointer now, which is why the ownership question
below has a single answer rather than one per widget.

### Who owns the mouse

The game and the editor share one window, one mouse and one keyboard, so something has to say
which of them an input belongs to. egui tracks it; `UiFocus` copies the answer somewhere the
game systems can read, a frame behind — which is fine, since a pointer over the panel this
frame is still over it next.

**F7 hands the cursor back. Clicking the arena takes it again. Escape returns it to the Oven.**

Three lines, and it took three attempts to get there. Releasing only while the pointer hovers
the panel leaves the first click after F7 spent on getting the pointer back. Never capturing
while the Oven is open means closing the panel to play. What both missed is that *clicking the
arena* is a different event from *clicking* — once the rule distinguishes them there is nothing
left to learn.

The keyboard keeps playing throughout, so a value can be dragged and then felt with W and J
without closing anything.

Pointer and keyboard are claimed separately. Hovering a slider must not stop the fighter
responding; a focused text field must stop it entirely, because `J`, `K` and `L` are attack
keys and searching the Oven for a move name would otherwise play a sequence.

### Families are gathered, not adjacent

The palette draws one collapsing header per family, keyed by name. Grouping walks the whole
registry and collects a family wherever its members sit, rather than treating a family as a run
of neighbouring knobs.

That distinction is load-bearing rather than fussy. **Appending a knob to the end of the
registry is what keeps every existing index in `tuned.rs` valid**, so a new knob almost always
arrives a long way from its relatives. The first version grouped by adjacency and drew a second
"Air" header the moment two air scalars were appended — egui flagged it as a duplicate widget,
correctly.

### Baking

`crates/sim/src/tuned.rs` is generated and is the single source of truth for values. `moves.rs`
keeps the move *names and prose*; its numbers live in the Oven, because a second copy would
drift and a move table that disagrees with the game is worse than no table.

The generated arrays carry `#[rustfmt::skip]` so the file stays byte-identical to what the
emitter produces — otherwise `cargo fmt` re-columnises it, the file stops matching its
generator, and the test that catches a stale bake has to be weakened to a fuzzy comparison.
That test (`the_committed_file_is_what_the_oven_would_write`) is what catches a hand-edited
`tuned.rs` or a bake that wrote the file but never got committed.

Bake writes the file, formats it, commits it and pushes on whatever branch is checked out. It
reports each step separately: a bake that wrote and committed but could not push is a
*different* outcome from one that worked, and blurring the two would cost someone an
afternoon.

`cargo run -p sim --bin bake_tuning` does the same write without launching the game.

### Every magnitude is reachable from the Oven, and a test says so

A feel number written straight into the code is invisible to the Oven *and* to the bake, so the
only way to change it is a recompile — which is the exact thing the harness exists to avoid.
Worse, it can silently disagree with the knob meant to control it. `crates/sim/tests/knobs.rs`
was written after finding precisely that: `arena.rs` collided against a hardcoded body radius
while the hit test used the Oven's, so tuning the body made fighters a different size to walls
than to attacks.

The rule it enforces: **in the simulation, an `Fx` built from a literal, or a `const` of a
numeric type, is a tuning value.** It belongs in the Oven, or it belongs in the test's `EXEMPT`
table with a sentence saying why it is not. A second test asserts every exemption has a real
reason, because an exemption nobody had to justify is just a way to silence the check.

It found thirty-two on the first run — the Champion's nine form multipliers, which are most of
that class; the Bulwark's shield speed, range, damage and knockback; the Reaver's leash; all
three velocity decays; the Dual mage's whole meter. None of them were tunable, and all of them
are the kind of number you want to move while watching the game move.

Four files are excluded and the reasons are in the test: `input.rs` is the wire format, and
`curve.rs`, `fixed.rs` and `math.rs` are arithmetic — the `3` in a cubic Bézier is the
definition of a cubic Bézier, and changing it would not change how anything feels, it would
stop the curve being a curve.

The known gap is inline integers: a `damage: 85` written in a struct literal is not caught,
only a named `const`. Fixing that means parsing rather than scanning, and the named-const rule
already covers the shape these actually take.

## Curves: what the time is spent doing

A single number says *how long*. A curve says what happens during it. A structure rising out of
the ground over a quarter second can be a steady slide or a hold followed by an eruption, and
those are different things to play against even though the duration is identical.

The shape is a **cubic Bézier from (0,0) to (1,1) with two handles** — the same four numbers as
a CSS easing. Four because it is the smallest thing that can express hold-then-burst *and* be
edited by dragging two points, which is what the curve editor will do when it exists. Until
then they are four ordinary knobs in the Oven, baked like everything else: the data model is
already right, only the widget is missing.

Evaluation solves for the curve parameter by **bisection with a fixed iteration count**, not
Newton. Newton converges faster, but its step count depends on the handles, so the answer would
vary with the shape — and a value that depends on how hard it was to compute is not something
two peers can agree on. Twenty halvings puts the bracket below what 16.16 can represent, at the
same cost every time.

### Not yet

Curves. Several of these want to be splines rather than scalars — a knockback that varies with
damage, an acceleration that eases. The store is integers precisely so that adding a curve type
later is a new `Unit` and a new editor widget rather than a rewrite. Animation authoring is the
other half the Oven is eventually meant to hold; today that lives in `crates/anim` and is baked
offline.

## The creature is a second frame of reference

`sim::monster` adds one thing the simulation did not have: a **moving,
rotating coordinate frame** that a fighter can stand in. Four decisions follow
from rollback, and none of them are about monsters.

**Parts are axis-aligned in the creature's own space, not the world's.** That
is what makes colliding a player with a nine-metre animal the same routine as
colliding them with the arena: transform the player into body space, resolve
against boxes by least penetration, transform back. One collision rule, two
frames of reference, and `arena.rs`'s own arithmetic reused rather than
paralleled.

**The pose is a pure function and therefore not in the snapshot.** Five scalars
-- an extra yaw, a pitch, a bob, a tail swing, a head reach -- computed from
`(action, frames into it)` every tick. This is the same rule the fighters' poses
already follow, but here it is load-bearing rather than tidy: the pose is what
riders are standing on, so if it drifted, riders would drift.

**A rider's authoritative position is in body space; their world position is
derived.** Unmounted it is the other way round. Keeping a world position and
correcting it for the rotation each frame would work, and it would also
accumulate the round trip's error into a slow crawl across the creature's back
-- which the first version did, at about a millimetre a frame.

**The control algorithm is handed a `Quarry`, not a `World`.** Positions,
velocities, alive, aboard. No buttons, no action state, no frame counters. That
is not an optimisation; it is the reason "the monster reads your inputs" cannot
quietly become true later. Its randomness is a `u32` in the snapshot advanced
only from inside the tick, so a rollback re-rolls the same choices, and GGRS
SyncTest runs 1200 frames with the creature in the arena.

### One overflow worth remembering

`V3::len` squares its components, and a squared 16.16 value saturates just past
181. That is ample for a position in a twenty-eight metre arena and useless for
an **acceleration**: the buck runs into the hundreds of metres per second
squared, so `len` returned 181 for every one of them, and no move in the game
ever threw a rider. Saturation is not an error, so nothing said so. `math::big_len`
squares in `i64` instead.

The general lesson is about the choice `Fx` makes: saturating rather than
wrapping "degrades into a stuck character instead of a teleport, which is far
easier to notice". True for positions. For a value that is *compared against a
threshold*, saturating degrades into a comparison that is quietly always false.

## Arena geometry

`sim::arena` is a fixed array of axis-aligned boxes resolved along the axis of
least penetration. Not a physics engine, and not a placeholder for one: capsule
versus box and capsule versus capsule is all an arena fighter needs.

Geometry is a constant rather than part of `World` -- it never changes during a
match, so it does not belong in the rollback snapshot. The renderer builds its
meshes from the same array, so if you can see it, you collide with it.

The walls are deliberately low. Tall ones read as a box and put geometry between
the camera and the fight, which is exactly the thing an auto-framing camera
cannot solve.

## The browser sandbox

`crates/web` compiles the simulation to WebAssembly and `build-sandbox.sh` inlines it into
one self-contained HTML file — no server, no fetch, no CORS. Open the file.

It is a **training mode**, not a demo: hitbox and guard-arc overlays, a frame-data timeline
per player, pause and single-frame stepping, quarter-speed, dummy modes, and the live desync
checksum. Frame-stepping is the point — it is how frame data gets tuned.

The exported surface is a handful of C-ABI functions returning raw fixed point; JavaScript
divides by 65536 to draw. **No wasm-bindgen**, so the module has zero imports and comes to
about 21 KB. Float conversion happens on the far side of the boundary, which keeps the
simulation integer-only.

It runs the *real* simulation. Anything felt in the browser is what the game does.

## Current state

Everything below builds and passes today.

| Piece | State |
| --- | --- |
| `Fx` fixed point, vectors, trig | Working, tested |
| `Input` bitfield | Matches [controls.md](controls.md) |
| `World`, tick, hitboxes, guard, parry, hitstun | Bulwark stand-in: Bash 4/3/10, Slam 14/4/24 |
| GGRS integration + SyncTest | Passing over 1200 frames |
| `LocalSession` readable harness | Passing against ground truth |
| Test suites | 298 tests |
| Headless soak (`cargo run -p game`) | 3600 frames, 900 rollbacks, converges exactly |
| Browser frame-data tool | `./crates/web/build-sandbox.sh` |
| **Bevy prototype** | **`cargo run -p game`** — 3D arena, standins, HUD, debug overlay, local 2P |
| Bulwark kit | Bash, Slam, Guard, parry, Grapple — which actually **holds** you — shield throw/recall/leap |
| Persistent effects | Fire pillar (two growing volumes), black spike (drain + slow), structures that expire |
| Uppercut | Leaps, and takes whoever it catches into the air with it |
| Universal movement | Variable-height jump, shift-dodge with i-frames, once-per-jump airdodge, crouch |
| Air movement | Quake-style acceleration, per-class jump/gravity/fall/steering, per-move aerial hang |
| **Mouse look** | **Third-person camera, camera-relative movement, aimed attacks** |
| Crosshair | Projected from facing, so it is honest during a committed move |
| Settings | `~/.config/arena/settings.conf` — sensitivity, field of view, camera distance |
| **The Oven** | **F7** — 639 live tuning knobs, searchable, with bake-and-push, each move headed by the key that throws it |
| Help | `./scripts/help.sh` — generated, and tested against the game's own source |
| Dev mode | `./scripts/dev.sh` — wireframes, the Oven and the class pickers |
| Round flow | Knockout, round wins, reset |
| **Peer to peer** | **`game --port N --peer ADDR`** — verified over real UDP; **a link in the browser** (`?room=`) — verified between two tabs of headless Chromium (`crates/web/room-smoke.mjs`), not yet between two networks |
| Headless screenshots | `./scripts/screenshot.sh` — Xvfb + lavapipe, no GPU needed |
| Frame profile | `./scripts/profile.sh`, `game --profile` — frame time, what is on screen, and each render pass's GPU cost; see "Where a rendered frame goes" above |
| **All six classes** | **`game --p1 champion --p2 elementalist`**, or Tab to cycle |
| Feel harness | `crates/sim/src/tuning.rs`, `tests/feel.rs`, [feel-log.md](feel-log.md) |
| **The Ridgeback** | **`game --hunt`, or `H`** — ten parts, six moves, per-part armour, poise and a topple |
| Riding | Mount by landing, move relative to the surface, brace, and get bucked off by acceleration |
| Fight report | `cargo run -p hunt --bin fight` — a scripted hunter, and the dozen numbers that say whether the fight is any good |
| Frame table | `cargo run -p sim --bin frametable` — every move, on-block and on-hit |
| **Sound** | **Derived from the fight's own numbers, `crates/sound`; `cargo run -p sound --example sheet` renders every sound** — see [sound.md](sound.md) |
| **Replays** | **`Y` / `--record` save the fight's inputs; `cargo run -p hunt --bin replay` judges them; `--replay` plays them back** — see [replays.md](replays.md) |
| **Skeleton** | **Twenty-one joints, per-class builds, joint limits, two-bone IK** — see [animation.md](animation.md) |
| **Animation factory** | **`cargo run -p anim --bin bake`**; `--bin preview` draws a clip as a PNG |
| **Animation hub** | **F9** — every clip, live: timeline, spline editor, joint sliders, save and bake |
| Repeatable capture | `SHOT_FRAME=N` stops on an exact frame; `BIND_POSE=1` freezes the rig at rest |

Each class has its **class mechanic** and **three exemplar moves** -- a poke, a committed
move, and a special -- not a finished kit. Enough to find out how the classes feel against
each other, which is the only question a dummy cannot answer.

The point of the scaffold is that **the determinism harness existed before the gameplay
did**, so every class implemented from here is checked from its first commit.

## Next

1. **Play it against a person.** Everything below is downstream of that. The open
   questions in [feel-log.md](feel-log.md) are written so an answer can be recorded
   against them rather than lost.
2. **Mechanic animations.** Throwing the shield, and changing form. They need a clock in
   the simulation the way attacks have one. The two mechanics that became *moves* -- the
   Blood mage's Black spike, the Reaver's Send shadow -- already have one, and are animated.
3. **glTF standins.** The pose function's signature does not change, only what it returns.
   Kenney and Quaternius have CC0 rigged low-poly characters.
4. **A TURN relay**, for the network pairs that will not take a direct connection.
