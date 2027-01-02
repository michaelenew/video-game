# Tool components: the prose rig's parts, `tell` (slice 2A, part 4)

Parts of [tell-prose-rig](tool.md#tell-prose-rig). Format: [README](README.md). Dates are `git log -1` dates of the main file.

### tell-verb-sheet
- is: what each class can do with its hands and feet, measured by running the real simulation, never typed in; the source the narrator's hooks and the stretches are set against
- aka: tell::verbs, verb sheet, what a class can do, hooks sheet
- kind: tool
- state: BUILT (last touched 2026-12-31); fixed by `tests/hooks.rs`
- lives: `crates/tell/src/verbs.rs`; `crates/tell/tests/hooks.rs`
- needs: movement-envelope, move-tables
- used by: tell-narration, tell-prose-rig
- try: `./scripts/test-all.py -p tell --only hooks`

### tell-narration
- is: a run read back as a scene: space, screen, time and the world's answer; stretches (the spans between beats, each stating what it had to do in numbers), the narrator's hooks made from the verb sheet, and `tell walk`, a walk told as a scene including the moments between action
- aka: tell::narrate, tell::stretch, tell::hooks, tell::walk, tell::bands, narration, a novel it is not, very mechanical, bands of what is unusual
- kind: tool
- state: BUILT (last touched 2026-12-31); `bands` is the owner's 2026-12-28 answer to "very mechanical"; `tests/narrate.rs`, `hooks.rs`; narration is prose and cannot judge a picture
- lives: `crates/tell/src/narrate.rs`; `crates/tell/src/stretch.rs`; `crates/tell/src/hooks.rs`; `crates/tell/src/walk.rs`; `crates/tell/src/bands.rs`; `crates/tell/tests/narrate.rs`; [0047](../../design/exploration/0047_the_game_told_in_prose.md)
- needs: tell-verb-sheet, replay-tape, tell-fight-measures
- used by: tell-prose-rig, tell-readers, class-advancement
- try: `./scripts/test-all.py -p tell --only narrate,hooks`; `cargo run --release -p tell -- walk`

### tell-readers
- is: the cheap-model readers and the owner's rating sheet: the reader's exact prompt (only the intended feel and the narration under it), the feel vocabulary and checklists parsed from `crates/tell/data`, the spot check (one narration to three fresh readers with questions whose answers are known), and ten stretches for the owner to rate 1 to 5
- aka: tell::reader, tell::feel, tell::checklist, tell::spotcheck, tell::sheet, owner's rating sheet, readers, section D checklists, feel words
- kind: tool
- state: BUILT (last touched 2026-12-31); `tests/reader_doc.rs`, `spotcheck.rs`, `owner_sheet.rs`, `sheet.rs`; some ten-stretch sheet items are stand-ins (streams.md)
- lives: `crates/tell/src/reader.rs`; `crates/tell/src/feel.rs`; `crates/tell/src/checklist.rs`; `crates/tell/src/spotcheck.rs`; `crates/tell/src/sheet.rs`; `crates/tell/data/checklists.txt`; `crates/tell/data/feel.txt`; `crates/tell/tests/spotcheck.rs`
- needs: tell-narration
- used by: tell-prose-rig, first-hour-evidence
- try: `./scripts/test-all.py -p tell --only reader_doc,spotcheck,owner_sheet,sheet`

### tell-fight-measures
- is: a creature fight told as measured exchanges: one line per exchange joined from the sim's records, a fighter's falls and how they got up, what was done with a creature's recovery (thrown, landed, time in reach), the fight sheet's six columns read from what happened, true distances and reach of a blow, and when the first hunt's animal healed because nobody was near
- aka: tell::exchange, tell::fall, tell::opening, tell::observed, tell::resets, tell::space, tell::body, exchanges, observed fight row, body against real animals
- kind: tool
- state: BUILT (last touched 2027-01-02); `tests/exchange.rs`; defined in [evidence measures](../first-hour/evidence-measures.md)
- lives: `crates/tell/src/exchange.rs`; `crates/tell/src/fall.rs`; `crates/tell/src/opening.rs`; `crates/tell/src/observed.rs`; `crates/tell/src/resets.rs`; `crates/tell/src/space.rs`; `crates/tell/src/body.rs`; `crates/tell/tests/exchange.rs`
- needs: fight-sheet, knockdown-recovery, first-hunt-rules, hunt-report
- used by: tell-prose-rig, first-hour-evidence
- try: `./scripts/test-all.py -p tell --only exchange`

### tell-fair-punishing
- is: fair and punishing as two sets of numbers for the mechanic courses, why a course run failed with the one change that would have fixed it, and how long she could stand still at the end of a stretch before something fails her
- aka: tell::fair, tell::why, tell::safety, fair vs punishing, cost of failure, why the run failed, failure and calibration, juice
- kind: tool
- state: BUILT (last touched 2026-12-31); `tests/fair.rs`, `why.rs`
- lives: `crates/tell/src/fair.rs`; `crates/tell/src/why.rs`; `crates/tell/src/safety.rs`; `crates/tell/tests/fair.rs`; `crates/tell/tests/why.rs`; [juice, failure and calibration research](../../design/juice-failure-calibration.md)
- needs: hunt-course-runners, challenge-course-tables
- used by: class-courses, tell-prose-rig
- try: `./scripts/test-all.py -p tell --only fair,why`

### tell-screen-text
- is: where things fall on the player's screen with no picture drawn, every line of text the screen shows on the first-hour route with its time and kind (for the design owner's show-by-default question), and what a walk did in the camp before the hunt (owner 2027-01-02: 2-7 minutes in camp)
- aka: tell::screen, tell::screentext, tell::camp, screen text, text on the route, camp minutes
- kind: tool
- state: BUILT (last touched 2027-01-02); new on 2027-01-02, so not yet proven over a blind run
- lives: `crates/tell/src/screen.rs`; `crates/tell/src/screentext.rs`; `crates/tell/src/camp.rs`
- needs: camera-eye, camp-before-the-hunt, first-hour-length
- used by: tell-prose-rig, first-hour-evidence
- try: `./scripts/cargo.sh run --release -p tell -- first-hour`
