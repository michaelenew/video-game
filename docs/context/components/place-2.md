# Components: place (part 2)

Entries of kind `place`, continued from [place.md](place.md); format in [the catalogue](README.md).

### versus-stages
- is: The twenty versus stages: four floating duel stages, five King of the Hill maps in three sizes and one five-point map. Could be the base for any new match level.
- aka: versus arenas, KOTH, King of the Hill, stages, fight spaces (the places; the measuring is fightspace-tool), Kilnworks
- kind: place
- state: BUILT
- lives: `crates/sim/src/versus.rs`; `crates/sim/src/arena/stages.rs`; `crates/sim/src/arena/hills/mod.rs`; `crates/sim/src/arena/kilnworks.rs`; `crates/sim/tests/versus.rs`; [versus design](../../design/versus.md)
- needs: fight-space-rule (design: stages are sized against the classes in moves and held to it by a test; docs/design/fight-spaces.md), drifts-rule, versus-stage-table, terrain-asks-rule
- try: `./scripts/versus-check.sh`; `cargo run --release -p sim --bin fightspace`

### arenas-and-dev-rooms
- is: Stand-alone arenas as tables of boxes: one hunt arena per creature, a proving ground, class halls and dev rooms. Could host any quick test fight.
- aka: hunt arenas, `--arena <name>`, the range, lab, bench, class halls, tutorial halls, proving ground, warden island (older opening)
- kind: place
- state: BUILT; the class halls are not on a new player's path
- lives: `crates/sim/src/arena/mod.rs`; `crates/sim/src/arena/range.rs`; `crates/sim/src/arena/lab.rs`; `crates/sim/src/arena/hall.rs`; `crates/sim/tests/arena.rs`; [arenas design](../../design/arenas.md)
- needs: terrain-asks-rule, hand-built-monsters, valley
- try: `cargo run --release -p game -- --arena range`

### jump-courses
- is: Ten hand-built jump courses measured by search. Could test any mover's reach.
- aka: the courses (ambiguous), `sim/src/course.rs`; NOT the challenge courses (timed target breaking in `targets.rs`) and NOT underfall/course.rs (the climb)
- kind: place
- state: BUILT; older than the challenge courses
- lives: `crates/sim/src/course.rs`; `crates/sim/src/arena/climb.rs`; `crates/sim/src/coursecheck.rs`; [courses design](../../design/courses.md)
- needs: terrain-asks-rule, movement-check-tools
- try: `cargo run --release -p sim --bin courses`
