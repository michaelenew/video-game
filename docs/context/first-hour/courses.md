# Challenge courses (timed target breaking)

Short timed courses of targets, per class, run at the camp under the city wall. A target can ask for a
particular click or use of it. Best time and medals are kept. BUILT with
[33 courses](../../../crates/sim/src/targetcourses.rs).

## Seeing a blow that did not count

**BUILT**, 2026-12-31. [Fresh visits](../creatures/crossing-review.md#fresh-visits)
left a wrong move hard to distinguish from a miss. In the existing play
observer, a hammer at 5.9 m produced a swing. At 1.5 m it added a wooden
knock but gave no visible reaction in the report. The sword took one of
three blows. Reproduce with [the command test](../../../crates/play/tests/step_up.rs)
`the_practice_board_distinguishes_a_miss_a_knock_and_a_counted_blow`.

In `--course trial`, tap middle at the start. Walk straight for about 0.6 s,
stop, tap middle again, then left after recovery. In the 800×450 replay of
the command test, the hunter and companion hid the requested button at
592 and through the knock at 626. The first version rolled in place.
[The revised face](../../../crates/game/src/targets.rs) swings out to the right
on an isolated post. Its wooden bullseye stays where the next blow counts.
Close groups keep the roll to avoid crossing neighbouring boards.

The hammer contacted by 616 and was still recovering at 644. A buffered
cut pressed at 645 counted at 654. The plate returns in 24 ticks. Another
attack can already be in flight, so [a counted hit](../../../crates/sim/src/targets.rs)
clears the shake immediately. [Six isolated tests](../../../crates/look/src/targets.rs)
passed, including the swing clearance estimate and return. In the native replay
at `854d1cff0` the left button cleared the companion at 622 and 628,
roughly 30 pixels right of centre. It returned by 642, before the next
sword hit. The target was still hard to see before contact. Check whether
a fresh player reads the movement as a correction or a second target.
Keep the close groups in that check.

## Available moves in practice

[First job](../intent/first-job.md) governs both the timed courses and the
separate [tutorial halls](../../../crates/sim/src/tutorial/mod.rs). Course
glyphs describe core clicks, movement and timing. The hall coach and the
physical rooms both follow each class's `ROOMS` selection. The larger
`LESSONS` table keeps drills for future grants. A withheld power must never
be taught, required for progress or offered as a shortcut. Check class
introductions as well as tasks and keys. In a mixed lesson keep the usable
parts, including the dash to a shadow and the dodge through a stone.
[Hall tests](../../../crates/sim/tests/tutorial.rs) check active text and
exercise inputs against the dummy.

## Story entry at Harrowgate

The free arrival now has an optional course route at the teacher: when the
first hunt is laid, `X` within the teacher's marked spot starts the first
course for the chosen class. On that class's first course, `Shift+X` returns
to Harrowgate. From a later course it steps back one. The key row keeps
showing the number of steps home even after the last target breaks.
`X` wraps from last to first. The first hunt pauses during practice and
resumes on return. The [prose controls](../code/play.md) and the key row
share `steps_to_camp`. Clearing the fence leaves the course active.
The contextual prompt and keys are in `crates/game/src/course_hud.rs`, with
the existing course-word handling in `crates/sim/src/targets.rs`. This route
is gated to the first-hour Harrowgate story, so standalone course cycling is
unchanged. `crates/sim/tests/teacher_course.rs` covers entry, return and the
standalone control.

## Before writing a brief

- [dictionary.md](../../world/first-hour/courses/dictionary.md): fixed meanings of click, ability, script, walker, good time, hunter's time, and four builds the owner rejected. Every course brief uses these words.
- Method, "script first": write a fast run in the class's own moves, run it in the empty yard, put each target where a blow of the script lands, film it. Never fit a script to targets and never search target orders (owner: "a known fast script around which the targets are placed").
- Owner's rules (from coordinator, recorded in docs/context/intent.md, 2026-12-26 and 27): walking must be clearly slower; never out and back; not one straight line; courses 1-4 finish with walking, jumping and attacking; the fifth and hard ones may need class movement and must show how; no ability in basic courses (the Champion's Rush is an ability); held clicks are clicks; leave the Dual mage's both-buttons click off; a short static course is not excused by cooldowns.
- How a course is judged (sections, send-backs; proposals): `docs/world/first-hour/courses-method.md` exists only ON BRANCH `origin/claude/world-systems-firsthour`, although `crates/sim/src/targets.rs` names it.

## What exists on the working line

