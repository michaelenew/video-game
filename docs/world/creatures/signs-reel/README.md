# The take's signs, and the creature's bar (Look, 2026-12-08)

Branch `look/bar-and-signs` from `claude/world-picture` (4cf06351). Nothing in
`crates/sim` changed and no versus behaviour changed. Every picture here is the
real game, headless on lavapipe (`./target/release/game --underfall`,
`DEMO=0`, `SHOT_FRAME`, `SHOT_AT`, `SHOT_YAW`/`SHOT_PITCH`; the three
`*_near` and `top` pictures that need a camera nobody's fighter has also use
`SHOT_EYE`). Frames are the simulation's, not a staged creature: the take
begins on arrival, the rush is f593, the kill f614, the hunter drags the kill
to (-6.8, 108.2) by f1220, feeds on it until f3060, and the body then lies at
(-7.3, 105.9) until f8460 (`defence_trace`, and a replay of the same world).
The game runs at most five simulation ticks to a drawn frame, so on lavapipe
`SHOT_FRAME=3300` takes about six and a half minutes of wall time.

## 1. The creature's health bar

**Cause.** `QuarryRow` is a direct child of the HUD root in `hud::setup`, and
the root is a column with `justify_content: SpaceBetween` over five siblings
(the head group, the creature's bar, the online line, the round banner, the
bottom group). The free height is shared out between them, so the bar lands
two thirds of the way down the screen -- x 254..1026, y 495..515 at 1280 x 760
-- whatever the place is, across the fighter's body. It is drawn only while a
hunt is on (`creatures_here() && !resident()`), which is why the Underfall's
first frame has none and a woken Brackenmaw has.

**It is not new and not the Underfall's.** An ordinary creature fight today
draws it in exactly the same place (`bar_before_ordinary_fight.png`, a
Ridgeback, same rectangle), and the old gallery's Ridgeback frames
(`docs/design/gallery/0030_ridgeback_in_game.jpg`) have it two thirds down in
all four. The first commit that has the row at all (413f68a7, 2026-10-20) has
it as a root child. The rival fighter's bar was moved into the head group on
that day for this very reason (the comment in `hud::setup`: "so the root's
spacing does not push the two apart"); the creature's was not. So: **no
change made**, per the brief. The Underfall's own frame, before:
`../defence-reel/brackenmaw_fight_f225.png`.

**Proposal: top right, opposite the fighter's own bar.** The top row already
holds `[class] [your health ...... ] 0 f225` on the left and nothing at all on
the right. Put the creature's two bars there -- health 12 px over poise 5 px,
the same two meters, right aligned, 18 px from the edge, level with the
fighter's own bar. `bar_mock_top_right_underfall.png` (the Brackenmaw woken,
f225, the fighter hurt) and `bar_mock_top_right_ridgeback.png` are the real
HUD with that one change (an absolute node in `hud::setup`; mock-up only,
reverted, not committed).

| Needs | Top right | Where it sits now | Top centre (also mocked, `bar_mock_top_centre.png`: the rival's slot, `QuarryRow` moved into `head`) |
| --- | --- | --- | --- |
| Not over the fighter, not in the crosshair's lane | yes: the fighter is bottom centre, the lane the middle | no: across the fighter's body, 120 px under the crosshair | yes |
| Not over the creature's own tells | yes: nothing of a creature is at the screen's top right in either fight | yes at the fight camera, no when it stands near: it crosses the body | **no**: a creature that fills the screen has its head and shoulders at top centre, and the bar crosses the Ridgeback's legs in the mock |
| Reads during a fight | the same two colours, the same size, a fixed place the eye learns | has to be hunted for, where something is happening | yes |
| Consistent with the HUD that exists | the fighter's bar is top left, so each side of the fight has its bar on its own side | beside nothing | the rival's bar is there |

I recommend top right. The cost is that the screen's top right is something a
very large creature could one day reach at the fight camera; the top centre is
reached much sooner. A creature's name above the bar (the fighter's class
button has one) is the obvious next step and is not mocked.

## 2. The take's signs

