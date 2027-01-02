# Components: streams (workstreams, each a player outcome)

A stream has its own state and a `uses:` line naming what it stands on, including uses that are OWED. A stream's state is about the outcome, never about the systems inside it.

### underfall-climb-out
- is: The opening of the first hour: wake beside the wreck as a Recruit, arm from the wagon, cross the lake, climb the fall and leave the pit. Worth a look for anything about the first five minutes.
- aka: the climb, step 1 of the way to a playable hour, waking orders, the Underfall experience (as a player outcome), the first five minutes
- kind: stream
- state: BUILT; owner finds the climb trivial and the rest of the Underfall thin, so it is not yet good
- lives: [first hour](../first-hour.md#the-way-through-stage-by-stage); [roadmap](../roadmap.md); [first-hour-length](../intent/first-hour-length.md); [first hour direction](../../world/first-hour/direction.md); [first hour plan](../../world/first-hour/plan.md); [ease12 round](../../world/ease12/README.md)
- consists of: underfall-wake-ledge, underfall-wreck-site, novice-wreck-start, underfall-lake-crossing, underfall-tree-root, underfall-climb, underfall-summit, underfall-summit-camp
- try: `cargo run --release -p tell -- walk underfall`; `cargo run --release -p game -- --underfall --novice`

### underfall-threat
- is: The umbrella for making the rest of the Underfall dangerous and worth the walk: a clock, a beast in the water, unbeatable monsters, a guardian at the tree root and a fair ledge fight. Each piece is its own stream below.
- aka: the Underfall experience, more threatening Underfall, creatures in the water, the waterfall fight, guardian at the pods, claude/underfall-threat
- kind: stream
- state: ON BRANCH claude/underfall-threat; clock, lake beast and ledge fight built in simulation there, unreviewed; guardian and slow monster not started; the branch note saying no building is stale
- lives: [branches](../branches.md); [first-hour-length](../intent/first-hour-length.md); [components intent](../intent/components.md); [Underfall](../places/underfall.md)
- consists of: underfall-pass-clock, underfall-water-beast, underfall-ledge-fight, underfall-pod-guardian, underfall-unbeatable-monsters
- try: `git log origin/claude/underfall-threat --oneline` (38 commits past this line on 2027-01-02); its test files `crates/sim/tests/underfall_beast.rs`, `underfall_ledge.rs`, `underfall_pass_breaker.rs` are on that branch only (not run here)

### intro-scene-opening
- is: The opening film: the recorded march, the real fight in the upper bowl, the collapse through the ground and the handoff to a lone Recruit. Could give a strong first impression once the gameplay is solid.
- aka: the intro cutscene, the opening, intro scene, the cinematic, the column, the recordings, introfilm, `--scene`, `--introfilm`, the opening attack
- kind: stream
- state: PAUSED; owner put solid gameplay ahead of the cinematic; what exactly is retained is not verified
- lives: [intro scene](../first-hour/intro-scene.md); [opening review](../intent/intro-review.md); [script](../../world/intro/script.md); [opening (first plan, superseded)](../../design/opening.md); [staging](../../world/intro/staging.md); [systems plan](../../world/intro/systems-plan.md)
- consists of: intro-cutscene, intro-crew-script, opening-tapes, opening-look-and-reveal, opening-sound, bowl-continuity
- try: `cargo run --release -p game -- --introfilm`; `cargo test --release -p sim --test scene`

### pass-breaker-gameplay
- is: The playable ambush in the upper bowl: a burrowing animal's wake gives it away, and the hunter reads it, provokes it or steps clear as it erupts and breaks the ground. Could become a signature predator encounter and a model for any hidden-threat fight.
- aka: the quarry (ambiguous: also the first hunt's animal), the tail, the tail lure, the live ambush, ground break, predator first, the burrower, the playable tail
- kind: stream
- state: PARTLY: the live ambush is built; its crest is a smooth swell the owner rejected, so shattered-earth plates are owed; no fight-sheet row
- lives: [quarry](../first-hour/quarry.md); [ground break](../first-hour/ground-break.md); [owner decision](../intent/intro-review.md#play-the-predator-first--owner-decision-2026-12-29)
- consists of: pass-breaker-monster, pass-breaker-ground, pass-breaker-drawn, underfall-bowl, opening-sound
- try: `cargo run --release -p game -- --ambush 24`; `./scripts/test-all.py -p sim --only quarry_ambush`

### first-hunt
- is: The small first hunt past the camp's west saddle: one warned animal to read and beat, whose plate earns the class. Could become the repeatable challenge that forces a fight or a skilled evasion.
- aka: the first hunt, the quarry (ambiguous: also the pass breaker), the small hunt, the first kill, the first job, west-road hunt, practice (`--harrowgate`)
- kind: stream
- state: PARTLY: built in simulation; owner finds it unsatisfying and wants it repeatable; hand-tuning sits on the unmerged claude/first-hour-fights
- lives: [first hunt](../creatures/first-hunt.md); [crossing review](../creatures/crossing-review.md); [knockdown effect](../creatures/first-hunt-knockdown.md); [fight feel](../intent/fight-feel.md)
- consists of: first-hunt-animal, first-hunt-young, first-hunt-rules, first-hunt-pose, floor-signs-telegraphs, harrowgate-west-road, camp-fire-rest, knockdown-recovery
- try: `cargo run --release -p game -- --harrowgate --p1 reaver`; `./scripts/cargo.sh run --release -p hunt --bin bredfight -- --kind 65 --by beginner --class champion --repeats 10`

### class-advancement
- is: The class is earned at the camp: the Recruit hunts alone, lifts the loose plate and hands it to a camp hunter, which grants the class with a flash, and the teacher then teaches it. Worth a look for anything about progression.
- aka: the advancement moment, the notch, the class choice, the first job grant, becoming, level-up flash, the plate handover, step A, step D, progression, parked progression, novices and subclasses
- kind: stream
- state: PARTLY: built; owner judges it from films; tell, play and rig partly still read the old summit choice; claude/camp-advancement holds newer commits
- lives: [streams](../streams.md); [classes](../classes.md); [0039](../../design/exploration/0039_class_advancement.md); [advancement films](../../world/first-hour/advancement/advancement_champion.mp4); [parked progression (historical)](../../design/parked.md); [first hour class advancement](../../world/first-hour/class-advancement.md); [choice status (history)](../../world/first-hour/choice-status.md)
- consists of: harrowgate-camp, first-hunt, class-advance-table, advancement-flash, sound-advancement-cue, veteran-class-shows, class-courses, player-abilities
- try: `cargo run --release -p tell -- journey champion`; `./scripts/advancement-film.sh`

### camp-before-the-hunt
- is: Gives the camp things to try for a few minutes before the hunt, so players walk past what they cannot yet do without advancement. Could make the camp a place to linger and hint at progression.
- aka: the camp plan, things to do in camp, walk past what you cannot do, the shelf course above camp (the Span, NOT the Shelf tier), the yard and Recruit courses, trainees
- kind: stream
- state: PARTLY: the east arrival is built; the Span, courses and trainees are owed; on claude/camp-advancement
- lives: [plan](../../design/plans/camp-before-the-hunt.md); [shelf plan](../../design/plans/camp-shelf.md); [branches](../branches.md)
- consists of: harrowgate-camp, camp-drawn, camp-east-arrival, captain-gesture, veteran-class-shows, harrowgate-training-yard, camp-span-and-trainees, lit-way-decision
- try: `cargo run --release -p sim --example camp_plan -- walk` (from the plan text); `python3 scripts/camp-plan-picture.py`

### lit-way-decision
- is: Decides how the way to the first hunt is shown: lit stakes with a banner, amber lozenges, or nothing at all, with the owner choosing. Could settle how much guidance any route needs.
- aka: the lit way, markers, the way, guidance, `--way lozenges`, `--way none`, blindingly obvious, the gold diamond, WAY_LOOK
- kind: stream
- state: PARTLY: three looks built, owner's choice open; blind walkers without markers found the hunt late or never; a human walk is owed; the first-hour-length note saying no-way is owed is stale
- lives: `crates/game/src/camp/guidance.rs`; `crates/sim/src/harrow/way.rs`; [first hour](../first-hour.md#finding-training-and-returning-proof); [camp plan](../../design/plans/camp-before-the-hunt.md); [no-way walks](../first-hour/evidence-no-way.md); [owner](../intent/first-hour-length.md)
- consists of: lit-way-look
- try: `cargo run --release -p game -- --harrowgate --way lozenges` (flag from streams.md); `./scripts/test-all.py -p sim --only harrow_way`

### knockdown-recovery
- is: A heavy blow sends a fighter off balance, through the air and onto the ground, with a readable get-up and a punish window; small creatures are thrown by the same rule. Could make combat heavier and more readable across every fight.
- aka: knockdown, the fighter fall, impact recovery, launch, Fall::from_hit, thrown blows, floored, repeat-launch rule, codex/impact-recovery
- kind: stream
- state: PARTLY: fighter fall built; a branch with films is unmerged; the small-creature throw awaits review and its pose
- lives: [recovery](../intent/recovery.md); [knockdown by kind](../creatures/knockdown-by-kind.md); [thrown blows](../creatures/thrown-blows.md); [first-hunt-knockdown](../creatures/first-hunt-knockdown.md); `crates/sim/tests/ledge_fall.rs`
- consists of: knockdown-fall, stun-knockback, recovery-cue-drawn
- try: `cargo run --release -p hunt --example knockdown_by_kind -- --all`

### underfall-crossing-fights
- is: Hand-tunes the Underfall's crossing fights (ford hunter, spitter, den guard, armoured swimmer, far-shore hunter) and the first hunt so they are worth coming back to. Baseline tables come first, then a re-table once knockdown lands.
- aka: the crossing fights, the ford hunter, den fight, the spitter, first-hour-fights, fights worth coming back to (the waterfall ledge fight is underfall-ledge-fight, a different stream)
- kind: stream
- state: PARTLY: comparison tool built; tuning sits on the unmerged claude/first-hour-fights
- lives: [crossing fights](../places/underfall-exchange.md); [fight feel](../intent/fight-feel.md); [branches](../branches.md)
- consists of: ford-hunter, den-guard, spitter, armoured-swimmer, far-shore-hunter
- try: `cargo run --release -p hunt --example underfall_exchange -- 7 step den.replay`

### first-hour-evidence
- is: Gathers evidence that the first hour is challenging, clear and compelling without human testers: audited blind walks, measures, a text count and the ten worst moments. Could show where to fix next.
- aka: the evidence lead, blind walks, screen-only testers, tastes, the rating sheet, focused week evidence, claude/first-hour-evidence
- kind: stream
- state: PARTLY: baseline and probes done; none proves enjoyment; human impressions wait until the model walks are clean
- lives: [evidence](../first-hour/evidence.md); [no-way walks](../first-hour/evidence-no-way.md); [worst ten](../first-hour/evidence-worst-ten.md); [focus week](../intent/focus-week.md); [operations](../operations.md)
- consists of: blind-playtest-rig, tell-prose-rig
- try: `cargo run --release -p tell -- journey champion`; `python3 rig/walks.py ready underfall`

### class-courses
- is: Timed target-breaking courses for each class at the camp's yard, with medals and hints, which the owner wants to become the class tutorials. Could teach each class's kit by playing.
- aka: challenge courses, courses, the teacher's lesson, target courses, tutorials (the old halls), the fifth courses
- kind: stream
- state: PARTLY: courses built; new ones for the coverage gaps are proposed and wait on the owner
- lives: [courses](../first-hour/courses.md); [coverage](../first-hour/course-coverage.md); [course dictionary](../../world/first-hour/courses/dictionary.md)
- consists of: camp-teacher, first-cuts-course, recruit-course-up, challenge-course-tables, course-hud-and-targets, look-targets, hunt-course-runners
- try: `cargo run --release -p tell -- course champion 1`; `./scripts/test-all.py -p sim --only targetcourses`

### first-hour-length
- is: The owner's target: about 45 to 55 minutes before advancement including retries, from a harder Underfall, a repeatable challenge and reward and a distinct advancement animation. It is a benchmark, not a quota.
- aka: first hour pacing, five minutes, the impossible challenge, the hour, playable hour
- kind: stream
- state: PROPOSED; engagement over length, no padding; the agreed pieces are separate streams, none on main; what follows the hunt is undecided
- lives: [first-hour-length](../intent/first-hour-length.md); [focus week](../intent/focus-week.md); [roadmap](../roadmap.md)
- consists of: underfall-experience, camp-before-the-hunt, first-hunt, class-advancement, after-the-first-hunt
- try: `cargo run --release -p tell -- journey champion` (time to first notch about 313 s practiced)

### morph-companion
- is: An optional unformed companion waiting beside the wagon: offer a hand, feed it parts and it takes a form, saved with the hunter. Could grow into a pet or ally system.
- aka: the morph, the pet, the companion, the unformed companion, tend, the heel
- kind: stream
- state: PARTLY: built in the rig; unaided discovery and first feeding are unchecked
- lives: [morph in play](../../world/systems/morph-in-play.md); [first hour](../first-hour.md#the-novice-looting-growth)
- consists of: tend-morph-reader, tend-morph-stance, morph-creature, morph-meal-seen, egg-and-trophies, keep-bag-and-heel
- try: `cargo run --release -p play -- 'start underfall novice'` (then the morph commands in the play manual, inferred)

### opening-sound
- is: Believable sound for the opening and the live ambush: weight, distance, surface, a distinct roof break and no marching steps. Worth a look for any sound work in the world.
- aka: the sound pass, the listening check, sound lead, opening listening
- kind: stream
- state: PARTLY: effects, mix and checks recorded; owner found the effects poor; timbre needs ears, not agents
- lives: [sound](../sound.md); [opening listening](../look-and-sound/opening-listening.md); [hunt listening](../look-and-sound/hunt-listening.md)
- consists of: sound-cues, sound-advancement-cue
- try: `cargo run -p sound --example sheet`

### place-generator
- is: A generator for places that leans on the lessons of the Underfall; if a generated place is not good enough, the generator is improved rather than a place hand-built. Could speed up building the world.
- aka: build the thing that builds the thing, world generator, place builder
- kind: stream
- state: OWED; not yet in a design document; a lessons page exists
- lives: [underfall lessons](../places/underfall-lessons.md); [places](../places.md)
- try: `cargo run --release -p sim --example growthmap -- x0 x1 z0 z1 ppm out.ppm`

### refilling-animal-pool
- is: A standing pool of animals that refills after kills, some of them not hostile. Could make the world feel alive and support repeated hunting.
- aka: animals that come back, respawning animals, the standing pool, ecology pool, many lives, the middle tier
- kind: stream
- state: OWED; agreed, never started; a killed creature stays dead today
- lives: [roadmap](../roadmap.md); [streams](../streams.md); [0039 many lives](../../design/exploration/0039_many_lives.md); [world engagement plan](../../design/plans/world-engagement.md); [pool plan](../../world/creatures/pool-plan.md)
- consists of: bred-homes-ecology, meadow-middle-tier
- try: `python3 scripts/components.py find refill`
