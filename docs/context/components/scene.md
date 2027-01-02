# Scene components: staged sequences and films (slice 1, half A)

Format and rules: [README](README.md). Naming trap: **"scene" is three things**: `sim::scene` (the intro's crew playing itself), `replay::Scene` (a replay's starting world) and the game flag `--scene` (a live rehearsal of the intro on the High Plane). **"The intro film" has three forms**: the staged first-pass film (`--introfilm`), the recorded fight played back (the Story's film), and the live rehearsal (`--scene`).

### intro-crew-script
- is: the intro's fight playing itself: a `Crew` of eight hunters, each with a list of cues that wait on what has really happened in the world (a plate cracked, the tail down, held, running), never on a frame count, handing back the eight `Input`s a player could press; `World::intro_scene` is what the fight starts with
- aka: sim::scene, scene.rs, Crew, Cue, intro_scene, the crew, the eight hunters, the bowl fight script, the staged fight, the intro's fight playing itself, ambient crew
- kind: scene
- state: BUILT (last changed 2026-12-31) and held by `tests/scene.rs` and `bowl_intro.rs`. Not part of the `World` (nothing in the snapshot). The owner's ruling (2026-12-29): the film must use a recorded fight and the playable tail lure comes first, so new work on it is paused behind the live hunt
- lives: `crates/sim/src/scene.rs`; `crates/sim/tests/scene.rs`; `crates/sim/tests/bowl_intro.rs`; `crates/sim/tests/opening.rs`; [intro scene page](../first-hour/intro-scene.md); [the recording README](../../world/intro/scene/README.md); [systems plan](../../world/intro/systems-plan.md)
- needs: pass-breaker-monster, harpoon-cart, harpoon-irons, heave-plates, heave-scenery, kit-champion, kit-reaver, kit-elementalist, kit-blood-mage
- used by: opening-tapes, intro-cutscene
- try: `./scripts/cargo.sh run --release -p game -- --scene` (`--scene 7` another tail; `?scene` in the browser); `cargo test --release -p sim --test bowl_intro`

### opening-tapes
- is: the opening as recorded fights: the approach column (895 ticks hauling) and the bowl fight and fall (4,088 ticks), both replays passing the local driver with matching checksums, with their subtitles and the shipped camera track
- aka: bowl.replay, column.replay, bowl.track, bowl.srt, the recorded intro, recorded fight, the Story's film, the recorded march, the handoff recording, no_lash (the loose-Recruit control), bowl_film
- kind: scene
- state: BUILT as files (recordings under `docs/world/intro/scene/`); must be re-recorded after a change to the tail or plates (a checksum no longer matches otherwise). The film's surprise (the opening ground) and the trap are to be made again after the live hunt is convincing (owner, 2026-12-29): PAUSED for re-recording
- lives: `docs/world/intro/scene/bowl.replay`; `docs/world/intro/scene/bowl.track`; `docs/world/intro/scene/bowl.srt`; `docs/world/intro/scene/column.replay`; `crates/sim/examples/bowl_film.rs`; `crates/sim/examples/no_lash.rs`; [intro scene page](../first-hour/intro-scene.md); [the recording README](../../world/intro/scene/README.md)
- needs: intro-crew-script, replay-tape, pass-breaker-monster, harpoon-cart
- used by: intro-cutscene, intro-camera-work
- try: `cargo run --release -p sim --example bowl_film -- docs/world/intro/scene/bowl.replay /tmp/bowl`; `cargo run --release -p view --example opening_read -- opening.replay`

### intro-cutscene
- is: the opening film as played in the game: the recorded fight with directed shots laid over it (each shot names the moment it starts at, how fast it runs, how long it is on screen and where the eye is), subtitles, and the first-pass staged film
- aka: intro, the opening, the opening film, introcut, introfilm, `--introfilm`, the cutscene, INTRO_CUT, INTRO_SHEET, the Story opening, Story (the first-hour story mode)
- kind: scene
- state: PARTLY. The intro's art review is not this week (focus week); its scene plays in Story; not paused as a system (coordinator, 2027-01-02; the code was not re-read for this line). The older `PAUSED 2026-12-26` wording is gone from the pages.
- lives: `crates/game/src/introcut.rs`; `crates/game/src/introfilm.rs`; `crates/game/src/introland.rs`; `crates/game/src/introcast.rs`; `crates/game/src/opening.rs`; [intro scene page](../first-hour/intro-scene.md); [intro review](../intent/intro-review.md)
- needs: opening-tapes, intro-camera-work, pass-breaker-monster (conceptual: the film draws its own tail body (introland), not the bred pool record), heave-plates (conceptual: the film draws its own breaking ground, not the sim's Heave), heave-bowl-failure, harpoon-cart (conceptual: the film stages its own cart shapes, it does not read the sim's Cart), harpoon-irons (conceptual: the film draws its own irons and lines (introfilm irons), not the sim's), cart-drawn (conceptual: the film stages its own first-pass cart in introfilm.rs, not the game's drawn sledge)
- used by: underfall-threat, intro-scene-opening
- try: `INTRO_CUT=0` for the single take; `INTRO_SHEET=1` one still per shot; `--introfilm`

### intro-camera-work
- is: the directed cameras and rehearsal shots for the opening: shots laid on the action, the sweep and Vise shots, the prose read of what the Recruit sees (`opening_read`), and the camera test that checks sight lines
- aka: rehearsal, rehearsal.rs, opening.rs, shot list, camera track, directing, opening_read, the camera tests, `--recorded-look`
- kind: scene
- state: PARTLY (new sweep and Vise shots built, directing unfinished, as the proposal records; rendered occlusion and comprehension are open per intro-scene.md). State of the current shot list: not verified
- lives: `crates/view/src/rehearsal.rs`; `crates/view/src/opening.rs`; `crates/view/examples/opening_read.rs`; `crates/game/src/introcut.rs`; [intro scene page](../first-hour/intro-scene.md); [intro review](../intent/intro-review.md); [staging](../../world/intro/staging.md)
- needs: opening-tapes, intro-crew-script
- used by: intro-cutscene
- try: `cargo run --release -p view --example opening_read -- opening.replay --recorded-look`
