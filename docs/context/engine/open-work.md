# Engine: open, owed and parked

Source: the dated log [status/engine.md](../../world/status/engine.md) (newest entries at the bottom).
Items are as that log left them; "not re-checked" is implied unless a date says otherwise.

## Intro's scene and broken ground ([live rehearsal](../first-hour/intro-scene.md), collapse still owed)

- BUILT: broken ground steps 1 to 3 (`crates/sim/src/heave.rs`, `heave/`, `view/src/{heave,dust}.rs`; `--heave --quarry`), design [0046](../../design/exploration/0046_ground_that_breaks.md), films in `docs/design/exploration/0046_img/`.
- BUILT and merged: the slot and the towed cart (`--heave --quarry --ride`). Nobody has ridden it by hand.
- OWED: the bowl's own broken-ground lines (points are in the log, "PARKED 2026-12-26").
- OWED: the collapse into the pit (plan in the same entry; `bowl::NEW_HOLE`, `bowl::plug()`).

## Core cleanup and load (2026-12-26 to 27)

- BUILT: field lists, shared blow and ray questions, lingering effects per class. There is deliberately no single `Body` type for all bodies.
- OWED, by size of saving: textures compressed at build time, the river, the holes' edges, fewer drawing programs.
- Set aside: covering every start (`docs/world/engine-wip/cover-any-start.patch`).
- With the owner: Quake and Tremor never hurt a creature; Cataclysm hurts only a creature.

## Close camera (2026-12-27)

