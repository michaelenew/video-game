# Creature lead -- status (PARKED 2026-12-06 ~15:35 UTC)

- Done: Underfall web (`creatures/web-underfall.md`, 0102); pages for Brackenmaw, Lakestilts, Motes, lake scene -- stage 1 passed (0103, 0105); bodies by family chosen on evidence (0106); family code merged here (`crates/sim/src/family/`, unregistered); Strider decided (0107); timing in `notes/line-timing.md`.
- Half-done (unpushed local worktrees, may be lost): Brackenmaw low-hunter family body (`.claude/worktrees/agent-a27068c8a2b9e0024`); Motes pure function (`.claude/worktrees/agent-af27abec66879d2e9`); final Strider page (`creatures/strider.md`, if present, is partial). All stopped by the usage limit.
- 12-08 slice: THE SHORE HAS A STORY — OFFERED. Line merged (Meadow, dc75d842). The take (stalk, rush, kill, drag, feed, bluff; first at ~60 s, then every 4 min), the herd's answers (kick, mob jab, sentinel charge, mourning) and the Brackenmaw fight (7 moves, neck plate breaks; scripted 83%, 212 s) are on the branch. With the Meadow: hunter in `monsters[0]` at every tier, death on the shore stands you back up there, `Start::of` does not read the herd as a hunt. Full gate on 8d6aa15c: fmt ok, clippy no new, 225 suites 0 failed, versus-check PASS. True-camera pictures: `docs/world/creatures/notes/take/`. Open: from the Lip (349 m) the take is a speck, and the herd is in the Meadow out there (needs herd home moved, or MeadowNear ~350, or the hunter counted as an asker).
- The herd on the Underfall lake shore, offered 12-07: 7+3 homed in the shallows at map (0,352); first sign is drawn-only track data (`underfall/signs.rs`), not yet drawn. Herd costs ~35 us/advance on the Lip and at the shore alike (land height lookups); acceptable now, wants a far tier before the hunter lands. Notes: `docs/world/creatures/notes/lakestilts-underfall.md`.
- Next small step: merge note `notes/stage2-lakestilts-diffs.md` says the Lakestilts need ONE species id (young is a kind), draw by option B (game look table, no shared sim change).
- Needs: engine -- stopgap ids (Lakestilts 14, Brackenmaw 15; 16 spare), yes/no on CritterKind `cut`; Picture -- grown pictures of family bodies (critter drawing is ten boxes today); Shelf -- merge the Vane with the web's Sailwing; how the shelf meets the Strider's reach at the Stem.
- 2026-12-07 15:11: second active seat (beside the Look lead). Line merged (21ba1946). Lakestilts stage-2 worker started (brief `notes/brief-lakestilts-stage2.md`).

## Needs from other seats
- Engine: a pack that lives in a place should not count as a hunt (`hunting()`): on the Underfall the herd turns off the cairn heal, cairn travel and absent-fighter parking, and killing it all credits a hunt won. A cache for land height (59% of the herd's frame).
- Picture: draw `underfall::signs` as flat quads (x, z, yaw, size).
- Picture: draw the Lakestilts from the wader family cut (critters draw as ten boxes today).
- Rig: `crates/play/src/observe.rs` now prints a Lakestilt's head-up/head-down/running for seen bodies -- please own/keep it.
- Engine: yes/no on a static `cut` on CritterKind (not needed while drawing is the look table's).
- Underfall: a lake-edge scenario for the play tool; the herd needs ~48x40 m or it pins on walls.
