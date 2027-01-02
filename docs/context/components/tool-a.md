# Tool components: sim instruments, net tools, sound and animation helpers (slice 2A, part 1)

Format: [README](README.md). Dates are `git log -1` dates of the main file.

### creature-reach-checks
- is: Two checks that play a hunt: can every creature move touch something short, and can a fighter on the floor strike each part of a big creature's body. Could judge any new creature for small targets or huge bodies.
- aka: sim::critcheck, sim::reachcheck, critcheck, beastcheck, can every move touch something short, M2, A1, critcheck, reachcheck
- kind: tool
- state: BUILT; run as the critter and beast check programs
- lives: `crates/sim/src/critcheck.rs`; `crates/sim/src/reachcheck.rs`; `crates/sim/src/bin/critcheck.rs`; `crates/sim/src/bin/beastcheck.rs`; `crates/sim/tests/short_bodies.rs`; [critters](../../design/critters.md)
- needs: aiming, hand-built-monsters
- try: `./scripts/cargo.sh run --release -p sim --bin critcheck`

### movement-envelope
- is: Measures what each class can really do with its feet by playing a scripted pilot in the lab: jump heights, reaches and timings. Could size jump courses and gaps to real ability; fight-space sizing uses a separate measure of the same thing.
- aka: sim::envelope, envelope.txt, the envelope fixture, full jump, class jump
- kind: tool
- state: BUILT; a committed file pins the result
- lives: `crates/sim/src/envelope.rs`; `crates/sim/src/bin/envelope.rs`; `crates/sim/tests/fixtures/envelope.txt`; [courses design](../../design/courses.md)
- needs: move-tables, terrain-queries
- try: `./scripts/cargo.sh run --release -p sim --bin envelope`

### net-load-tools
- is: Three small programs for online play: two put a match under load for a long time, one plays two peers on one machine. Worth a look when checking that online play holds up.
- aka: net bins, soak, load test, p2p localhost
- kind: tool
- state: BUILT; not run here, so what they report now is unverified
- lives: `crates/net/src/bin/load.rs`; `crates/net/src/bin/soak.rs`; `crates/net/src/bin/p2p_localhost.rs`; [0029 networking at scale](../../design/exploration/0029_networking_at_scale.md)
- needs: net-rollback-session, net-meeting-lines, net-region-session, world-snapshot
- try: `./scripts/cargo.sh run --release -p net --bin soak`

### sound-spectrum-wav
- is: Lets a sound be looked at without the game: a spectrogram, a brightness measure and a sound-file writer. Could support any analysis or picture of audio.
- aka: sound::spectrum, sound::wav, spectrogram, WAV writer, the sheet's images, FFT, spectral centroid, WAV writer
- kind: tool
- state: BUILT; the sound sheet tool uses it
- lives: `crates/sound/src/spectrum.rs`; `crates/sound/src/wav.rs`; [sound design](../../design/sound.md)
- needs: sound-voice
- try: `cargo run -p sound --example sheet`

### anim-bake-intent
- is: Turns sparse motion intent into dense natural motion: how the time between two poses is spent, springs that settle, and chains of segments that follow a moving root. Could make a new clip feel alive from a few key poses.
- aka: anim::bake, anim::ease, anim::spring, anim::chain, clip baking, follow-through, secondary motion, ease, damped springs, chains
- kind: tool
- state: BUILT; printing is anim-bake-tool; the committed result is baked-animation-tables
- lives: `crates/anim/src/bake.rs`; `crates/anim/src/ease.rs`; `crates/anim/src/spring.rs`; `crates/anim/src/chain.rs`; `crates/anim/tests/clips.rs`; [animation design](../../design/animation.md)
- via: anim::bake_all
- needs: anim-attack-track
- try: `./scripts/test-all.py -p anim`

### anim-beast-clips
- is: The creatures' animation, authored as per-creature recipes and baked, with edits written back out so they survive. Could support giving a new creature its own moves.
- aka: anim::beast, anim::source, beast clips, bake_beast, export_beast, preview_beast
- kind: tool
- state: BUILT; which creatures have clips is not verified
- lives: `crates/anim/src/beast`; `crates/anim/src/source.rs`; `crates/anim/src/bin/bake_beast.rs`; `crates/anim/src/bin/export_beast.rs`; `crates/anim/src/bin/preview_beast.rs`
- needs: anim-bake-intent
- try: `./scripts/cargo.sh run --release -p anim --bin preview_beast`

### anim-attack-track
- is: Records the hit volume on every frame of an attack, and where the hands go, so the drawn blow and the hit box agree. Could catch any blow that looks one way and hits another.
- aka: anim::track, attack track, hit volume per frame, audit
- kind: tool
- state: BUILT; the hit-volume overlay rule is the standing rule
- lives: `crates/anim/src/track.rs`; `crates/anim/src/bin/audit.rs`
- needs: hit-resolution, overlay-hitbox-rule
- try: `./scripts/cargo.sh run --release -p anim --bin audit`

### anim-contact-sheets
- is: Draws an animation as a sheet of frames in a plain picture file with no game running. Could support quick review of any clip.
- aka: anim::sheet, anim::png, PNG writer, animation contact sheet
- kind: tool
- state: BUILT
- lives: `crates/anim/src/sheet.rs`; `crates/anim/src/png.rs`; `crates/anim/src/bin/preview.rs`
- needs: anim-bake-intent
- try: `./scripts/cargo.sh run --release -p anim --bin preview`
