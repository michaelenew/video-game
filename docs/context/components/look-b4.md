# Look components: the Bevy program and the presentation logic (slice 2B, part 4)

Format and rules: [README](README.md). The drawn side decides nothing; each piece draws the simulation's own numbers.

### class-motion-poses
- is: the body's own motion on top of a clip: the grounded dodge roll each class does, lean into starts stops and turns, hands on the edge when hanging, and the free swim and the wade with the change between them
- aka: dodge.rs, lean.rs, ledge.rs, swim.rs, wade.rs, hang_on, head-up crawl, treading water
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/view/src/dodge.rs`; `crates/view/src/lean.rs`; `crates/view/src/ledge.rs`; `crates/view/src/swim.rs`; `crates/view/src/wade.rs`
- needs: defence-guard-dodge, skeleton-and-ik
- used by: class-models-drawn (conceptual: applied to the drawn bodies through view interp)
- try: `cargo test -p view`

### wader-poses
- is: how a Lakestilt stands, steps, drinks, notices and bolts, posed from nothing but the herd's snapshot; the Brackenmaw's simulation pose is in the same family
- aka: view::waders, view::brackenmaw, wader_poses, brackenmaw_poses
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/view/src/waders.rs`; `crates/view/src/brackenmaw.rs`; [animal look and motion standard](../../world/playbook/animal-look-and-motion.md)
- needs: lakestilts, brackenmaw, skeleton-and-ik
- used by: lakestilts, brackenmaw
- try: `cargo run -p view --example wader_poses`, `--example brackenmaw_poses`

### camera-rig
- is: the third-person follow camera (`CameraRig`: update, update_around, shift; zones, collision bubble, eye held under a cave vault) and the camera check that walks a route with the fight's own camera and says where it misbehaves
- aka: view::camera, CameraRig, camcheck, unobstructed_fraction, inside_geometry, eye_under
- kind: look
- state: BUILT (last touched 2027-01-02 for camera; camcheck 2026-12-31); squeezes in across the broken-ground slot is OWED (engine/camera.md)
- lives: `crates/view/src/camera.rs`; `crates/view/src/camcheck.rs`; [camera history](../engine/camera.md)
- needs: aiming, terrain-queries, world-shift-rule
- used by: see-through-window (conceptual: window.rs reads the main camera's transform, not the rig), morph-meal-seen (conceptual: the meal close-up works along the rig's boom arm), place-standards-rule (conceptual: the standard asks for a camcheck play check), camcheck-tool
- try: `cargo run -p view --example camcheck`

### fight-hud
- is: what is on the screen in a fight: health, rounds, action frame readout, class meters (Champion momentum and tempo), online and hill text, seat rows, the tiles of buttons bottom centre, and the engine-free decisions of what the tiles and the hint line say (`view::hud`)
- aka: hud.rs, tiles.rs, view::hud, button tiles, hint line, meters, vitals
- kind: look
- state: BUILT (last touched 2026-12-31); see health-bars for creature bars and numbers
- lives: `crates/game/src/hud.rs`; `crates/game/src/tiles.rs`; `crates/view/src/hud.rs`; [screen code map](../code/game/screen.md); [hud README](../../world/hud/README.md); [damage "!" numbers](../../world/numbers/special-hits.md); [offer 13](../../world/systems/offer-13.md); [offer 11](../../world/systems/offer-11.md)
- needs: move-tables, world-snapshot, reading-face
- used by: first-hunt, class-courses
- try: any fight

### crosshair-drawn
- is: the crosshair, fixed at the screen centre while the camera moves (the frame of reference the whole aiming model stands on)
- aka: crosshair.rs, reticle
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/crosshair.rs`
- needs: aiming
- used by: first-hunt
- try: any fight

### reading-face
- is: the typeface for words a person reads (Alegreya): what is said, the kit's line, the rock's offer, the place's name, the round's banner, with the sizes and colours
- aka: typeface.rs, Alegreya, the reading face
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/typeface.rs`; `crates/game/assets/fonts/`
- needs: 
- used by: fight-hud, voice-on-screen, front-door-screens
- try: any screen with words

