# Code: `crates/net` (rollback netcode and rooms)

GGRS rollback sessions, and how peers find each other with no server of our own. It knows no
gameplay; `game/src/online.rs` picks and drives it. BUILT. Behaviour and open work: [engine](../engine.md).
Run tests with `./scripts/test-all.py -p net`. Paths below are under `crates/net/`.

## Source (`src/`)

| File | Lines | What it holds | Main items |
| --- | --- | --- | --- |
| `lib.rs` | 180 | Module list and the `Rollback` contract with the game. | |
| `ggrs_glue.rs` | 230 | GGRS wiring: the input type, servicing save/load/advance. | `NetInput`, `SessionConfig`, `handle_requests_kept`, `may_advance` |
| `p2p.rs` | 85 | Starting a 2 to 4 player session on a seat already found. | `INPUT_DELAY`, `start` |
| `meet.rs` | 1,240 | Meeting: the `Board` (where strangers leave notes), `Line` and `Room` seams. | `BROKERS`, `STUN`, `PROTOCOL` |
| `lobby.rs` | 1,550 | A room you come and go from. | `Lobby`, `Lineup`, `Gathering` |
| `drop_in.rs` | 260 | One session per lineup, switching at a frame; what the online driver holds. | `DropIn::tend`, `Change` |
| `group.rs` | 1,270 | Players near each other share a world; far ones send heartbeats; merge and split. | `Session`, `Room`, `Packet` |
| `region.rs` | 1,110 | Own rollback session for a peer running only the regions it stands in. | `Session`, `Packet` |
| `cells.rs`, `crowd.rs` | 230, 235 | Region leaders, and their summaries sent to neighbours. | `leaders`, `PostBox` |
| `browser.rs` | 775 | Browser peer: MQTT broker or `BroadcastChannel` board, WebRTC line. wasm only. | `MqttBoard`, `TabsBoard`, `RtcLine` |
| `native.rs` | 980 | Desktop peer in a browser's room: brokers over TLS, WebRTC by `str0m`. | `MqttBoard`, `RtcLine` |
| `mqtt.rs` | 260 | Just enough MQTT 3.1.1. | `Reader`, `publish`, `subscribe` |
| `seal.rs` | 300 | Encrypts room notes; topic and key come from the link. | `RoomKey`, `Sealed` |
| `direct.rs` | 210 | Desktop `--port` / `--peer` over UDP. | `Direct` |
| `raw.rs` | 150 | `World` and `Player` as bytes for late joiners; only between identical builds. | `world_bytes`, `world_from` |
| `loopback.rs` | 490 | In-memory boards and lossy, delayed lines for tests. | `Hall`, `Wire`, `Switchboard` |

## Bins

| Command | What it does |
| --- | --- |
| `cargo run -p net --bin p2p_localhost` | Two real peers on two UDP ports play and must agree (also `./scripts/p2p-localhost.sh`). |
| `cargo run --release -p net --bin load [-- --frames N --delay N --loss N --apart M --peers N]` | Bot peers on simulated lines; what each one pays. |
| `cargo run -p net --bin soak` | Headless replay and rollback soak, no network. |

## Tests (`tests/`)

| File | What it enforces |
| --- | --- |
| `ggrs_synctest.rs` | GGRS SyncTest finds no desync: duel, creature, things in flight, map crossings, halls, ranges, the Underfall's bred dozen. In the quarry roll test, the three Champions stop swinging at the warning. Lunging after the windup can move everyone out of harm’s way and leave no damage for rollback to replay. |
| `rollback.rs` | Mispredictions converge on the truth; trips land on the same frame. |
| `synctest_edits.rs` | Oven knobs moved mid-match survive every rollback. |
| `budget.rs` | A rollback fits inside the frame it happens on. |
| `bred_warm.rs` | A world received as bytes has its bred creatures built before its first awake frame. |
| `meet.rs` | The meeting protocol end to end with notes lost, then a real GGRS match. |
| `slow_page.rs` | A page stalled while loading can still be joined. |
| `drop_in.rs` | Join, leave, rejoin and a full room, mid-match. |
| `group_room.rs`, `groups.rs` | Groups on the wire: merge when they meet, split when they part, a leaver gone at one frame. |
| `region.rs` | Four region-only peers agree with the global truth; a wrong one is found; a late joiner is exact. |
| `books_online.rs` | The region books kept as the online driver keeps them never desync two peers. |
| `trips_online.rs` | H, Shift+H and N mid-match happen on both machines on the same frame. |
| `meadow.rs`, `meadow_room.rs` | The distant herds over real GGRS and through a late join (`meadow.rs` has one ignored reading). |
| `burst.rs` | Ignored: a timing of worst-case rollback bursts, not a guard. |
| `rooms_reading.rs` | Ignored: what joining and leaving costs the others. `cargo test --release -p net --test rooms_reading -- --ignored --nocapture --test-threads 1` |
