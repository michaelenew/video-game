# Components: streams, part 3 (camera, creatures, the rig, what follows the hunt, the wider game)

Workstreams the owner asked for or floated that had no entry of their own. Sources read 2027-01-02: `roadmap.md`, `roadmap/*.md`, `intent.md`, `intent/*.md`, `first-hour.md`, `streams.md`. Ideas the owner floated and said not to build (gathering, ranks, training monsters) are not streams: they are listed in `roadmap.md` section 5.

### simpler-camera
- is: a camera whose sphere is always centred on the character's centre of targeting, zoom set only by ground or a solid blocking the view, one smooth curve below the horizon, the same degrees per mouse motion everywhere, so "stuff goes where the crosshairs are" in sky, at the feet and in a jump.
- aka: the camera simplification, the boom camera zones, camera backlog, the pull-in at the floor
- kind: stream
- state: OWED (owner 2026-12-27: "minor", "the camera works quite well for now, confirmed in playtest"; backlog, not started); the older direction that the camera pulls in as the eye nears the floor is BUILT (engine/camera.md) though intent.md still calls it ON BRANCH `claude/world-engine`, which is stale
- lives: [roadmap section 3](../roadmap.md); [camera](../engine/camera.md); [intent section 1](../intent.md)
- uses: camera-rig, camera-eye, aiming, one-aim-rule, see-through-window, camcheck-tool, terrain-queries
- used by: none
- try: `cargo run -p view --example camcheck -- <arena> "x,z,from; ..."` (from engine/camera.md)

### creature-generator-next
- is: adapt the creature grower so it naturally produces the diversity built by hand for the Underfall fights and the first hunt: habitat for open country, then threat traits, a review of the generated animals (cluster like ones, add lizards, crocodilians and moles, fewer insect and spider forms in daylight), and a decision on the table that has drifted from its saved skins.
- aka: the generator, grow the creature, adapt the grower, habitat for open country, threat traits, rebake the table, the review of generated animals
- kind: stream
- state: PAUSED for the focus week (owner 2027-01-02: adapt the grower only after both hand-tuned fights are good); habitat for open country and threat traits OWED; the review OWED "at some point" (2026-12-27); whether to re-bake the committed table and nine saved skins waits on the owner (streams.md)
- lives: [generator](../creatures/generator.md); [creatures](../creatures.md); [focus week](../intent/focus-week.md); [roadmap section 3](../roadmap.md); [calibration](../../world/creatures/generator/calibration.md)
- uses: creature-generator, creature-generator-tools, bred-table, bred-kinds, grown-body-parts, creature-skins, brood-coats, species-looks, crossbreed-hand-edits, fight-sheet, underfall-crossing-fights, first-hunt
- used by: animal-groups-and-packs, underfall-water-beast
- try: `cargo run --release -p sim --example growthmap -- x0 x1 z0 z1 ppm out.ppm` (the place growth map; the creature searches are under the creature-generator-tools entry)

### animal-groups-and-packs
- is: groups of individuals of one kind with after-generation variation (size, sex, young) that feel alike and fight together, in species clusters with open ground between them, with more than four awake at once.
- aka: packs, species clusters, knots, groups feel like one kind, more than four animals live, a monster every couple of metres
- kind: stream
- state: PARTLY: eight awake is built (was four) and one pack row (`PACKS`, plumbing only, no behaviour: `crates/sim/src/breed/homes.rs`); the knots (`homes::KNOTS`, `KNOT_HOMES`, six knots, `tests/ecology.rs`) are in the code (creatures.md still says ON BRANCH `wt/clusters`, which no longer exists); a group fighting together, the draw cost of eight animals and re-choosing members by body plan are OWED; not this week (focus week)
- lives: [creatures](../creatures.md); [late December](../intent/late-december.md); [engine](../engine.md); [streams](../streams.md)
- uses: bred-creatures, bred-record-and-body-rule, bred-homes-ecology, critters-and-packs, creature-generator, bred-moves-and-brain, perception-filter, frame-budget-rule, distant-creatures-drawn
- used by: underfall-onboarding, refilling-animal-pool
- try: `./scripts/test-all.py -p sim --only bred_world,ecology`

