# System components: the game program's own machinery (slice 2B, part 1)

Format and rules: [README](README.md). The drawn side decides nothing; each piece draws the simulation's own numbers.

### player-settings
- is: player settings persisted between runs: mouse speed, field of view, volume, delay, as a `key = value` file (local storage in the browser)
- aka: settings.rs, key = value file, mouse speed, FOV
- kind: system
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/settings.rs`
- needs: one-platform-rule
- used by: front-door-screens
- try: `cargo test -p game settings`

### online-play
- is: playing against a person: the `Driver`, rooms and links (`link_of`, join, leave), pacing and announce; the netcode itself is `crates/net`
- aka: online.rs, rooms, link_of, Driver, UDP or WebRTC, ?room
- kind: system
- state: BUILT (last touched 2026-12-31); the rooms rework (0045) is NOT BUILT (engine.md)
- lives: `crates/game/src/online.rs`; [web design](../../design/web.md)
- needs: one-platform-rule, net-rollback-session
- used by: front-door-screens
- try: `./scripts/room-desktop.sh`, `./scripts/web-smoke.sh`

### keep-bag-and-heel
- is: what you carry and where it walks: eggs and trophies on the floor, each seat's morph at heel (close at peace, tucked in when wary, hidden from what is after you), the bag screen (B) and a few lines saying what you hold; the bag and morphs are this game's own, not in the shared world
- aka: keep.rs, bag.rs, heel.rs, tend::walk, the bag, morph at heel
- kind: system
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/keep.rs`; `crates/game/src/bag.rs`; `crates/game/src/heel.rs`
- needs: morph-creature, novice-recruit-kit
- used by: morph-companion, novice-wreck-start
- try: B in a game

### novice-wreck-start
- is: the Underfall as the Novice in the real game: `--novice` (wreck salvage, cut C), the `--morph` wreck where the morph lies (cut N), and the menu's Story choice that replays the recorded attack
- aka: novice.rs, tended.rs, story.rs, --novice, --morph, Story choice
- kind: system
- state: BUILT (last touched 2027-01-02 for novice and story; tended 2026-12-31). `--morph` is on in Play; no cage and no ball since 2026-12-28
- lives: `crates/game/src/novice.rs`; `crates/game/src/tended.rs`; `crates/game/src/story.rs`; [cut C](../../world/systems/cut-c.md); [morph N](../../world/systems/morph-n.md); [frozen after waking](../../world/systems/frozen-after-waking.md)
- needs: novice-recruit-kit, morph-creature, opening-tapes, underfall-wreck-site
- used by: first-hunt, morph-companion, intro-scene-opening
- try: `./scripts/cargo.sh run --release -p game -- --novice`; `--morph`
