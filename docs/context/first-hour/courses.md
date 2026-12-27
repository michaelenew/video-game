# Challenge courses (timed target breaking)

Short timed courses of targets, per class, run at the camp under the city wall. A target can ask for a
particular click or use of it. Best time and medals are kept. BUILT on the working line (2026-12-27);
nobody has played one by hand. 23 courses on the line; four more on a branch.

## Before writing a brief

- [dictionary.md](../../world/first-hour/courses/dictionary.md): fixed meanings of click, ability, script, walker, good time, hunter's time, and four builds the owner rejected. Every course brief uses these words.
- Method, "script first": write a fast run in the class's own moves, run it in the empty yard, put each target where a blow of the script lands, film it. Never fit a script to targets and never search target orders (owner: "a known fast script around which the targets are placed").
- Owner's rules (from coordinator, recorded in docs/context/intent.md, 2026-12-26 and 27): walking must be clearly slower; never out and back; not one straight line; courses 1-4 finish with walking, jumping and attacking; the fifth and hard ones may need class movement and must show how; no ability in basic courses (the Champion's Rush is an ability); held clicks are clicks; leave the Dual mage's both-buttons click off; a short static course is not excused by cooldowns.
- How a course is judged (sections, send-backs; proposals): `docs/world/first-hour/courses-method.md` exists only ON BRANCH `origin/claude/world-systems-firsthour`, although `crates/sim/src/targets.rs` names it.

## What exists on the working line

| Class | Basic four (slugs) | Fifth and hard |
| --- | --- | --- |
| Champion | `sword`, `hammer`, `spear`, `together` | `trial` (time limit per part), `crossing` (fall sends you back) |
| Shadow Reaver | `reave`, `tumble`, `shadow`, `mark_and_cut` | `gauntlet` (three parts) |
| Dual mage | `dark`, `light`, `chain`, `both_hands` | none on the line |
| Elementalist | `stone`, `fire`, `wind`, `wildfire` | none on the line |
| Blood mage | `claw`, `spike`, `scythe`, `bleed_and_spike` | none on the line |

- ON BRANCH `origin/claude/world-systems-fifths` (2026-12-27, offered, not merged): the fifth course of four classes, each with a film and movement hints. `ride` (Elementalist: updraft up a 3 m top, then across a 12 m gap to a 5 m top), `climb` (Blood mage: the rising spike, reap and scythe cast), `tower` (Reaver: drive, tumble, whirl, dive, shadow dash), `span` (Dual mage: hops and the chain ride). The plain walker cannot finish the first three (a mark it cannot make, such as an updraft or a drive); it does finish `span`, in about 32 s and seven send-backs against a good 10.7 s, which the owner's word ("some moderate challenge to complete it at all") was ruled to cover. The fall rule alone does not stop a walker on a ranged class's course, since her blows reach the target from the floor: the gate is a takeoff mark.
- ON BRANCH `origin/claude/world-picture` (commit `d3254599`): three more target marks (burning, on the beat, never strike), not gated or merged.
- The Bulwark has none.
- Hints (BUILT on the line): a movement hint is a `Section.hints` entry (`Hint`, `Until`); a blow's hint is read from its target's mark with no entry. The bar shows one hint at a time, the one for the next target in the table's order (`Course::next_target`) and none if that target needs none; `crates/sim/tests/targets.rs` (`a_hint_is_for_a_target_that_can_be_next`) holds every hint to a target that can be the next. Words: "+" means together, "then" one after the other. Open: where the bar sits (it overlaps the fighter in some frames; awaiting the owner).
- Films and stills of every run: [docs/world/first-hour/courses/](../../world/first-hour/courses).

- What the old class tutorials taught that no course teaches yet, per class, and the owner's five named mechanics against the courses: [course-coverage.md](course-coverage.md).

## Run and measure

- Play one: `cargo run --release -p game -- --course sword` (web `?course=sword`), or "Courses" on the main menu.
- Scripted times (good, hunter's, beginner): `cargo run --release -p hunt --bin targets`; `-- --trace 1` follows one; `-- --save DIR` writes replays for `--replay`.
- Tests: `crates/hunt/tests/courses.rs` (the runner finishes every course and the hunter's time still follows it; a test-only runner `Skill::Able` finishes all basic courses; no good run is ever sent back), `crates/hunt/tests/hints.rs` (every hint is a move the script presses), `crates/sim/tests/targets.rs`.

## Where the code is

| What | Where |
| --- | --- |
| Course tables, targets, marks, hints | `crates/sim/src/targetcourses.rs` (`COURSES`, about line 201; `bare_hints`) |
| What a course does: blows, sections, failing | `crates/sim/src/targets.rs` (`Course`, `Section`, `Fail`, `struck`, `section_failed`) |
| Medals | `targets.rs` `Course::medal_times`: gold is the scripted time (`measured`), silver 125%, bronze 150%, bronze also being the "hunter's time" shown |
| The scripted runner and per-class scripts | `crates/hunt/src/course.rs`, `crates/hunt/src/course_plans.rs` and `course_plans/<class>.rs` |
| Clock, medal disc, end line | `crates/game/src/course_hud.rs` |
| Move hints with mouse and key caps | `crates/game/src/course_hint.rs` |
| Time-limit bars over targets | `crates/game/src/course_signs.rs` |
| Target faces | `crates/game/src/targets.rs`, `crates/look/src/targets.rs` |
| Best times saved | `crates/game/src/records.rs` (a file, or local storage on the page) |
| The yard and camp | `crates/sim/src/arena/yard.rs`, `crates/sim/src/harrow/`; drawn by `crates/game/src/camp_wall.rs`, `camp_grass.rs`, `camp_things.rs` |

## Traps

- A target is a small body (`sim::critter`), so every move already strikes it; do not teach a move about targets.
- `measured` in the table is the good runner's frames and is held by a test: move a target and it must be re-measured.
- A blind tester tool cannot judge courses for fun; the owner asked for gameplay the owner can try.
- Known faults from 2026-12-26/27 offers: small target faces at 20 m read by colour more than by the lit button; camp wrongness listed in [status/coordinator.md](../../world/status/coordinator.md) (grep "camp under the wall").
