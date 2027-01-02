# Components: tools (things that make or check other things)

### blind-playtest-rig
- is: blind playtesters: fresh subagents whose only tool is one line into the `play` text game, with audits of their transcripts and reports, so a first-time player's path can be tried without a human.
- aka: the rig, blind walks, blind testers, playtesters, `rig/`, slots, observed walks (diagnostic only), screen-only testers, `mcp__playN__command`
- kind: tool
- state: BUILT (last touched 2027-01-02); evidence only: machines cannot say whether a thing is fun, and the testers' picture is `eye`, not the game's renderer; observed walks cannot satisfy the blind audit
- lives: `rig/README.md`; `rig/walks.py`; `rig/audit-transcript.py`; `rig/make-testers.py`; `.mcp.json`; [observed](../operations/observed.md); [affinities](../operations/affinities.md)
- needs: play-text-game, eye-quick-picture
- used by: first-hour-evidence, lit-way-decision
- try: `python3 rig/walks.py ready underfall novice` then `python3 rig/walks.py status`

### play-text-game
- is: the game on stdin and stdout, one short line at a time (`start`, `step`, `do`, `goto`, `take`, `eye`), time passing only when the agent says so; the protocol the blind testers use.
- aka: play, protocol A, the text game, the harness, `scripts/play.sh`, observe.rs
- kind: tool
- state: BUILT (last touched 2027-01-02); the game side of some new first-hour steps may lag (streams.md said play read the old summit choice on 2027-01-02, not re-verified)
- lives: `crates/play/src/lib.rs`; `crates/play/src/observe.rs`; `crates/play/src/main.rs`; `scripts/play.sh`; [play playbook](../../world/playbook/tools/play.md); [code map play](../code/play.md)
- needs: eye-quick-picture, tend-morph-reader
- used by: blind-playtest-rig, first-hour-evidence
- try: `cargo run --release -p play -- --log s.txt 'start underfall novice'`

### tell-prose-rig
- is: the game told in prose: narrates a replay, a walk, a course or the whole first-hour journey, counts on-screen text, writes the owner's rating sheet and prepares readers' prompts and spot checks.
- aka: tell, narration, the narrated walk, tell journey, tell first-hour, tell sheet, the rating sheet, readers, spotcheck, the game told in prose, narrator
- kind: tool
- state: BUILT (last touched 2027-01-02); narration is prose and cannot judge a picture; some ten-stretch sheet items are stand-ins (streams.md)
- lives: `crates/tell/src/main.rs`; `crates/tell/src/journey.rs`; `crates/tell/src/first_hour.rs`; [0047](../../design/exploration/0047_the_game_told_in_prose.md); [code map](../code/tools-and-tests.md); [telling play back (feel and engagement research)](../../design/feel-and-engagement.md)
- needs: hunt-scripted-hunter, play-text-game
- used by: first-hour-evidence, class-advancement, underfall-climb-out
- try: `cargo run --release -p tell -- journey champion --save story.replay`; `cargo run --release -p tell -- first-hour`

### eye-quick-picture
- is: a small plain picture from a fighter's own camera drawn on the processor from the same boxes and land the simulation stands on, in milliseconds, with no GPU.
- aka: eye, the quick eye, the testers' picture, crates/eye
- kind: tool
- state: BUILT (last touched 2027-01-02); not the game's renderer: shows nothing of the game's look
- lives: `crates/eye/src/lib.rs`; `crates/eye/src/pods.rs`; `crates/eye/examples/shot.rs`
- needs: terrain-asks-rule
- used by: play-text-game, blind-playtest-rig
- try: `cargo run --release -p eye --example shot`

### hunt-scripted-hunter
- is: a scripted player that fights a creature or course a thousand times and reports whether the fight is any good (openings used, floored per fight, wins); it plays, it does not simulate.
- aka: hunt, the hunter, bredfight, quarryfight, opening (map|density|stand|walk), the fight report, skill good/beginner
- kind: tool
- state: BUILT (last touched 2027-01-02); trap: `quarryfight` fights the opening's tail, not the first hunt's animal (first-hunt-knockdown.md)
- lives: `crates/hunt/src/lib.rs`; `crates/hunt/src/bin/bredfight.rs`; `crates/hunt/src/bin/quarryfight.rs`; `crates/hunt/src/bin/opening.rs`; `crates/hunt/examples/underfall_exchange.rs`; [code map](../code/hunt.md)
- needs: aiming
- used by: tell-prose-rig, knockdown-recovery (conceptual: the stream checks its fights with the hunter, no code link), first-hunt, underfall-crossing-fights
- try: `cargo run -p hunt --bin fight -- --repeats 5`; `cargo run --release -p hunt --bin bredfight -- --kind 65 --by beginner --class champion --repeats 10`

