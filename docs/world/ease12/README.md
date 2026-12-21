# Ease the intro: the foot, the first step, the line (Underfall worker EASE, round 12, 2026-12-21)

Brief: the Underfall is the opening level and one objective is the climb by the fall. With the skill knob
(`docs/world/playtests/round12/skill.md`) apron to lookout was 20/20 at skill 100, 12/20 at 75, 6/20 at 50, 3/20 at 25.
Ease the main line so a fall costs time, not the run; put the first step where the eye goes; measure the whole line.

**Short answer, and it is not the one the brief expected.** Most of what the table called "the course is hard for a clumsy
hand" was the *bot*, not the stones: a body that falls short of a stone and grabs its lip **hung there for the rest of the
run** (the bot never pulled itself up), so a hop that came up short ended the run instead of costing a few seconds. With that
mended (`crates/play/src/path.rs`, below) the *unchanged* course is 19 or 20 of 20 at skill 75 and 11 of 20 at skill 50.
Lowering the foot's hops to 1.85 m and shortening its gaps (what is shipped) then changed the success rate **very little**
(skill 75: 20/20 became 18/20, skill 50: 4/10 became 5/10, both inside the noise of 10 and 20 seeds) and cut the time a bit
(median at skill 75: 95 s to 76 s) and the falls by about a tenth. A lower arm still (rises of 0.9 to 1.5 m, sixteen stones) was
**worse** and is not shipped (what I tried, below). What stops a clumsy run now is not a hop; it is what a fall lands in (the
pockets of water between the pillar and the foot's boulders, and a 30 m fall off the line).

## 1. Which hops the clumsy runs fall at

`crates/play/examples/skill_falls.rs` (new; `skill_course` with every fall put on a hop). `Session::fall_log` (new, in
`crates/play/src/{lib,bot,path}.rs`) records, for every fall a walk ended on, where the feet left the ground, where the leg in hand
was going, and where the body came down; the example turns the first two into the course's stand indices. Falls per hop,
20 seeds at skill 75 and 10 at skill 50, bot as mended, the course as it was (stand numbers are the old course's; positions in metres):

| Hop (stand, x z) | Gap m | Rise m | Falls at 75 | Falls at 50 |
| --- | --- | --- | --- | --- |
| 3 (-8.0, 556.2) to 4 (-0.8, 563.1) | 3.2 | 2.2 | 10 | 44 |
| 2 (-8.1, 547.4) to 3 (-8.0, 556.2) | 2.4 | 2.7 | 9 | 41 |
| 103 (18.0, 564.9) to 102 (8.6, 563.7), the north ramp | 3.1 | 2.7 | 13 | 31 |
| 4 to 5 (9.4, 562.0) | 3.3 | 2.6 | 19 | 19 |
| 6 (14.6, 554.4) to 7 (11.3, 544.2) | 4.1 | 1.4 | 15 | 16 |
| 5 to 6 | 3.4 | 2.1 | 8 | 10 |
| 102 to 4, the ramp's last | 2.8 | 1.5 | 4 | 14 |
| every other hop of the foot and the line's first | 2.0 to 3.5 | 1.5 to 2.4 | 29 | 29 |
| all falls | | | **107** | **204** |

Where a fall *comes from* is the first hops of the arm (2 to 3, 3 to 4: the boulders beside the pillar) and the ramp; the
long gap of 6 to 7 (4.1 m) is the one hop with a gap over the Novice tier's comfortable; the rest is spread, which is what a
random hand does. The reason a rise matters is arithmetic, measured here: a held jump lifts the Novice 3.97 m; a jump
let go after `n` frames lifts 1.39 m (3 frames), 1.77 (5), 2.12 (7), 2.44 (9), 2.73 (11), 3.00 (13), 3.25 (15), 3.46 (17).
The skill knob lets a quarter of a skill-50 hand's jumps go after 3 to 17 frames, so a rise of 2.7 m is cleared only by a hold of 13 or
more (4 in 15 of those jumps) and a rise of 1.2 m by every hold. The *lag* between a short hold and clearing the edge makes the real
threshold higher than the rise itself.

## 2. What changed (all level data in `crates/sim/src/underfall/course.rs`)

| | Before | After |
| --- | --- | --- |
| Foot arm: rise per stone | 1.4 to 2.7 m (the first 2.7) | at most 1.85 m (`FOOT_RISE`), the plain steps 1.7 to 2.0 (`FOOT_STEP`) |
| Foot arm: gap | 2.4 to 4.1 m | 1.6 to 3.4 m (`FOOT_GAP`) |
| Foot arm: top across | 4.4 to 7.9 m | 5.6 to 8.3 m (`FOOT_R`) |
| Foot arm: stones | 11 | 12 (the arm winds 1.55 turns, `SWEEP`) |
| North ramp rises | 2.7 and 1.5 | 2.3 and 2.6 (the same three stones; the first hop is lower, the last is up to the arm's third step, which stands higher now) |
| Line: rise per stone | 1.5 to 2.9 m (mean 2.5) | 1.5 to 2.5 m (mean 2.2; `LINE_RISE`) |
| Line: gap | 2.3 to 4.2 m (mean 2.9) | 1.9 to 3.0 m (mean 2.4; `LINE_GAP`) |
| Line: boulder radius | 2.0 to 4.25 m | 2.5 to 4.0 m (`LINE_DISC`), roots 4.0 to 5.4 m wide |
| Line: a resting slab | every 12 | every 8 (`REST_EVERY`), none above 155 m (the notch is too narrow), no long slab there either (`REST_UNTIL`) |
| Line: stones | 67 | 75 |
| First step | a boulder off to the west of the pillar | a boulder in front of the pillar (below) |
| Branch 2 leaves the line at | 74 m | 72 m (`BRANCH_FROM[1]`) |

**Shared with the branch worker.** The branches leave the main line at stones the line decides, so the line's change moves every
branch stone (they are placed off the stand they leave). Branch 2 had no room for its floating stones where it used to
leave (the floats at the line stone over 74 m); I moved only that attachment height, `BRANCH_FROM[1]` 7400 to 7200 (any of 7000
to 8000 builds), and touched no branch stone, rule or knob. Anyone who tuned a branch stone by position has to look at it again.

## 3. The first step from the apron

*Before*: `docs/world/light12/b_apron_after.jpg`. The eye goes to the pillar (the lookout's column, 21 m, a stone 13 m across at the
water) in the middle of the screen; the first step was the boulder off to the right, edge-on, and what is in front of the pillar is
water between its flared foot and the second boulder, where a walker of round 11 waded in and wedged at (-3.7, 557.5).

*After*: `a_apron.png` (the same camera). **A broad boulder stands in front of the pillar, against its foot, a hand (1.2 m) over the
apron: `course::FRONT_*`, stand 14, at (2.7, 546.0), 7.8 m across, the first stone of the spiral.** The old first step is the
second (a plain step up, 1.7 m, a 3.4 m hop to the west). The west step stays and joins the arm at the second.
It overlaps the apron (nothing between them to wade into) and the pillar's foot (nothing behind it to wade into).

**What it cost, found by `tests/no_traps.rs` (`the_novice_can_get_back_to_where_it_came_to`: "2 cannot get back")**: the front step
closes the way out, south, of the water between the pillar and the second and third steps; a body that falls off either into it
has no floor to climb out from. **A catch plate** (`course::CATCH_R`, stand 15, at (-3.1, 554.5), 3.2 m across, a hand over the
surface, hung) is that floor, a metre from the front step. The test passes with it. The same test is what showed that the pockets
of section 5 are real and not only the bot's; the second of them, north of the pillar, it does not flag.

Tests changed for it (not weakened): the first step may overlap the apron (it did not have to be a gap away) and the plain step
after it may rise 150 cm, not 200; the cone test measures a pillar by its middle, not its near face (the pillar is *behind* the
front step now, not in front of it); the west and south walkers need *one* first step in sight, not both (the front step is
behind the second from the west, which the west step is for); and the probe that put the apron's pad on the apron looked down
from 40 m and found a hung stone; it looks from 3 m. The shore arrival, the lane test, the every-15-degree test, every hop made by
every mover: unchanged and passing.

## 4. The measure, before and after

Harness: `skill_falls <skill[,..]> <seeds> <minutes> lookout|lid`. Everything in section 1 and below counts a fall as a
drop of 2.5 m or more that ended an ask, as `skill_course`. **Harness changes** (a person does these; the bot did not), noted
here because they change the numbers: after an ask that got nowhere the tester looks round once (the bot goes only over ground
that has been on the screen) and, if down at the water, swims to the apron or to the north ramp's first stone with
`go ... swim`; the run is given up after nine asks in a row that gain nothing (it was six).

| Skill | Original table (brief) | Course unchanged, bot as it was (this tree, 20 seeds) | Course unchanged, bot mended (20) | + tester looks round and swims (v4) | Shipped course, same harness |
| --- | --- | --- | --- | --- | --- |
| 100 | 20/20, 15 s | 20/20, 15 s | 20/20, 15 s | 20/20, 15 s | 20/20, 21 s (13 hops, not 11) |
| 75 | 12/20, 50 s | 12/20 (my rerun of it) | **19/20**, 69 s | 20/20, 95 s median | 18/20, 76 s |
| 50 | 6/20, 155 s | 2 of the first 13 (stopped) | **11/20**, 213 s | 4/10, 268 s | 5/10, 312 s |

Skill 50 mostly reaching the lookout (14 of 20) was **not** reached by either course; the gap between 4/10 and 5/10 is nothing.

### The rejected arm

I tried a foot of sixteen stones rising 0.9 to 1.5 m each (so even a hold of 3 frames clears them), no braids (the
stones paid for the extra arm), gaps 2.0 to 3.4 m, the ramp kept clear of the shore's north side. It built and passed every
underfall test (and needed one more fix: the ramp's second boulder pinched the shore ring so it stopped at the north and the
east was a wall). **At skill 75 it reached the lookout in 6 of the first 13 runs against 20/20 and 18/20**, "no way on" in the
other seven. The cause is not a hop. A fall off any stone of the arm that lands east of the boulders beside the pillar lands in
a **pocket of shallow water between the pillar's flared foot and the boulder's cone**, walled all round by stone steeper than the
swimmer's climb-out (0.8 m); the bot there is `grounded true`, `water up to 2.0 m deep round it`, and the planner finds nothing
to climb. More stones gave more falls into the same pockets. Not shipped; the commit is `d3582e46` for anyone who wants it.

### What a fall costs

Foot, falls of the lookout runs (v4 harness, 20 seeds at 75 and 10 at 50, the shipped course):

| | Skill 75 | Skill 50 |
| --- | --- | --- |
| falls | 95 | 187 |
| median drop | 10 m | 7 m |
| median hp lost per fall | 28 of 1000 | 0 |
| time to be as high again, median | 34 s | 114 s |
| falls never made good in the run | 8 | 80 |
| deaths | 0 | 0 |
| falls of 15 m or more | 18, median 251 hp | 20, median 179 hp |

A fall into the pool from the foot costs 10 to 60 s and no health (the lake is 3 m deep); **a fall from over 15 m onto stone or
into the pool costs 150 to 580 hp, the worst 581 (a 30 m drop off the line), and two of those are a death**. No run ended on a
death in these tables because a run that falls from height with hp left climbs again, but `min hp` in the lid runs is 10, 77, 268
and 77 at skill 75: the line has no catch, and a person who falls from the middle of it twice is dead or back at the apron.

### The whole line, apron to lid (the shipped course)

`skill_falls ... 25 lid`, 25 game minutes allowed, 6 seeds at 100, 4 at 75, 1 at 50 (the clumsy rows are hours of wall time):

| Skill | Reached the lookout | Reached the lid | Median time to it | Falls (per run) | Highest y of the runs |
| --- | --- | --- | --- | --- | --- |
| 100 | 6/6 (21 s) | **6/6** | **138 s** (was 156 s) | 0 | 190 m |
| 75 | 4/4 | **0/4** | | 4, 9, 5, 13 | 57.7, 112.8, 74.5, 61.2 m |
| 50 | 0/1 | 0/1 | | 39 | 18.7 m |

At skill 100 the old line also lost 547 hp en route (`min hp` 453, a planned drop; the new line loses none, `min hp` 1000).
At skill 75 every run is given up ("no way on") after a fall from 30 to 60 m into the pit with the Novice at 10 to 270 hp, **a fall
costs the run**: the line is a hundred and sixty metres of hops of 2 to 2.5 m with nothing under them; a clumsy hand
that misses one in thirty falls somewhere along it, and the pit takes it back to the bottom. I did **not** make the line
catch a fall (a resting slab every eight stones is the one change that does anything for it, and every slab is a place to land
only if the body falls onto it); a real catch is wide slabs under the line every 20 to 30 m, which is tens of stones more.
That is the Underfall lead's decision: a wide, low "second floor" under the line, or the line's hops lowered to 1 m with the
stones that costs.

## 5. Faults found (plain)

1. **The bot hangs from a ledge for ever** (`play`). A hop that comes up short grabs the lip (`state::hang_on`); the planner's
   input kept the stick on the *plan's* way (along the wall, or away), which does not climb; after the leg's 140-frame cap it
   gave up and idled hanging. At skill 75, 7 of the 8 runs the original table lost were this (19 of 20 once mended), at skill 50 5 of the 14 ("stuck at y 8.1, 10.1, 13.9":
   the stone's top less 1.9 m, the body's height). Mended: face the wall and press forward (`Leg::step` and the between-legs branch of
   `Path::frame`). Reproduce: the old course, skill 75 seed 3, hung under stone 6 at (11.5, 10.1, 552.9). **Edits to `crates/play`:**
   `path.rs` (+15: the two branches and `Path::planned_to`), `bot.rs` (+14: the fall log), `lib.rs` (+12: `Fall`,
   `Session::fall_log`); new examples `skill_falls.rs` and `course_dump.rs`. Nothing in the bot's tests changed.
2. **Pockets** (engine/geometry, not mine). Between the pillar's flared foot and the boulders of the arm are pockets of shallow
   water walled in by stone a swimmer cannot climb out of (the climb-out is 0.8 m; the cones rise at about 80 degrees): at
   (-3.7, 552.5) (floor -0.5 m) and (5.3, 560.6) (swimming, -1.3 m: the body bounces at 15.7 m/s up against the wall, "grounded
   false"). The walker of round 11 at (-3.7, 557.5) was in the second. A way out is a plate in each pocket, or a pillar foot that
   does not flare (its radius is `course::PILLAR`, 7.8 m at the foot, 6.5 at the water). **I added one catch plate** (the first
pocket, section 3) and **left a lure open**: the 2 m channel between the front step and the second step leads into that pocket,
and a walk from the apron toward the fall's water (`go 6 585 swim`) wades in and stops at (-3.5, 549.6) ("no headway for 5 s"). Closing
it (the front step meeting the second at the water) leaves the west step no place that is not a wading lane (`course::lane_free`),
so the channel stays; a plate or low stone in it is the way, and the lane rule has to be told it is a stepping stone.
3. **A hop that is a hop on paper is not one for a body**: the Novice's "full jump 3.97 m" and the tier's 3.0 m rise leave a 1 m margin
   that a 25 % short hold removes (section 1). The tier is fine for the *test* (every mover, perfect hand) and wrong as a rule
   for an intro: if a clumsy hand is to make it, a rise over 1.4 m is a gamble at 5 to 10 % a hop.

## 6. Pictures (the Novice's own lit camera, `game --underfall --novice`, Xvfb, lavapipe)

All `DEMO=0 SHOT_IDLE=<file> SHOT_IDLE_EXTRA=200 SHOT_AT=<x,z,y> SHOT_FACE=<yaw> SHOT_PITCH=<p>` with
`DISPLAY=:N WGPU_BACKEND=vulkan` (the same as `docs/world/light12/README.md`; `y` the height to stand on, as the fourth number,
so a stone hung over the spot is not the ground).

| File | What | Environment |
| --- | --- | --- |
| `a_apron.png` | the apron looking at the fall: the front step stands in front of the pillar, flat-topped, pale, a hand over the grass (compare `../light12/b_apron_after.jpg`) | `SHOT_AT=1.2,533.5,3 SHOT_FACE=90 SHOT_PITCH=0.1` |
| `b_front_step_to_second.png` | from the front step's west edge, the second step (the big boulder on the right) and the 3.4 m hop to it | `SHOT_AT=0.0,546.3,3 SHOT_FACE=172 SHOT_PITCH=0.12` |
| `c_second_to_third.png` | on the second step, the third (the block ahead), the 1.6 m hop north | `SHOT_AT=-8.1,549.6,4.6 SHOT_FACE=90 SHOT_PITCH=0.12` |

No before pictures of the two hops (the old course would need its own build of the game); the numbers are in section 2.

## Edits outside `crates/sim` (the Rig and Look leads' files, kept minimal)

- `crates/play/src/{path,bot,lib}.rs`: the ledge mantle, `Fall`, `Session::fall_log` (section 5).
- `crates/play/tests/intents.rs` (`swimming_is_said_before_it_is_done`): the herd across the lake comes into view from the
  stones the bot now climbs on the way (a `new` wake); the test asks again, up to three times, before it asks for `arrived`.
- `crates/play/tests/rig_faults.rs`: two tests named stands by number (65 = the first stone of the line over the fall's top;
  3 to 5 = stones of the arm "5 to 10 m up"). They find them by what they are now (the first line stone at or over 138 m;
  the spiral's third to fifth).
- `crates/view/tests/swim.rs`: `in_the_lake(-30, 548)` looked down from 60 m and found a hung stone of the line; it looks down
  from 3 m.

## Checks

`crates/sim/tests/underfall_*` and `no_traps` pass; camcheck over the arm (14 stops): cramped 1.4 %, snapped 0.0 %, PASS. The
full `cargo test --release --workspace --no-fail-fast` was run once before the catch plate and the front step's last change, and
failed in four targets, all named above (and mended); the changed targets were run again after. See the report for what
was and was not run last.