What the simulation says exists (`underfall/signs.rs`, `layout::carcass`,
`species/brackenmaw/take.rs`): twelve three-toed prints, three down feathers
and a pale patch (data, in centimetres, no collision, nothing in the
snapshot); an old kill, a spine and six ribs, as `Sand` boxes at (52, 70); and
the take itself, which leaves a real dead critter (`is::DEAD`, 5400 frames
at the end of the feed). **There is no drag-mark data and no dead clip.**

What was wrong before:

- The sign was sixteen flat straight-edged quads. Where they ended in the
  shallows they were laid on the water's face (dark squares floating on the
  lake, `shore_15m_before.png`), and on the turf they were a fleck at 5 m
  (`trail_*_before.png`).
- The old kill was a sand tray with six posts (`carcass_*_before.png`).
- The fresh kill was not drawn: the simulation leaves it on the lake bed
  under 0.87 m of water, so only its outline showed
  (`kill_near_f3300_before.png`).

What is drawn now (`crates/game/src/forms/trail.rs`, one mesh from the sim's
table and the land, in the existing `Paint` material; colours are
`look::Palette::bank_*`, `down`, `bone`, `bone_stain`, all at or below 1;
nothing draws where water stands). Nothing is a box, a disc or a straight
line: every outline is a smooth radius with its own harmonics, seeded off the
table's numbers.

| Sign | How it is drawn | 30 m | 15 m | 5 m |
| --- | --- | --- | --- | --- |
| Trodden earth (new; `disturbed ground`) | ragged blots of bare soil, shaded from a lighter middle to a damp margin, thinning at both ends, along the print line | reads: a worn track winding to the water | reads | reads, the blots are mottled |
| Prints (12) | pad, three toes with a claw each, a small hind claw; a dark hollow in a lighter heave, clods thrown behind; none alike | a dark claw shape, once you are on the line | clear | clear, the heave catches light |
| Drag (new, drawn-only) | a furrow with spoil thrown up on either side, wandering wide of the prints, in broken runs | a dark scar | clear | clear |
| Down (3 drifts) | curled feathers, quill and barbs, 9 to 14 round each table point, thicker at the point | pale flecks only if you look | reads as feathers | clear |
| Patch (1) | pale flattened turf, ragged, blades lying out from the middle | not drawn: it is in the water | | |
| The old kill's boxes | vertebrae (drums, spurs, processes) and ribs that arch back over the spine, inside the same boxes | a low pale row, reads as bones | vertebrae and ribs tell apart | clear, with the skull and two shafts lying near |
| The fresh kill (`is::DEAD`) | the existing `Cue.down` lying pose, now drawn afloat | a speck at the crosshair | a body | clear (`kill_near_f3300_after.png`) |

Pictures: `trail_{30,15,5}m_{before,after}.png`,
`carcass_{30,15,5}m_{before,after}.png`, `carcass_front_after.png`,
`shore_15m_{before,after}.png`, `kill_near_f3300_{before,after}.png`,
`kill_30m_f3300_after.png`, `true_spawn_f3300.png`. 30, 15 and 5 m are from
the fighter's own camera, standing on the bank (`SHOT_AT`); the kill-near pair
is a free camera 9 m off (`SHOT_EYE`), because a fighter that close can
wake the hunter (it came to meet one at 10 m in a trial).

**The carcass.** The sim has no dead clip, so this is the existing `down` pose
(`view::waders`, "dead": the body collapsed flat, the neck let go). It was
under water. `game::waders::place` now draws a dead body in the Underfall with
its feet 0.1 m under the water's face (`afloat`), a function of the
snapshot's position and the land's surface only; a drowned bird floats. At
0.4 m it was still hidden (the outline only), at 0.1 m its back clears the
water.

**What still does not read.**

- **The true spawn.** At 100 m and under the Lip's rim nothing of the take
  reads: neither the signs nor the body (`true_spawn_f3300.png`). The first
  chance a player has is on the bank, 40 to 50 m off.
- **Colour.** The bank is in the lid's shade, lit by a cold sky; every warm
  albedo comes out grey. The marks read by value and shape, not as brown
  earth. A warm reading wants light, which is the Look lead's.