### voice-on-screen
- is: a voice shown as words over a black fade: the dying hunter's orders and the camp's at the top of the climb; hides the `Hushed` HUD
- aka: voice.rs, the hunter's orders, Hushed, captions, hunter's voice on screen, voice fade
- kind: look
- state: BUILT (last touched 2027-01-02)
- lives: `crates/game/src/voice.rs`; [voice README](../../world/voice/README.md); [offer 10](../../world/systems/offer-10.md)
- needs: underfall-summit-camp, reading-face
- used by: intro-cutscene (conceptual: the film has its own subtitles, voice.rs is not called from it)
- try: `./scripts/cargo.sh run --release -p game -- --novice`

### tutorial-panel
- is: the class halls' screen: the room you are in, what it is for and a checklist of what to do in it
- aka: tutorial.rs, tutorial halls, class halls checklist
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/tutorial.rs`; [tutorials design](../../design/tutorials.md)
- needs: tutorial-halls
- used by: 
- try: the class halls from the front door (not verified)

### course-hud-and-targets
- is: the challenge courses on screen: the clock (high and large, top right), best time, the moves a part needs shown before they are needed, the bar over a timed target, the targets drawn from the course table, and the player's best times kept in a file
- aka: course_hud, course_hint, course_signs, targets.rs, records.rs, best times
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/course_hud.rs`; `crates/game/src/course_hint.rs`; `crates/game/src/course_signs.rs`; `crates/game/src/targets.rs`; `crates/game/src/records.rs`
- needs: challenge-course-tables, reading-face, one-platform-rule
- used by: class-courses, jump-courses (conceptual: drawn over the courses - reads sim targets not sim course)
- try: a class course from the front door

### front-door-screens
- is: the landing screen and the screens under it (Courses, Hunts, Versus, More, Settings, Friends, Travel, Paused) as a stack with Back going up one, plus the Esc menu of everything that is not the fight and the arena picker (which creature, in which arena, at which temper)
- aka: front.rs, menu.rs, picker.rs, Screen, landing screen, Esc menu, arena picker, fast travel, front door
- kind: look
- state: BUILT (last touched 2027-01-02 for front; menu and picker 2026-12-31). A choice is written as settings; nothing here builds a world
- lives: `crates/game/src/front.rs`; `crates/game/src/menu.rs`; `crates/game/src/picker.rs`; [front door](../../world/front-door/README.md); [built](../../world/front-door/built/README.md)
- needs: reading-face, player-settings, trophies-and-cairns, online-play, versus-stages
- used by: camp-before-the-hunt, class-courses
- try: launch the game with no flag

### trophies-and-cairns
- is: which creatures this player has beaten (at which temper) and which cairns they have touched for fast travel, kept outside the fight in a file
- aka: trophies.rs, cairns.rs, trophy list, fast travel cairns
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/trophies.rs`; `crates/game/src/cairns.rs`; [world design](../../design/world.md)
- needs: one-platform-rule
- used by: front-door-screens
- try: not verified

### captain-gesture
- is: the captain at Harrowgate turns to a newcomer within 8 m and throws an arm out toward the saddle where the hunt is, held about three seconds with a jab, a pace toward the road; made again each approach while the hunt is unwon (re-armed past 14 m); no text, no mark
- aka: the captain's answer, captain points, captain.rs, the gesture, captain answers a newcomer
- kind: look
- state: BUILT 2027-01-02 (drawn only: a function of the frame and two positions, kept in the renderer's own `Camp`, never in the simulation); made again the same day because the first was too small to read
- lives: `crates/game/src/camp/captain.rs`; `crates/game/src/camp.rs`
- needs: camp-drawn, harrowgate-camp
- used by: camp-before-the-hunt
- try: walk up to the captain in the camp as a Recruit with the hunt unwon; unit tests in `captain.rs`

### veteran-class-shows
- is: a Recruit who comes within 7 m of one of the camp's five veterans gets that class's signature move once (2.5 s, bigger than anything a Recruit can do), then the veteran goes back to work; again on the next approach after 12 m
- aka: veterans' shows, class-move shows, show.rs, the veterans show the class, signature move shown
- kind: look
- state: BUILT 2027-01-02 (drawn only, like the captain's gesture: the class's own joints bent plus pooled meshes, no clip added, nothing in the simulation; nothing drawn for a non-Recruit or during the flash)
- lives: `crates/game/src/camp/show.rs`; `crates/game/src/camp.rs`
- needs: camp-drawn, harrowgate-camp
- used by: class-advancement
- try: walk a Recruit up to each of the five veterans at Harrowgate; unit tests in `show.rs`