### tend-morph-reader
- is: the morph in the wreck as one thing the rig and the game both read (its recipe, meals, body); not a tool that makes anything.
- aka: tend, the morph reader, systems morph cut N
- kind: tool
- state: BUILT (last touched 2027-01-02, `crates/tend` as a whole)
- lives: `crates/tend/src/lib.rs`; [morph in play](../../world/systems/morph-in-play.md)
- needs: none
- used by: play-text-game, morph-companion
- try: `./scripts/test-all.py -p tend`

### gate-and-test-runner
- is: the checks before a push: format, every test, versus pins, lint, the browser type-check and frame budgets once each; the parallel test runner with its ten slowest and `--changed` checkpoint reuse.
- aka: the gate, gate.sh, test-all.py, the merge gate, GATE_ALL, GATE_PLAY
- kind: tool
- state: BUILT (last touched 2027-01-02); no CI tests anything, it all runs on the machine (operations.md)
- lives: `scripts/gate.sh`; `scripts/test-all.py`; `scripts/versus-check.sh`; [build notes](../../world/budgets/build.md); [operations](../operations.md)
- needs: none
- used by: none (every change)
- try: `./scripts/cargo.sh fmt --all && ./scripts/gate.sh`; `./scripts/test-all.py -p sim --only combat,feel`

### cargo-build-scripts
- is: warm, shared, one-at-a-time builds: `cargo.sh`, `warm.sh`, `seed-target.sh`, `clean-targets.sh`, and `game-bin.sh` that reuses a binary built from the same source.
- aka: cargo.sh, warm, BUILD ALERT, seed target, game-bin, cold container
- kind: tool
- state: BUILT (last touched 2027-01-02); a cold container takes 20 to 30 minutes to warm
- lives: `scripts/cargo.sh`; `scripts/warm.sh`; `scripts/seed-target.sh`; `scripts/game-bin.sh`; `scripts/clean-targets.sh`
- needs: none
- used by: gate-and-test-runner, screenshot-reel-tools
- try: `./scripts/warm.sh --state`; `./scripts/cargo.sh --report`

### screenshot-reel-tools
- is: headless pictures, films and timing of the real game: a screenshot with `SHOT_AT`/`SHOT_EYE`, several places in one start, reels and contact sheets, a frame-cost profile, the advancement film.
- aka: screenshot.sh, places.sh, reel.sh, profile.sh, contact-sheet.py, advancement-film.sh, SHOT_*, bowl-capture
- kind: tool
- state: BUILT (last touched 2027-01-02); needs Xvfb, a software Vulkan driver and ImageMagick (`setup-tools.sh shot`); a quick build runs the simulation at half speed
- lives: `scripts/screenshot.sh`; `scripts/places.sh`; `scripts/reel.sh`; `scripts/profile.sh`; `scripts/contact-sheet.py`; `scripts/advancement-film.sh`
- needs: cargo-build-scripts, setup-tools-script
- used by: intro-scene-opening, class-advancement, lit-way-decision
- try: `GAME_ARGS="--underfall" SHOT_AT=x,z,y ./scripts/screenshot.sh out.png`

### setup-tools-script
- is: installs the optional tools a fresh machine lacks: web (wasm-bindgen), shot (Xvfb, Vulkan, ImageMagick), browser (Playwright), broker, desktop (ALSA headers), art (Blender).
- aka: setup-tools.sh, session start hook, ALSA, install in the background
- kind: tool
- state: BUILT (last touched 2027-01-02); the session-start hook may be unneeded (CLAUDE.md asks to tell the owner if so)
- lives: `scripts/setup-tools.sh`; `.claude/hooks/session-start.sh`
- needs: none
- used by: screenshot-reel-tools, web-smoke-tool
- try: `./scripts/setup-tools.sh shot > target/setup-tools.log 2>&1 &`

### web-smoke-tool
- is: builds, serves and loads the browser page in headless Chromium, failing on any console error, failed request or missing controls entry, and leaves a screenshot.
- aka: web-smoke, the page test, `--full`, browser build check
- kind: tool
- state: BUILT (last touched 2027-01-02); the quick form skips drawing in some steps; `--full` runs before main
- lives: `scripts/web-smoke.sh`; `crates/web/build-game.sh`; [web design](../../design/web.md)
- needs: setup-tools-script, one-platform-rule
- used by: none
- try: `./scripts/web-smoke.sh`

### frame-table-tool
- is: prints the derived frame table: startup, active, recovery and on-block and on-hit advantage for every move, with its declared line of effect.
- aka: frametable, frame data, on-block advantage, the aimed column
- kind: tool
- state: BUILT (last touched 2026-12-31)
- lives: `crates/sim/src/bin/frametable.rs`; `crates/sim/src/moves.rs`
- needs: move-tables
- used by: feel-properties-rule, class-courses, knockdown-recovery
- try: `cargo run -p sim --bin frametable`