- **The ribs from the lee side** (`carcass_front_after.png`) are nearly black
  against the cliff; bone there is lit by the little the sky gives.
- **The pale patch and the last prints.** `PATCH` (1, 102) and `TO` (-2, 100)
  are in the shallows (ground -0.85, water 0): by the rule that nothing
  underwater is drawn, they are not drawn. See below.
- **The fresh kill at 30 m** is a speck. A pale scatter of down on the water
  round it would carry it, and it would have to be positioned from the
  snapshot every frame (not done: a per-frame mesh).
- **The dead pose pops.** `down` goes 0 to 1 in a frame; there is no fall.

## 3. For the creature lead (nothing was changed in sim)

- **The signs table ends in the water.** `signs::TO` (-2, 100) and `PATCH`
  (1, 102) are 0.85 m under. If they are to be seen, end the trail and put the
  patch on dry ground (at x 0 to 10 the bank's edge is about z 95 to 98).
- **No drag-mark data.** The drag drawn is invented, off the print line. The
  take's real drag is from the kill's spot to the feed spot in the shallows
  (z 116 to 108), under water. If the owner wants marks of the take itself
  they would be the kill's spot and the feed spot, which a constant per place
  would give, or the take's state would have to carry; today nothing on the
  bank is a result of the take.
- **The kill lies on the lake bed** (`take::carry` puts it at `ground_under`).
  The Look side floats it; a floating corpse in the sim (a `DEAD` body held at
  the water's surface) would let the aim and the sight agree with the picture.
- **A death clip.** The kill's `DEAD` state is one frame of `down`; a fall and a
  settle, one shot, would make the Snap read.
- **`Terrain` has no water query.** `game::waders::afloat` and
  `game::forms::trail` ask `valley::land::Land::sample` (the Underfall's land,
  built once); a `Terrain::water_at` would be one place for both.
- **A pretty small thing**: the Underfall's HUD hides the creature's bar for a
  resident herd, so the bar first shows when the Brackenmaw is woken; nothing
  to change.

## 4. Cost

Lavapipe, release build, the same view with the signs and the carcass in it
(`SHOT_AT=51,65,5 SHOT_YAW=1.5 SHOT_FRAME=60`, the simulation stopped, so the
frame is the picture and nothing else), `--profile`'s `frame_time`, the median
of the last eight readings of each run, alternating before (4cf06351) and
after:

| | runs | medians (ms) | median of the runs |
| --- | --- | --- | --- |
| before | 4 | 234.0, 241.0, 239.6, 232.7 | **236.8 ms** |
| after | 3 | 230.8, 242.5, 243.2 | **242.5 ms** |

A difference of 5.7 ms (2.4 %), inside the runs' own spread (about 5 ms). A
fourth "after" run did not start (the X display of the run before it had not
gone) and is not counted. The sign is one mesh on one entity, 5288 triangles
in `--profile`'s list (the sixteen quads it replaces were under its cut), built
once when the lid is; the spine and ribs are two shapes in the boxes the
Underfall's streaming already draws. The one thing that runs each frame is a
`Land::sample` (memoised) for each *dead* wader, in `game::waders::place`:
nothing allocates. The Underfall's land is built once, the first time a body
is dead there.

## 5. Checks

All run with `CARGO_TARGET_DIR` on tmpfs, because the disk was full (about
600 MB free; the 28 GB `target/` of the main checkout is not this branch's to
clear).

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets`: no errors; the warnings are the
  ones the base has (sim 20, hunt 3, net 1, view 1, game 1 at `beast.rs:700`),
  none in a file this branch touched.
- `cargo test -p game -p view -p look -p manual`: all pass (game 148 with two
  new, `forms::trail::tests`; look 54 with one new; `one_platform`, `warm`,
  `budget`, `presentation` among them).
- `cargo check -p game --target wasm32-unknown-unknown`: passes.
- `./scripts/versus-check.sh`: PASS (51 test names, 466 s, release; TIMING OK).
