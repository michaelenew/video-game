# Tool components: the scripted hunter's parts, `hunt` (slice 2A, part 3)

Parts of [hunt-scripted-hunter](tool.md#hunt-scripted-hunter). Format: [README](README.md). Dates are `git log -1` dates of the main file.

### hunt-class-plans
- is: how each class fights a creature, as one hunter plan per creature, with the names its report calls things
- aka: hunt::class, hunt::plans, plan per creature, class plans, the hunter
- kind: tool
- state: BUILT (last touched 2026-12-31); `tests/class.rs`, `brackenmaw.rs`, `veilstalker.rs`, `packs.rs`, `first_hunt_caster.rs`
- lives: `crates/hunt/src/class.rs`; `crates/hunt/src/plans`; `crates/hunt/tests/class.rs`; `crates/hunt/tests/packs.rs`
- needs: aiming, move-tables, hand-built-monsters
- used by: hunt-scripted-hunter, hunt-report, hunt-course-runners (conceptual: course_plans are the course counterpart - no call), tell-prose-rig
- try: `./scripts/test-all.py -p hunt --only class,packs`

### hunt-report
- is: judging whether a fight is any good: the report, and the replay judge that applies the scripted hunter's measures to a person's fight
- aka: hunt::report, hunt::replay, fight report, judge a replay, the report
- kind: tool
- state: BUILT (last touched 2026-12-31); `tests/replay.rs`, `fight.rs`, `window.rs`, `windows.rs`; bins `fight`, `replay`
- lives: `crates/hunt/src/report.rs`; `crates/hunt/src/replay`; `crates/hunt/src/bin/fight.rs`; `crates/hunt/src/bin/replay.rs`; `crates/hunt/tests/replay.rs`
- needs: replay-tape, fight-sheet, hunt-class-plans
- used by: hunt-scripted-hunter, tell-prose-rig, hunt-link-lag
- try: `./scripts/cargo.sh run --release -p hunt --bin fight`; `./scripts/test-all.py -p hunt --only replay,fight`

### hunt-duel
- is: a sparring partner that fights a fighter rather than the creature
- aka: hunt::duel, duel bot, sparring bot, versus bot, training dummy, --bot, Difficulty levels
- kind: tool
- state: BUILT (last touched 2026-12-31); `tests/duel.rs`, `sim/tests/duel.rs`; bin `duel`
- lives: `crates/hunt/src/duel`; `crates/hunt/src/bin/duel.rs`; `crates/hunt/tests/duel.rs`; [sparring bot design](../../design/sparring.md)
- needs: aiming, kit-dual-mage
- used by: hunt-scripted-hunter
- try: `./scripts/cargo.sh run --release -p hunt --bin duel`

### hunt-course-runners
- is: scripted runners of the challenge courses: a good one (its time is the hunter's time) and a beginner, plus what each class's runner tries beyond the plain presses, one file per class
- aka: hunt::course, hunt::course_plans, course runner, beginner runner, bin targets, good runner
- kind: tool
- state: BUILT (last touched 2026-12-31); `tests/courses.rs`; bin `targets`
- lives: `crates/hunt/src/course.rs`; `crates/hunt/src/course_plans`; `crates/hunt/src/bin/targets.rs`; `crates/hunt/tests/courses.rs`
- needs: challenge-course-tables, hunt-class-plans (conceptual: course_plans are the course counterpart - no call)
- used by: class-courses, tell-fair-punishing
- try: `./scripts/test-all.py -p hunt --only courses`

### hunt-bred-fights
- is: the hunter against a bred creature (the Underfall's dozen): first fights with the bred pool, plus the bins `bredfight`, `quarryfight`, `brood`
- aka: hunt::bred, bredfight, quarryfight, brood fight
- kind: tool
- state: BUILT (last touched 2027-01-02)
- lives: `crates/hunt/src/bred.rs`; `crates/hunt/src/bin/bredfight.rs`; `crates/hunt/src/bin/brood.rs`; `crates/hunt/src/bin/quarryfight.rs`; [hunts 2026-12-24](../../world/creatures/hunts-2026-12-24.md); [hunts for people](../../world/creatures/hunts-2026-12-24-people.md)
- needs: bred-creatures, hunt-class-plans, hunt-report
- used by: hunt-scripted-hunter, pass-breaker-monster
- try: `./scripts/cargo.sh run --release -p hunt --bin bredfight`

### hunt-hand-audit
- is: "could a hand have done this?": an audit of a tape, not of the code that wrote it (did the inputs look human)
- aka: hunt::hand, hand audit, human-ness of a tape, replay audit
- kind: tool
- state: BUILT (last touched 2026-12-31); `tests/hand.rs`; bin `hand`
- lives: `crates/hunt/src/hand`; `crates/hunt/src/bin/hand.rs`; `crates/hunt/tests/hand.rs`
- needs: replay-tape, hunt-report
- used by: opening-tapes (conceptual: the audit is run over the tapes - they do not call it)
- try: `./scripts/test-all.py -p hunt --only hand`

### hunt-link-lag
- is: the link laid beside the fight: where a match against a person got laggy and why (`docs/design/replays.md` section 6)
- aka: hunt::link, link lag, laggy match, replay vs link
- kind: tool
- state: BUILT (last touched 2026-12-31); not verified whether a live lag log is still produced
- lives: `crates/hunt/src/link.rs`; [replays](../../design/replays.md)
- needs: replay-tape, net-rollback-session (conceptual: reads the link record a tape keeps - no net code)
- used by: (none known)
- try: `grep -rn "link::" crates/hunt/src | head`

### hunt-water-fights
- is: the Brackenmaw hunted on the Underfall's shore, and two water questions asked by scripted swimmers: can a swimmer keep the Brackenmaw at a distance (`waterfight --keep`), and what do shots at range do in the water (`--range`)
- aka: hunt::shore, hunt::water_keep, hunt::water_range, waterfight, keeping it off, fighting in water
- kind: tool
- state: BUILT (last touched 2026-12-31); `tests/out_of_the_water.rs`; findings: docs/world/water-bodies
- lives: `crates/hunt/src/shore.rs`; `crates/hunt/src/water_keep.rs`; `crates/hunt/src/water_range.rs`; `crates/hunt/src/bin/waterfight.rs`; `crates/hunt/tests/out_of_the_water.rs`; [keeping it off](../../world/water-bodies/keeping-it-off.md); [fighting in water](../../world/water-bodies/fighting-in-water.md); [shore hunt](../../world/creatures/shore-hunt.md); [what carries further](../../world/creatures/carry.md)
- needs: brackenmaw, water-beast, hunt-class-plans, underfall-lake-crossing
- used by: underfall-crossing-fights
- try: `./scripts/cargo.sh run --release -p hunt --bin waterfight -- --keep`
