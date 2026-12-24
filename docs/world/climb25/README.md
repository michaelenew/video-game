# The climb in one minute: stone to stone, light and stone magic (2026-12-24)

The plan is `docs/world/climb22/README.md`; the proof of the light and the slab `docs/world/climb24/README.md`. Built on branch
`wt/climb25`. Nobody has walked it by hand yet: everything here is from tests, scripted bodies and screenshots.

## The biggest faults

1. **From the shore at (-30, 112) the climb cannot be picked out.** From the wake ledge the seven lights climb beside the fall, small
   but clear.
2. **Every light is lit from the start**: there is no dark crystal yet, and no body of light on a catch. Drawing's.
3. The great clusters are big from close by (a third of the screen at rest 0) and their shards are not solid.
4. The lookout (24 m) is left standing with no way up to it.
5. Some old tests are off while the climb is laid (list below), and no play bot but `climb course` knows a slab.

## What it is

From the dry land at the fall's foot: the old west boulder, three stones to **rest 0** (5.9 m), a slab to **rest 1** (46 m), four hops to
**rest 2** (50.6 m), the slow slab (the view) to **rest 3** (102 m), four hops to **rest 4** (106.8 m), a slab into the shaft to **rest 5**
(152 m), four hops in daylight to **rest 6** (157 m), and a slab out on to the lid at 190 m. `side.png` and `plan.png` are drawn from the
shipped table (`python3 layout.py`). `shots/` has the fighter's own view from the start, every rest, the wake ledge, the shore and the lid.

Stones are uneven: rises 0.5 to 1.6 m, gaps about 1 to 2.5 m, long slabs, lumps, a grown-together pair, a rest with a broken corner.
At every landing the next thing is within 61 degrees of the way you came on to it.

## The simulation's part (Engine's to review)

`catch.rs`, `underfall/seam.rs`, `drift::Kind::Ridden`, `Player::lit/drawn/drawn_of`, `World::lifts`, six knobs under "Light catches".
The catch also takes a body sliding down the shaft's wall, 9 m under its lit rest. World 25,888 bytes of 26,624 (measured before the
merge of Engine's water work).

## Measured

`crates/sim/tests/underfall_seam.rs`, the Novice and the five movers, scripted bodies:
- A clean run from the dry land to the lid: 54.8 to 58.0 s; with every jump pressed a metre early, 54.1 to 56.2 s. About
  26 s of it is on the slabs. The pilot is perfect at walking; a person will be slower.
