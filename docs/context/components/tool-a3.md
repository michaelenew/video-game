# Tool components: the scripted hunter's parts, `hunt` (slice 2A, part 3)

Parts of [hunt-scripted-hunter](tool.md#hunt-scripted-hunter). Format: [README](README.md). Dates are `git log -1` dates of the main file.

### hunt-class-plans
- is: How each class fights each creature, written as a plan per creature that the scripted hunter follows, with the names its report uses. Could check a new creature against every class.
- aka: hunt::class, hunt::plans, plan per creature, class plans, the hunter
- kind: tool
- state: BUILT
- lives: `crates/hunt/src/class.rs`; `crates/hunt/src/plans`; `crates/hunt/tests/class.rs`; `crates/hunt/tests/packs.rs`
- needs: aiming, move-tables, hand-built-monsters
- try: `./scripts/test-all.py -p hunt --only class,packs`

### hunt-report
- is: Judges whether a fight is any good, and applies the same measures to a person's recorded fight. Could compare human play with the scripted hunter.
- aka: hunt::report, hunt::replay, fight report, judge a replay, the report
- kind: tool
- state: BUILT
- lives: `crates/hunt/src/report.rs`; `crates/hunt/src/replay`; `crates/hunt/src/bin/fight.rs`; `crates/hunt/src/bin/replay.rs`; `crates/hunt/tests/replay.rs`
- needs: replay-tape, hunt-class-plans
- try: `./scripts/cargo.sh run --release -p hunt --bin fight`; `./scripts/test-all.py -p hunt --only replay,fight`

### hunt-duel
- is: A sparring partner that fights a fighter rather than a creature. Could support testing player-against-player balance.
- aka: hunt::duel, duel bot, sparring bot, versus bot, training dummy, --bot, Difficulty levels
- kind: tool
- state: BUILT
- lives: `crates/hunt/src/duel`; `crates/hunt/src/bin/duel.rs`; `crates/hunt/tests/duel.rs`; [sparring bot design](../../design/sparring.md)
- needs: aiming, kit-dual-mage
- try: `./scripts/cargo.sh run --release -p hunt --bin duel`

### hunt-course-runners
- is: Scripted runners of the challenge courses, a good one whose time is the hunter's time and a beginner, plus what each class tries beyond plain presses. Could set medal times and show whether a course is beatable.
- aka: hunt::course, hunt::course_plans, course runner, beginner runner, bin targets, good runner
- kind: tool
- state: BUILT
- lives: `crates/hunt/src/course.rs`; `crates/hunt/src/course_plans`; `crates/hunt/src/bin/targets.rs`; `crates/hunt/tests/courses.rs`
- needs: challenge-course-tables
- try: `./scripts/test-all.py -p hunt --only courses`

### hunt-bred-fights
- is: The scripted hunter against the bred creatures, the Underfall's dozen: first fights with the bred pool, plus programs for the quarry and broods. Could check any new bred kind before people meet it.
- aka: hunt::bred, bredfight, quarryfight, brood fight
- kind: tool
- state: BUILT
- lives: `crates/hunt/src/bred.rs`; `crates/hunt/src/bin/bredfight.rs`; `crates/hunt/src/bin/brood.rs`; `crates/hunt/src/bin/quarryfight.rs`; [hunts 2026-12-24](../../world/creatures/hunts-2026-12-24.md); [hunts for people](../../world/creatures/hunts-2026-12-24-people.md)
- needs: bred-creatures, hunt-class-plans, hunt-report
- try: `./scripts/cargo.sh run --release -p hunt --bin bredfight`

### hunt-hand-audit
- is: Asks whether a human hand could have made a recorded set of inputs: it audits a tape, not the code that wrote it. Could catch inhuman feats in recordings.
- aka: hunt::hand, hand audit, human-ness of a tape, replay audit
- kind: tool
- state: BUILT
- lives: `crates/hunt/src/hand`; `crates/hunt/src/bin/hand.rs`; `crates/hunt/tests/hand.rs`
- needs: replay-tape, hunt-report
- try: `./scripts/test-all.py -p hunt --only hand`

### hunt-link-lag
- is: Lays the network link beside a fight to show where a match against a person got laggy and why. Could support diagnosing online play.
- aka: hunt::link, link lag, laggy match, replay vs link
- kind: tool
- state: BUILT; not verified whether a live lag log is still produced
- lives: `crates/hunt/src/link.rs`; [replays](../../design/replays.md)
- needs: replay-tape, hunt-report
- try: `grep -rn "link::" crates/hunt/src | head`

### hunt-water-fights
- is: The Brackenmaw hunted on the Underfall's shore, with scripted swimmers asking whether a swimmer can keep it at a distance and what ranged shots do in water. Could support designing any water fight.
- aka: hunt::shore, hunt::water_keep, hunt::water_range, waterfight, keeping it off, fighting in water
- kind: tool
- state: BUILT; findings are in the water-bodies docs
- lives: `crates/hunt/src/shore.rs`; `crates/hunt/src/water_keep.rs`; `crates/hunt/src/water_range.rs`; `crates/hunt/src/bin/waterfight.rs`; `crates/hunt/tests/out_of_the_water.rs`; [keeping it off](../../world/water-bodies/keeping-it-off.md); [fighting in water](../../world/water-bodies/fighting-in-water.md); [shore hunt](../../world/creatures/shore-hunt.md); [what carries further](../../world/creatures/carry.md)
- needs: brackenmaw, water-beast, hunt-class-plans, underfall-lake-crossing, water-rules
- try: `./scripts/cargo.sh run --release -p hunt --bin waterfight -- --keep`
