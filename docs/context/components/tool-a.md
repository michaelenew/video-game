# Tool components: sim instruments, net tools, sound and animation helpers (slice 2A, part 1)

Format: [README](README.md). Dates are `git log -1` dates of the main file.

### creature-reach-checks
- is: two generic instruments that play a hunt: `critcheck` asks whether every creature move can touch something short (the Gnawers' M2); `reachcheck` asks whether a fighter on the floor can strike each body part (the Broodmother's section 1)
- aka: sim::critcheck, sim::reachcheck, critcheck, beastcheck, can every move touch something short, M2, A1
- kind: tool
- state: BUILT (last touched 2026-12-31); `cargo run -p sim --bin critcheck` and `beastcheck`; only 8 sim files and 1 for reachcheck import them
- lives: `crates/sim/src/critcheck.rs`; `crates/sim/src/reachcheck.rs`; `crates/sim/src/bin/critcheck.rs`; `crates/sim/src/bin/beastcheck.rs`; `crates/sim/tests/short_bodies.rs`; [critters](../../design/critters.md)
- needs: aiming, hand-built-monsters
- used by: creature-generator-tools, movement-check-tools
- try: `./scripts/cargo.sh run --release -p sim --bin critcheck`

### movement-envelope
- is: what each class can actually do with its feet, played rather than read off prose: a scripted pilot in the lab arena yields jump heights, reaches and timings that the jump courses are sized from (fight spaces measure their own `sim::fightspace::full_jump`, not this)
- aka: sim::envelope, envelope.txt, the envelope fixture, full jump, class jump
- kind: tool
- state: BUILT (last touched 2026-12-31); a committed fixture `crates/sim/tests/fixtures/envelope.txt` pins it; `play::jump` (via `sim::fightspace::full_jump`) is a separate measure of the same thing
- lives: `crates/sim/src/envelope.rs`; `crates/sim/src/bin/envelope.rs`; `crates/sim/tests/fixtures/envelope.txt`; [courses design](../../design/courses.md)
- needs: move-tables, terrain-queries
- used by: jump-courses (conceptual: the courses are sized from its numbers, course.rs does not call it), movement-check-tools, tell-verb-sheet, play-jump-measure (conceptual: a sister measure, jump.rs uses fightspace::full_jump not the envelope)
- try: `./scripts/cargo.sh run --release -p sim --bin envelope`

### net-load-tools
- is: net's three small programs: `load` and `soak` put a match under load for a long time, `p2p_localhost` plays two peers on one machine over UDP
- aka: net bins, soak, load test, p2p localhost
- kind: tool
- state: BUILT (last touched 2026-12-31); not run here, so what they currently report is not verified
- lives: `crates/net/src/bin/load.rs`; `crates/net/src/bin/soak.rs`; `crates/net/src/bin/p2p_localhost.rs`; [0029 networking at scale](../../design/exploration/0029_networking_at_scale.md)
- needs: net-rollback-session, net-meeting-lines
- used by: (none known)
- try: `./scripts/cargo.sh run --release -p net --bin soak`

### sound-spectrum-wav
- is: looking at a sound without the game: a small FFT, a spectrogram, a spectral centroid, and a 16-bit WAV writer (mono or stereo) the sheet and the game's mixer decode
- aka: sound::spectrum, sound::wav, spectrogram, WAV writer, the sheet's images
- kind: tool
- state: BUILT (last touched 2026-12-31); used by `sound-sheet-tool`
- lives: `crates/sound/src/spectrum.rs`; `crates/sound/src/wav.rs`; [sound design](../../design/sound.md)
- needs: sound-voice
- used by: sound-sheet-tool, sound-listening-check
- try: `cargo run -p sound --example sheet`

### anim-bake-intent
- is: sparse intent in, dense natural motion out: how the time between two poses is spent (`ease`), damped springs, and chains of segments following a driven root; the tools that bake clips to tables
- aka: anim::bake, anim::ease, anim::spring, anim::chain, clip baking, follow-through, secondary motion
- kind: tool
- state: BUILT (last touched 2026-12-31); the printing tool is `anim-bake-tool`; the committed result is `baked-animation-tables`
- lives: `crates/anim/src/bake.rs`; `crates/anim/src/ease.rs`; `crates/anim/src/spring.rs`; `crates/anim/src/chain.rs`; `crates/anim/tests/clips.rs`; [animation design](../../design/animation.md)
- needs: anim-attack-track
- used by: anim-bake-tool, baked-animation-tables, anim-beast-clips
- try: `./scripts/test-all.py -p anim`

### anim-beast-clips
- is: the creatures' animation, authored: per-beast clips written as recipes and baked, with recipes written back out as Rust so an edit survives
- aka: anim::beast, anim::source, beast clips, bake_beast, export_beast, preview_beast
- kind: tool
- state: BUILT (last touched 2026-12-31); bins `bake_beast`, `export_beast`, `preview_beast`; which creatures have beast clips is not verified
- lives: `crates/anim/src/beast`; `crates/anim/src/source.rs`; `crates/anim/src/bin/bake_beast.rs`; `crates/anim/src/bin/export_beast.rs`; `crates/anim/src/bin/preview_beast.rs`
- needs: anim-bake-intent
- used by: baked-animation-tables (conceptual: beast tables are written beside baked.rs by bake_beast), creature-skins
- try: `./scripts/cargo.sh run --release -p anim --bin preview_beast`

### anim-attack-track
- is: the hit volume on every frame of an attack clip, in the body's own space, plus the hands put on it (so the drawn blow and the hit box agree)
- aka: anim::track, attack track, hit volume per frame, audit
- kind: tool
- state: BUILT (last touched 2026-12-31); `anim/src/bin/audit.rs` audits; `overlay-hitbox-rule` is the standing rule
- lives: `crates/anim/src/track.rs`; `crates/anim/src/bin/audit.rs`
- needs: hit-resolution, overlay-hitbox-rule
- used by: anim-bake-tool, anim-bake-intent
- try: `./scripts/cargo.sh run --release -p anim --bin audit`

### anim-contact-sheets
- is: look at an animation without running the game: a contact sheet of frames drawn to a dependency-free PNG (about a hundred lines)
- aka: anim::sheet, anim::png, PNG writer, animation contact sheet
- kind: tool
- state: BUILT (last touched 2026-12-31)
- lives: `crates/anim/src/sheet.rs`; `crates/anim/src/png.rs`; `crates/anim/src/bin/preview.rs`
- needs: anim-bake-intent
- used by: anim-bake-tool, look-sheets-tool
- try: `./scripts/cargo.sh run --release -p anim --bin preview`
