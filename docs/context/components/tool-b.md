# Tool components: the game program's developer tools (slice 2B, part 1)

Format and rules: [README](README.md). The drawn side decides nothing; each piece draws the simulation's own numbers.

### tuning-palette-f7
- is: F7, the Oven live in the game: every tuned number editable while it runs, and the bake that commits a session to `tuned.rs` (desktop only)
- aka: palette.rs, bake.rs, F7, Oven palette, bake_tuning, UiFocus
- kind: tool
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/palette.rs`; `crates/game/src/bake.rs`; [oven knobs](../../design/feel-and-engagement.md)
- needs: oven-baked-tuning, one-platform-rule
- used by: oven-knobs-rule (conceptual: the rule names F7 as the way to edit knobs, it is not code that calls it)
- try: F7 in a game; `cargo run -p sim --bin bake_tuning`

### animation-hub
- is: F9, the animation hub: every clip in the game editable while it runs: timeline, key editor, IK, save and re-bake (the `anim` crate)
- aka: hub.rs, F9, anim hub
- kind: tool
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/hub.rs`; [animation design](../../design/animation.md)
- needs: baked-animation-tables, anim-bake-tool, skeleton-and-ik
- used by: 
- try: F9 in a game

### debug-overlay
- is: F1 overlay: hit and hurt boxes, guard arcs, shields, mechanic markers, drawn from `state::hitbox` the same description a hit is tested with
- aka: debug.rs, F1, hitbox overlay
- kind: tool
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/debug.rs`
- needs: overlay-hitbox-rule, hit-resolution
- used by: 
- try: F1 in a game

### profile-readout
- is: `--profile`: a frame-cost readout on request, with the measuring switches; prints every pipeline as it is asked for
- aka: profile.rs, --profile, --sync-pipelines
- kind: tool
- state: BUILT (last touched 2026-12-31); never read a speed off a quick build (CLAUDE.md)
- lives: `crates/game/src/profile.rs`; `./scripts/profile.sh`
- needs: frame-budget-rule (conceptual: it reads frame cost, the rule is enforced by tests not by profile.rs)
- used by: 
- try: `./scripts/profile.sh`

### shot-rig-hooks
- is: the render-side hooks of the screenshot rig: pictures taken from inside the game on the render frame (`SHOT_RENDER`, `SHOT_IDLE`, `SHOT_OPEN`, `SHOT_FILM`, `SHOT_REC`, `SHOT_PLACES`)
- aka: shot.rs, SHOT_*, screenshot hooks, places.sh
- kind: tool
- state: BUILT (last touched 2026-12-31); Bevy screenshots omit egui (damage numbers, creature bars)
- lives: `crates/game/src/shot.rs`; `./scripts/places.sh`
- needs: screenshot-reel-tools
- used by: 
- try: `./scripts/places.sh target/p 'x,z;...'`

### trunk-gap-measure
- is: a measurement (ignored by default) of the five great trunks drawn against stood on, built without a window
- aka: trunk_gap.rs, great trunks, drawn against stood on
- kind: tool
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/trunk_gap.rs`
- needs: arenas-drawn, underfall-growth-table
- used by: 
- try: `cargo test -p game trunk_gap -- --ignored --nocapture`
