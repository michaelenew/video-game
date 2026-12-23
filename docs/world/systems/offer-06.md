# Offer 06 -- the leftovers of offer 05 (2026-12-22)

Tested head d357415a, on line 2cf14fc3; merges the line at e20cacea clean.

1. **The Novice's kit and the morph survive a Restart in a hunt or an arena**, and a trip into a
   Hunt or an Arena and back. Tests: `sim/tests/novice_death.rs` (5).
2. **A versus match or stage takes nothing in** (a kit turns blows, a morph lends an Edge), so
   neither comes back after one. To have them back would need bytes held through the match: not
   built, the engine lead's to approve if it is wanted.
3. **A tape recorded in a developer's world plays back**: `replay::Start` carries `dev=1`, written
   only when set; old tapes read as before. Tests: `sim/tests/replay_dev.rs` (3).
4. **`obs` marks a part `(bag full)`** while the morph's bag has no room (`play/tests/take_reasons.rs`).

**Proof, by the lead**: `./scripts/gate.sh` PASS in 1547 s at d357415a: 3080 passed, 0 failed, 36
ignored; versus pins among them; lint, browser check, frame budgets ok. No new `World` bytes.

**Not run**: a blind walk (nothing here changes what a first player meets); pictures (nothing drawn).

**Defaults in force, the owner's to change**: no healing for the other classes; the morph does not
fight beside the player; wreck pieces not taken are gone after a Restart.

**TIME**: one Haiku worker, about 90 minutes, most of it waiting for the build lock; the lead read
and merged. Building: the gate's cold build 17.1 min (a BUILD ALERT, sent), lint and browser check
beside it.

**I followed these principles for this:** D1 (four jobs, four commits), D2 (a small head), D5 and D6
(this page, with what was not run). D3's blind walk and D4 set aside by the lead, as above.
