# The camp before the hunt: the walk, the things on it, the minutes

Status: PLAN, **step 1 BUILT 2027-01-02** (the east arrival and the through road: section 7, what I changed); the Span, the courses and the trainees are not built. Measured on branch `claude/camp-advancement`; two tools:
`crates/sim/examples/camp_plan.rs` (`dump` the map's tables, `walk` a Recruit along the proposed road, timed) and
`scripts/camp-plan-picture.py` (draws [the picture](camp-before-the-hunt.png) from the real tables). Scope:
Harrowgate's camp, yard and the road to the saddle (`sim::harrow`), the Recruit's time there before the first
hunt. Builds on [the shelf plan](camp-shelf.md) (the Span, the Recruit's courses). Owner's words (2027-01-02,
[first-hour-length](../../context/intent/first-hour-length.md)): "The camp should have things to do they should
try before the hunt ... 2-7 minutes in camp ... we would want them to have to walk past all the things they
cannot yet do without advancement"; "If blind playtesters find the hunt without [markers], then no markers";
"I don't want to pad content for the sake of it". Bulwark never; sized for `class::MOVERS`.

![the walk](camp-before-the-hunt.png)

## 0. Findings that change the brief

1. **Today the arrival IS the start of the hunt road.** `harrow::ARRIVAL` (-62, 24) is the road's bend: the
   camp is 10 to 35 m north of it, the road to the saddle leaves west from where the Recruit stands. Measured:
   arrival to the crest **17.1 s** (Recruit, real map). The camp, yard and Span all lie east and north of it, so
   the coordinator's fault (a) is built in, and nothing can be put "on the way" without moving something.
2. **The shelf plan's E1/E2 stair is a way UP.** Its rises are 3.3, 2.9 and 2.8 m, each inside the Recruit's
   held jump (apex 3.9 m, `tests/recruit_jump.rs`), so a Recruit walks round the gap, climbs E2, E1, the pad and
   D2, and the gap is not a barrier (L13). Drop E1/E2; the way down is a jump off the pad (9.0 m, inside the
   free fall of 9 m) or the gap's own trench. Everything else in that plan stands.
3. **The class courses are not on the field.** Their targets are made by a standing course
   (`targets::stand_course`); on arrival in the free camp `critters` is set to none (`targets.rs`, the arrival code above `stand_on_camp_road`), so a
   Recruit sees the yard's furniture (tops 1.5, 3, 5 m, a post, the 28 m tower) and nothing to strike. The
   furniture already holds a class-own thing (below); nothing new needs to be drawn for fault (b)'s "a course
   target he cannot break".
4. The east field is higher than the camp: the proposed arrival (72, -20) stands on a **6.0 m rise** (the
   mounds at (72, -8) and (88, -15), `land.rs`), so the whole camp, the yard and the Span are below the first
   frame. Trees: the nearest to the road is 7.5 m (computed from `trees.rs`); a grove at (67..82, -12..0) frames
   the arrival.

## 1. The walk

**Choice: move the arrival to the east end of a through road, so the hunt road leaves from the camp's far
(west) side.** The Recruit arrives on the east rise facing west (yaw 180), and the road he stands on runs
west through everything, then down the camp road and out to the saddle. No text, one road.

| # | Where (map m) | What is passed, on which hand | from arrival: m / s (measured) |
| --- | --- | --- | --- |
| 1 | (72, -20) on the rise, facing west | the wall 25 m to the right (north), the 28 m tower and the yard's fence left, the Span end-on ahead, the fire's smoke beyond | 0 |
| 2 | (51, -19.5) to (-4, -19.5): the Span's south face, **4.5 m off** its deck edge (z -24) | the 9 m gap (x 16..25) overhead on the right, the trainees crossing it, the yard's 3 m and 5 m tops through the fence on the left | 21 m / 2.8 s to the east end; 76 m / 10.7 s to the west end |
| 3 | (-32, -19.5), the yard's NW corner, then south to (-33, -2) | the yard's open **mouth** 3 m to the left; the teacher (-27.5, -8.5) and the board 6 to 9 m in | 121 m / 17.0 s |
| 4 | (-46, -7), then (-57, -8): through the tents | the fire (-46, 0) 7 m south; the Blood mage (-54.5, -5.6) and the Reaver (-58.5, -10.5) within 3 m | 146 m / 20.6 s |
| 5 | (-62, -8) south to the bend (-62, 24) | the Dual mage (-59, 3.5) at 3 m, the Elementalist (-53.5, 1) and the Champion (-54, 11.5) at 8 m: the five at their crafts | 184 m / 25.7 s |
| 6 | the bend west to the crest (-177, 58) | the lit road (unchanged) | 305 m / **43.0 s** |

Measured by `cargo run --release -p sim --example camp_plan -- walk` (60 frames a second, the harrow test's
steering, 7.1 m/s average over 305 m, matching the shelf plan's 7.0): the camp alone is **26 s of walking**, the
hunt road **+17 s**, so the animal (mark (-219, 57)) is about **49 s** from the arrival against today's ~24 s.
The arrival is a 2 minute plan only if the Recruit stops at things: see section 4.

**What the change touches** (grep of `ARRIVAL` and `land::road`): `harrow::ARRIVAL` splits in two: `ARRIVAL`
(east, the first crossing from the summit: `stand_on_camp_road` at `targets.rs:1001`) and `ROAD` (today's bend:
defeat, `state.rs stand_back` 3227, and a reload). A reload or a defeat must not walk the camp again. `land.rs`:
`BED` gains the east run (new points before the gate spur; the spur stays a drawn branch), so `land::road()`,
`land::surface`, the ruts (`game/country.rs:177`) and the lit way (`way.rs`: `MAX_POINTS` 12 to 16, 14 points
now) all follow the one polyline. `guidance.rs` `road_yaw`/`opening_yaw` (the opening look), tests standing at
`ARRIVAL` (`harrow_way.rs` x7, `first_hunt.rs` 411 and 439: the quarry walk's 2400 frames becomes 3600; the
"warns on approach" test keeps `ROAD`), `tell/journey.rs:134`, the camp's opening pictures. Nothing in the
world's numbers moves: the Oven, the snapshot, `shift` and `tests/valley.rs` are untouched (a position
constant is not state).

**Rejected.** (B) Keep the arrival at the bend and lead east first, then back: +42 s of walking for a loop, and
the road west starts at the player's feet, so only a gated marker could send him east ("no help the player did
not ask for"; and a blind player simply takes the road). (C) Put things along today's road: it passes nothing;
the camp is 10 m off, the yard 30 m, the wall (the Span's backdrop) 65 m. (D) Arrive at the gate: the gate
is shut and the road to the saddle would still be 60 m behind the player. The lit way (`WAY_LOOK`, `--way
none`) is unchanged: with the road drawn through the camp the world leads without stakes, which is what the
owner asked the blind walks to prove.

## 2. The things, one by one

"Exists" names the file. Hours are builder-hours, as in the shelf plan. Nothing tells the player what he
cannot do.

| Thing | What the Recruit can do | How it refuses him (shown) | Whose it is later | State, cost |
| --- | --- | --- | --- | --- |
| The Span's gap | climb S1, S2, D1 (each rise 2.3 m), walk to the lip, jump | the far lip stands 0.9 m past his best jump (8.1 m caught, gap 9.0 m, `recruit_jump.rs`); he falls 7 m, free, into the open trench, walks out and back in ~8 s; five hunters cross it meanwhile | all five, each in its own move (the shelf plan's table: spear jump, dash jump, updraft, zip, chain ride) | shelf plan section 3 minus E1/E2: new, 20 h for boxes and tests 1-5 (includes the open Reaver crossing, section 6 of this plan) |
| The trainees and their response | watch; stand at D1's lip | a hunter turns square to him and beckons while he stands within 3 m of the lip, then crosses in front of him; no text | one per class | shelf plan section 4: new, 8 h (`sim::harrow::span`, `game::camp`); five more skinned bodies: **cost to measure** |
| The five veterans at their crafts | walk up (heads turn within 9 m, `camp.rs` `NOTICE`) | pictures, not bodies: the Champion cuts at a post, the Reaver holds her shadow, the Elementalist turns stones and flame, the Blood mage binds her arm, the Dual mage has light and dark beside her: none of it is his | the same five, and the plate is handed to one | EXISTS (`game/camp.rs` `pose`, `Held`; `harrow/camp.rs` `HUNTERS`), now passed at 1 to 9 m at the end of the walk: 0 h |
| The yard's 28 m tower and tops | climb the 1.5, 3, 5 m tops (5 m by the catch, 5.7 m) | the tower is the Elementalist's (`structure`, only her double stone jump clears it) and the 12 m gap at +2 between the 3 m and 5 m tops is the Champion's (`crossing`); a Recruit stops 6 m up | Elementalist, Champion | EXISTS (`arena/yard.rs`): 0 h; whether a Recruit can reach the tower by a ricochet is unmeasured: one flail test |
| The teacher and board | X at the teacher (within 2 m) starts a Recruit course | today `targets::has_lesson` is false for a Recruit, so the teacher offers nothing | the class's own courses after the notch | EXISTS; the Recruit's course is below |
| The fire | stand still by it: the rest | nothing | all | EXISTS (`fire.rs`), passed at 7 m |

**Does every mover class have something plainly its own on the way?** Yes, already: the five veterans are one
craft each, and the Span adds the same gap crossed five different ways. **No new per-class object is needed**;
the road, not a sixth thing, is what puts the five in front of the Recruit. If the Span is cut, four are still
covered by the veterans and the "something he tried and failed" from the advancement checklist is the
tops and the tower only: thin, and the reason the Span is kept (the owner: "terrain we can entice the player to
but not allow them to reach without their class advancement").

## 3. What the Recruit can do and finish

**Two courses, not three** (the shelf plan offered three; "no padding"): `first_cuts` (walk, jump, the
stroke: five targets, a turn each way, one on the 1.5 m top) and `up` (a line north over the fence to S1 and
S2; it ends on the Span, so it starts the player up the thing he cannot finish). `hops` is dropped: `first_cuts`
already asks for the jump and the owner's rule is "finish with walking, jumping and attacking"
(`first-hour/courses.md`). Files and hours as the shelf plan section 8 (`targetcourses.rs`, a new
`hunt/src/course_plans/recruit.rs`, the tests it names): 12 h for two. The reward is the time board and
the medal (gold the scripted time, silver 125%, bronze 150%) and nothing else: no item, no number.
The Recruit's one stroke's click decides the `Mark` (`moves::recruit`): read it first.

## 4. A first-timer's minutes in camp

**Measured**: the walking legs above (7.1 m/s, 60 frames a second, the real map; through the camp 26 s, to
the crest 43 s). **Measured, for scale**: the scripted good player's time in the four basic courses of each
class is 285 to 590 frames, i.e. 4.8 to 9.8 s (Champion 6.2 s on average, Reaver 6.1, Dual 6.1, Elementalist
8.1, Blood 9.4; `targetcourses.rs` `measured`). **Measured, in the plan**: a fall from D1 and the walk back to S1
is about 8 s (`camp-shelf.md` section 3). **Not measured**: any human time; there is none on file.

| Component | Range | Rests on |
| --- | --- | --- |
| Walk through the camp and out to the crest | 43 s | measured |
| Looking (the first frame from the rise, the trainees, the veterans) | 15 to 45 s | GUESS |
| The Span: climb to the lip, 2 to 6 tries at the gap (about 15 to 20 s a try with the walk back) | 40 to 130 s | guess built on the measured 8 s and 0.9 s of air |
| One Recruit course, first run: a first-timer takes 2.5 to 5 times the scripted 6 to 9 s, plus the X prompt and the return | 25 to 60 s | GUESS (the multiple is mine) |
| Retries for a medal, per course | 0 to 3 runs | GUESS |
| The fire, the veterans | 10 to 40 s | GUESS |

Result: a player who ignores everything reaches the animal in about **50 s**; a typical one (the Span, a few
tries, one course twice, a look at the veterans) **about 3 to 5 minutes**; a thorough one (both courses with
medals, many tries) **6 to 9 minutes**. So **2 to 7 minutes is reachable but not forced**, and it rests
entirely on guessed engagement; the geometry forces only the 26 s and the passing of every thing within
1 to 9 m. I would not force more (the owner: a lesson is never required). The number to get is a blind
round on steps 1 to 5 below, timed from arrival to the first step over the saddle.

## 5. The picture

[camp-before-the-hunt.png](camp-before-the-hunt.png) (1908 x 1142, 6 px a metre, from
`scripts/camp-plan-picture.py`, which draws from `camp_plan dump`). Legible at full size: the wall, gate, yard
with its tops and tower, the eight tents, the fire, the five veterans as letters, today's road in brown, the
proposed walk in blue with eight numbered stops and arrows, the Span (proposed, gap hatched red). Not drawn:
trees, the banners, the mounds, and the Span's heights (written as labels).

## 6. Order of building (each step ends in a test), risks, questions

1. **Road and arrival** (8 h): `ARRIVAL`/`ROAD`, `BED`, `way.rs`, `guidance.rs`, the tests above. Test: every
   `MOVERS` class walks arrival to crest in 40 to 60 s (`camp_plan walk` as a test); defeat and reload land at
   `ROAD`; `every_mover_walks_the_camp`, `harrow_way`, `camp_save`, `first_hunt` green; a picture of the first
   frame and of the camp road with `--way none`.
2. **`first_cuts` and the Recruit at the teacher** (6 h): `hunt/tests/courses.rs`, `teacher_course.rs`.
3. **The Span, bare** (20 h): boxes and shelf plan tests 1 to 5, **E1/E2 dropped**, plus the Reaver's crossing
   measured on the real boxes first (it decides the gap, 9.0 or 8.8 m).
4. **`up`** (6 h): ends on S2.
5. **Trainees and response** (8 h), after a measured cost of five more bodies in `game::camp`.
6. **A blind round** (screen-only, told nothing) on 1 to 5: time in camp, whether the Span is tried, whether the
   hunt is found with `--way none`. Decide `hops` and more only from it.
Total about 50 h, of which 8 are new (the shelf plan's two parts were 58 h).

**Risks.** The walk is 26 s longer for a player who skips (a cost the owner asked for, but a replay or a
defeat must not pay it: the `ROAD` split). Stakes along the camp may clutter the veterans' marks
(`HUNTERS_CLEAR_CM`); the first frame from a 6 m rise is a guess until a picture is taken from the fighter's
camera (`camcheck`, L3, L10). The Span is now 4.5 m from the road and the tallest thing beside it: it must
not out-draw the road (the shelf plan's rule: nothing on it is lit). The east road has no story: the Recruit
comes down from the eastern ridge; the summit's "two days on the road" must end on that side (`opening.rs`).

**Questions.** (1) East arrival over the eastern ridge, or the gate side? (2) Accept five extra skinned bodies
for the trainees, or fewer trainees (then some classes lose their crossing)? (3) Two Recruit courses, `hops`
dropped? (4) Lit stakes along the whole camp stretch, or only from the bend (`--way none` stays the fallback)?
(5) The Reaver's crossing: may the gap shorten to 8.8 m if measured short?

## 7. What I changed (step 1 built, 2027-01-02): the east arrival and the through road

The owner's words: "From the east over the ridge, looking down on the camp"; "walk past all the things they
cannot yet do". The coordinator's order: the lit way starts at the bend, no stake in the camp.

**The arrival moved from the plan's (72, -20) to (86, -17) m**, on the natural shelf of the field's east hill
(8.7 m up, the plan had 6.0): a first picture from the fighter's camera at (72, -20) showed the camp small and the
wall at the right, but no fall in the ground; at (86, -17) the ground falls away under the road, the yard, the
28 m tower, the tents and the lookout hill with its banner are in the first view, the wall runs down the right,
and the Span's site (x -4 to 51, z -24 to -28, left bare) is the grass between the road and the wall.
No mound was added (a knoll of r 38 m, h 4.5 m put the west flank at 0.5, steeper than the road; reverted): the
rise is the land as it was. The road's steepest metre on it is **0.37** against 0.46 on the rest of the road
(`tests/harrow.rs`, `the_road_up_the_rise_is_no_steeper_than_the_hunt_road`); a body's limit is 1.05.
Eight trees on the line of sight (x 67 to 87, z -12 to 0) were taken out of `harrow/trees.rs` (187 to 179).

| What | Where | Note |
| --- | --- | --- |
| `harrow::ARRIVAL` | (86, -17) m, facing west | a first crossing from the summit (`state.rs`, the summit's travel) |
| `harrow::ROAD` (new) | (-62, 24) m, facing west, the old arrival | defeat, Backspace, the teacher's "Previous", a reload (`Camp::world`); the camp is not walked again |
| `land::EAST`, `SPUR`, `hunt_road()` | `harrow/land.rs` | `road()` = EAST then `hunt_road()` (bend, west road, water): packed earth and ruts on the land, no bed cut (`BED` is unchanged); `SPUR` (gate to the camp road) stays a drawn branch |
| `way.rs` | starts from `hunt_road()` | **no lit stake in the camp stretch**, out or back (`harrow_way.rs`, `no_light_stands_in_the_camp_stretch`); `WAY_LOOK` and `--way none` unchanged; `MAX_POINTS` 12 is enough |
| `Camp::at_the_rise`, `start::recruit_arrival_start()` | `replay/camp.rs`, `harrow/start.rs` | a tool's start on the rise (`.at7`), never a save's; `recruit_camp_start()` and `recruit_with_plate_start()` stand at the bend |
| `guidance::opening_yaw`, `opening_pitch` | `game/camp/guidance.rs` | on the rise: turned on the camp's middle (-10, -12) m, pitch -0.22; elsewhere as before |

**A reload or a save taken at the moment of arrival lands at the bend, not on the rise** (a saved camp record
says nothing of where the seat was): a first crossing saved and reloaded at once skips the camp. Accepted
(the plan: a replay must not pay the walk).

**Measured** (`cargo run --release -p sim --example camp_plan -- walk`, the road's own points, the Recruit,
60 frames a second): arrival to the bend **197.6 m, 27.7 s**; to the crest (-177, 58) **322.8 m, 45.5 s**
(every mover and the Recruit: 45.5 s, `tests/harrow.rs`, asserted 40 to 60 s); today's arrival to the crest
was 17.1 s. The plan's (72, -20) start had measured 184 m / 25.7 s and 305 m / 43.0 s; the 14 m and 2 s
more are the longer descent from the shelf.

**Checks**: every mover and the Recruit walk the road end to end; the arrival is inside the edge, stands 600
frames without moving, and every mover flailing east over the rise for 15 s never ends a frame past the edge
(`the_arrival_is_inside_the_edge_and_stable_and_the_rise_is_no_way_out`); the restart after a first crossing
stands at the bend (`the_first_crossing_stands_on_the_rise_and_a_restart_at_the_bend`); `camcheck yard` along
the road: PASS. Pictures from the fighter's camera, full size: [arrival_look](../../world/first-hour/east/arrival_look.jpg),
[road_yard](../../world/first-hour/east/road_yard.jpg), [road_camp](../../world/first-hour/east/road_camp.jpg).
**What the first view holds, honestly**: the yard, the tower, the wall's whole run and the empty Span site, the
road down to the camp, the tents and the lookout hill: yes. The camp's tents and the five veterans are small
at the far end (about 130 m), partly behind the yard's boxes: the whole camp is in the frame, not legible in
it until the walk brings it near; and the chase camera keeps the Recruit large in the lower third. It reads as
standing on a shoulder looking down a slope at the camp, not as an aerial view.

**Not done / left**: the picture above (section 5) and `scripts/camp-plan-picture.py` still draw the plan's
(72, -20) and label the arrival "today's"; `tell/src/journey.rs:134` (the Evidence lead's) stands at
`ARRIVAL` and now starts on the rise; play/tend/hunt/rig hold no `ARRIVAL` (grep); the Span, courses, trainees.

## 8. First-view study

2027-01-02, pictures only, nothing moved (placeholder boxes and a lift edit were tried locally and reverted).
The owner: "From the east over the ridge, looking down on the camp". All from the player's camera, 1280x760,
one start each: [the sheet](../../world/first-hour/east/study_sheet.jpg); full size `east/study_a.jpg`..`study_d_b.jpg`.

| | Where, look | Judged on the picture |
| --- | --- | --- |
| A | today: (86,-17), 8.7 m up, pitch -0.22, yaw 3.09 | fails: the yard's boxes and the 28 m tower are nearest; tents and five veterans are 10 px, dark, behind the yard; the Span's ground is empty grass |
| B | (66,-32), on the grass between the Span site and the wall, pitch -0.15, yaw 2.86 | the best of the four: the yard lies in front of the camp with its floor seen, the tents beyond it, grass and the Span's site in the foreground, the wall on the right. Still about 100 m off and the yard still stands in front of the tents |
| C | (86,-17), pitch -0.30, yaw 3.00 (fire) | worse: steeper only adds road and grass; the camp drops to the top third and shrinks. A pitch cannot fix a 130 m distance |
| D | A and B plus a placeholder Span (D1 7.0 m, D2 9.0 m, 12 m gap, two stand-ins) | from A it sits right of the road and reads as a bridge, a real landmark: the first thing "up" to do. From B it stands between the eye and the camp and hides it: the Span must not be 7 m high in front of the arrival's line |

Other spots tried (`target/st1`, `st2`, not kept): (100,-12) has a grass bank hiding the chase camera; (90,-36) and
(96,-28) stand on a slope hard under the wall; (72,-22) is the plan's own start, good, but the Span's east end is
then at the player's feet (by the plan's numbers; not shot with the Span).

**Why the yard's boxes draw near-black from the east: shade, not a bug.** `look::skies::CAMP_SUN` is (-9, 14.4, 10.6):
from the west. Looking west from the rise, every face seen points east, away from the sun. `camp_things::lift_shade`
(`crates/game/src/camp_things.rs:74`) gives a face whose normal has `dot(sun) < 0.15` a vertex alpha of 2.0, which
`paint.wgsl` reads as a lift of the ambient diffuse alone (`shade_lift`); the sun and the fill are never lifted. The
tower's boards are also laid on a dark backing (`col::MOUTH`). Measured on the same tower: lit west face sRGB
about (136,124,104), shaded east face (43,41,27). The same boxes from the camp side
([west](../../world/first-hour/east/study_shade_west.jpg), [east](../../world/first-hour/east/study_shade_east.jpg)).
**Smallest fix**: the lift's `2.0` in that one line. Tried locally: 5.0 gives (61,57,38), 10.0 gives (79,74,51), a
readable dark olive, [picture](../../world/first-hour/east/study_shade_fix10.jpg); not applied, because the yard's
other looks (the lit side, the fire's light) were not re-judged.
The veterans (cape, dulled colour) are small dark figures at that distance: shade and 130 m together.

**Recommendation.** A first view from the east will not read as looking down on the camp by pitch or by a
sideways step: the camp is 130 m off at the arrival, and only nearness makes tents and people legible. Use B's
place or a little nearer, with the look on the tents (B), raise the shade lift (10.0), and build the Span beside the
road where the plan has it, north of the road (D1), and keep B off its line of sight. What still fails in B: the camp is a
strip on the horizon and the Recruit fills the lower third.