### surface-contact-marks
- is: a mark where any move touches any surface, as water splashes do now, so the player can calibrate the range of their moves and feel the world answer; about a move's own volume meeting the world, not a hit on a body.
- aka: splashes on every surface, the doom splash, hit marks on the ground, a mark where a thrown body meets a surface
- kind: stream
- state: OWED (owner 2026-12-28, "QUEUED, not built"; the focus week lists it as small owed item 5 "if it comes cheaply with a landing"); only water answers today (`crates/view/src/splash.rs`, `crates/sim/src/state/water_shots.rs`)
- lives: [late December](../intent/late-december.md); [focus week](../intent/focus-week.md); `crates/view/src/splash.rs`
- uses: splash-drawn, creature-contact-traces (conceptual: planned reuse, the stream is not built), hit-resolution, overlay-hitbox-rule, hit-body-fx (conceptual: planned reuse, the stream is not built), element-effects (conceptual: planned reuse, the stream is not built), terrain-queries (conceptual: planned reuse, the stream is not built)
- used by: knockdown-recovery (conceptual: a thrown body meeting a surface should leave a mark, a wish not code)
- try: none yet

### prose-rig-calibration
- is: the game told in prose so agents can judge feel without the owner: readers that agree on the right answer, narration that covers the time between actions, numbers for fair and punishing, and calibration against the owner's ratings and other games; plus the eight small calibration steps from the research.
- aka: the rig, the prose harness, spot checks, the rating sheet, calibration, juice and failure steps, a novel not a table
- kind: stream
- state: PARTLY: narration, readers, the spot check (`crates/tell/src/spotcheck.rs`) and the ten-stretch sheet are BUILT; the owner's ratings of the ten stretches are awaited (two of the ten are stand-ins for first-hunt openings); downtime and exploration narration, calibration against other games and the eight calibration steps are OWED or PROPOSED with the Rig lead
- lives: [feel and fun section 6](../intent/feel-and-fun.md); [juice, failure, calibration](../../design/juice-failure-calibration.md); [gameplay threads](../roadmap/gameplay-threads.md); [rating sheet](../../world/ops/owner-rating-sheet-2026-12-28.md); [operations](../operations.md)
- uses: tell-prose-rig, tell-narration, tell-readers, tell-verb-sheet, tell-fair-punishing, tell-screen-text, eye-words, play-text-game, blind-playtest-rig, first-hour-evidence
- used by: first-hour-evidence
- try: `cargo run --release -p tell -- sheet --out FILE` (regenerates the owner's rating sheet, per streams.md)

### operational-efficiency
- is: nobody waits on a build or a test instead of working: every regularly-run check has an owner, a measured time, a target and a date last looked at, and a check over target is reported the same turn.
- aka: the page test is a bottleneck, build and test time, check times, the gate's ten slowest, the engine seat, BUILD ALERT
- kind: stream
- state: PARTLY: the rules are written (owner 2026-12-27 and 2027-01-02); the time table's targets are PROPOSED, not the owner's until the coordinator confirms them; the efficiency lead works on `claude/check-times` (1 commit not in this line); the engine seat is empty and the coordinator holds it
- lives: [code health](../code-health.md#operational-efficiency); [engine open work](../engine/open-work.md); [build budgets](../../world/budgets/build.md)
- uses: gate-and-test-runner, cargo-build-scripts, web-smoke-tool, screenshot-reel-tools, setup-tools-script, profile-readout, frame-budget-rule
- used by: none
- try: `./scripts/cargo.sh --report` (today's build time); the gate prints `slowest programs:` at its end

### underfall-load-time
- is: the Underfall loads in a second or two, and the waterfall hole no longer slows the whole game.
- aka: load at build time, cold start, the frame cost at the waterfall, the slow hole, far surfaces cast no shadows
- kind: stream
- state: OWED (owner, quoted 2026-12-27: "a second or two"; the waterfall's slow frames are "a hard edge for the backlog" 2026-12-28); smaller mends and a one-page proposal exist (load-at-build-time.md); the shadow mend (far surfaces cast none while the fighter is above) is unbuilt
- lives: [load at build time](../../world/engine-wip/load-at-build-time.md); [roadmap section 3](../roadmap.md); [engine](../engine.md)
- uses: frame-budget-rule, pipelines-warm-rule, pipeline-warm-up, distance-streaming, still-shadow, falls-drawn, underfall-pit-roof, profile-readout
- used by: operational-efficiency
- try: `./scripts/profile.sh` (from CLAUDE.md; arguments not verified)

### after-the-first-hunt
- is: what the player does once the first hunt has earned the class: the hunt is the license to go explore, so a larger world is offered, with reasons to go out and come back and something worth pursuing that is not just a higher number.
- aka: roadmap step 6, what follows the hunt, the next hunt, beyond camp, the first hour beyond the hunt, a town with contracts, drops
- kind: stream
- state: OWED (roadmap step 6 "NOT PLANNED"; owner: "what follows the hunt is undecided"; the first job wants terrain, routes and views to invite investigation beyond the camp); not this week (focus week: more hunts)
- lives: [roadmap section 2](../roadmap.md); [first job](../intent/first-job.md); [world plan](../roadmap/world-plan.md); [drops proposal](../../world/creatures/drops-proposal.md)
- uses: first-hunt, class-advancement, harrowgate-west-road, egg-and-trophies, trophies-and-cairns, class-courses, refilling-animal-pool, bred-creatures, meadow-middle-tier, valley-roaming
- used by: first-hour-length
- try: none

### lost-fight-and-defeat
- is: what losing a fight costs: the player knows why they lost, can retry at once, loses no meaningful progress unfairly, and a long-term death penalty waits.
- aka: what happens when you lose, defeat, retry, the three ways, Backspace restart
- kind: stream
- state: PROPOSED (three ways written 2026-12-23, none chosen); built so far: a defeat returns the hunter to the camp road and Backspace restarts the hunt there (first-hour.md); the owner's fairness numbers are in fight-numbers
- lives: [lost fight](../../world/lost-fight/README.md); [first hour](../first-hour.md#the-first-hunt); [gameplay threads](../roadmap/gameplay-threads.md)
- uses: first-hunt-rules, camp-fire-rest, replay-tape, world-snapshot, harrowgate-camp, keep-bag-and-heel, fight-hud, fight-numbers
- used by: first-hunt
- try: `cargo run --release -p tell -- journey champion` (takes hits until defeated, then fights again)

### character-creation
- is: a Recruit has a name, a crest and a local save slot, and a saved hunter returns to the wreck or the camp; a fuller character builder waits.
- aka: characters, the character builder, the front door's Characters screen, keep and play, the crest, roster
- kind: stream
- state: PARTLY: names, shield colour and mark, local slots and camp checkpoints BUILT; there is no model editor; a fuller builder is among the owner's post-handoff work (2026-12-28) and not this week (focus week)
- lives: [first hour, keeping a hunter](../first-hour.md#keeping-a-hunter); [front door](../../world/front-door/README.md); [delivery](../roadmap/first-hour-delivery.md)
- uses: front-door-screens, player-settings, character-builder, class-models-drawn, keep-bag-and-heel, class-advance-table, replay-tape, novice-wreck-start
- used by: class-advancement
- try: `FRONT_CHARACTERS=1` mode of `crates/web/front-smoke.mjs` (per first-hour.md)

### magic-schools-beyond-stone
- is: the magic schools other than stone get attacks and drawing, and the world itself has rules of magic (floating rocks that fade, jets of air, light paired with dark) that a place and its animals share.
- aka: schools of magic, the eight schools, the eigen-decomposition of schools, a dominant school per place, magic in the world
- kind: stream
- state: OWED (owner 2026-12-19, design accepted; only stone attacks are built); reducing the schools to fewer principles is a research stretch, not building
- lives: [magic design](../../world/creatures/magic/design.md); [roadmap section 3](../roadmap.md); [feel and fun section 6](../intent/feel-and-fun.md)
- uses: creature-generator, bred-moves-and-brain, grown-body-parts, element-effects, lingering-effects, floor-hazards, underfall-growth-table
- used by: none
- try: none yet

### rooms-and-friends
- is: rooms people can enter and leave freely, with challenge and fellowship together: link entry, exit and co-op timing, mixed progression and a stronger partner who cannot erase the challenge.
- aka: rooms you come and go from, drop in, fellowship, multiplayer vs monster, join a friend, peer-to-peer only
- kind: stream
- state: OWED (owner 2026-12-23); design only (0045, three questions for the owner at its end); the drop-in lobby is built in `net` but the rooms rework is NOT BUILT (engine.md)
- lives: [0045 rooms](../../design/exploration/0045_rooms_you_come_and_go_from.md); [regions](../../design/regions.md); [roadmap section 3](../roadmap.md)
- uses: net-lobby-drop-in, net-meeting-lines, net-rollback-session, online-play, player-groups, world-regions, regions-session-watch
- used by: none
- try: `./scripts/test-all.py -p net --only drop_in`
