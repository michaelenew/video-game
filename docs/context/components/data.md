# Components: data (tables and baked sets)

### baked-animation-tables
- is: generated animation tables (`baked.rs`) the view reads by index, produced offline from recipes in `crates/anim/src/clips/`; never edited by hand.
- aka: baked.rs, animation bake, clips, poses, baked clips
- kind: data
- state: BUILT (last touched 2027-01-02); GENERATED: edit the recipes or the hub (F9)
- lives: `crates/view/src/baked.rs`; `crates/anim/src/clips/mod.rs`
- needs: anim-bake-tool
- used by: class-advancement
- try: `cargo run -p anim --bin bake`

### challenge-course-tables
- is: where each timed target stands, how big, what breaks it and in which wave, per class (32 courses), run in the yard.
- aka: targetcourses, course tables, the fifth courses, practice board, Course data
- kind: data
- state: BUILT (last touched 2026-12-31); coverage gaps PROPOSED (course-coverage.md)
- lives: `crates/sim/src/targetcourses.rs`; `crates/sim/src/targets.rs`; [courses](../first-hour/courses.md)
- needs: none
- used by: harrowgate-training-yard, class-courses
- try: `cargo run --release -p tell -- course champion 1`

### underfall-growth-table
- is: trees, rocks, logs, bushes, reeds, bones and ferns placed by habit rules over the land's fields as one table pinned by a hash (`HABITS`, `density_at`, `relax`, `table`).
- aka: growth table, growth.rs, habits, clutter, scatter by rule, teeming by rule
- kind: data
- state: BUILT (last touched 2026-12-31); the rule-based part a place generator would start from
- lives: `crates/sim/src/underfall/growth.rs`; `crates/sim/tests/growth.rs`; [underfall lessons](../places/underfall-lessons.md); [teem round](../../world/teem/README.md); [teeming by rule](../../world/teeming-by-rule.md)
- needs: terrain-asks-rule
- used by: underfall, place-generator
- try: `cargo run --release -p sim --example growthmap -- x0 x1 z0 z1 ppm out.ppm`

### versus-stage-table
- is: `STAGES`: twenty stage records naming arena, pit, hill, vents, drifts and promised ways.
- aka: STAGES, versus table, stage list
- kind: data
- state: BUILT (last touched 2026-12-31); pins checked by `versus-check.sh`
- lives: `crates/sim/src/versus.rs`; `crates/sim/tests/versus.rs`
- needs: drifts-rule
- used by: versus-stages, fight-space-rule
- try: `./scripts/versus-check.sh`

### first-cuts-course
- is: the Recruit's own timed course `first_cuts` ("First cuts", class Recruit, seven targets, 765 measured): break every target with the left button, jumping for the high ones; the script is walk, hop, one stroke, in legs that turn each way and never back
- aka: first_cuts, the Recruit course, the Recruit's first course, recruit lesson
- kind: data
- state: BUILT 2027-01-02 (its `up` sibling is OWED, see camp-span-and-trainees); the teacher offers it to a Recruit because `sim::targets::has_lesson` is true for any class with a course
- lives: `crates/sim/src/targetcourses.rs`; `crates/sim/tests/first_cuts.rs`; `crates/sim/tests/teacher_course.rs`; `crates/hunt/src/course.rs` (`Runner::first_cuts`, plays `FIRST_CUTS_BARE`); `crates/hunt/tests/hints.rs`; `crates/play/src/lib.rs` (`at_teacher`, uses `sim::targets::has_lesson`); [courses](../first-hour/courses.md)
- needs: challenge-course-tables, kit-recruit, harrowgate-training-yard
- used by: class-courses, camp-span-and-trainees (OWED: names it)
- try: `./scripts/test-all.py -p sim --only first_cuts,teacher_course`