- OFFERED, accepted (e49800c15): a low top beside the fighter is looked over. Wall numbers: 977 stands in the training yard, 495 with an arm under 2.5 m beside a low top before, 0 after (`crates/view/tests/camera_by_a_wall.rs`).
- OPEN FAULT, not to be mended now: the eye can end inside a floating platform slab (15 of 327 stands at the yard's far edge; 4 before the mend).
- OWED: the weapon fade for the model classes (Reaver first), about 60 to 80 lines; no close-weapon case found yet. Not measured: where the fighter stands on screen facing a 5 m body at sword reach.

- BUILT, ON BRANCH `claude/world-engine`, offered (2026-12-27): standing, looking up no longer shuts the camera onto the head at 10 degrees: the arm is shortened only as far as keeps the eye off the floor (`crates/sim/src/camera.rs` `room`, `kept_off`, `kept_out`; knob `Eye bubble, kept off the floor standing` = 0.3 m). Open ground arm 7.5 m at +0.3 rad (was 0.9); facing down a slope 3.1 m. The aimed eye moves for upward looks (aim, the movement search's fixtures and `tests/eye_bubble.rs` restated). Open: his head sits on the crosshair at +0.15 to +0.3 rad (dimmed); the eye can still be in land at a LEVEL look facing down a slope (the aimed eye, as before). Numbers: `camera_looking_up`, `camera_up_the_land` examples; feel log 2026-12-27.

## Classes on the wire (2026-12-28)

- OFFERED (own commit): a class word names any of 2,047 classes (the owner: "a little extra room in the network for classes"). `sim::input::Travel` is a `u32`: its low 16 bits are every request as before, bits 16 to 23 are the class code above its low three (`class_code`, `class_of_code`; code 7 stays "ready", so the seventh class, the Recruit, is code 6 and still fits the old three bits, the eighth is code 8). Change, admit and become words carry it; anything else with bits above 16 is no request. On the wire the high half rides in `NetInput`'s second word's top sixteen bits (zero for every input today, so no more bytes after GGRS's delta); replay text is unchanged for every word that existed (old replays read); the group and region packets write one byte more after a class word's low half and nothing more for any other word (same-build peers only, as every sim change). `crates/sim/tests/recast.rs` `a_class_word_names_more_classes_than_there_are`, `net/tests/rollback.rs` round trip.
- FAILS ON THE LINE, not from this: `ggrs_synctest_finds_no_desync_fighting_the_quarrys_tail` (`ggrs_glue.rs` `assertion failed: seats.is_some() || frame == world.frame`) at line head 22f049bde-ish; it fails the same way with my change taken out.

## The page's memory on a slow machine (2026-12-28, FOUND: a headless-browser artifact; mended in the smokes)

- `node crates/web/slow-entry.mjs URL 4 80` reproduces it (CPU throttled four times): entering a world, the renderer and browser grew 100 MB/s each until the tab died. A Chrome trace of the stall (toplevel, ipc, mojom) showed 85,000 `blink.mojom.WidgetInputHandler` messages a second (380 MB in eight seconds) from the browser to the renderer: the **mouse events a headless browser sends for a locked pointer**. A page that keeps up reads them; a slow one queues them. With `requestPointerLock` made a no-op the same throttled entry is flat (renderer 980 MB, 130 frames per 20 s). A person's mouse does not do this; the smoke does, and so did the coordinator's slow machine.
- Mend: `menuOf` makes `requestPointerLock` a no-op in every smoke (`POINTER_LOCK=1` puts it back); the full front smoke then passes here with the browser at 2.1 to 2.8 GB. Nothing in the game changed. Not tried: whether a real browser with a real mouse on a slow machine queues enough ordinary mouse events to matter (an ordinary mouse is about 125 to 1,000 events a second, not 85,000).
- Also found on the way, and kept: `hand.settle`, `collect`, fewer pictures, the pace line.

## Eight bred animals awake (2026-12-28, the owner: "we need more than 4 animals live at once")

- BUILT, slots only: `breed::world::LIVE` 8 (was 4), Pool 976 B, snapshot cap 27 KiB. Readings: `what_awake_animals_cost` in `crates/sim/tests/budget.rs`: 3 to 11 us more an advance at the homes that wake eight (budget 347 us). The headroom left under 27 KiB is about 990 B.
- **Packs are NOT built.** Several individuals of one kind awake together will not work as the Pool stands: it is ONE RECORD PER KIND. `Pool::slot_of(kind)` finds the first record of a kind (67 uses outside tests), `slain` is a bit per kind, `wounds` two bits per kind, `Pool::tend` keeps the four (now eight) nearest KINDS, and the renderer keeps one posed body per kind (`bredskin` `kind.posed`, `herd.joints[own]`). A pack needs a record per individual (slot by index, not by kind), a per-individual dead bit or a count, and a body per record. A byte on a `Live` costs 8 B in the Pool and in the World at eight records; Live is 116 B and its spare padding is not counted yet.
- **Plan for two records of one kind awake together (2026-12-28, for the Underfall lead; NOT BUILT).** Sizes: `Live` 116 B. A pack member needs a size dial (1 B), sex and young (1 B of bit flags): +2 B a record, +16 B in the Pool at eight records, and the World has about 990 B under 27 KiB. A count of the dead per pack row (`[u8; ROWS_WITH_PACKS]`, one byte a pack, say 8 packs = 8 B) beside `slain`: the kind's `slain` bit is set when the count reaches the pack's size. Wounds stay per kind for singles; a pack member's wound is in its own `health`, lost at rest (a pack member goes back to full when its pack rests, or add 2 bits each). Uses grouped (`slot_of(kind)`, 67 outside tests): (1) the pool itself, `crates/sim/src/breed/world.rs` (7 `slot_of`, 23 of `slain`/wounds/`tend`): the real change, slots found by (kind, member) not kind; `tend` keeps the nearest MEMBERS not kinds; wake and rest by member. (2) The hand-made minds that look up a partner, `species/{pair,siegeshell,galewing}` and `morph_seat.rs` (about 14): they ask for the first record of a kind; keep that meaning (member 0) and add `slots_of(kind)` for those that want all. (3) The bots and observers, `crates/hunt` and `crates/play` and `crates/eye` (about 36): bots plan against a kind; they must iterate records instead; mostly mechanical. (4) The renderer, `crates/game` and `crates/view` (about 8): the real cost: a body is made per KIND and posed from `herd.joints[own]`; a pack needs one set of joint entities per record (21 joints times the parts) so a skinned body can be drawn four times in four poses, i.e. instances per RECORD (8 sets, not one per kind), and `kind.posed`, health bars, hit effects keyed by slot. Order: pool (with a test that two of a kind wake, are hurt, die and rest independently), then the minds, then bots, then the renderer, one picture a step. Estimate: the pool and its tests 4 to 6 hours, the minds and bots 3 to 4, the renderer 4 to 6.
- Draw cost of eight grown bodies: ONE CRUDE READING (2026-12-28, software rasteriser, `profile.sh` `--underfall`, whole build, `SHOT_AT=-88,138` home 26, three readings): frame 612 ms median, 620 worst, against a quiet place (home 22, `SHOT_AT=24,430`) 555 median, 560 worst; shadow casters 55 vs 54, meshes in view 787 vs 1098: the views differ, so this does NOT isolate eight bodies; it only shows no jump (about 10%). Not measured: a LIVE=4 build at home 26, the CPU side (needs `bevy/trace_chrome`), a real GPU. Every kind already has its body made and `MOST_DRAWN` is by kind rows, so eight awake need no new bodies, only more of them posed and drawn (each a skinned mesh and its shadow). The gate's `view` frame budget passed at d5cf243c0 but does not stand eight awake near a fighter. To measure: `./scripts/profile.sh target/p.log 40 --underfall` at a place that wakes eight (homes 26 to 29, 9, 10, 12, 16, 18, 19), against a quiet one, same build; the frame budget test with eight posed is the guard to add.

## Water (BUILT, 2026-12-20 to 23)

- `crates/sim/src/water.rs`; documents in [water-bodies](../../world/water-bodies/README.md). Swimmers fight, shots and fire are weakened, bred creatures wade or dive.
- Open: should a swimmer be able to keep the Brackenmaw at a distance; nothing draws `World::splashes` or `spent_in_water`; the lake's edge is drawn but not simulated in places; the valley's far view draws water that is not there.

## Other loose ends

- Unconfirmed: the Dual mage and Blood mage gain height in open air (12-24, not looked at by the engine seat).
- The Underfall's bowl costs 60 to 65 µs a step at the camp (creatures finding their way round).
- The page draws no shadow of the fighter's own.
- Unfinished spikes kept as patches in `docs/world/engine-wip/` (many-lives, meadow).
- Parked: teaching agent testers class movement; a short gate (an everyday one after a sim change was still about 12 minutes on 12-24).
