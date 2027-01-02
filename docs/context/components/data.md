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