### fightspace-tool
- is: measures every fight place in reaches and jumps (how much is out of reach of the middle, levels, structure) and can draw a plan as SVG.
- aka: fightspace, fight space measure, `--plan quarry`
- kind: tool
- state: BUILT 2026-11-02 (module doc)
- lives: `crates/sim/src/bin/fightspace.rs`; `crates/sim/src/fightspace.rs`; [fight spaces](../../design/fight-spaces.md)
- needs: fight-space-rule, fight-space-measure
- used by: versus-stages (conceptual: it measures the stages - they do not call it), place-generator
- try: `cargo run --release -p sim --bin fightspace`

### camcheck-tool
- is: walks a fighter along stops with the game camera and fails if the camera is cramped, snaps or cuts walls.
- aka: camcheck, camera check, camera cramped, the play check's camera step
- kind: tool
- state: BUILT (last touched 2026-12-31)
- lives: `crates/view/examples/camcheck.rs`; [camera](../engine/camera.md)
- needs: terrain-asks-rule, camera-rig
- used by: place-standards-rule
- try: `cargo run -p view --example camcheck -- underfall "x,z,from; ..."`

### movement-check-tools
- is: the movement envelope of each class played in the lab, the jump courses' every hop searched, and whether every move can touch something short.
- aka: envelope, courses bin, critcheck, lab, search, coursecheck
- kind: tool
- state: BUILT (last touched 2026-12-31); fixtures committed under `crates/sim/tests/fixtures/`
- lives: `crates/sim/src/bin/envelope.rs`; `crates/sim/src/bin/courses.rs`; `crates/sim/src/bin/critcheck.rs`; `crates/sim/src/search.rs`; `crates/sim/tests/fixtures/envelope.txt`
- needs: bulwark-not-a-mover-rule
- used by: jump-courses, underfall-climb (conceptual: the climb was sized with the envelope and course checks, no code link)
- try: `cargo run --release -p sim --bin envelope`; `cargo run --release -p sim --bin courses`

### bake-tuning-tool
- is: writes every baked tuning file (`tuned.rs` and each species') from whatever the Oven holds.
- aka: bake_tuning, bake, the Oven bake
- kind: tool
- state: BUILT (last touched 2026-12-31); the Oven test fails if the committed file differs from what it would write
- lives: `crates/sim/src/bin/bake_tuning.rs`; `crates/sim/src/tuned.rs`
- needs: oven-baked-tuning
- used by: oven-knobs-rule
- try: `cargo run -p sim --bin bake_tuning`

### anim-bake-tool
- is: the offline animation factory: recipes in `anim/src/clips/` baked to static tables the game reads by index, audited against the hit volume, previewable.
- aka: anim, bake, audit, the animation hub (F9), clip recipes
- kind: tool
- state: BUILT (last touched 2027-01-02)
- lives: `crates/anim/src/bin/bake.rs`; `crates/anim/src/bin/audit.rs`; `crates/anim/src/clips/mod.rs`; [animation design](../../design/animation.md)
- needs: move-tables
- used by: baked-animation-tables
- try: `cargo run -p anim --bin bake`; `cargo run -p anim --bin audit`

### creature-generator-tools
- is: the bred creature generator's search and bake, its check programs and contact sheets: `generate` writes `breed/bred.rs`; `breedcheck` and `beastcheck` print what a body measures; `bake-bred.sh` bakes grown skins.
- aka: generator, generate, breedcheck, beastcheck, bake-bred, contact sheets, the Oven (creature)
- kind: tool
- state: PARTLY: built; the committed animal table and nine saved skins have drifted from what the current code writes (streams.md, owner asked whether to re-bake)
- lives: `crates/sim/src/bin/generate.rs`; `crates/sim/src/bin/breedcheck.rs`; `crates/sim/src/bin/beastcheck.rs`; `scripts/bake-bred.sh`; [creatures](../creatures.md)
- needs: bred-table, creature-generator
- used by: bred-creatures (conceptual: bred-creatures reads the table generate writes not the tool), first-hunt
- try: `cargo run -p sim --bin breedcheck`; `cargo run --release -p sim --bin generate -- --dry`

### look-sheets-tool
- is: pictures of the art direction without starting a game: every sky in one picture, the valley from above, the grass, palettes.
- aka: skies sheet, atlas example, cover, look examples, palette sheet
- kind: tool
- state: BUILT (last touched 2027-01-02)
- lives: `crates/look/examples/skies.rs`; `crates/look/examples/atlas.rs`; `crates/look/examples/cover.rs`; `crates/look/examples/palettes.rs`
- needs: none
- used by: none
- try: `cargo run -p look --example skies`
