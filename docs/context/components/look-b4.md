# Look components: the Bevy program and the presentation logic (slice 2B, part 4)

Format and rules: [README](README.md). The drawn side decides nothing; each piece draws the simulation's own numbers.

### class-motion-poses
- is: Adds the body's own motion over a clip: dodge rolls, leans into starts and turns, hands on a hanging edge, swimming and wading. Could add motion variety to any class.
- aka: dodge.rs, lean.rs, ledge.rs, swim.rs, wade.rs, hang_on, head-up crawl, treading water
- kind: look
- state: BUILT
- lives: `crates/view/src/dodge.rs`; `crates/view/src/lean.rs`; `crates/view/src/ledge.rs`; `crates/view/src/swim.rs`; `crates/view/src/wade.rs`
- needs: defence-guard-dodge, skeleton-and-ik
- try: `cargo test -p view`

### wader-poses
- is: Poses a Lakestilt as it stands, steps, drinks, notices and bolts, using only the herd's state; the Brackenmaw's pose is similar. Could animate any herd animal.
- aka: view::waders, view::brackenmaw, wader_poses, brackenmaw_poses
- kind: look
- state: BUILT
- lives: `crates/view/src/waders.rs`; `crates/view/src/brackenmaw.rs`; [animal look and motion standard](../../world/playbook/animal-look-and-motion.md)
- needs: lakestilts, brackenmaw, skeleton-and-ik
- try: `cargo run -p view --example wader_poses`, `--example brackenmaw_poses`

### camera-rig
- is: The third-person follow camera with zones, a collision bubble and the eye held under a cave roof, plus a check that walks a route and reports where it misbehaves. Worth a look before changing any view.
- aka: view::camera, CameraRig, camcheck, unobstructed_fraction, inside_geometry, eye_under
- kind: look
- state: BUILT; squeezes through the broken-ground slot are OWED
- lives: `crates/view/src/camera.rs`; `crates/view/src/camcheck.rs`; [camera history](../engine/camera.md)
- needs: aiming, terrain-queries, world-shift-rule, camera-eye
- try: `cargo run -p view --example camcheck`

### fight-hud
- is: Shows what a fight needs on screen: health, rounds, class meters, online text, seat rows, button tiles and their hints. Could host any new class meter.
- aka: hud.rs, tiles.rs, view::hud, button tiles, hint line, meters, vitals
- kind: look
- state: BUILT; creature bars are in health-bars
- lives: `crates/game/src/hud.rs`; `crates/game/src/tiles.rs`; `crates/view/src/hud.rs`; [screen code map](../code/game/screen.md); [hud README](../../world/hud/README.md); [damage "!" numbers](../../world/numbers/special-hits.md); [offer 13](../../world/systems/offer-13.md); [offer 11](../../world/systems/offer-11.md)
- needs: move-tables, world-snapshot, reading-face
- try: any fight

### crosshair-drawn
- is: Draws the crosshair fixed at screen centre while the camera moves, the frame all aiming is built on. Worth knowing before touching aiming.
- aka: crosshair.rs, reticle
- kind: look
- state: BUILT
- lives: `crates/game/src/crosshair.rs`
- needs: aiming
- try: any fight

### reading-face
- is: Sets the typeface and sizes for words a person reads: speech, kit lines, offers, place names and banners. Could style any new text.
- aka: typeface.rs, Alegreya, the reading face
- kind: look
- state: BUILT
- lives: `crates/game/src/typeface.rs`; `crates/game/assets/fonts/`
- needs: 
- try: any screen with words

### voice-on-screen
- is: Shows a voice as words over a black fade, such as the dying hunter's and camp's orders. Could deliver any spoken scene.
- aka: voice.rs, the hunter's orders, Hushed, captions, hunter's voice on screen, voice fade
- kind: look
- state: BUILT
- lives: `crates/game/src/voice.rs`; [voice README](../../world/voice/README.md); [offer 10](../../world/systems/offer-10.md)
- needs: underfall-summit-camp, reading-face
- try: `./scripts/cargo.sh run --release -p game -- --novice`

### tutorial-panel
- is: Shows the class halls' screen: the room you are in, its purpose and a checklist. Could teach any new area.
- aka: tutorial.rs, tutorial halls, class halls checklist
- kind: look
- state: BUILT
- lives: `crates/game/src/tutorial.rs`; [tutorials design](../../design/tutorials.md)
- needs: tutorial-halls
- try: the class halls from the front door (not verified)

### course-hud-and-targets
- is: Shows challenge courses: the clock, best time, moves shown before needed, a bar over timed targets and best times kept in a file. Could frame any timed challenge.
- aka: course_hud, course_hint, course_signs, targets.rs, records.rs, best times
- kind: look
- state: BUILT
- lives: `crates/game/src/course_hud.rs`; `crates/game/src/course_hint.rs`; `crates/game/src/course_signs.rs`; `crates/game/src/targets.rs`; `crates/game/src/records.rs`
- needs: challenge-course-tables, reading-face, one-platform-rule
- try: a class course from the front door

### front-door-screens
- is: Provides the landing screen and those under it (courses, hunts, versus, settings, friends, travel, paused) and the arena picker. Builds no world itself; a choice only becomes settings.
- aka: front.rs, menu.rs, picker.rs, Screen, landing screen, Esc menu, arena picker, fast travel, front door
- kind: look
- state: BUILT
- lives: `crates/game/src/front.rs`; `crates/game/src/menu.rs`; `crates/game/src/picker.rs`; [front door](../../world/front-door/README.md); [built](../../world/front-door/built/README.md)
- needs: reading-face, player-settings, trophies-and-cairns, online-play, versus-stages
- try: launch the game with no flag

### trophies-and-cairns
- is: Remembers which creatures you have beaten and at what temper, and which cairns you touched for fast travel, kept in a file. Could drive any progress tracking.
- aka: trophies.rs, cairns.rs, trophy list, fast travel cairns
- kind: look
- state: BUILT
- lives: `crates/game/src/trophies.rs`; `crates/game/src/cairns.rs`; [world design](../../design/world.md)
- needs: one-platform-rule
- try: not verified

### captain-gesture
- is: the captain at Harrowgate turns to a newcomer within 8 m and throws an arm out toward the saddle where the hunt is, held about three seconds with a jab, a pace toward the road; made again each approach while the hunt is unwon (re-armed past 14 m); no text, no mark
- aka: the captain's answer, captain points, captain.rs, the gesture, captain answers a newcomer
- kind: look
- state: BUILT 2027-01-02 (drawn only: a function of the frame and two positions, kept in the renderer's own `Camp`, never in the simulation); made again the same day because the first was too small to read
- lives: `crates/game/src/camp/captain.rs`; `crates/game/src/camp.rs`
- needs: harrowgate-camp

### veteran-class-shows
- is: a Recruit who comes within 7 m of one of the camp's five veterans gets that class's signature move once (2.5 s, bigger than anything a Recruit can do), then the veteran goes back to work; again on the next approach after 12 m
- aka: veterans' shows, class-move shows, show.rs, the veterans show the class, signature move shown
- kind: look
- state: BUILT 2027-01-02 (drawn only, like the captain's gesture: the class's own joints bent plus pooled meshes, no clip added, nothing in the simulation; nothing drawn for a non-Recruit or during the flash)
- lives: `crates/game/src/camp/show.rs`; `crates/game/src/camp.rs`
- needs: harrowgate-camp
