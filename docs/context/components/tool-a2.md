# Tool components: the blind testers' text game, `play` (slice 2A, part 2)

The game as text for blind testers ([play-text-game](tool.md#play-text-game) is the whole; these are its parts). Format: [README](README.md). Dates are `git log -1` dates of the main file.

### play-bot-skill
- is: The automatic player's hands: the tester gives the intent and the bot does the moment-to-moment, with a skill setting from perfect down to a player bad at this. Could show whether a course or fight is fair to a weaker player.
- aka: play::bot, play::hand, skill knob, clumsy hand, bot hand, `do` intents, skill 0..100
- kind: tool
- state: BUILT; the bot may only aim at what the tester has seen
- lives: `crates/play/src/bot.rs`; `crates/play/src/hand.rs`; `crates/play/tests/skill.rs`; `crates/play/examples/skill_course.rs`; `crates/play/examples/skill_falls.rs`
- needs: aiming (`look_onto`), play-sight-modes, play-reflexes, play-jump-measure
- try: `./scripts/test-all.py -p play --only skill`

### play-reflexes
- is: Lets a tester give a goal such as go there or approach that, carried out frame by frame until something needs attention, with an up-front check on whether the place can be reached and a note of what passed on screen during long walks. Could let agents explore the world cheaply.
- aka: play::intent, play::path, play::reach, play::hop, play::passing, do goto, on the way, reflex
- kind: tool
- state: BUILT
- lives: `crates/play/src/intent.rs`; `crates/play/src/path.rs`; `crates/play/src/reach.rs`; `crates/play/src/hop.rs`; `crates/play/src/passing.rs`; `crates/play/tests/goto.rs`; `crates/play/tests/passing.rs`
- needs: terrain-queries, play-sight-modes, play-jump-measure
- try: `./scripts/test-all.py -p play --only goto,intents,hop,passing,no_way`

### play-sight-modes
- is: Controls what a tester may perceive: the scene, a picture, both, or only what a screen and speakers would carry, such as eight bearings round the player. Could test whether a place is readable to someone who only sees the screen.
- aka: play::screen, play::round, play::seen, play::pose, --sight, evidence-screen-mode, look round, screen mode
- kind: tool
- state: BUILT
- lives: `crates/play/src/screen.rs`; `crates/play/src/round.rs`; `crates/play/src/seen.rs`; `crates/play/src/pose.rs`; `crates/play/tests/screen_sight.rs`; [screen mode](../first-hour/evidence-screen-mode.md)
- needs: eye-quick-picture, camera-eye, first-hunt-pose, eye-words
- try: `./scripts/test-all.py -p play --only screen_sight,round,seen,sight`

### play-review-strip
- is: A numbered picture for every reply that ends game time, with what was said and enough of the game to start again from it. Could support reviewing a tester's whole run afterwards.
- aka: play::strip, strip, review strip, numbered pictures, reel of replies
- kind: tool
- state: BUILT
- lives: `crates/play/src/strip.rs`; `crates/play/tests/strip.rs`
- needs: play-text-game, eye-quick-picture
- try: `./scripts/test-all.py -p play --only strip`

### play-jump-measure
- is: Measures what a class's jump really is by running it rather than writing it down, so a tester is told truthfully whether a gap can be made. Could keep any guidance from promising jumps that fail.
- aka: play::jump, full jump, jump measured, can I make that jump
- kind: tool
- state: BUILT; the same number feeds fight-space-measure
- lives: `crates/play/src/jump.rs`; `crates/play/tests/far_goal.rs`
- needs: fight-space-measure, fight-space-rule
- try: `./scripts/test-all.py -p play --only far_goal`

### play-start-scenarios
- is: Named starting points a tester can begin from: the novice at the caravan's wreck, the companion morph in the wreck, the Underfall's lures, and the one-minute climb. Could test any part of the opening without replaying the start.
- aka: play::loot_c, play::morph, play::lures, play::seam, start underfall novice, cut C, morph-z, placed starts
- kind: tool
- state: BUILT; the lures give no cues since round one was cut
- lives: `crates/play/src/loot_c.rs`; `crates/play/src/morph.rs`; `crates/play/src/lures.rs`; `crates/play/src/seam.rs`; `crates/play/tests/placed.rs`; [cut C](../../world/systems/cut-c.md); [morph Z](../../world/systems/morph-z.md); [lures](../../world/lures.md); [starts](../first-hour/evidence-order-dependencies.md)
- needs: novice-recruit-kit, morph-creature, underfall-climb, egg-and-trophies, tend-morph-stance
- try: `./scripts/test-all.py -p play --only placed,novice_morph,morph,lures,climb_seam`
