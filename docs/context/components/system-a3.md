# System components: the wire and the open-world session (slice 2A, part 3)

Format: [README](README.md). Dates are `git log -1` dates of the main file. The game's own online driver is `crates/game/src/online.rs` (worker B's slice).

### net-meeting-lines
- is: how players find each other and get a line: the `Board` (where a room is posted), a `Line` to exactly one other player, a `Mesh` and a `Rendezvous`; boards and lines made of a public MQTT broker, a browser's WebRTC, UDP to an address, a desktop joining a browser's room, or in-process loopback; a room sealed so a public broker sees noise
- aka: net::meet, mqtt, seal, browser, native, direct, loopback, Board, Line, Mesh, Rendezvous, the broker, the room, --port --peer, sealing a room
- kind: system
- state: BUILT (last touched 2026-12-31); `tests/meet.rs`, `rooms_reading.rs`, `books_online.rs`; the browser and desktop halves are checked by `./scripts/web-smoke.sh` and `./scripts/room-desktop.sh` (not run here)
- lives: `crates/net/src/meet.rs`; `crates/net/src/mqtt.rs`; `crates/net/src/seal.rs`; `crates/net/src/browser.rs`; `crates/net/src/native.rs`; `crates/net/src/direct.rs`; `crates/net/src/loopback.rs`; [web design](../../design/web.md)
- needs: (none)
- used by: net-rollback-session, net-lobby-drop-in, online-play, web-smoke-tool
- try: `./scripts/test-all.py -p net --only meet,rooms_reading`; `./scripts/room-desktop.sh`

### net-rollback-session
- is: a rollback session for two to four players on a seat a meeting found: the `Rollback` trait a simulation must meet (advance, save, load, checksum), the GGRS wiring (`handle_requests*`, `may_advance`) and the p2p start; the sim knows no networking and this crate no gameplay
- aka: net lib, Rollback, GGRS, ggrs_glue, p2p, rollback, synctest, SessionConfig, NetInput
- kind: system
- state: BUILT (last touched 2026-12-31); `tests/rollback.rs`, `ggrs_synctest.rs`, `synctest_edits.rs`, `burst.rs`, `budget.rs`; `tests/bred_warm.rs` holds the bred pool's rollback
- lives: `crates/net/src/lib.rs`; `crates/net/src/ggrs_glue.rs`; `crates/net/src/p2p.rs`; `crates/net/tests/rollback.rs`; `crates/net/tests/ggrs_synctest.rs`; `crates/net/tests/budget.rs`
- needs: net-meeting-lines, world-snapshot, input-controls, float-free-deterministic-rule (conceptual: rollback needs a deterministic sim, the net code has no link to it)
- used by: net-lobby-drop-in, net-region-session (conceptual: region.rs rolls back on its own and does not use the Rollback trait), online-play, bred-record-and-body-rule (conceptual: the rule is checked by net's ggrs_synctest, a test not a use)
- try: `./scripts/test-all.py -p net --only rollback,ggrs_synctest,budget`

### net-lobby-drop-in
- is: a room you come and go from: a `Lobby`'s sessions, one per lineup, and the frames they change at (the owner 2026-10-22); what the game's online driver steps
- aka: net::lobby, net::drop_in, room you come and go from, drop in, lineups, join mid-match, rooms you come and go from
- kind: system
- state: BUILT (last touched 2026-12-31); `tests/drop_in.rs`, `trips_online.rs`; how far the game uses it online is not verified
- lives: `crates/net/src/lobby.rs`; `crates/net/src/drop_in.rs`; `crates/net/tests/drop_in.rs`; [versus design](../../design/versus.md); [0045 rooms you come and go from](../../design/exploration/0045_rooms_you_come_and_go_from.md)
- needs: net-rollback-session, net-meeting-lines, player-groups
- used by: online-play
- try: `./scripts/test-all.py -p net --only drop_in,trips_online`

### net-raw-bytes
- is: simulation state as bytes for the wire: a region's outcome and a newcomer's snapshot (a `Player`, a whole `World`) written and read without floats
- aka: net::raw, state as bytes, newcomer snapshot, world bytes
- kind: system
- state: BUILT (last touched 2026-12-31); `sim/tests/world_bytes.rs` holds the byte form
- lives: `crates/net/src/raw.rs`; `crates/sim/tests/world_bytes.rs`
- needs: world-snapshot
- used by: net-region-session, player-groups, net-lobby-drop-in
- try: `./scripts/test-all.py -p sim --only world_bytes`

### net-region-session
- is: the region session on the wire: a peer that runs only the regions it stands in, sending a region's outcome to neighbours and rolling back on theirs
- aka: net::region, region session, Peer, Outcome, open-world session on the wire
- kind: system
- state: PARTLY (last touched 2026-12-31): exact with no sockets and over the lines in tests; that the game plays a live open world on it is not verified (see `regions-ledger-tool`)
- lives: `crates/net/src/region.rs`; `crates/net/tests/region.rs`; `crates/net/tests/meadow_room.rs`; [regions design](../../design/regions.md); [0005 open-world netcode](../../design/exploration/0005_open_world_netcode.md)
- needs: regions-session-watch, world-regions, net-rollback-session (conceptual: region.rs rolls back on its own and does not use the Rollback trait), net-raw-bytes
- used by: regions-ledger-tool
- try: `./scripts/test-all.py -p net --only region,meadow_room`

### net-cells-leaders
- is: cells and leaders for a crowd, with no protocol to speak of: who leads a cell of regions and what they send (exploration 0018 section 5)
- aka: net::cells, cell leader, leaders, crowds on the wire
- kind: system
- state: PARTLY (last touched 2026-12-31): code and a header; live use not verified
- lives: `crates/net/src/cells.rs`; [0018 crowds](../../design/exploration/0018_crowds.md)
- needs: crowd-field, player-groups (conceptual: cells.rs does not use groups, they belong together by design), world-regions
- used by: net-region-session
- try: `grep -rn "cells::" crates/net/src crates/net/tests | head`

### regions-session-watch
- is: a peer of the open world running one region (its members' inputs only; a neighbour's `Outcome` makes it roll back and replay), plus a dev-mode watchdog that checks the region logic's promises (at most three regions per body, not too fast...) on every confirmed frame
- aka: regions::session, regions::watch, Peer, Outcome, the watchdog, defence trace
- kind: system
- state: PARTLY (last touched 2026-12-31): proven exact by `tests/session.rs`, `stack.rs`, `watch.rs`, `restart.rs`; the open world on it is not played live (`regions-ledger-tool`)
- lives: `crates/regions/src/session.rs`; `crates/regions/src/watch.rs`; `crates/regions/tests/session.rs`; `crates/regions/tests/watch.rs`; `crates/regions/examples/defence_trace.rs`
- needs: world-regions, crowd-field (conceptual: the crowd tape is in regions' lib.rs, session.rs and watch.rs do not use it)
- used by: net-region-session, regions-ledger-tool
- try: `./scripts/test-all.py -p regions`
