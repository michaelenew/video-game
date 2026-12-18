# Systems offer 02 (2026-12-16)

On top of offer 01, which is merged on the line. **Head: see the commit that adds this file** on
`claude/world-systems`; it merges clean into `claude/world-engagement-plan-x5amk6`.

## What is in it

1. **Kill drops.** A kill leaves one part where the body fell, in `keep::Loose`.
   When `Loose` is full the oldest dropped part goes; gear is never evicted. There is one
   placeholder part per species, a table for the creature lead (`keep::PART`). The test is
   `crates/sim/tests/kills.rs`.
2. **A longer gap between the morph's meals** (worker H). Hunger fills by *blows
   landed*, not by damage, so a crowd no longer feeds it 30 times faster. A run of frames that strikes
   anything is one blow. `MorphBlood` = 90. Measured with
   `crates/play/examples/meals.rs`: before, it ate about every 10 s; now the herd gives about 40 blows
   a minute and the Brackenmaw about 128, so the meal gap is about 40 s to over 2 minutes.
   Blind walk 19 got its second meal 7.4 minutes in.
3. **The morph grows past 100%.** It passes three stages (`MorphElder`, `MorphStages`) and leans toward the
   species it has eaten most. `KeepPartReach` 3 m takes a part with one `goto`.
   `take <name>` and `feed <name>` work, and an egg restarts a fed morph only with `yes`.
4. **The wreck at the Underfall's hulk** (worker I). `salvage::WRECK` reads
   `underfall::wreck::pieces()`, the wagon is the hulk, and the cage and parts lie
   on its south side.
5. **The HUD says Novice, and X and Z were pressed in the game** (worker K).
   The fix is in the presentation layer only, in `game/src/hud.rs`; the Novice is a Champion body
   underneath. The `SHOT_NOVICE` capture hook (`X@f`, `Z@f`, `HURT@f:hp`, `NEAR@f:i`) is read in
   the same block as the real keys, so it goes through `take_nearest` and `use_salve`.
   It is documented in the manual.
6. **The wake-at-spawn freeze is diagnosed** (`frozen-after-waking.md`). It was the Underfall's lost-hunt
   branch in `World::advance`. The Underfall lead fixed it at dc3efb9f and switched our
   repro on; that is merged here (worker J), together with the morph tests moved to the hulk.

## Pictures

- `shots/wreck_at_the_hulk.png`: a demo frame, not the fighter's camera.
- `shots/novice_x_before_salve_in_reach.png`, `novice_x_after_salve_taken_hurt.png`,
  `novice_z_after_salve_mended.png`: the follow camera. The screen shows
  "Taking the pot of drover's salve.", "salves 1/2", then "You rub the salve in: hp 30 -> 380.",
  and "Novice" in both places where the class is named.

## Checks (on 68de3841, by the lead)

- `cargo fmt --all --check`: 0.
- `cargo clippy --workspace --all-targets`: 0.
- `cargo test --workspace --no-fail-fast`: 0, 258 result lines, 0 failed.
- `./scripts/versus-check.sh`: PASS, 51 names, TIMING OK. This was run on ac1db89d; the only later
  code is worker K's, which touches only `crates/game` and `crates/manual`.

## Cost

- **World:** 23,296 B. That is +32 for the drops (`World::living` u64, and `Lying.since` u32 in each of the 8
  Loose slots, less padding), on offer 01's 23,264. H, I, J and K add no World field.
  It is under the 26,624 B cap.
- **Step:** a kill is checked once per frame against a u64 of who was alive, and only a death
  writes anything. The budget tests pass.
- **Knobs:** `KeepKillParts`, `KeepKillWitness`, `KeepPartReach`, `MorphElder`,
  `MorphStages`, and `MorphBlood` reworded. `tuned.rs` was rebaked and the oven test passes.

## What does not work

- The action line under "Novice" still says "sword / rush ready", from the Champion body,
  while the Novice may hold bare hands.
- X and Z were pressed by the capture hook, not by a person at a keyboard. The web page was not loaded.
- The blow-paced appetite is in `play` only. The game's own bag (`game::bag`) does not use it yet,
  and the morph is not yet in the game.
- Lakestilts and the Brackenmaw have no genome. They are eaten as the galewing and the mantis (`STAND_IN`),
  and every such meal says so. The creature lead owes a `CAST` row for each.
- Whether 90 blows is the right gap is open. Haiku walk 19 saw one change in ten minutes, which may be
  too few. 60 is the next value, after a Sonnet walk judges it.
- Health does not come back for any class but the Novice's salves. Walk 19 stopped partly
  on that. This is recorded as evidence for the survival decision, not acted on.

## Blind play

Round 6 (`walks-06-hulk.md`), Haiku only, because the one Sonnet slot was building K:
- walk 19, the morph: the loop was learned, and the wing was "the most interesting thing";
- walk 20, the Novice: looted, swapped, used both salves, and the mail broke.
There has been no Sonnet walk on this build.

## Time

- **Lead:** briefs, three merges (one help-text conflict), my own full checks twice, the
  meal-gap trial at 40 (reverted), the walk write-up and this offer.
- **Workers:** H, I, J and K (Sonnet), about 80 minutes each, and walks 19 and 20 (Haiku), about 6 minutes each.

## I followed these principles for this

- **D1:** planned in the briefs, rough and playable first, then polished.
- **D2:** a small whole: each part was merged only when it worked end to end.
- **D3:** fmt, clippy, tests and versus; every piece and part was walked to and taken by `goto`; screenshots taken.
- **D4:** loaded in `play` blind, and in the game through the capture hook.
- **D5:** this report.
- **D6:** set aside: the fix in `World::advance`, which is the Underfall's code, so it went to its owner;
  and versus-check on the final head, because K touched no sim code.
- **D7:** the Novice's promise (find, take, swap, salve) was checked in the walk and in the game.
