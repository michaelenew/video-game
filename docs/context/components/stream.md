# Components: streams (workstreams, each a player outcome)

A stream has its own state and a `uses:` line naming what it stands on, including uses that are OWED. A stream's state is about the outcome, never about the systems inside it.

### underfall-climb-out
- is: the first hour's opening playable stretch: wake beside the wreck as a Recruit, arm from the wagon, cross the lake, climb the fall and leave the pit.
- aka: the climb, step 1 of the way to a playable hour, waking orders, the Underfall experience (as a player outcome), the first five minutes
- kind: stream
- state: BUILT (roadmap step 1); owner 2027-01-02: climb is trivial and the rest of the Underfall is unsubstantial (first-hour-length.md), so it is BUILT but not yet good; no person's timed climb of the newest layout recorded
- lives: [first hour](../first-hour.md#the-way-through-stage-by-stage); [roadmap](../roadmap.md); [first-hour-length](../intent/first-hour-length.md); [first hour direction](../../world/first-hour/direction.md); [first hour plan](../../world/first-hour/plan.md); [ease12 round](../../world/ease12/README.md)
- uses: underfall-wake-ledge, underfall-wreck-site, underfall-lake-crossing, underfall-tree-root, underfall-climb, underfall-summit, underfall-summit-camp, underfall-pit-roof, novice-recruit-kit, novice-wreck-start, voice-on-screen, dying-hunter-drawn, glide-pods, morph-companion, underfall (design: the climb is through the Underfall map; docs/context/first-hour.md), underfall-onboarding (design: owed; the place should teach the start of this stretch; docs/context/roadmap.md section 3)
- try: `cargo run --release -p tell -- walk underfall`; `cargo run --release -p game -- --underfall --novice`

### underfall-threat
- is: the umbrella for making the rest of the Underfall threatening and worth the walk: the pass breaker as a clock, a beast in the water (with fins, not the virus look), one unbeatable monster and one or two near-unbeatable escapable ones, a reasonably beatable guardian at the tree root, a fair ledge fight on the way to the fall. Each piece is its own stream below.
- aka: the Underfall experience, more threatening Underfall, creatures in the water, the waterfall fight, guardian at the pods, claude/underfall-threat
- kind: stream
- state: ON BRANCH `claude/underfall-threat` (opened 2027-01-02; 38 commits past this line, none on main; read from its docs, not re-run): the pass breaker clock, the lake beast and the lookout ledge fight are BUILT IN SIMULATION there and unreviewed in the game; no tree-root guardian and no big slow near-unbeatable monster exist yet; branches.md still says "first report (no building) awaited", which is stale; each sub-stream carries its own state
- lives: [branches](../branches.md); [first-hour-length](../intent/first-hour-length.md); [components intent](../intent/components.md); [Underfall](../places/underfall.md)
- uses: underfall-pass-clock, underfall-water-beast, underfall-ledge-fight, underfall-pod-guardian, underfall-unbeatable-monsters, fight-numbers, underfall-lake-crossing, underfall-tree-root, underfall-climb, underfall-west-bank, pass-breaker-monster, heave-plates (ON BRANCH use), water-beast, bred-creatures, underfall (design: the umbrella makes this place threatening; owner 2027-01-02, docs/context/intent/first-hour-length.md; docs/context/branches.md claude/underfall-threat), underfall-climb-out (design: the threat is added to this stretch; docs/context/intent/first-hour-length.md)
- try: `git log origin/claude/underfall-threat --oneline` (38 commits past this line on 2027-01-02); its test files `crates/sim/tests/underfall_beast.rs`, `underfall_ledge.rs`, `underfall_pass_breaker.rs` are on that branch only (not run here)

### intro-scene-opening
- is: the opening film: the recorded march, the real upper-bowl fight, the collapse through the ground and the handoff to a lone Recruit (Story plays both recordings; Space skips to the Recruit).
- aka: the intro cutscene, the opening, intro scene, the cinematic, the column, the recordings, introfilm, `--scene`, `--introfilm`, the opening attack
- kind: stream
- state: PAUSED (owner 2026-12-26; places.md); the owner asked instead to play the predator first (2026-12-29), found the look, reveal and ground break wanting (2026-12-30), and on 2027-01-02 put the opening cinematic behind solid gameplay ("I would rather have the gameplay solid"; focus week: the opening's art review is not this week); streams.md still describes Story playing both recordings and a handoff test, so what "paused" covers (recordings retained, no new directing) is not verified
- lives: [intro scene](../first-hour/intro-scene.md); [opening review](../intent/intro-review.md); [script](../../world/intro/script.md); [opening (first plan, superseded)](../../design/opening.md); [staging](../../world/intro/staging.md); [systems plan](../../world/intro/systems-plan.md)
- uses: intro-cutscene, intro-camera-work, intro-crew-script, heave-plates, heave-bowl-failure, pass-breaker-monster, harpoon-cart, harpoon-irons, cart-drawn, drawn-soil-mesh, underfall-bowl, underfall-wreck-site, opening-tapes, opening-sound, replay-tape, player-abilities (the recorded crew uses real advanced moves), opening-look-and-reveal, bowl-continuity, underfall (design: the film ends in the collapse into the Underfall; docs/context/first-hour/intro-scene.md)
- try: `cargo run --release -p game -- --introfilm`; `cargo test --release -p sim --test scene`

### pass-breaker-gameplay
- is: the playable upper-bowl ambush: a burrowing animal's wake gives itself away, the hunter reads it, provokes it or steps clear of the eruption; the ground breaks as plates.
- aka: the quarry (ambiguous: also the first hunt's animal), the tail, the tail lure, the live ambush, ground break, predator first, the burrower, the playable tail
- kind: stream
- state: PARTLY: the live ambush is BUILT (`--ambush`); the crest is drawn as a smooth swell, which the owner rejected 2027-01-02 ("looks like a wave sim", use the plates): using `sim::heave` plates is OWED on this line (see pass-breaker-ground-plates); the fight sheet has no row for the pass breaker (OWED)
- lives: [quarry](../first-hour/quarry.md); [ground break](../first-hour/ground-break.md); [owner decision](../intent/intro-review.md#play-the-predator-first--owner-decision-2026-12-29)
- uses: pass-breaker-monster, heave-plates (OWED), pass-breaker-ground-plates, pass-breaker-ground, pass-breaker-drawn, underfall-bowl, underfall-west-bank, opening-sound, fight-sheet (OWED: no row), sound-cues
- try: `cargo run --release -p game -- --ambush 24`; `./scripts/test-all.py -p sim --only quarry_ambush`

### first-hunt
- is: the small first hunt past Harrowgate's west saddle: one warned animal (seed 33:5, bred kind 65) to read and beat, whose plate earns the class.
- aka: the first hunt, the quarry (ambiguous: also the pass breaker), the small hunt, the first kill, the first job, west-road hunt, practice (`--harrowgate`)
- kind: stream
- state: PARTLY: built in simulation and laid on arrival (roadmap step 5); reviews found the hunt incl. a ranged win; owner (2026-12-30) found it unsatisfying and (2027-01-02) wants it to be the repeatable challenge, forcing a fight or a skilled evasion (timed dodges); hand-tuning is in the history of this line from `claude/first-hour-fights` (not on main)
- lives: [first hunt](../creatures/first-hunt.md); [crossing review](../creatures/crossing-review.md); [knockdown effect](../creatures/first-hunt-knockdown.md); [fight feel](../intent/fight-feel.md)
- uses: first-hunt-animal, first-hunt-young, first-hunt-rules, first-hunt-pose, bred-creatures, harrowgate-west-road, harrowgate-camp, aiming, knockdown-recovery, hunt-scripted-hunter, fight-sheet, fight-numbers, floor-signs-telegraphs, camp-fire-rest, kit-recruit, recruit-first-job
- try: `cargo run --release -p game -- --harrowgate --p1 reaver`; `./scripts/cargo.sh run --release -p hunt --bin bredfight -- --kind 65 --by beginner --class champion --repeats 10`

### class-advancement
- is: the class is earned at Harrowgate: the Recruit hunts alone, lifts the loose plate (X) and hands it to a camp hunter (X), which is the class, the flash and the notch; the teacher then teaches the new class.
- aka: the advancement moment, the notch, the class choice, the first job grant, becoming, level-up flash, the plate handover, step A, step D, progression, parked progression, novices and subclasses
- kind: stream
- state: PARTLY: sim and game built 2027-01-02 (`Player::becoming`, camp hunters, X Hand over, flash and Ascend cue); owner judges it from films with sound (`scripts/advancement-film.sh`); tell, play and rig partly still read the old summit choice (streams.md, not re-verified); the owner wants one simple distinct animation after a longer build-up; `claude/camp-advancement` holds 3 commits not in this line (the captain points a newcomer west; first-view study)
- lives: [streams](../streams.md); [classes](../classes.md); [0039](../../design/exploration/0039_class_advancement.md); [advancement films](../../world/first-hour/advancement/advancement_champion.mp4); [parked progression (historical)](../../design/parked.md); [first hour class advancement](../../world/first-hour/class-advancement.md); [choice status (history)](../../world/first-hour/choice-status.md)
- uses: harrowgate-camp, harrowgate-training-yard, underfall-summit-camp, class-advance-table, kit-recruit, advancement-flash, sound-advancement-cue, camp-fire-rest, first-hunt, player-abilities (OWED: the ability unlock after the class is withheld), character-creation, class-courses (design: the teacher teaches the new class by its courses; docs/context/classes.md, intent.md 2026-12-27), screenshot-reel-tools (design: the owner judges advancement from films; docs/context/streams.md)
- try: `cargo run --release -p tell -- journey champion`; `./scripts/advancement-film.sh`

### camp-before-the-hunt
- is: give the camp things to try before the hunt (2 to 7 minutes) so players walk past what they cannot yet do without advancement; the pieces are camp-east-arrival (built) and camp-span-and-trainees (owed); a way to the hunt that leaves from the camp's far side.
- aka: the camp plan, things to do in camp, walk past what you cannot do, the shelf course above camp (the Span, NOT the Shelf tier), the yard and Recruit courses, trainees
- kind: stream
- state: PARTLY: plan step 1 BUILT 2027-01-02; the Span, the courses and the trainees are not built (plan header); on `claude/camp-advancement` per branches.md
- lives: [plan](../../design/plans/camp-before-the-hunt.md); [shelf plan](../../design/plans/camp-shelf.md); [branches](../branches.md)
- uses: camp-east-arrival, camp-span-and-trainees, harrowgate, harrowgate-east-rise, harrowgate-training-yard, class-courses, lit-way-decision, first-hour-evidence
- try: `cargo run --release -p sim --example camp_plan -- walk` (from the plan text); `python3 scripts/camp-plan-picture.py`

### lit-way-decision
- is: the mainline path to the first hunt is lit, not said: hunters' lit stakes with a crest banner (`--way stakes`; not the default since 2027-01-02) or amber lozenges with a crest diamond, from the bend to the saddle, and back from anywhere with the plate; the owner is choosing.
- aka: the lit way, markers, the way, guidance, `--way lozenges`, `--way none`, blindingly obvious, the gold diamond, WAY_LOOK
- kind: stream
- state: PARTLY: three looks built 2027-01-02 (`WAY_LOOK` = none by default from 2027-01-02, the owner's call; stakes; lozenges; `--way none` draws no way, verified in `crates/game/src/camp/guidance.rs`); owner's choice open; blind probes with no way (first-hour/evidence-no-way.md): 3 of 4 model walkers found the hunt unmarked, later and by luck, 1 never did, so markers make it the same 14 s for everyone; owner: "if blind playtesters find the hunt without markers, then no markers"; human walk owed; intent/first-hour-length.md still says `--way none` is owed, which is stale
- lives: `crates/game/src/camp/guidance.rs`; `crates/sim/src/harrow/way.rs`; [first hour](../first-hour.md#finding-training-and-returning-proof); [camp plan](../../design/plans/camp-before-the-hunt.md); [no-way walks](../first-hour/evidence-no-way.md); [owner](../intent/first-hour-length.md)
- uses: harrowgate-west-road, harrowgate-camp, lit-way-look, first-hour-evidence (design: the way is decided on blind-walk evidence; docs/context/first-hour/evidence-no-way.md), blind-playtest-rig (design: the no-way probes were blind walks; docs/context/first-hour/evidence-no-way.md), camp-east-arrival, one-platform-rule
- try: `cargo run --release -p game -- --harrowgate --way lozenges` (flag from streams.md); `./scripts/test-all.py -p sim --only harrow_way`

### knockdown-recovery
- is: a heavy blow sends a fighter off balance, through the air and onto the ground, with a readable get-up and a punish window; small bred kinds are thrown by the same rule.
- aka: knockdown, the fighter fall, impact recovery, launch, Fall::from_hit, thrown blows, floored, repeat-launch rule, codex/impact-recovery
- kind: stream
- state: PARTLY: the fighter fall is built and `codex/impact-recovery` is in this line; `claude/combat-recovery` (opened 2027-01-02) has 2 commits (films) not in this line and is not on main; the bred small-kind throw is built and awaiting review and the view's pose; ledge fall for bred bodies built (`tests/ledge_fall.rs`)
- lives: [recovery](../intent/recovery.md); [knockdown by kind](../creatures/knockdown-by-kind.md); [thrown blows](../creatures/thrown-blows.md); [first-hunt-knockdown](../creatures/first-hunt-knockdown.md); `crates/sim/tests/ledge_fall.rs`
- uses: knockdown-fall (design: the stream builds the fall rule; docs/context/intent/recovery.md), stun-knockback (design: the fall rule builds on the stun weights; docs/context/intent/recovery.md), recovery-cue-drawn (design: the stream owns the get-up cue; docs/context/intent/recovery.md), bred-creatures, hunt-scripted-hunter (design: the stream checks its fights with the hunter; docs/context/intent/recovery.md ("hunter numbers")), frame-table-tool
- try: `cargo run --release -p hunt --example knockdown_by_kind -- --all`

### underfall-crossing-fights
- is: hand-tune the Underfall's crossing fights (ford hunter, spitter, den guard, armoured swimmer, far shore hunter) and the first hunt: baseline tables first, re-table when knockdown lands.
- aka: the crossing fights, the ford hunter, den fight, the spitter, first-hour-fights, fights worth coming back to (the waterfall ledge fight is underfall-ledge-fight, a different stream)
- kind: stream
- state: PARTLY: `claude/first-hour-fights` (opened 2027-01-02) is in the history of this line, not on main; baseline tables first, re-table when knockdown lands; the comparison tool itself is BUILT; the seven crossing runs are recorded in integration-handover.md
- lives: [crossing fights](../places/underfall-exchange.md); [fight feel](../intent/fight-feel.md); [branches](../branches.md)
- uses: underfall-lake-crossing, bred-creatures, knockdown-recovery, hunt-scripted-hunter, hunt-bred-fights, fight-sheet, fight-numbers
- try: `cargo run --release -p hunt --example underfall_exchange -- 7 step den.replay`

### first-hour-evidence
- is: evidence on whether the first hour is challenging, clear and compelling without human testers: audited blind walks, the rig's measures, a count of on-screen text, the ten worst moments.
- aka: the evidence lead, blind walks, screen-only testers, tastes, the rating sheet, focused week evidence, claude/first-hour-evidence
- kind: stream
- state: PARTLY: baseline, tastes, measures, text count, ten worst moments and the no-way probes done 2027-01-02; none of it establishes enjoyment (evidence.md); the human first impressions are held until the model walks come back clean
- lives: [evidence](../first-hour/evidence.md); [no-way walks](../first-hour/evidence-no-way.md); [worst ten](../first-hour/evidence-worst-ten.md); [focus week](../intent/focus-week.md); [operations](../operations.md)
- uses: blind-playtest-rig, play-text-game, tell-prose-rig, tell-screen-text, play-sight-modes, eye-quick-picture, underfall-climb-out, first-hunt, camp-east-arrival, tell-fight-measures (design: the rig measures are defined in evidence measures; docs/context/first-hour/evidence-measures.md)
- try: `cargo run --release -p tell -- journey champion`; `python3 rig/walks.py ready underfall`

### class-courses
- is: timed target-breaking challenge courses per class at the camp's yard, with medals and hints; 32 courses built; the owner wants them to become the class tutorials.
- aka: challenge courses, courses, the teacher's lesson, target courses, tutorials (the old halls), the fifth courses
- kind: stream
- state: PARTLY: 32 courses BUILT; new courses for the gaps in course-coverage.md are PROPOSED and wait on the owner
- lives: [courses](../first-hour/courses.md); [coverage](../first-hour/course-coverage.md); [course dictionary](../../world/first-hour/courses/dictionary.md)
- uses: harrowgate-training-yard, challenge-course-tables, course-hud-and-targets, look-targets, hunt-course-runners, tell-fair-punishing, tutorial-halls, arenas-and-dev-rooms, frame-table-tool
- try: `cargo run --release -p tell -- course champion 1`; `./scripts/test-all.py -p sim --only targetcourses`

### first-hour-length
- is: the owner's target: about 45 to 55 minutes before class advancement including retries (today about 5 minutes of content): a harder Underfall, a repeatable challenge and reward, a distinct advancement animation.
- aka: first hour pacing, five minutes, the impossible challenge, the hour, playable hour
- kind: stream
- state: PROPOSED (owner direction 2027-01-02): 45 to 55 minutes is a benchmark, not a quota ("engagement over length, no padding"); the beats the owner agreed in words are now streams (clock, water beast, unbeatable monsters, guardian, ledge fight, the camp Span); none is merged to main; what fills the time after the hunt is undecided (after-the-first-hunt); roadmap step 6 NOT PLANNED
- lives: [first-hour-length](../intent/first-hour-length.md); [focus week](../intent/focus-week.md); [roadmap](../roadmap.md)
- uses: underfall-climb-out, underfall-threat, underfall-pass-clock, underfall-water-beast, underfall-ledge-fight, underfall-pod-guardian, underfall-unbeatable-monsters, first-hunt, class-advancement, camp-before-the-hunt, camp-span-and-trainees, after-the-first-hunt, fight-numbers, first-hour-evidence
- try: `cargo run --release -p tell -- journey champion` (time to first notch about 313 s practiced)

### morph-companion
- is: the optional unformed morph waiting beside the wagon: a hand offered within two metres, fed parts (F) it takes a form; saved with the hunter.
- aka: the morph, the pet, the companion, the unformed companion, tend, the heel
- kind: stream
- state: PARTLY: standalone rig fed six meals; Story starts alone with an optional companion at the wreck; unaided discovery and first feeding unchecked (streams.md 2026-12-31, not re-verified)
- lives: [morph in play](../../world/systems/morph-in-play.md); [first hour](../first-hour.md#the-novice-looting-growth)
- uses: underfall-wreck-site, tend-morph-reader, tend-morph-stance, morph-creature, morph-meal-seen, egg-and-trophies, keep-bag-and-heel, novice-wreck-start
- try: `cargo run --release -p play -- 'start underfall novice'` (then the morph commands in the play manual, inferred)

### opening-sound
- is: believable sound for the opening and the live ambush: weight, distance, surface, a distinct roof break, no marching steps.
- aka: the sound pass, the listening check, sound lead, opening listening
- kind: stream
- state: PARTLY: shared effects, live mix and listening checks recorded in sound.md; owner found the effects poor across cuts (2026-12-29); judging timbre needs ears (not verifiable by agents)
- lives: [sound](../sound.md); [opening listening](../look-and-sound/opening-listening.md); [hunt listening](../look-and-sound/hunt-listening.md)
- uses: sound-voice, sound-cues, sound-advancement-cue, sound-sheet-tool, sound-listening-check, sound-spectrum-wav, camp-fire-rest (OWED: the rest has no sound cue)
- try: `cargo run -p sound --example sheet`

### place-generator
- is: a generator for places "leaning on the lessons of the Underfall"; if a generated place is not good enough, improve the generator, do not hand-build one.
- aka: build the thing that builds the thing, world generator, place builder
- kind: stream
- state: OWED (owner 2026-12-27); not written into a design document (places.md); lessons page exists
- lives: [underfall lessons](../places/underfall-lessons.md); [places](../places.md)
- uses: underfall-growth-table, atlas-plan, fight-space-rule, fightspace-tool, terrain-asks-rule, place-standards-rule, creature-generator (the model it copies)
- try: `cargo run --release -p sim --example growthmap -- x0 x1 z0 z1 ppm out.ppm`

### refilling-animal-pool
- is: a standing pool of animals that refills after kills, some not hostile; a killed bred kind stays dead today.
- aka: animals that come back, respawning animals, the standing pool, ecology pool, many lives, the middle tier
- kind: stream
- state: OWED (agreed 2026-12-24, never started; streams.md remaining gaps)
- lives: [roadmap](../roadmap.md); [streams](../streams.md); [0039 many lives](../../design/exploration/0039_many_lives.md); [world engagement plan](../../design/plans/world-engagement.md); [pool plan](../../world/creatures/pool-plan.md)
- uses: bred-creatures, bred-record-and-body-rule, bred-homes-ecology, meadow-middle-tier, world-snapshot
- try: `python3 scripts/components.py find refill`
