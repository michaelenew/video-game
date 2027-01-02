# The camp's shelf (the Span) and the Recruit's courses: measured plan

Status: **the Span and the Recruit's `up` BUILT 2027-01-02** on branch `claude/camp-advancement` (section 10 says
what was built and where it differs from the tables below; the trainees, section 4, are OWED). Measured the same
day: **the gap 12.0 m, not 9.0** (section 1b). Two tests pin the numbers
([`recruit_jump.rs`](../../../crates/sim/tests/recruit_jump.rs), [`span_gap.rs`](../../../crates/sim/tests/span_gap.rs)), and one plays the real boxes
([`harrow_span.rs`](../../../crates/sim/tests/harrow_span.rs)).
Scope: Harrowgate's camp and yard (`sim::harrow`, `arena/yard.rs`), first hour, before and after the
class advancement. Not the Shelf tier (`docs/design/plans/world-engagement.md` §2e): in code and in the
world this is **the Span**, so the two are never confused.

The owner (2027-01-02, [first-hour-length](../../context/intent/first-hour-length.md)): "the motif of
'up' ... terrain we can entice the player to but not allow them to reach without their class
advancement"; "other hunters that are doing the shelf course for training, and if they pass you toward
the part you cannot cross will have some response"; "I don't want to pad content". Rules carried:
every ledge can be grabbed; walking clearly inferior; the lit way west is the mainline and the shelf
must not compete; no help the player did not ask for; Bulwark never; sized for `class::MOVERS`.

## 0. Two findings that change the brief (the coordinator should read these first)

