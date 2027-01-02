# Components: tools (things that make or check other things)

### blind-playtest-rig
- is: Fresh helper agents play the game through a plain-text window knowing nothing about it, and their transcripts and reports are audited, so a first-time player's path can be tried without a human. Worth a look before claiming any part of the opening is clear or findable.
- aka: the rig, blind walks, blind testers, playtesters, `rig/`, slots, observed walks (diagnostic only), screen-only testers, `mcp__playN__command`
- kind: tool
- state: BUILT; evidence only: it cannot say whether something is fun, and testers see a plain picture, not the game's look; watched-over walks are diagnostic only
- lives: `rig/README.md`; `rig/walks.py`; `rig/audit-transcript.py`; `rig/make-testers.py`; `.mcp.json`; [observed](../operations/observed.md); [affinities](../operations/affinities.md)
- needs: play-text-game, eye-quick-picture
- try: `python3 rig/walks.py ready underfall novice` then `python3 rig/walks.py status`

### play-text-game
- is: The game played as short typed lines, with time passing only when the player says so. It is how the blind testers see the game, and could drive any automated or agent player.
- aka: play, protocol A, the text game, the harness, `scripts/play.sh`, observe.rs, stdin and stdout, one line at a time
- kind: tool
- state: BUILT; some newer first-hour steps may not yet be read by it (not re-verified)
- lives: `crates/play/src/lib.rs`; `crates/play/src/observe.rs`; `crates/play/src/main.rs`; `scripts/play.sh`; [play playbook](../../world/playbook/tools/play.md); [code map play](../code/play.md)
- via: play
- needs: eye-quick-picture, input-controls, tutorial-halls, play-bot-skill, play-reflexes, play-sight-modes, play-start-scenarios, eye-words
- try: `cargo run --release -p play -- --log s.txt 'start underfall novice'`

### tell-prose-rig
- is: Retells a play session, a walk, a course or the whole first hour as prose a reader can judge, and counts the text the screen shows. Could support judging feel and pacing without a person watching, and produces the owner's rating sheet.
- aka: tell, narration, the narrated walk, tell journey, tell first-hour, tell sheet, the rating sheet, readers, spotcheck, the game told in prose, narrator
- kind: tool
- state: BUILT; prose cannot judge a picture; some rating-sheet items are stand-ins
- lives: `crates/tell/src/main.rs`; `crates/tell/src/journey.rs`; `crates/tell/src/first_hour.rs`; [0047](../../design/exploration/0047_the_game_told_in_prose.md); [code map](../code/tools-and-tests.md); [telling play back (feel and engagement research)](../../design/feel-and-engagement.md)
- needs: hunt-scripted-hunter, play-text-game, input-controls, hunt-class-plans, hunt-report, tell-verb-sheet, tell-narration, tell-fight-measures, tell-fair-punishing, tell-screen-text
- try: `cargo run --release -p tell -- journey champion --save story.replay`; `cargo run --release -p tell -- first-hour`

### eye-quick-picture
- is: Draws a small plain picture from a fighter's own camera in milliseconds, with no graphics card, from the same ground and boxes the simulation uses. Could support quick sightline checks and what testers see; it shows none of the game's look.
- aka: eye, the quick eye, the testers' picture, crates/eye
- kind: tool
- state: BUILT; not the game's renderer
- lives: `crates/eye/src/lib.rs`; `crates/eye/src/pods.rs`; `crates/eye/examples/shot.rs`
- via: eye
- needs: terrain-asks-rule, camera-eye, glide-pods, eye-raster-scene, eye-draws-things
- try: `cargo run --release -p eye --example shot`

### hunt-scripted-hunter
- is: A scripted player that fights a creature or course a thousand times and reports whether the fight is any good: openings used, how often the fighter is floored, wins. Could judge any new creature's fairness before a person plays it. It plays the game, it does not simulate one.
- aka: hunt, the hunter, bredfight, quarryfight, opening (map|density|stand|walk), the fight report, skill good/beginner, quarryfight, bredfight
- kind: tool
- state: BUILT; trap: the quarry-fight program fights the opening's tail, not the first hunt's animal
- lives: `crates/hunt/src/lib.rs`; `crates/hunt/src/bin/bredfight.rs`; `crates/hunt/src/bin/quarryfight.rs`; `crates/hunt/src/bin/opening.rs`; `crates/hunt/examples/underfall_exchange.rs`; [code map](../code/hunt.md)
- via: hunt
- needs: aiming, input-controls, hunt-class-plans, hunt-report, hunt-duel, hunt-bred-fights
- try: `cargo run -p hunt --bin fight -- --repeats 5`; `cargo run --release -p hunt --bin bredfight -- --kind 65 --by beginner --class champion --repeats 10`

