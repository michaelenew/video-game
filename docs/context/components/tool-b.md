# Tool components: the game program's developer tools (slice 2B, part 1)

Format and rules: [README](README.md). The drawn side decides nothing; each piece draws the simulation's own numbers.

### tuning-palette-f7
- is: Every tuned number editable while the game runs, with a bake that commits a session's changes. Could support tuning any feel number without a rebuild.
- aka: palette.rs, bake.rs, F7, Oven palette, bake_tuning, UiFocus
- kind: tool
- state: BUILT; desktop only
- lives: `crates/game/src/palette.rs`; `crates/game/src/bake.rs`; [oven knobs](../../design/feel-and-engagement.md)
- needs: oven-baked-tuning, one-platform-rule
- try: F7 in a game; `cargo run -p sim --bin bake_tuning`

### animation-hub
- is: Every clip in the game editable while it runs: timeline, key editor, inverse kinematics, save and re-bake. Could support animating from inside the game.
- aka: hub.rs, F9, anim hub
- kind: tool
- state: BUILT
- lives: `crates/game/src/hub.rs`; [animation design](../../design/animation.md)
- needs: baked-animation-tables, anim-bake-tool, skeleton-and-ik, anim-beast-clips
- try: F9 in a game

### debug-overlay
- is: Shows hit and hurt boxes, guard arcs, shields and mechanic markers in the game, drawn from the same description a hit is tested with. Could support checking any blow's reach by eye.
- aka: debug.rs, F1, hitbox overlay
- kind: tool
- state: BUILT
- lives: `crates/game/src/debug.rs`
- needs: overlay-hitbox-rule, hit-resolution
- try: F1 in a game

### profile-readout
- is: A frame-cost readout on request, with measuring switches and a list of every pipeline as it is asked for. Could support finding what costs time or causes a hitch.
- aka: profile.rs, --profile, --sync-pipelines
- kind: tool
- state: BUILT; never read a speed off a quick build
- lives: `crates/game/src/profile.rs`; `./scripts/profile.sh`
- needs: none
- try: `./scripts/profile.sh`

### shot-rig-hooks
- is: Lets the game take pictures from inside itself on the render frame: idle, open, film, record and several places. Could support automated screenshots and films.
- aka: shot.rs, SHOT_*, screenshot hooks, places.sh
- kind: tool
- state: BUILT; screenshots omit the text overlay such as damage numbers and creature bars
- lives: `crates/game/src/shot.rs`; `./scripts/places.sh`
- needs: screenshot-reel-tools (design: the SHOT_* hooks are what screenshot.sh drives; scripts/screenshot.sh)
- try: `./scripts/places.sh target/p 'x,z;...'`

### trunk-gap-measure
- is: A measurement of the five great trunks, as drawn against as stood on, built without a window and ignored by default. Could catch a trunk that looks different from how it collides.
- aka: trunk_gap.rs, great trunks, drawn against stood on
- kind: tool
- state: BUILT
- lives: `crates/game/src/trunk_gap.rs`
- needs: arenas-drawn
- try: `cargo test -p game trunk_gap -- --ignored --nocapture`
