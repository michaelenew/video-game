# Components: streams, part 3 (camera, creatures, the rig, what follows the hunt, the wider game)

Workstreams the owner asked for or floated that had no entry of their own. Sources read 2027-01-02: `roadmap.md`, `roadmap/*.md`, `intent.md`, `intent/*.md`, `first-hour.md`, `streams.md`. Ideas the owner floated and said not to build (gathering, ranks, training monsters) are not streams: they are listed in `roadmap.md` section 5.

### simpler-camera
- is: A camera always centred on the character, with zoom set only by ground or a solid blocking the view, one smooth curve below the horizon and the same mouse response everywhere, so things go where the crosshair is. Could tidy camera behaviour in sky, at the feet and in jumps.
- aka: the camera simplification, the boom camera zones, camera backlog, the pull-in at the floor
- kind: stream
- state: OWED; minor backlog, the camera works well now; the pull-in near the floor is already built, so an intent note calling it on a branch is stale
- lives: [roadmap section 3](../roadmap.md); [camera](../engine/camera.md); [intent section 1](../intent.md)
- uses: camera-rig, camera-eye, aiming, one-aim-rule, see-through-window, camcheck-tool, terrain-queries
- try: `cargo run -p view --example camcheck -- <arena> "x,z,from; ..."` (from engine/camera.md)

### creature-generator-next
- is: Adapts the creature grower to produce the diversity built by hand for the Underfall and the first hunt: habitat for open country, threat traits, a review of generated animals and a decision on the drifted table. Could make new creatures cheaply.
- aka: the generator, grow the creature, adapt the grower, habitat for open country, threat traits, rebake the table, the review of generated animals
- kind: stream
- state: PAUSED for focus week; habitat, threat traits and the review are owed; re-baking waits on the owner
- lives: [generator](../creatures/generator.md); [creatures](../creatures.md); [focus week](../intent/focus-week.md); [roadmap section 3](../roadmap.md); [calibration](../../world/creatures/generator/calibration.md)
- uses: creature-generator, creature-generator-tools, bred-table, bred-kinds, grown-body-parts, creature-skins, brood-coats, species-looks, crossbreed-hand-edits, fight-sheet, underfall-crossing-fights, first-hunt
- try: `cargo run --release -p sim --example growthmap -- x0 x1 z0 z1 ppm out.ppm` (the place growth map; the creature searches are under the creature-generator-tools entry)

### animal-groups-and-packs
- is: Groups of one kind with variation in size, sex and young that feel alike and fight together, in clusters with open ground between them, with more than four awake at once. Could make hunts against packs and herds.
- aka: packs, species clusters, knots, groups feel like one kind, more than four animals live, a monster every couple of metres
- kind: stream
- state: PARTLY: eight awake is built and the clusters are in the code, though creatures.md wrongly says on a branch; fighting together and draw cost are owed
- lives: [creatures](../creatures.md); [late December](../intent/late-december.md); [engine](../engine.md); [streams](../streams.md)
- uses: bred-creatures, bred-record-and-body-rule, bred-homes-ecology, critters-and-packs, creature-generator, bred-moves-and-brain, perception-filter, frame-budget-rule, distant-creatures-drawn
- try: `./scripts/test-all.py -p sim --only bred_world,ecology`

### surface-contact-marks
- is: A mark where any move touches any surface, as water splashes do now, so players can judge their moves' range and feel the world answer. Could make every move read better.
- aka: splashes on every surface, the doom splash, hit marks on the ground, a mark where a thrown body meets a surface
- kind: stream
- state: OWED; only water answers today; a small item if it comes cheaply with a landing
- lives: [late December](../intent/late-december.md); [focus week](../intent/focus-week.md); `crates/view/src/splash.rs`
- uses: splash-drawn, hit-resolution, overlay-hitbox-rule
- try: none yet