| Class | Basic four (slugs) | Fifth and hard |
| --- | --- | --- |
| Champion | `sword`, `hammer`, `spear`, `together` | `trial`, `crossing`, `finisher` |
| Shadow Reaver | `reave`, `tumble`, `shadow`, `mark_and_cut` | `gauntlet`, `tower`, `dash_jump` |
| Dual mage | `dark`, `light`, `chain`, `both_hands` | `span`, `chain_jump` |
| Elementalist | `stone`, `fire`, `wind`, `wildfire` | `ride`, `structure` |
| Blood mage | `claw`, `spike`, `scythe`, `bleed_and_spike` | `climb`, `zip` |
| Recruit | `first_cuts`, `up` (both BUILT 2027-01-02; `hops` not built, [camp-shelf](../../design/plans/camp-shelf.md)) | none |

- The fifth courses and the five mechanic courses are on the line (merged 2026-12-28; each has a film in [docs/world/first-hour/courses/](../../world/first-hour/courses)):
  - The fifth course of four classes, with movement hints: `ride` (Elementalist: updraft up a 3 m top, then across a 12 m gap to a 5 m top), `climb` (Blood mage: the rising spike, reap and scythe cast), `tower` (Reaver: drive, tumble, whirl, dive, shadow dash), `span` (Dual mage: hops and the chain ride). The plain walker cannot finish the first three (a mark it cannot make, such as an updraft or a drive); it does finish `span`, in about 32 s and seven send-backs against a good 10.7 s, which the owner's word ("some moderate challenge to complete it at all") was ruled to cover. The fall rule alone does not stop a walker on a ranged class's course, since her blows reach the target from the floor: the gate is a takeoff mark or a clock.
  - Five courses that each require one named mechanic, not the walker's moves or the test runner `Skill::Able`'s: `dash_jump` (Reaver: a clock only the jump as she arrives at her shadow beats; good 6.66 s), `structure` (Elementalist, REBUILT 2026-12-28: the double stone jump lands her on a tower 28 m up in the yard's NE corner, and a broad target there is struck by fire laid from the air; good 2.86 s; see the next bullet), `finisher` (Champion: a new mark `Use::Third`, a held third link; good 8.05 s; the spear is thrown standing, 12 m from the post, and flies to it), `zip` (Blood mage: a 12 m gap crossed by the scythe's chain; a fall rule keeps her on the top; good 4.60 s), `chain_jump` (Dual mage: a post hung 7 m up and 27 m out, reached by the jump off the ride; good 5.71 s).
  - `structure`, measured on the real sim (`crates/hunt/tests/structure_top.rs`): apex of a plain jump 5.0 m, the updraft 9.5 m (with a run 9.5), a ball then a jump 5.0, the best single stone jump 25.9 m (one timing in forty), the double 44.3 m best (42.6 at the next timing; 45 of 560 timings of the second stone land on the top). So the top is 28 m, not the 50 m first asked: no double reaches 50. Margin: 2.1 m over the best single stone, 14 m under the double's best. A stone, Raise or Fissure placed from the floor settles onto the top of any box within 6 m horizontally however high, and a gale reaches 32 m, so a stone or gale mark was struck from the floor; the target's mark is the fire carpet laid from the air (middle click while jumping), which no floor blow can make. One yard box (10 of 64). No fall rule: a failed ascent leaves her on the floor at the start, which is where a send-back would put her.
  - The window of the jump off the ride: a press counts while the disk is within 5 m (6 frames of a 50 m/s haul; seven states of the haul counter), the rule `dual::jump_window_open` that the jump itself banks by; the speed kept is 80%. The hint's Space key (`Glyph::Window`, drawn by `course_hint.rs`) is a filled cap: dim grey, pale cream from 12 frames before the ride's end, and solid gold with dark lettering and a thick border while a press counts (stills `chain_jump_tile_dark/ready/bright.png`); `crates/hunt/tests/window.rs` holds the bright frames equal to the counting ones. A press outside the window is a plain jump.
  - An idea, not built (owner): a line of four targets that can all be hit from the top of a structure jump, perhaps as part of the fastest course.
  - Withheld-move test: `crates/hunt/tests/withheld.rs` plays each of the five courses' own script with its taught input taken out: `chain_jump` Space on the ride, `structure` the stones, `finisher` the hold on the third link, `zip` the left tap (all hard: never finished in 1500 frames), `dash_jump` Space as she arrives (a clock: the part's 110-frame clock sends her back). 
  - The panel prints a part's line once: while the hint bar is showing a move, the panel keeps to the line's "If you ..." sentence (`course_hint::Bar`, `course_hud::consequence`); stills of six courses in the films folder, `panel_once_*.jpg`.
  - What a failed part says is one table, `sim::targets::SAYS_AFTER` / `says_after(slug, part, why)` (2026-12-28): a fall line per part naming that class's own move (held by `a_fall_says_its_own_classs_move` in `crates/sim/tests/targets.rs`), the dash jump's slow line naming the jump, and the structure jump's line, which has no send-back: `course_hud` shows it for a second after she lands from a stone ride (message only, no rule). Stills `message_*.jpg` in the films folder. Add a part's line to that table; the default is generic.
