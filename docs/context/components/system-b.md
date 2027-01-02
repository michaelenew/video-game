# System components: the game program's own machinery (slice 2B, part 1)

Format and rules: [README](README.md). The drawn side decides nothing; each piece draws the simulation's own numbers.

### player-settings
- is: Player settings kept between runs: mouse speed, field of view, volume and delay. Use it for any new option.
- aka: settings.rs, key = value file, mouse speed, FOV
- kind: system
- state: BUILT
- lives: `crates/game/src/settings.rs`
- needs: one-platform-rule
- try: `cargo test -p game settings`

### online-play
- is: Playing against a person: rooms, joining and leaving, pacing and announcing, on top of the netcode. Worth a look for any online feature.
- aka: online.rs, rooms, link_of, Driver, UDP or WebRTC, ?room
- kind: system
- state: BUILT; a planned rework of rooms is NOT BUILT
- lives: `crates/game/src/online.rs`; [web design](../../design/web.md)
- needs: one-platform-rule, net-rollback-session, net-meeting-lines, net-lobby-drop-in
- try: `./scripts/room-desktop.sh`, `./scripts/web-smoke.sh`

### keep-bag-and-heel
- is: What you carry and where it walks: eggs and trophies on the floor, your morph following at heel, and a bag screen listing what you hold. Could support inventory and companion features.
- aka: keep.rs, bag.rs, heel.rs, tend::walk, the bag, morph at heel
- kind: system
- state: BUILT
- lives: `crates/game/src/keep.rs`; `crates/game/src/bag.rs`; `crates/game/src/heel.rs`
- needs: morph-creature
- try: B in a game

### novice-wreck-start
- is: Starts the Underfall as the Novice in the real game: salvage the wreck, a morph variant, and a menu choice that replays the recorded attack. Worth a look for first-hour flow.
- aka: novice.rs, tended.rs, story.rs, --novice, --morph, Story choice
- kind: system
- state: BUILT
- lives: `crates/game/src/novice.rs`; `crates/game/src/tended.rs`; `crates/game/src/story.rs`; [cut C](../../world/systems/cut-c.md); [morph N](../../world/systems/morph-n.md); [frozen after waking](../../world/systems/frozen-after-waking.md)
- needs: novice-recruit-kit, morph-creature, opening-tapes, underfall-wreck-site, keep-bag-and-heel
- try: `./scripts/cargo.sh run --release -p game -- --novice`; `--morph`
