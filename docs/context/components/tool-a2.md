# Tool components: the blind testers' text game, `play` (slice 2A, part 2)

The game as text for blind testers ([play-text-game](tool.md#play-text-game) is the whole; these are its parts). Format: [README](README.md). Dates are `git log -1` dates of the main file.

### play-bot-skill
- is: the bot: intents come from the tester, the moment-to-moment from here; a skill knob (100 = every rehearsed hop made, down to 0 = a player bad at this) gives it a seeded clumsier hand
- aka: play::bot, play::hand, skill knob, clumsy hand, bot hand, `do` intents, skill 0..100
- kind: tool
- state: BUILT (last touched 2027-01-02); `tests/skill.rs`, `examples/skill_course.rs`, `skill_falls.rs`; the bot may only aim at and route through what the tester has seen (`play-sight-modes`)
- lives: `crates/play/src/bot.rs`; `crates/play/src/hand.rs`; `crates/play/tests/skill.rs`; `crates/play/examples/skill_course.rs`; `crates/play/examples/skill_falls.rs`
- needs: aiming (`look_onto`), play-sight-modes, play-reflexes
- used by: play-text-game, blind-playtest-rig
- try: `./scripts/test-all.py -p play --only skill`

### play-reflexes
- is: the reflex layer: an intent is played frame by frame until something wakes the agent; `do goto <x> <z>` and `do approach` take a path, a reachability check says at frame zero whether the place can be walked to, `hop` lets the tester make one jump themself, and `passing` ends a long walk's reply with what was on screen as it went
- aka: play::intent, play::path, play::reach, play::hop, play::passing, do goto, on the way, reflex
- kind: tool
- state: BUILT (last touched 2026-12-31); `tests/intents.rs`, `goto.rs`, `hop.rs`, `passing.rs`, `no_way.rs`, `stuck.rs`
- lives: `crates/play/src/intent.rs`; `crates/play/src/path.rs`; `crates/play/src/reach.rs`; `crates/play/src/hop.rs`; `crates/play/src/passing.rs`; `crates/play/tests/goto.rs`; `crates/play/tests/passing.rs`
- needs: terrain-queries, play-sight-modes
- used by: play-bot-skill, play-text-game
- try: `./scripts/test-all.py -p play --only goto,intents,hop,passing,no_way`

### play-sight-modes
- is: what the tester is allowed to perceive: `--sight scene|picture|both|round|screen|text`; `screen` tells a fight with only what the screen and speakers carry; `round` gives eight bearings; `seen` remembers what has been on screen; `pose` words the first hunt's quarry from the boxes its skin hangs on
- aka: play::screen, play::round, play::seen, play::pose, --sight, evidence-screen-mode, look round, screen mode
- kind: tool
- state: BUILT (last touched 2027-01-02); `tests/screen_sight.rs`, `round.rs`, `seen.rs`, `sight.rs`, `eye_unnamed.rs`, `unseen_things.rs`
- lives: `crates/play/src/screen.rs`; `crates/play/src/round.rs`; `crates/play/src/seen.rs`; `crates/play/src/pose.rs`; `crates/play/tests/screen_sight.rs`; [screen mode](../first-hour/evidence-screen-mode.md)
- needs: eye-quick-picture, camera-eye, first-hunt-pose
- used by: play-bot-skill, play-reflexes, play-text-game, first-hour-evidence
- try: `./scripts/test-all.py -p play --only screen_sight,round,seen,sight`

### play-review-strip
- is: the review strip: a numbered picture for every reply that ends game time, what the reply said and enough of the game to start again from it
- aka: play::strip, strip, review strip, numbered pictures, reel of replies
- kind: tool
- state: BUILT (last touched 2027-01-02); `tests/strip.rs`
- lives: `crates/play/src/strip.rs`; `crates/play/tests/strip.rs`
- needs: play-text-game, eye-quick-picture
- used by: blind-playtest-rig
- try: `./scripts/test-all.py -p play --only strip`

### play-jump-measure
- is: what a class's jump is, measured by running it (the `fightspace::full_jump` recipe) rather than written down, so a tester is told a gap is makeable
- aka: play::jump, full jump, jump measured, can I make that jump
- kind: tool
- state: BUILT (last touched 2026-12-31); the same number feeds `fight-space-measure`
- lives: `crates/play/src/jump.rs`; `crates/play/tests/far_goal.rs`
- needs: movement-envelope (conceptual: a sister measure, jump.rs uses fightspace::full_jump not the envelope), fight-space-measure
- used by: play-reflexes, play-bot-skill
- try: `./scripts/test-all.py -p play --only far_goal`

### play-start-scenarios
- is: the placed starts a tester can name in `start ...`: the Novice and the caravan's wreck (systems cut C, `start underfall novice`), the morph in the wreck (`morph`, `morph-y`), the Underfall's lures told as they happen, and `climb course` on the one-minute climb
- aka: play::loot_c, play::morph, play::lures, play::seam, start underfall novice, cut C, morph-z, placed starts
- kind: tool
- state: BUILT (last touched 2027-01-02); `tests/novice_morph.rs`, `morph.rs`, `lures.rs`, `climb_seam.rs`, `placed.rs`; the lures note says no cues since round 1 was cut
- lives: `crates/play/src/loot_c.rs`; `crates/play/src/morph.rs`; `crates/play/src/lures.rs`; `crates/play/src/seam.rs`; `crates/play/tests/placed.rs`; [cut C](../../world/systems/cut-c.md); [morph Z](../../world/systems/morph-z.md); [lures](../../world/lures.md); [starts](../first-hour/evidence-order-dependencies.md)
- needs: novice-recruit-kit, morph-creature, underfall-climb, egg-and-trophies
- used by: play-text-game, first-hour-evidence
- try: `./scripts/test-all.py -p play --only placed,novice_morph,morph,lures,climb_seam`
