# Scene components: staged sequences and films (slice 1, half A)

Format and rules: [README](README.md). Naming trap: **"scene" is three things**: `sim::scene` (the intro's crew playing itself), `replay::Scene` (a replay's starting world) and the game flag `--scene` (a live rehearsal of the intro on the High Plane). **"The intro film" has three forms**: the staged first-pass film (`--introfilm`), the recorded fight played back (the Story's film), and the live rehearsal (`--scene`).

### intro-crew-script
- is: The opening fight playing itself: eight hunters follow cues that wait on what has really happened in the world, handing back the inputs a player could press. Could script any staged scene.
- aka: sim::scene, scene.rs, Crew, Cue, intro_scene, the crew, the eight hunters, the bowl fight script, the staged fight, the intro's fight playing itself, ambient crew
- kind: scene
- state: BUILT; new work is paused behind the live hunt
- lives: `crates/sim/src/scene.rs`; `crates/sim/tests/scene.rs`; `crates/sim/tests/bowl_intro.rs`; `crates/sim/tests/opening.rs`; [intro scene page](../first-hour/intro-scene.md); [the recording README](../../world/intro/scene/README.md); [systems plan](../../world/intro/systems-plan.md)
- needs: pass-breaker-monster, harpoon-cart, harpoon-irons, heave-plates, heave-scenery, kit-champion, kit-reaver, kit-elementalist, kit-blood-mage
- try: `./scripts/cargo.sh run --release -p game -- --scene` (`--scene 7` another tail; `?scene` in the browser); `cargo test --release -p sim --test bowl_intro`

### opening-tapes
- is: The opening as recorded fights: the approach column and the bowl fight and fall, with subtitles and the camera track. Must be re-recorded after a change to the tail or plates.
- aka: bowl.replay, column.replay, bowl.track, bowl.srt, the recorded intro, recorded fight, the Story's film, the recorded march, the handoff recording, no_lash (the loose-Recruit control), bowl_film
- kind: scene
- state: PAUSED; re-recording waits until the live hunt is convincing
- lives: `docs/world/intro/scene/bowl.replay`; `docs/world/intro/scene/bowl.track`; `docs/world/intro/scene/bowl.srt`; `docs/world/intro/scene/column.replay`; `crates/sim/examples/bowl_film.rs`; `crates/sim/examples/no_lash.rs`; [intro scene page](../first-hour/intro-scene.md); [the recording README](../../world/intro/scene/README.md)
- via: Tape
- needs: intro-crew-script, replay-tape, pass-breaker-monster, harpoon-cart
- try: `cargo run --release -p sim --example bowl_film -- docs/world/intro/scene/bowl.replay /tmp/bowl`; `cargo run --release -p view --example opening_read -- opening.replay`

### intro-cutscene
- is: The opening film as played: the recorded fight with directed shots, subtitles and a first staged pass. Could serve as a pattern for other cutscenes.
- aka: intro, the opening, the opening film, introcut, introfilm, `--introfilm`, the cutscene, INTRO_CUT, INTRO_SHEET, the Story opening, Story (the first-hour story mode)
- kind: scene
- state: PARTLY; plays in Story, art review not this week
- lives: `crates/game/src/introcut.rs`; `crates/game/src/introfilm.rs`; `crates/game/src/introland.rs`; `crates/game/src/introcast.rs`; `crates/game/src/opening.rs`; [intro scene page](../first-hour/intro-scene.md); [intro review](../intent/intro-review.md); `crates/game/src/story.rs`; `crates/game/src/bowl_holes/breakage.rs`
- needs: opening-tapes, intro-camera-work, look-class-colours, dying-hunter-drawn, bowl-ground-colour (design: the opening's ground uses the meadow palette up to rupture; docs/context/first-hour/ground-break.md)
- try: `INTRO_CUT=0` for the single take; `INTRO_SHEET=1` one still per shot; `--introfilm`

### intro-camera-work
- is: Directed cameras and rehearsal shots for the opening, with a check that sight lines hold. Could guide cinematography for any staged scene.
- aka: rehearsal, rehearsal.rs, opening.rs, shot list, camera track, directing, opening_read, the camera tests, `--recorded-look`
- kind: scene
- state: PARTLY; directing unfinished, current shot list unverified
- lives: `crates/view/src/rehearsal.rs`; `crates/view/src/opening.rs`; `crates/view/examples/opening_read.rs`; `crates/game/src/introcut.rs`; [intro scene page](../first-hour/intro-scene.md); [intro review](../intent/intro-review.md); [staging](../../world/intro/staging.md)
- needs: opening-tapes, intro-crew-script
- try: `cargo run --release -p view --example opening_read -- opening.replay --recorded-look`