### tend-morph-reader
- is: Holds the companion morph as one thing that both the tester rig and the game read: its recipe, meals and body. Not a tool that makes anything; worth a look for anything that needs to know what the companion is.
- aka: tend, the morph reader, systems morph cut N
- kind: tool
- state: BUILT
- lives: `crates/tend/src/lib.rs`; [morph in play](../../world/systems/morph-in-play.md)
- needs: egg-and-trophies, tend-morph-stance
- try: `./scripts/test-all.py -p tend`

### gate-and-test-runner
- is: The checks run before anything is pushed: formatting, every test, lint, the browser build's type-check and the frame budgets, with a parallel test runner that lists its slowest programs. Worth a look before adding a test or judging a check's cost.
- aka: the gate, gate.sh, test-all.py, the merge gate, GATE_ALL, GATE_PLAY
- kind: tool
- state: BUILT; nothing else runs it, everything runs on the machine
- lives: `scripts/gate.sh`; `scripts/test-all.py`; `scripts/versus-check.sh`; [build notes](../../world/budgets/build.md); [operations](../operations.md)
- needs: cargo-build-scripts
- try: `./scripts/cargo.sh fmt --all && ./scripts/gate.sh`; `./scripts/test-all.py -p sim --only combat,feel`

### cargo-build-scripts
- is: Builds that are warm, shared and one at a time, so sessions on one machine do not each pay to compile the big libraries, and a game binary is reused when the source has not changed. Worth using for every build on a fresh machine or worktree.
- aka: cargo.sh, warm, BUILD ALERT, seed target, game-bin, cold container
- kind: tool
- state: BUILT; a cold container takes 20 to 30 minutes to warm
- lives: `scripts/cargo.sh`; `scripts/warm.sh`; `scripts/seed-target.sh`; `scripts/game-bin.sh`; `scripts/clean-targets.sh`
- needs: none
- try: `./scripts/warm.sh --state`; `./scripts/cargo.sh --report`

### screenshot-reel-tools
- is: Takes pictures, films and timings of the real game without a screen: a screenshot from a chosen place and angle, several places in one start, contact sheets and a frame-cost profile. Could support any look-and-see check of a change.
- aka: screenshot.sh, places.sh, reel.sh, profile.sh, contact-sheet.py, advancement-film.sh, SHOT_*, bowl-capture
- kind: tool
- state: BUILT; needs extra tools installed; a quick build runs the simulation at half speed
- lives: `scripts/screenshot.sh`; `scripts/places.sh`; `scripts/reel.sh`; `scripts/profile.sh`; `scripts/contact-sheet.py`; `scripts/advancement-film.sh`
- needs: cargo-build-scripts, setup-tools-script
- try: `GAME_ARGS="--underfall" SHOT_AT=x,z,y ./scripts/screenshot.sh out.png`

### setup-tools-script
- is: Installs the optional tools a fresh machine lacks: the browser build, headless pictures, page checks, the room broker, sound libraries and character art. Worth a look whenever something reports a missing tool.
- aka: setup-tools.sh, session start hook, ALSA, install in the background
- kind: tool
- state: BUILT; the session-start hook may be unneeded (tell the owner if so)
- lives: `scripts/setup-tools.sh`; `.claude/hooks/session-start.sh`
- needs: none
- try: `./scripts/setup-tools.sh shot > target/setup-tools.log 2>&1 &`

### web-smoke-tool
- is: Builds the browser version, loads it in a headless browser and fails on any error, failed request or missing control, leaving a screenshot. Worth running before any change to the browser build goes out.
- aka: web-smoke, the page test, `--full`, browser build check
- kind: tool
- state: BUILT; the quick form skips some drawing; the full form runs before main
- lives: `scripts/web-smoke.sh`; `crates/web/build-game.sh`; [web design](../../design/web.md)
- needs: setup-tools-script (design: the script tells you to install the tools with it; scripts/web-smoke.sh)
- try: `./scripts/web-smoke.sh`

### frame-table-tool
- is: Prints every move's timing: startup, active, recovery, advantage on block and on hit, and how it is aimed. Could support balance reviews or checking that a new move is readable and punishable.
- aka: frametable, frame data, on-block advantage, the aimed column
- kind: tool
- state: BUILT
- lives: `crates/sim/src/bin/frametable.rs`; `crates/sim/src/moves.rs`
- needs: move-tables, overlay-hitbox-rule
- try: `cargo run -p sim --bin frametable`

