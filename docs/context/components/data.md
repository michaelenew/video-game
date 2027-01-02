# Components: data (tables and baked sets)

### baked-animation-tables
- is: Generated animation tables the view reads by index, produced offline from recipes and never edited by hand. Edit the recipes or the animation hub instead.
- aka: baked.rs, animation bake, clips, poses, baked clips
- kind: data
- state: BUILT; generated
- lives: `crates/view/src/baked.rs`; `crates/anim/src/clips/mod.rs`
- needs: anim-bake-tool, anim-bake-intent
- try: `cargo run -p anim --bin bake`

### challenge-course-tables
- is: Where each timed target stands, its size, what breaks it and in which wave, for every class's course in the yard. Could support new practice courses.
- aka: targetcourses, course tables, the fifth courses, practice board, Course data
- kind: data
- state: BUILT; coverage gaps PROPOSED
- lives: `crates/sim/src/targetcourses.rs`; `crates/sim/src/targets.rs`; [courses](../first-hour/courses.md)
- via: sim::targets
- needs: none
- try: `cargo run --release -p tell -- course champion 1`

### underfall-growth-table
- is: Trees, rocks, logs, bushes, reeds, bones and ferns placed by habit rules across the land, fixed by a hash. The rule-based part a place generator would start from.
- aka: growth table, growth.rs, habits, clutter, scatter by rule, teeming by rule
- kind: data
- state: BUILT
- lives: `crates/sim/src/underfall/growth.rs`; `crates/sim/tests/growth.rs`; [underfall lessons](../places/underfall-lessons.md); [teem round](../../world/teem/README.md); [teeming by rule](../../world/teeming-by-rule.md)
- via: growth
- needs: atlas-plan
- try: `cargo run --release -p sim --example growthmap -- x0 x1 z0 z1 ppm out.ppm`

### versus-stage-table
- is: The list of twenty versus stages, each naming its arena, pit, hill, vents, drifts and promised ways. Could seed new arenas.
- aka: STAGES, versus table, stage list
- kind: data
- state: BUILT
- lives: `crates/sim/src/versus.rs`; `crates/sim/tests/versus.rs`
- needs: drifts-rule
- try: `./scripts/versus-check.sh`

### first-cuts-course
- is: the Recruit's own timed course `first_cuts` ("First cuts", class Recruit, seven targets, 765 measured): break every target with the left button, jumping for the high ones; the script is walk, hop, one stroke, in legs that turn each way and never back
- aka: first_cuts, the Recruit course, the Recruit's first course, recruit lesson
- kind: data
- state: BUILT 2027-01-02 (its `up` sibling is OWED, see camp-span-and-trainees); the teacher offers it to a Recruit because `sim::targets::has_lesson` is true for any class with a course
- lives: `crates/sim/src/targetcourses.rs`; `crates/sim/tests/first_cuts.rs`; `crates/sim/tests/teacher_course.rs`; `crates/hunt/src/course.rs` (`Runner::first_cuts`, plays `FIRST_CUTS_BARE`); `crates/hunt/tests/hints.rs`; `crates/play/src/lib.rs` (`at_teacher`, uses `sim::targets::has_lesson`); [courses](../first-hour/courses.md)
- needs: challenge-course-tables, kit-recruit, harrowgate-training-yard
