# Creature lead -- status (PARKED 2026-12-06 ~15:35 UTC)

- Done: Underfall web (`creatures/web-underfall.md`, 0102); pages for Brackenmaw, Lakestilts, Motes, lake scene -- stage 1 passed (0103, 0105); bodies by family chosen on evidence (0106); family code merged here (`crates/sim/src/family/`, unregistered); Strider decided (0107); timing in `notes/line-timing.md`.
- Half-done (unpushed local worktrees, may be lost): Brackenmaw low-hunter family body (`.claude/worktrees/agent-a27068c8a2b9e0024`); Motes pure function (`.claude/worktrees/agent-af27abec66879d2e9`); final Strider page (`creatures/strider.md`, if present, is partial). All stopped by the usage limit.
- 12-08 slice 2 (after blind walk 4): OFFERED @ HEAD. (1) The first take runs from frame 0: the hunter starts mid-stalk 14 m out (knob FirstOut; TakeFirst 0; the first stalk skips its own alarm): rush f545, kill f615, drag f661, herd bolts f734, feed f1261 (play walk from the true spawn: notes/take/first-take.play.txt; picture lip-true-spawn-f616-the-kill.png + 6x crop). Later takes keep the 4-min rhythm. (2) Class band: a hunter hand bug (Dual mage stood idle with both bars full) fixed in crates/hunt; new Oven scalars 'Creature worth / <class>' (Champion 100, Reaver 160, Elementalist 55, Blood 160, Dual 140) on every fighter blow on a monster, never PvP. Brackenmaw won: Champion 92, Reaver 42, Elementalist 75, Blood 50, Dual 75 (was 92/8/100/21/0). Gate: fmt ok, clippy no new, sim+hunt 134 ok, versus-check PASS.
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
