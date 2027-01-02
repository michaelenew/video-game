# System components: the wire and the open-world session (slice 2A, part 3)

Format: [README](README.md). Dates are `git log -1` dates of the main file. The game's own online driver is `crates/game/src/online.rs` (worker B's slice).

### net-meeting-lines
- is: How players find each other and connect: rooms posted on a public broker, direct lines through browser or UDP, and sealed rooms so a public broker sees noise. Could support lobbies and invites.
- aka: net::meet, mqtt, seal, browser, native, direct, loopback, Board, Line, Mesh, Rendezvous, the broker, the room, --port --peer, sealing a room
- kind: system
- state: BUILT; browser and desktop halves checked by scripts, not run here
- lives: `crates/net/src/meet.rs`; `crates/net/src/mqtt.rs`; `crates/net/src/seal.rs`; `crates/net/src/browser.rs`; `crates/net/src/native.rs`; `crates/net/src/direct.rs`; `crates/net/src/loopback.rs`; [web design](../../design/web.md)
- needs: crowd-field, net-lobby-drop-in
- try: `./scripts/test-all.py -p net --only meet,rooms_reading`; `./scripts/room-desktop.sh`

### net-rollback-session
- is: A rollback session for two to four players: the simulation only has to advance, save, load and checksum, and the networking wiring does the rest. Could host any new mode needing live play.
- aka: net lib, Rollback, GGRS, ggrs_glue, p2p, rollback, synctest, SessionConfig, NetInput
- kind: system
- state: BUILT
- lives: `crates/net/src/lib.rs`; `crates/net/src/ggrs_glue.rs`; `crates/net/src/p2p.rs`; `crates/net/tests/rollback.rs`; `crates/net/tests/ggrs_synctest.rs`; `crates/net/tests/budget.rs`
- needs: net-meeting-lines, world-snapshot, input-controls, float-free-deterministic-rule (design: rollback needs a deterministic sim; docs/design/architecture.md)
- try: `./scripts/test-all.py -p net --only rollback,ggrs_synctest,budget`

### net-lobby-drop-in
- is: A room players come and go from, with one session per lineup and the frames at which they change. Could support drop-in play.
- aka: net::lobby, net::drop_in, room you come and go from, drop in, lineups, join mid-match, rooms you come and go from
- kind: system
- state: BUILT; how far the game uses it online is not verified
- lives: `crates/net/src/lobby.rs`; `crates/net/src/drop_in.rs`; `crates/net/tests/drop_in.rs`; [versus design](../../design/versus.md); [0045 rooms you come and go from](../../design/exploration/0045_rooms_you_come_and_go_from.md)
- needs: net-rollback-session, net-meeting-lines, player-groups, net-raw-bytes
- try: `./scripts/test-all.py -p net --only drop_in,trips_online`

### net-raw-bytes
- is: Simulation state turned to bytes for the wire: a region's result and a newcomer's snapshot, without floats. Worth a look for anything that must send game state.
- aka: net::raw, state as bytes, newcomer snapshot, world bytes
- kind: system
- state: BUILT
- lives: `crates/net/src/raw.rs`; `crates/sim/tests/world_bytes.rs`
- needs: world-snapshot
- try: `./scripts/test-all.py -p sim --only world_bytes`

### net-region-session
- is: A peer that runs only the regions it stands in, sending results to neighbours and rolling back on theirs. Could scale play past a few players.
- aka: net::region, region session, Peer, Outcome, open-world session on the wire
- kind: system
- state: PARTLY; exact in tests, live open world unverified
- lives: `crates/net/src/region.rs`; `crates/net/tests/region.rs`; `crates/net/tests/meadow_room.rs`; [regions design](../../design/regions.md); [0005 open-world netcode](../../design/exploration/0005_open_world_netcode.md)
- needs: regions-session-watch, world-regions, net-raw-bytes, net-cells-leaders
- try: `./scripts/test-all.py -p net --only region,meadow_room`

### net-cells-leaders
- is: Who leads a cell of regions and what they send, for a crowd. Could support large shared worlds.
- aka: net::cells, cell leader, leaders, crowds on the wire
- kind: system
- state: PARTLY; code and a header, live use unverified
- lives: `crates/net/src/cells.rs`; [0018 crowds](../../design/exploration/0018_crowds.md)
- needs: crowd-field, world-regions
- try: `grep -rn "cells::" crates/net/src crates/net/tests | head`

### regions-session-watch
- is: A peer running one region of the open world, plus a development watchdog that checks the region rules hold on every confirmed frame. Worth a look for debugging open-world play.
- aka: regions::session, regions::watch, Peer, Outcome, the watchdog, defence trace
- kind: system
- state: PARTLY; proven exact in tests, not played live
- lives: `crates/regions/src/session.rs`; `crates/regions/src/watch.rs`; `crates/regions/tests/session.rs`; `crates/regions/tests/watch.rs`; `crates/regions/examples/defence_trace.rs`
- needs: world-regions
- try: `./scripts/test-all.py -p regions`
