# Components: place (part 2)

Entries of kind `place`, continued from [place.md](place.md); format in [the catalogue](README.md).

### versus-stages
- is: the twenty versus stages: four floating duel stages, five King of the Hill maps in three sizes, one five-point map (Kilnworks), each naming its pit, hill, vents, drifts and promised ways.
- aka: versus arenas, KOTH, King of the Hill, stages, fight spaces (the places; the measuring is fightspace-tool), Kilnworks
- kind: place
- state: BUILT (last touched 2026-12-31)
- lives: `crates/sim/src/versus.rs`; `crates/sim/src/arena/stages.rs`; `crates/sim/src/arena/hills/mod.rs`; `crates/sim/src/arena/kilnworks.rs`; `crates/sim/tests/versus.rs`; [versus design](../../design/versus.md)
- needs: fight-space-rule (conceptual: sized to it and held to it by a test), drifts-rule
- used by: arenas-drawn, capture-discs-drawn
- try: `./scripts/versus-check.sh`; `cargo run --release -p sim --bin fightspace`

### arenas-and-dev-rooms
- is: stand-alone arenas as tables of boxes: one hunt arena per built creature, proving ground, class tutorial halls, and dev rooms (range, lab, bench).
- aka: hunt arenas, `--arena <name>`, the range, lab, bench, class halls, tutorial halls, proving ground, warden island (older opening)
- kind: place
- state: BUILT (last touched 2026-12-31); the class halls are not on the new player's path
- lives: `crates/sim/src/arena/mod.rs`; `crates/sim/src/arena/range.rs`; `crates/sim/src/arena/lab.rs`; `crates/sim/src/arena/hall.rs`; `crates/sim/tests/arena.rs`; [arenas design](../../design/arenas.md)
- needs: terrain-asks-rule
- used by: class-courses (hall tables are the old tutorials), blind-playtest-rig
- try: `cargo run --release -p game -- --arena range`

### jump-courses
- is: ten hand-built jump courses (stair, causeway, spiral, falls, slalom, fork, waterfall, spire, gulf, reach) measured by search.
- aka: the courses (ambiguous), `sim/src/course.rs`; NOT the challenge courses (timed target breaking in `targets.rs`) and NOT underfall/course.rs (the climb)
- kind: place
- state: BUILT (last touched 2026-12-31); older than the challenge courses
- lives: `crates/sim/src/course.rs`; `crates/sim/src/arena/climb.rs`; `crates/sim/src/coursecheck.rs`; [courses design](../../design/courses.md)
- needs: terrain-asks-rule, movement-envelope (conceptual: sized from its numbers)
- used by: movement-check-tools
- try: `cargo run --release -p sim --bin courses`