- Every way off every stone, rest and half way up every slab, 32 ways each (138 rows): most health lost 0; the longest until
  standing again 8.0 s (it was 11.4 s: a slide down the shaft's wall before the light took it).
- A rider standing anywhere on any slab, doing nothing or taking one step, arrives.
- Not measured: a clean run by a person; what a skill 50 hand does.

## The old climb

`seam::LAID = false` brings it back whole (one line); so does reverting. `underfall_seam::the_old_climb_is_still_there_to_switch_back_to`
builds it every run. With it false, all `underfall_*` tests, `every_edge`, `roof`, `fall_way` and the affected play tests passed (by hand,
before the last change to the catch).

## Tests off or changed while the climb is laid

Off (each says why; they run with `LAID` false):
- `underfall_course`, 12: the lookout has no way up, the old first steps, bobbing stones, coil and paper rule, no crystals off a rest.
- `underfall_line_falls`, 3: the old coil. `underfall_plunge`, 2: nothing hangs over the pool.
- play: `intents::a_climb_that_ends_says_how_high_the_next_ground_is`, `rig_faults::a_climb_goes_on_past_its_landmarks_height...`
  (`climb waterfall` does not ride slabs), one of `water_stuck` (the fork: no spot of the new foot asks its question; the cleft was re-pointed).

Changed: `every_edge` (fewer rims; three of the owner's seven grabs still have their rock), `underfall_summit` (62% of the fall seen from
the rim point, not 75: the way you came stands in the view; ruled by the Underfall lead, 2026-12-24), `underfall_step_up` and the summit's
last leg (a ride, not a hop), `roof` and `crystals` (the rests' lights stand), `play/tests/placed` (the stones start is low now), `view/tests/ledge` (36 hangs, asks 32).

## For the drawing lead

- A crystal dark and lit at each rest (`seam::crystal_at(k)`); the stones of the burst it lights are `seam::burst(k)`. The stand-in glow
  is one line, `.chain(super::seam::lights())` in `crystals.rs`.
- A player drawn as light while `Player::drawn > 0`. A slab that wakes under the feet (`World::lifts`).

## For Rig

`climb course` (crates/play/src/seam.rs) walks the climb leg by leg from the table, only for the Underfall's `course` landmark while the
climb is laid: it is scripted and does not look, so a blind walker who types it is shown the way. It starts from the climb or from dry
ground within 14 m of the first step, and picks up after a catch. It is no measure of skill: `--skill` mistakes are applied to its
buttons, but it has no judgement of its own. New start: `start underfall_climb <class>`. A skill run needs a hand that knows a slab
waits and a fall is drawn back.

## Since the blind walks

Three of three reached the top (`playtests/2026-12-24_climb`). Fixed: a slab's path now has about 0.8 m of air
to every stone, so a rider is not knocked off; a small light on the first two stones and by each lifting rest; one old boulder west of
the pillar stays at its own height, because without it, or lower, a swimmer is left wading, a rim is no hold or a walk's swim fails.

**Still wrong: arriving at (3, 540) facing +z the first stone is not in view** (`shots/30_arrive_3_540.png`): it is about 105 degrees to
the right, and the pillar fills the screen. From (0, 520) its light shows right of the pillar. Turned to it, it reads at once
(`shots/32_toward_first.png`). The pillar comes out next window. Both walkers who stood on slab 1 did not know it lifts:
drawing's.

**The catch, filmed** (`catch.gif`, real speed, six pictures a second; `catch_sheet.jpg`; how: `catch.sh.txt`): a step off rest 2, caught about
11 m down, standing again. **A fault no test asked about**: the way back is a straight line to the rest's middle, so it goes up through the stone,
and about frame 210 the camera is inside the rock and the screen is brown. Mended since (below); this
reel is of the old way back.

## The way back goes round (2026-12-24, later)

The light no longer draws a faller in a straight line through the stone. `sim::catch::way_back(origin, from, spot, k, which)`
is the whole way and `sim::catch::choose_way(ground, origin, from, spot, k)` picks it; both are public.

**Shape.** At most four straight legs: to a first point, up to the point **beside** rest `k` (its reach and `CatchRound` out on
one of sixteen sides, at the height of the gate), in to the **gate** (`CatchGate` over the spot), and straight down on to the
spot. The first point is either under the rest's stone (`CatchUnder` below its top, and a body) or at the body's own height,
both at the foot of that side; or there is none. A straight way is gate and spot.

**State.** One byte, `Player::drawn_way`: 0 straight, 1 to 16 the side, a bit for first under, one for first level, one for
"chosen a second time". No position. It is chosen when the draw begins: straight if a body has room; else the shortest with
room by eight sides a body's width clear, then the other eight, then all sixteen only just clear, asking the ground about at
most thirty legs. Each frame after works out the next point from where the body is and the byte, and casts one ray along the
next metre; if that is stopped the way is chosen once more, never twice. The body steers at a point `CatchTurn` further along,
never over `CatchSpeed`, its speed changing by no more than an eighth of that a frame.

**The camera.** `state.rs` holds a drawn body's `clear` at nought, so a look upward does not let the eye out under her, where
there is stone.

**Measured** (`tests/underfall_seam.rs`, `view/tests/carried_eye.rs`): 1,864 caught falls, no frame with the body in a
stone, none with the eye in one on a look upward; median 2.0 s, longest 3.2 s. A faller from 10 m under a rest (where the
light usually takes one) takes 2.3 s, from 22 m under 3.0 s: the way round at 25 m/s. The catch's own time with two drawn:
3 µs on an ordinary frame (worst 14), 94 to 104 µs on the worst first frame on a quiet machine and up to 182 on a loaded
one (the yardstick then read 293%). Engine's `drawn_back_as_light_the_eye_is_in_no_rock`: 85,776 frames, the eye in rock on
32 (rest 6, the shaft's wall; it was 10,030), the body on none (it was 8,880). **That test still fails on those 32.**
Looks down on her can still have the eye in stone for a moment in the sim's own `eye_under` (worst 92 frames running, rest 6).

## The start faces whoever arrives (2026-12-24, later)

**Moved.** With the climb laid the pillar, the lookout, the spires and the west boulders but one are gone. The first steps were
west of the pillar, 105 degrees to the right of somebody arriving at (3, 540) facing +z; now they stand ahead: **A1** (1.5, 547),
top 2.45; **A2** (-2.6, 550.4) with a second piece locked into it, top 3.95; **rest 0** (-9.9, 553.7), top 5.45, its crystal at
(-5.9, 555.6). The first slab is at (-10.3, 561.4) and rises 40.55 m. The two boulders north of the start stay (the owner's grabs
are of them), and one west boulder (without it a swimmer is left wading). The old foot is unchanged with `seam::LAID` false.

**Angles from straight ahead (+z), to the right** (worked out from the table):

| from | first stone | its small light | crystal of rest 0 | rest 0's middle |
| --- | --- | --- | --- | --- |
| (3, 540) | 12 | 10 | 30 | 43 |
| (0, 520) | -3 | -3 | 9 | 16 |
| (0, 480) | -1 | -1 | 5 | 8 |

**Rises** 1.2 m (off the apron), 1.5, 1.5; **gaps** 1.4 and 1.6 m. **Time to the top**, scripted: 54.8 to 58.0 s, about 26 s of
it on slabs. **Falls**: every way off every stone, rest and slab, no health lost.

**Followers.** For Rig: the play landmark "course" is now named at rest 0 and only as wide as it (`play/src/observe.rs`), and
`go waterfall` aims at the water's face, its name and distance as they were (`play/src/bot.rs`). For the burst budget: "the course's foot" stands on rest 0. The roof test leaves out three columns
through the summit's spur slabs, which the old second stone had hidden.

**The pillar's rock** went a commit after its stand did (`course::solids` added it regardless);
`underfall_seam::nothing_stands_between_an_arrival_and_the_first_step` asks the terrain for the sight lines now.
**Not looked at by the builder:** the pictures from the shore and the start.