1. **The city wall cannot carry the shelf as approved.** Measured on the real map, Recruit and
   Champion alike (`World::yard`, 40 random-button seeds of 700 frames from every 4 m of the face,
   ground-up, only frames not past the edge counted): they already reach **12.1 to 23.2 m up the
   wall**, 12.1 to 13.4 m at the lowest (x 30-38 round tower, x 74-78 broken tower), 14-16 m on most
   plain face, 21-23 m at x -2..2, 18, 82-86, 94-102. The batter (2, 4, 6 m steps, 4.0/2.7/1.4 m out)
   is a stair along the whole foot, the buttresses (7/12/17 m tops, 5.2/3.7/2.2 m out) a stair to 17 m,
   and wall jumps add the rest. A far ledge anywhere under ~24 m is reachable from below, so "cannot
   reach without the advancement" is false there. The top (24 to 34 m) is held by the edge ring, so it
   is not a place either. Second, the face is crowded: plain bays between towers and buttresses are
   3 to 8 m wide (the widest, x -24..-16, is in the arrival's view), and a gap of 12 m does not fit
   without moving features that `tests/harrow.rs` and the renderer were built on.
2. **No edge admission is needed.** `wall::past_the_edge` is two-dimensional: the ring runs 30 cm
   in front of the face (and round the towers' fronts), so any box standing in front of the wall is
   inside it; only `on_the_gate` (above the lintel) and ground behind the face are out. The Span
   stands 22 to 26 m from the face. If the coordinator still wants the wall, section 7 says what it
   would take; nothing in this plan changes `wall.rs`.

So the plan below is **the Span: a ruined stone viaduct stood free of the wall, north of the yard**,
with the wall as its backdrop. The owner's motif, the hunters training on it, the "cannot cross yet"
part and the lure are all kept. Ask the coordinator before building if the wall matters more than the
reasons above.

## 1. The measured numbers

Everything is the simulation's own: `envelope` (`cargo run --release -p sim --bin envelope`),
`sim::envelope::{off_the_edge, airdodge_paths, widest, widest_caught}` (a running jump off the lab
runway replayed against a ledge at each gap and rise; "caught" is the ledge catch, front at the face,
feet within the hands' 2.3 m), `tell verbs <class>`, the existing courses. Metres.

**The Recruit** (same grid as the Champion; test `the_recruit_jumps_as_the_champion_does` holds them
equal at every rise). Run 7.0 m/s. Held jump apex **3.9 m**, 53 frames; short hop 0.9 m. A run-up changes
nothing: 0, 1, 2, 3, 5, 10 and 30 m runs all give the same gap (6.6-6.7), so there is no run-up to
design against. Air-dodge (Shift in the air, best of every third frame) adds 1.0-1.4 m. Widest gap
crossed (landed on top / caught at the face), plain and with the air-dodge:

| far top vs takeoff | -2 m | 0 | +1 | **+2** | +3 | +4 | +4.5 to +6 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| lands, plain / dodge | 7.5/8.9 | 6.7/8.1 | 6.4/7.5 | **5.9/6.9** | 5.2/6.1 | 3.9/4.3 | none (caught: 5.7 to 4.4 plain, 6.7 to 4.9 dodged) |
| caught, plain / dodge | 8.4/9.6 | 7.5/8.9 | 7.2/8.5 | **6.7/8.1** | 6.4/7.6 | 5.9/7.0 | none past +6.0 |

So the Recruit's best at +2 m is **8.1 m**; a ledge more than 6.0 m above its feet is out of reach of
a standing grab (apex 3.9 + arms 2.3). Fall: free up to 9 m, 25 damage a metre past it, halved if
slower than 12 m/s (`fall_free`, `fall_per_metre`, `fall_soft`). Wall jump: a face at least 0.8 m wide
and 1.7 m tall (`WallFaceWide`, `WallFaceHigh`); pushed off at 20 m/s, rise 1.5x takeoff, same face
again only 6 m lower, **two facing faces are climbed** (`tests/wall_jump.rs`). That last rule is the
design's main danger: see section 3.

**The five crossing moves, each taught by that class's existing courses** (numbers flat, level,
the class's own; "caught + dodge" is the plain jump with the air-dodge, for comparison):

| class | the move (course that teaches it) | reach | plain jump caught + dodge at +2 |
| --- | --- | --- | --- |
| Champion | spear jump: Space, right click, W (`crossing`) | yard gap 12 m at +2, Heaven-piercer 26 m flat; finished by the scripted good run | 8.1 |
| Shadow Reaver | shadow to the lip, dash, jump as you arrive (`dash_jump`); fan of blades in the air (`blades`) | jump out of the dash **7.4 m past the shadow** plain, **10.5-11.8 m** with an aerial every 20 frames (`envelope::dash_jump`, flat) | 9.3 |
| Elementalist | updraft: Space + right click (`ride`) | yard gap 12 m at +2, 9.5 m rise | 9.4 |
| Blood mage | scythe cast at the far top, left tap to zip (`zip`) | yard gap 12 m at +2 | 7.7-8.3 |
| Dual mage | chain ride then jump out (`span`); jump then dark auto | yard gap 12 m at +2; 11.3 m flat; 15.6 m | 10.0 |

The yard already holds a **12 m gap at +2 m** (the 3 m top to the 5 m top) that Champion, Elementalist,
Dual and Blood cross in their fifth courses (`hunt/tests/courses.rs`, `withheld.rs`). The **Reaver
was taken to be the limiting class** (superseded, section 1b: she is not): no existing course crosses air for her at that size; her taught move is the
dash jump, 7.4 m plain (less than the Recruit's dodge jump!) and about 10.5 with the aerial. Sizing
everything to her is the whole design problem.

### 1b. The directed Recruit and the movers on a +2.0 m gap, measured (2027-01-02, `span_gap.rs`)

**The table above is the jump and the air-dodge only, and a Recruit has more.** A swing in the air (the
left click, bare hands or the spear) adds about 3 m/s forward and hangs the body, and an air-dodge
thrown late, on the way down, is the last push: a Recruit that runs, jumps on the last frame, swings at
frame 39 and dodges at frame 66 is **caught at 10.9 m at +2.0 m (lands 8.2 m)**; with the spear
9.6 / 7.3. A sweep of every swing frame and every dodge frame, a pitch of the look, a second swing and
the lead of the jump found nothing above 10.9. No run-up is needed (the stride is full in a second).

That figure is the lab replay's `caught` rule, which is generous (it does not ask that the body be free
to act). **Calibrated on a real ledge**: the yard's west screen (2.5 m over the floor, 0.6 m thick), the
same family jumped in the game: **9.8 m at +2.5 m** where the replay says 10.5, so the replay overstates by
0.7 m and the Recruit's real reach at +2.0 m is about **10.2 m** (10.9 is the upper bound; the game's
hands reach 0.2 m past the body, so the bound to clear is 11.1). **The plan's 9.0 m fails the Recruit
test**: it is crossed with 1.2 m (real) to 1.9 m (bound) to spare; 8.8 m by 1.4 to 2.1.

**The movers, in the game, on the yard's own 12 m gap at +2.0 m** (3 m top to 5 m top, floor 3 m below),
each also taking off 3.9 m further back, a 15.9 m flight: Champion (space + right click at the takeoff),
Elementalist (space + right click, the updraft), Dual mage (right click at frame 16, bars at 80),
Blood mage (left at 24, middle at 96 looking down) and Shadow Reaver (left at 24, middle at 87: the fan
and the blades) **all cross 15.9 m**, so each has 3.9 m or more over 12.0. The Reaver is not the limiting
class: the aerials hang her (each adds air time), and 7.4 + the fan is not her ceiling. Not measured: the
Blood zip and the Dual chain ride (they need a body or an anchor on the far side; the numbers above use
the moves that need none), and any mover from a run longer than the yard's 4 m top allows.

**The comb holds** (`Terrain::wall_face`, every 10 cm of height and 5 cm along both lips): a plain face
covers 1.7 m or more and is a wall; the slab over the piers never covers more than 1.6 m. The ricochet
itself (`tests/wall_jump.rs`: two facing faces 12 m apart are climbed) is therefore the plain-face danger
only, and the comb removes it without anyone having to play it.

**The chosen gap W\* = 12.0 m** (the yard's own): the Recruit falls short by 0.9 m even against the
generous bound plus the hands' 0.2 m (11.1), and by 1.8 m against the game's number; every mover has 3.9 m
over it. Smaller is possible but unproven: a gap of 10.8 m would keep 0.9 m over the real 10.2 and
clears every mover by 5 m; it needs the real boxes to prove (the Span's own D1 and D2 played by the
directed script), because no test can stand up an arena.

## 2. The Span's place (map metres, the yard's frame; the wall faces +z)

Wall near the yard, from `wall.rs`: run 3 (-34,-40) to (14,-50) top 31; run 4 (14,-50) to (62,-48)
top 24; run 5 (62,-48) to (105,-55) top 27. Towers: x -9 (34 m), 36 round (31 m), 80 broken (25 m,
stumps 31/28). Buttresses x -28, 5, 21, 53, 66, 97. The gate x -69..-55 (15 m high). The yard is x
-31..31, z -16..16, fence 1.2 m (open at the west end), the NE tower at (21.5-25.4, 10-15.5).

Sight: the arrival (-62, 24) faces north at the gate; the wall is 64 m off and the lit way runs west
and south-west along the road (`land::BED`, `TO_SADDLE`, `way.rs`). At a 40 degree half-field the
arrival sees the wall only from x -116 to -8. **The Span stands at x -4..54, z -26 (centre): 49 to
72 degrees off the arrival's look, to its right, behind the fire's tents**; the mainline turns the
other way. From the yard's start (-23, 0) looking east it is 31 degrees to the left, in front of the
wall that "leans over your left shoulder": it is seen from the run, not from the road. No light, no
lantern and no tall banner of the way's colours on it (the lit way is stakes or lozenges, amber).
Ground there is the LEVEL pad (to x 33) and field (beyond), with soft mounds (14,-25), (28,-28),
(42,-27) of +1 m at most and dips of 0.5 m at (-2,-28): the deck heights below are absolute, footed
at -3 m like `wall.rs` does, so the land never shows a gap.

## 3. The layout (centimetres; z -2800..-2400 unless said; 18 boxes + 2 rows)

A free-standing stone viaduct, running east. Everything the player stands on is a ledge that can be
grabbed; every step is within one held jump (3.9 m) with 1.5 m to spare.

| Box | x | top y | note |
| --- | --- | --- | --- |
| S1 (first block) | -400..0 | 230 | fallen capital; jumped onto from the floor |
| S2 | 0..400 | 460 | +2.3 |
| D1 deck | 400..1540 | 700 | +2.4; 11.4 m long, 4 m wide: run-up room and the trainees' lane |
| D1 lip | 1540..1600 | slab y 540..700 | slab **1.6 m thick** (under WallFaceHigh 1.7), over a **comb**: four piers 50 cm wide at 120 cm pitch, x 1540..1600, y -300..540 |
| **the gap** | 1600..2800 | none | **12.0 m, floor below** (was 9.0: section 1b) |
| D2 lip | 2800..2860 | slab y 740..900 | same slab and comb: piers x 2800..2860, y -300..740 |
| D2 deck | 2860..4000 | 900 | **+2.0 over D1**; the far top is 9.0 m over the floor |
| pad | 4000..4600, z -3000..-2200 | 900 | the reward: a broad place to stand and see (section 5) |
| E1, E2 | 4600..5000, 5000..5400 | 620, 330 | the way down, east; rises 2.8, 2.9, 3.3 |

Why these numbers (from section 1):
- **Gap 12.0 m at +2.0 m** (was 9.0, section 1b). The directed Recruit is caught at 10.2 m in the game
  (10.9 in the generous replay, 11.1 with the hands' reach): it falls short by **0.9 m at the bound,
  1.8 m in the game**. Every mover's taught move clears 15.9 m from the yard's 3 m top, so 12.0 has 3.9 m
  to spare (Champion spear jump, Elementalist updraft, Dual light click, Blood rising rend, Reaver fan and
  blades). The plain dodged jumps of the Dual mage and the Elementalist (10.0, 9.4) no longer cross: every
  class needs its move, the Recruit cannot find one. The Reaver is not the limiting class.
- **Far top 9.0 m over the floor** (L13: "nine for a wall with no run-up"): the Recruit's standing
  catch is 6.0, so the far deck cannot be grabbed from the floor; the deck and its approach have
  no tall neighbour for 19 m (the wall is 22-26 m off, and a drop from its 12-23 m reach needs more
  than 11 m of lateral, which the gap table gives only from above 8 m down).
- **The comb and the thin slab are the anti-ricochet.** Two facing faces 12 m apart are climbed by
  wall jumps, so the gap's two faces must not be walls: a face needs three probes 0.4 m apart each
  covered 1.7 m high (`Terrain::wall_face`). A 1.6 m slab over 50 cm piers is never three probes
  high, and a body (r 0.5) cannot enter a 70 cm slot. Tested (`span_gap.rs`): a plain face is a wall, the comb never is.
- **Fall**: from D1 (7.0) to the floor (worst +1.0 mound, -0.5 dip) is at most 7.5 m, inside the 9 m
  free fall. The fallen Recruit stands in the open trench (no walls along it), **walks out sideways
  and back to S1 in about 8 s** (S1 is 15 m from the trench's middle): the catch is the floor and the
  quick way back is the way it came. Nothing is built to catch it, which is the lesson ("costs little
  to fail and shows how little before you try", L8). Falls from D2 to the floor are 9.0+: they cost
  a little, and E1/E2 is the way down.
- **Boxes**: the camp map has no box cap (`MAX_SOLIDS` binds arenas fought on alone); 18 extra rows
  in `harrow::plan().extras`, tables in a new `harrow/span.rs` with a `Kind::Span` piece (deck,
  pier, slab) for `game::camp_things` to draw as arches. `fightspace` does not list the yard (it
  measures versus stages); the yardstick here is J = 3.9 m: every step is 2.3-2.4 m.
- Placement clears `trees.rs` (187 trees, check the table against the boxes: `tests/spawns.rs`
  style) and the mounds; the fence is 9 m south.

## 4. The trainees, and the response

Five hunters, `class::MOVERS` order, **pictures only** like the summit's and the camp's five
(`harrow::camp::HUNTERS`, drawn from a table by `game::camp`: `pose(i, frame, head)`). Not fighters,
not solids: the Recruit walks through them; they keep to the deck's south lane (z -2700..-2600).
New table `harrow::span::TRAINEES` and a pure `fn trainee(i, frame) -> (x, z, y, Step)`: **a function
of the frame number and nothing else**, so not in the snapshot and not in `shift` (the drift rule,
`sim::drift`). A cycle of 1800 frames each, offset 360 frames apart: climb S1, S2, D1 (120) -> walk to
the lip (180) -> stand, shoulders set (60) -> the class's own crossing, drawn as its arc and its
pose (Champion: spear thrust and a long leap; Reaver: a blade thrown, a blur to the lip, a leap,
a fan; Elementalist: a hand down, a column of dust, up and over; Blood: arm out, a hooked pull;
Dual: a hand out, a tether, a tuck) (90-150) -> rest on the pad, looking at the wall (400) -> E1, E2
and the floor (120) -> walk back under the span (780). Only motion and pose, no text, no sound but
footfalls (the sound crate reads the floor).

**The response** (`fn response(i, frame, recruit: Option<V3>) -> Gesture`, pure of the same inputs):
a Recruit **on D1 within 3 m of the lip** makes the nearest trainee on D2 (or at the lip) turn
square to them and **beckon with a raised hand, held while the Recruit stays** (no counter: the state
is the position); a trainee that runs past a Recruit on D1 toward the lip turns its head to them as it
passes and gives one short nod. A Recruit elsewhere gets nothing. Never a line of text. Draw this in
`game::camp` from the same table; the sim owns the numbers so a test can read them.

## 5. The lure, the reward, the mainline

- **Lure:** what the yard's runner sees over the left shoulder: a line of stone in front of the
  wall, hunters crossing it and landing on a far pad with a torn pennant (warm red, not the way's
  amber) on a pole 5 m over the pad. Movement is the lure; nothing is lit.
- **Reward (L11):** the view, and the company. The pad is 9 m up with the camp, the yard, the road
  and the wall's face all in frame; the trainees rest there facing the wall. No item, no creature, no
  number (no pad). A later owner decision could hang a mark on the pad for a Recruit that has the
  class; not here.
- **Mainline:** the lit stakes run from the road west to the saddle, away from the Span by 100 m and
  behind the arriving player's right shoulder; the Span is optional and does not stand in the way from
  the road to the fire, the teacher (-27.5, -8.5), the yard, or the hunters' marks.

## 6. Test plan

New `crates/hunt/tests/span.rs` (hunt, not sim, because the class scripts live in `hunt::course_plans`)
and `crates/sim/tests/harrow_span.rs`. Run with `./scripts/test-all.py -p sim --only harrow_span`,
`-p hunt --only span`.
1. **`every_mover_crosses_the_span`**: loop `MOVERS`. Walk the stair from the floor (S1, S2, D1),
   then the class's move on the real map: Champion Space+right+W; Reaver send-dash-jump-fan; Elementalist
   updraft; Blood cast-and-zip; Dual chain ride. Assert standing on D2/pad within 600 frames, no fall
   damage, and print the margin (the furthest the plain-jump family gets for that class).
2. **`the_recruit_cannot_cross`**: family of about 20,000 runs, every frame of each held and ended
   recorded: takeoff offset along the lip (0..60 cm in 5 cm), heading (+-20 degrees), held jump 1..60
   frames, run-up 0..15 m, air-dodge at every frame 1..60, a second Space press at each frame, the
   spear stroke in the air, stick steered into either face. Never stands on D2 or the pad. Must print
   the closest it got (the margin, expected 0.9 m or more against the bound, 1.8 m in the game).
3. **`a_flail_from_the_trench_and_the_stair_never_tops_d2`**: the ricochet and the wall jump: 300
   seeds of 900 random frames from the floor under the gap, from S1, S2, D1's lip and from the face
   of D2's deck, 5 s of each side. Never on D2/pad (the existing `flail`, `tests/harrow.rs`).
4. **`the_fall_costs_nothing_and_the_way_back_is_short`**: jump from the lip, assert health
   unchanged, then walk back to S1 in under 15 s (`walk` in `tests/harrow.rs`).
5. **`every_edge_of_the_stair_is_caught`**: the ledge test pattern of `course_ledges.rs` over the
   new boxes (every edge grabbed or stood on). Wall jump: the only faces 0.8 m wide and 1.7 m tall
   are the deck sides, not the gap's (assert with `Terrain::wall_face` along both gap faces).
6. The existing `tests/harrow.rs`: `every_mover_walks_the_camp`, `nobody_gets_out_over_the_ridges`,
   `the_top_of_the_wall_is_nobodys`, `every_landing_is_walked_away_from`; `tests/spawns.rs` for the
   trees; `cargo run -p view --example camcheck` at S1, the lip and the pad (L3, L10); the
   arrival's first frame picture to show the Span is not in it; the yard-run picture to show it is;
   `hunt/tests/courses.rs` stays green (the yard's own tops are untouched).
7. The hunter's own check (the owner's "blind" tester perspective): a screen-only tester in the yard
   told nothing, 10 minutes: do they see the hunters, try the climb, and fall short safely?
   ([playtest guidance](../../context/operations/affinities.md)). Done last.

Standards (D6): L2 (the goal seen before reached), L3, L5 (S1 is clear), L8 (short, off the main
way, cheap to fail), L9 (it all collides as it looks), L10, L11 (view), L12 (the stair with the shared
moves; the gap is the owner-instructed exception, dropped by instruction: "not allow them to reach
without their class advancement"), L13 (declares its crossing, held by test 2 and 3); D1-D5 as a
staged delivery, D3's play check and D4 (load it) after test 6.

## 7. If the coordinator keeps the wall

Needed and not free: (a) measure the directed reach first (the flail's 12-23 m is a floor, not a
ceiling); (b) the far end at 25+ m, which is above run 4's own top (24 m), so run 3 (31 m) or run 5
(27 m) only; (c) a comb and thin slab for the same reason as above; (d) remove or move features:
the bay between buttress x -28 and tower x -9 is 8 m wide, so a 12 m gap needs the tower's flank to
move; (e) the arrival sees x -116..-8, so only x >= 0 stays out of the first frame, and there the
buttresses are 13-16 m apart; (f) it makes a Recruit who climbs the buttress stair to 17 m the
neighbour of the far end (drop reach 8.4-11 m): the Recruit can reach it from above. Not recommended.

## 8. The Recruit's course set (step B)

**`first_cuts` and `up` BUILT 2027-01-02** (seven targets, not five, and five for `up`: see [courses](../../context/first-hour/courses.md); `hops` not built, by the lean to two courses). The text below is the plan as proposed.

Today `targets::has_lesson` is false for a Recruit (`COURSES.iter().any(|c| c.class == class)`,
`crates/sim/src/targets.rs:92`), so the teacher offers nothing and `guidance.rs` (lines 154, 312) shows
no prompt. Propose **three** courses, basic-four style (the champion's `sword` at
`crates/sim/src/targetcourses.rs:195` is the shape to copy), `class: Class::Recruit`, start
(-2700, 0), medal and time on the board as the only reward (`Course::medal_times`: gold is the
scripted time, silver 125%, bronze 150%), no abilities (nothing is withheld to teach; the Recruit has
none). "Walking must be clearly slower; never out and back; not one straight line; finish with
walking, jumping and attacking" (owner, docs/context/first-hour/courses.md).
1. **`first_cuts`** (walk and the stroke): five targets, a turn each way, one on the 1.5 m top.
2. **`hops`** (jump): targets on the 1.5 m and 3 m tops and one struck in the air (`Use::Air`), one
   wrong one to leave be; the 5 m top is a catch (Recruit can: 5.7 m caught) and is not required.
3. **`up`** (ends at the Span's start): a line crossing the yard north over the fence (1.2 m, one
   jump) to S1 and S2, the last target on S2's top at (200, 460, -2600) in yard centimetres: the
   course ends at the foot of the Span, and the yard's fence and the trainees' path are the only
   invitation.
Files and functions: the table rows in `crates/sim/src/targetcourses.rs` (`COURSES`, with `one`,
`of_wave`, `mending`, and the `Mark`s at the file's top); the scripts in a new
`crates/hunt/src/course_plans/recruit.rs`, registered in `course_plans.rs` (`gestures`, `script`);
`measured` set from `cargo run --release -p hunt --bin targets`; `hunt/tests/courses.rs` (every course
finished, hunter's time follows), `hunt/tests/hints.rs`, `hunt/tests/withheld.rs`, `sim/tests/targets.rs`
(a hint for a target that can be next, no fall line under a checkpoint), `sim/tests/teacher_course.rs`
(entry and return for a Recruit), `sim/tests/first_job.rs`. Course records key on the slug
(`game/src/records.rs`): nothing to change. **Which click is the Recruit's one stroke** (`moves::recruit`,
`moves.rs:1123`, one stroke per weapon, the camp gives the spear) decides the `Mark`: read it first.

## 9. What I am unsure of, and the cost

- ~~The Reaver's crossing at +2 m~~ measured: she crosses 15.9 m in the yard with the fan and the
  blades; no longer open (section 1b). The open one is the Recruit's real reach on the real boxes
  (10.2 m estimated from the yard's screen; needs the Span built to pin it).
- The comb against the ricochet: `wall_face` says no wall anywhere along either lip
  (`span_gap.rs`); the flail on the real boxes (section 6, test 3) is still to be run.
- Whether a directed Recruit (not a flail) finds a route to D2 by the wall's 12-23 m reach and the
  drop; the 19 m distance is from the gap table, not run.
- The Blood mage's zip and the Dual mage's chain ride on a lip with no target (they cast at a
  target in the courses; `aim::` gives the far top's face to the scythe, to be checked).
- Fall damage exactly at the 9 m free line for a jump off D2 (the fall starts from where a push up
  restarts it). Nothing here relies on it: D2's side is not the way down.
- Whether three Recruit courses are too much content (owner: no padding). The cheapest honest set is
  `up` alone plus `first_cuts`.

Cost, builder-hours: Span table, boxes, tests 1-6 on the map 14; Reaver crossing and the class
scripts 8; trainees and response in `sim::harrow::span` and `game::camp` 8; ricochet and bypass
tuning 6; pictures, camcheck, standards report, index 4; **about 40 h**. The Recruit courses: three
tables and scripts 9, the hunt and teacher tests 6, pictures 3; **about 18 h**. Decide section 0
before either starts.

## 10. What was built (stage 1, 2027-01-02), and where it differs from sections 3 and 8

The Span is `crates/sim/src/harrow/span.rs` (23 boxes, `Kind::Span`, `SpanSlab`, `SpanPier`, put into the camp's plan
after the camp and before the trees), drawn by `crates/game/src/camp_span.rs` (old dressed stone in small courses, a
block fallen out here and there as a recess behind the face, moss low and along the tops; hooked in
`arenas::solid_mesh` ahead of `camp_things::mesh`). `tests/harrow_span.rs` plays it. Differences from section 3:

- **The way down is a drop, not E1/E2.** A stair of 2.8, 2.9 and 3.3 m is climbed *up* by a Recruit as easily as
  down, and it reached the pad. The pad is left by one low block (`DESCENT`, top 2.0 m, 7.0 m under the pad: inside the
  9 m free fall, past what a standing catch holds).
- **The pad's east end is a third comb.** Measured: a plain 7 m face (the pad over the descent block) was climbed from
  below by a jump, a wall jump and a catch (`a_directed_recruit_cannot_climb...`: 180 of 800 tries before the comb, 0
  after). The comb (six piers, 80 cm between) is not a wall face, and a 7 m grab is out of reach.
- The four piers of a lip fill its width (67 cm slots, not 70; the plan's pitch of 120 left the fourth 10 cm outside).
- **Pad** 7 m wide (z -30 to -23 m), not the deck's 4 m.
- **The Blood mage's taught crossing is the zip**, not a scripted arc: cast the scythe (right button held) at the far top
  from the lip, tap the left button. A script of the air off the lip (the yard's) crosses only at the edge (12.0 m) and
  at fixed frames; the zip crosses from 13 m and from 15 m (`zip` in the test). The Reaver and the Dual mage cross from
  15.9 m (3.9 m of margin), the Champion and the Elementalist from 16.2 m or more.
- The measured margin of the Recruit on the real boxes: 1,400 scripts (bare hands and spear, a swing at every second
  frame from 26 to 50, an air-dodge every third from 50 to 75 or none, five takeoff offsets) and 540 random flails of
  15 s: none across, none caught. The farthest reach meets the far face with the feet **4.2 m (423 cm) over the floor,
  2.5 m under the catch** (the hands hold a lip from 6.7 m), so the gap is not close, though 12.0 m in the air is not
  far from what the body covers (its centre reaches the far face at 11.5 m: it arrives too low).
- A body can **hang from a pier's top** under the far slab (the slab over it, nowhere to climb): not a catch of the
  deck. The test counts a hold only with the hands at the deck's top.

`up` (section 8, the last course): five targets, 637 frames (10.6 s) the hunter's bare run, 548 with the spear, ending
on the second block. Which course a Recruit takes is the class's own two words, Next and Previous (`hear_the_yard`), read
in the order of `COURSES`: `first_cuts` first, then `up`. Nothing new to pick from.