### prose-rig-calibration
- is: Makes the game told in prose trustworthy, so agents can judge feel without the owner: readers that agree, narration covering the time between actions, numbers for fair and punishing, and calibration against the owner's ratings and other games.
- aka: the rig, the prose harness, spot checks, the rating sheet, calibration, juice and failure steps, a novel not a table
- kind: stream
- state: PARTLY: narration, readers, spot check and rating sheet built; owner's ratings awaited; downtime narration and calibration owed
- lives: [feel and fun section 6](../intent/feel-and-fun.md); [juice, failure, calibration](../../design/juice-failure-calibration.md); [gameplay threads](../roadmap/gameplay-threads.md); [rating sheet](../../world/ops/owner-rating-sheet-2026-12-28.md); [operations](../operations.md)
- uses: tell-prose-rig, tell-narration, tell-readers, tell-verb-sheet, tell-fair-punishing, tell-screen-text, eye-words, play-text-game, blind-playtest-rig, first-hour-evidence
- try: `cargo run --release -p tell -- sheet --out FILE` (regenerates the owner's rating sheet, per streams.md)

### operational-efficiency
- is: Nobody waits on a build or a test instead of working: every regular check has an owner, a measured time, a target and a last-looked date, and a check over target is reported the same turn. Could keep the build loop fast.
- aka: the page test is a bottleneck, build and test time, check times, the gate's ten slowest, the engine seat, BUILD ALERT
- kind: stream
- state: PARTLY: rules written; table targets are proposed until confirmed; efficiency lead on claude/check-times; the coordinator holds the empty engine seat
- lives: [code health](../code-health.md#operational-efficiency); [engine open work](../engine/open-work.md); [build budgets](../../world/budgets/build.md)
- uses: gate-and-test-runner, cargo-build-scripts, web-smoke-tool, screenshot-reel-tools, setup-tools-script, profile-readout, frame-budget-rule
- try: `./scripts/cargo.sh --report` (today's build time); the gate prints `slowest programs:` at its end

### underfall-load-time
- is: The Underfall loads in a second or two, and the waterfall hole no longer slows the whole game. Could fix the game's worst cold-start and frame hitch.
- aka: load at build time, cold start, the frame cost at the waterfall, the slow hole, far surfaces cast no shadows
- kind: stream
- state: OWED; a one-page proposal exists; the shadow mend (far surfaces cast none) is unbuilt
- lives: [load at build time](../../world/engine-wip/load-at-build-time.md); [roadmap section 3](../roadmap.md); [engine](../engine.md)
- uses: frame-budget-rule, pipelines-warm-rule, pipeline-warm-up, distance-streaming, still-shadow, falls-drawn, underfall-pit-roof, profile-readout
- try: `./scripts/profile.sh` (from CLAUDE.md; arguments not verified)

### after-the-first-hunt
- is: What the player does once the first hunt has earned the class: a larger world is offered, with reasons to go out and come back and something worth pursuing that is not just a higher number. Could shape the game beyond the first hour.
- aka: roadmap step 6, what follows the hunt, the next hunt, beyond camp, the first hour beyond the hunt, a town with contracts, drops
- kind: stream
- state: OWED; undecided and not planned; not this week
- lives: [roadmap section 2](../roadmap.md); [first job](../intent/first-job.md); [world plan](../roadmap/world-plan.md); [drops proposal](../../world/creatures/drops-proposal.md)
- uses: first-hunt, class-advancement, harrowgate-west-road, egg-and-trophies, trophies-and-cairns, class-courses, refilling-animal-pool, bred-creatures, meadow-middle-tier, valley-roaming
- try: none

### lost-fight-and-defeat
- is: What losing a fight costs: the player knows why they lost, can retry at once, loses no progress unfairly, and a long-term death penalty waits. Could settle how failure feels.
- aka: what happens when you lose, defeat, retry, the three ways, Backspace restart
- kind: stream
- state: PROPOSED; three ways written, none chosen; today a defeat returns to the camp road and Backspace restarts the hunt
- lives: [lost fight](../../world/lost-fight/README.md); [first hour](../first-hour.md#the-first-hunt); [gameplay threads](../roadmap/gameplay-threads.md)
- uses: first-hunt-rules, camp-fire-rest, replay-tape, world-snapshot, harrowgate-camp, keep-bag-and-heel, fight-hud, fight-numbers
- try: `cargo run --release -p tell -- journey champion` (takes hits until defeated, then fights again)

### character-creation
- is: A Recruit has a name, a crest and a local save slot, and a saved hunter returns to the wreck or the camp; a fuller character builder waits. Could grow into a fuller builder.
- aka: characters, the character builder, the front door's Characters screen, keep and play, the crest, roster
- kind: stream
- state: PARTLY: names, colours, marks, slots and camp checkpoints built; no model editor
- lives: [first hour, keeping a hunter](../first-hour.md#keeping-a-hunter); [front door](../../world/front-door/README.md); [delivery](../roadmap/first-hour-delivery.md)
- uses: front-door-screens, player-settings, character-builder, class-models-drawn, keep-bag-and-heel, class-advance-table, replay-tape, novice-wreck-start
- try: `FRONT_CHARACTERS=1` mode of `crates/web/front-smoke.mjs` (per first-hour.md)

### magic-schools-beyond-stone
- is: The magic schools other than stone get attacks and drawing, and the world itself has rules of magic (floating rocks that fade, jets of air, light paired with dark) that a place and its animals share. Could give each place a dominant magic.
- aka: schools of magic, the eight schools, the eigen-decomposition of schools, a dominant school per place, magic in the world
- kind: stream
- state: OWED; design accepted, only stone attacks built; reducing the schools to fewer principles is research
- lives: [magic design](../../world/creatures/magic/design.md); [roadmap section 3](../roadmap.md); [feel and fun section 6](../intent/feel-and-fun.md)
- uses: creature-generator, bred-moves-and-brain, grown-body-parts, element-effects, lingering-effects, floor-hazards, underfall-growth-table
- try: none yet

### rooms-and-friends
- is: Rooms people can enter and leave freely, with challenge and fellowship together: joining, leaving and co-op timing, mixed progression, and a stronger partner who cannot erase the challenge. Could support drop-in play with friends.
- aka: rooms you come and go from, drop in, fellowship, multiplayer vs monster, join a friend, peer-to-peer only
- kind: stream
- state: OWED; design only, with three questions for the owner; the drop-in lobby is built in the network layer but the rooms rework is not
- lives: [0045 rooms](../../design/exploration/0045_rooms_you_come_and_go_from.md); [regions](../../design/regions.md); [roadmap section 3](../roadmap.md)
- uses: net-lobby-drop-in, net-meeting-lines, net-rollback-session, online-play, player-groups, world-regions, regions-session-watch
- try: `./scripts/test-all.py -p net --only drop_in`