### fightspace-tool
- is: Measures a fight place in the classes' own units: how much is out of reach of the middle, how many levels it has, where its structure is, and can draw a plan. Could judge a new arena before anyone walks it.
- aka: fightspace, fight space measure, `--plan quarry`
- kind: tool
- state: BUILT
- lives: `crates/sim/src/bin/fightspace.rs`; `crates/sim/src/fightspace.rs`; [fight spaces](../../design/fight-spaces.md)
- needs: fight-space-rule, fight-space-measure
- try: `cargo run --release -p sim --bin fightspace`

### camcheck-tool
- is: Walks a fighter through chosen stops with the game camera and fails if the camera is cramped, snaps or cuts through walls. Worth running for any new place, cave or tight space.
- aka: camcheck, camera check, camera cramped, the play check's camera step
- kind: tool
- state: BUILT
- lives: `crates/view/examples/camcheck.rs`; [camera](../engine/camera.md)
- needs: terrain-asks-rule, camera-rig
- try: `cargo run -p view --example camcheck -- underfall "x,z,from; ..."`

### movement-check-tools
- is: Three checks of movement: what each class can do in the lab, whether every hop on the jump courses can be made, and whether every move can touch something short. Could size any new jump section to what the classes really do.
- aka: envelope, courses bin, critcheck, lab, search, coursecheck
- kind: tool
- state: BUILT; results pinned in committed files
- lives: `crates/sim/src/bin/envelope.rs`; `crates/sim/src/bin/courses.rs`; `crates/sim/src/bin/critcheck.rs`; `crates/sim/src/search.rs`; `crates/sim/tests/fixtures/envelope.txt`
- needs: bulwark-not-a-mover-rule, jump-courses, creature-reach-checks, movement-envelope
- try: `cargo run --release -p sim --bin envelope`; `cargo run --release -p sim --bin courses`

### bake-tuning-tool
- is: Writes the numbers tuned in the running game into the committed tuning files. Worth running after any change to what can be tuned, so the game matches what was tuned.
- aka: bake_tuning, bake, the Oven bake
- kind: tool
- state: BUILT; a test fails if the committed file differs from what it would write
- lives: `crates/sim/src/bin/bake_tuning.rs`; `crates/sim/src/tuned.rs`
- needs: oven-baked-tuning
- try: `cargo run -p sim --bin bake_tuning`

### anim-bake-tool
- is: The offline animation factory: motion written as sparse recipes is baked into fixed tables the game plays, checked against the attack's hit volume and previewable. Could support adding or reworking any move's animation.
- aka: anim, bake, audit, the animation hub (F9), clip recipes
- kind: tool
- state: BUILT
- lives: `crates/anim/src/bin/bake.rs`; `crates/anim/src/bin/audit.rs`; `crates/anim/src/clips/mod.rs`; [animation design](../../design/animation.md)
- needs: move-tables, anim-bake-intent, anim-contact-sheets, anim-attack-track
- try: `cargo run -p anim --bin bake`; `cargo run -p anim --bin audit`

### creature-generator-tools
- is: Searches for and bakes the bred creature bodies, with checks and contact sheets that print what a body measures, and grows and bakes their skins. Could support adding or reviewing creature kinds.
- aka: generator, generate, breedcheck, beastcheck, bake-bred, contact sheets, the Oven (creature)
- kind: tool
- state: PARTLY: built; the committed animal table and nine saved skins differ from what the code now writes; owner asked whether to re-bake
- lives: `crates/sim/src/bin/generate.rs`; `crates/sim/src/bin/breedcheck.rs`; `crates/sim/src/bin/beastcheck.rs`; `scripts/bake-bred.sh`; [creatures](../creatures.md)
- needs: bred-table, creature-generator, creature-reach-checks
- try: `cargo run -p sim --bin breedcheck`; `cargo run --release -p sim --bin generate -- --dry`

### look-sheets-tool
- is: Draws the art direction without starting a game: every sky in one picture, the valley from above, grass and palettes. Could support judging a new place's colour and sky in seconds.
- aka: skies sheet, atlas example, cover, look examples, palette sheet
- kind: tool
- state: BUILT
- lives: `crates/look/examples/skies.rs`; `crates/look/examples/atlas.rs`; `crates/look/examples/cover.rs`; `crates/look/examples/palettes.rs`
- needs: look-wash-strokes, look-contact-sheet, anim-contact-sheets
- try: `cargo run -p look --example skies`