- ON BRANCH `origin/claude/world-picture` (commit `d3254599`): three more target marks (burning, on the beat, never strike), not gated or merged.
- The Bulwark has none.
- **The Recruit's `first_cuts`** (BUILT 2027-01-02, builder, `claude/camp-advancement`): seven targets, left click only (the Recruit's one stroke: bare, the wreck's spear or a maul all count, `targets::mark_of`), no ability. Walk to A; jump over the 1.5 m top's face and strike B on it in the air; walk C and X; jump and strike D hung 5.0 m up (the spear's floor reach ends at 4.85 m: 4.8 is struck, 4.9 is not, so this is the lowest it can hang; bare hands and maul 3.25; a jump reaches past 6 m; **lowered from 5.2 on 2027-01-02** after two of four blind Recruits never reached them, and the gain is small: a held jump standing 38 to 45 % of the window for the spear, a tapped one 24 %, the maul's tap 0 and none walking in, `tests/first_cuts.rs`; tops under them were tried and dropped, they stand in the lanes of eight other courses' scripts; the course's line now says how, "hold jump, then click in the air"); walk E; jump for F, hung too. Script (spear) **12.7 s** (764 frames, `measured`, held by `crates/sim/tests/first_cuts.rs`), bare hands 12.5 s, maul 15.4 s on their own timings; a plain first try 14.4 s (1.13x: silver); a walker who never jumps **cannot pass B** (the top's face stops a blow from the floor). So the Recruit's gap between fast and plain is not the dictionary's 2x: it has one speed (7 m/s, the dodge's burst a few percent) and a blow costs it 16 frames of slowed walking on the floor and none in the air; the walker is held by the jump instead. The first-timer's 45 to 75 s is a guess, not measured. X at the teacher starts it (Recruit and class alike: `targets::has_lesson`), Shift+X returns; the captain's prompt and the blue marker now appear for a Recruit. Pictures (player camera, full size): [from the through road](../../world/first-hour/courses/first_cuts_start.jpg), [at the captain, with the prompt](../../world/first-hour/courses/first_cuts_prompt.jpg), [first frame](../../world/first-hour/courses/first_cuts_first_frame.jpg), [mid-course](../../world/first-hour/courses/first_cuts_mid.jpg). **Honest reading: the start is not plain from the road** (the captain is a small figure at a board with a small blue ring, and **no target of the course exists until X stands it** (`World::stand_course`), so none can be made visible from the road by placing it: moving target A into view is void; [first_cuts_mouth.jpg](../../world/first-hour/courses/first_cuts_mouth.jpg), from the yard's mouth, shows an empty yard); it is plain only at his feet, where `X  Train with the captain` shows within 2 m, and that words a lesson, not a timed course. Not built, and no existing form stands in for it (a static practice target needs a drawn form and a sim record: the superseded practice post in [streams](../streams.md)): left to the owner. **Hunt's good runner plays the course's own script** (2027-01-02: `sim::targetcourses::FIRST_CUTS_SPEAR/BARE/MAUL`, one table read by `tests/first_cuts.rs` and by `hunt::course::Runner::first_cuts`, bare hands; `the_good_runner_finishes_every_course_the_same_every_time` passes).
- **The Recruit's `up`** (BUILT 2027-01-02, `claude/camp-advancement`; the course that ends at the Span's stair, `sim::harrow::span`): five targets, left click only. Walk to A (south of the yard) and B (north-east), **jump the 1.2 m fence** at the yard's north side and strike C in the air on the road beyond, then jump onto the Span's first block (2.3 m) and strike D in the air, then its second (4.6 m) and strike E. It ends at the foot of the Span, in front of the decks it cannot cross (the gap is not asked: nothing tells him). Spear 9.1 s (548 frames), bare hands 10.6 s (637 frames, `measured`, the hunter's own run), maul 12 s; a walker is held at the fence. One table of cuts (`sim::targetcourses::UP_SPEAR/BARE/MAUL`) read by `tests/recruit_up.rs` and by `hunt::course::Runner::first_cuts`, which now plays any Recruit course with `targetcourses::recruit_cuts`. **Which of the two a Recruit runs** is the one mechanism every class with several courses has: X at the captain starts the first, the next-course word (X again, in a lesson) the next, wrapping; the previous word goes back, and from the first goes to the camp (`tests/teacher_course.rs`). No menu. **Trap** (cost an hour, 2027-01-02): `World::yard([class], n)` seats the *course's* class, whatever class is passed, so a test of a mover on the camp's map passes that class's own course number (`harrow_span.rs`: `course_of`); a first test that used course 0 for every class was five Champions.
- Hints (BUILT on the line): a movement hint is a `Section.hints` entry (`Hint`, `Until`); a blow's hint is read from its target's mark with no entry. The bar shows one hint at a time, the one for the next target in the table's order (`Course::next_target`) and none if that target needs none; `crates/sim/tests/targets.rs` (`a_hint_is_for_a_target_that_can_be_next`) holds every hint to a target that can be the next. Words: "+" means together, "then" one after the other. Open: where the bar sits (it overlaps the fighter in some frames; awaiting the owner).
- Films and stills of every run: [docs/world/first-hour/courses/](../../world/first-hour/courses).

- Which courses the beginner falls into a pit on (only `crossing`, `span`, `zip`, `chain_jump`, none basic; gaps 11.7 to 12.1 m against a 6.3 to 8.7 m jump): [course-gaps-2026-12-28](../../world/ops/course-gaps-2026-12-28.md).

- What the old class tutorials taught that no course teaches yet, per class, and the owner's five named mechanics against the courses: [course-coverage.md](course-coverage.md).

## Run and measure

- Play one: `cargo run --release -p game -- --course sword` (web `?course=sword`), or "Courses" on the main menu.
- Scripted times (good, hunter's, beginner): `cargo run --release -p hunt --bin targets`; `-- --trace 1` follows one; `-- --save DIR` writes replays for `--replay`.
- Tests: `crates/hunt/tests/courses.rs` (the runner finishes every course and the hunter's time still follows it; a test-only runner `Skill::Able` finishes all basic courses; no good run is ever sent back), `crates/hunt/tests/hints.rs` (every hint is a move the script presses), `crates/sim/tests/targets.rs` (including that no part's checkpoint stands below its own fall line, which would send her back every frame).

## Where the code is

| What | Where |
| --- | --- |
| Course tables, targets, marks, hints | `crates/sim/src/targetcourses.rs` (`COURSES`, about line 201; `bare_hints`) |
| What a course does: blows, sections, failing | `crates/sim/src/targets.rs` (`Course`, `Section`, `Fail`, `struck`, `section_failed`) |
| Medals | `targets.rs` `Course::medal_times`: gold is the scripted time (`measured`), silver 125%, bronze 150%, bronze also being the "hunter's time" shown |
| The scripted runner and per-class scripts | `crates/hunt/src/course.rs`, `crates/hunt/src/course_plans.rs` and `course_plans/<class>.rs` |
| Clock, medal disc, end line | `crates/game/src/course_hud.rs` |
| Move hints with mouse and key caps (a key lit only in a ride's last frames: `Glyph::Window`) | `crates/game/src/course_hint.rs` |
| Time-limit bars over targets | `crates/game/src/course_signs.rs` |
| Target faces | `crates/game/src/targets.rs`, `crates/look/src/targets.rs` |
| Best times saved | `crates/game/src/records.rs` (a file, or local storage on the page) |
| The yard and camp | `crates/sim/src/arena/yard.rs`, `crates/sim/src/harrow/`; drawn by `crates/game/src/camp_wall.rs`, `camp_grass.rs`, `camp_things.rs` |

## Traps

- A target is a small body (`sim::critter`), so every move already strikes it; do not teach a move about targets.
- `measured` in the table is the good runner's frames and is held by a test: move a target and it must be re-measured.
- A blind tester tool cannot judge courses for fun; the owner asked for gameplay the owner can try.
- Known faults from 2026-12-26/27 offers: small target faces at 20 m read by colour more than by the lit button; camp wrongness listed in [status/coordinator.md](../../world/status/coordinator.md) (grep "camp under the wall").

## Reading the trial in motion

A fresh viewer compared frames 588–682 of the same straight approach
at `04ab5fb5d` and `854d1cff0`. In the latter the orange plate came clear
of the hunter. They identified the left button and the failed hammer blow
but relied on the contextual line to explain why. They heard a dull knock
and a bright chime and saw the sword succeed in both takes. This was a
clip comparison. Keep the [fresh visit](../operations/observed.md) with
free movement and a choice of courses as a separate test.
