# Systems offer 03 (2026-12-16)

One head on `claude/world-systems`, the commit that adds this file. It sits on top of the line at
cf93e236 (merged in at 5b5c456d) and offer 02.

## What is in it

1. **The action line names what the Novice holds** (worker L, `game/src/hud.rs`).
   It reads "bare hands", then "spear", "maul" or "maul / 2nd hit". "Rush ready" is dropped,
   because the Novice has no rush: `salvage::has()` leaves out E. Other classes and sessions take the old path.
   The test is `hud::tests::a_novice_names_what_it_holds_and_never_offers_a_rush`. Picture:
   `shots/novice_action_line.png`.
2. **Hunger fills by seconds of fighting** (worker M). A second counts once if any damage of
   the fighter's own landed on a creature in it: blows, abilities, burns and bleeds, attributed
   by owner fields (`owns()`). The knob is `MorphFight`, **30**, my call from walks 19-23
   (`walks-06-hulk.md`): a whole herd fight is about 30 s fought, so one meal per real
   fight. Blows starved a caster (walk 21: 5 blows for 3,000 damage), and damage overfed a fight against a crowd.
   The test is `a_caster_fills_it_by_fighting_time_as_a_melee_class_does`.
3. **The morph in the game** (worker N): `--morph` / `?morph`, on the Underfall, with the cage at the
   hulk. X takes, Z feeds the first part in the bag, and Shift+Z is the "yes" an egg needs.
   The HUD line shows the stage, the hunger word and n of 4, meals, grown %, stage n of 3, what it leans toward,
   and the lent virtue. The morph is a ball sized by growth; parts sit under light columns.
   The rule lives in one place, `tend` (`Kept`): the rig (`play::morph`) and the
   game (`game::tended`) are thin faces on it. The capture hook is `SHOT_MORPH`, documented in the manual.
   Pictures:
   - `shots/morph_cage_before_feeding.png`
   - `morph_out_following.png`
   - `morph_feed_refused.png`
   - `morph_hud_after_meal.png`

## Checks (on dbe21a03, by the lead)

- `cargo fmt --all --check`: 0.
- `cargo clippy --workspace --all-targets`: 0.
- `cargo test --workspace --no-fail-fast`: 0, 259 result lines, 0 failed.
- `./scripts/versus-check.sh`: PASS, 51 names, TIMING OK.

## Cost

- **World: 23,296 B**, measured with `size_of::<World>()` at dbe21a03. No field was added. The
  morph's state lives in `tend::Kept`, outside World.
- **Step:** `Kept::tick` runs once a frame in the game, after `advance`, not inside it.
  On a quiet frame it returns an empty `Vec`, which does not allocate. It allocates a little only on
  a pickup or a meal, for the words it says.
- **Knobs:** `MorphFight` replaces `MorphBlood`, and `tuned.rs` is rebaked. Three `knobs.rs` exemptions
  were added with reasons: two probe heights for asking the floor, and the stand-in morph's
  follow speed of 0.2 m a frame.

## For the engine lead: two things outside World

- **The lent virtue is applied outside `advance`.** `Kept::tick` writes the lent Edge into
  creatures' health and the Ward into the fighter's after the step. That is harmless in single play,
  but a rollback or a second machine would not see it. The proper form costs **32 B**:
  `Lent` per seat, a 1-byte virtue plus a u32 for when it ends, padded to 8, times four seats, with the
  effect applied inside `advance`. The feed would be an input naming the item, as
  `Travel::feed` already is, at no further bytes. I am asking for those 32 B; `--morph`
  stays single-player until then.
- **`tend` holds `Vec`s and `String`s** (the bag, the ground, the words). It is outside the
  frame as the budget tests define it, but it is heap in the sim crate. If the engine lead would
  rather it lived outside `sim`, for example in a small crate both `play` and `game` use, it moves whole.

## What does not work

- The lent virtue is outside the step, as above.
- **Tested by script, not play.** Hunger in the game's pictures was filled by the capture hook (`FIGHT`), not by a
  real fight in the game. No person has played `--morph`. The web page was not loaded
  (`?morph` goes through the same `platform::flag`).
- **Display:**
  - the morph HUD prints the bag line twice;
  - the line under the name on a `--morph` session still says "Champion / sword / rush ready";
  - the cage is a pale see-through box that reads weakly on grass;
  - the morph's following was not captured moving.
- **Stand-ins:** lakestilts and the Brackenmaw are still eaten as stand-ins (`STAND_IN`); the creature lead owes the
  genomes.
- **Damage attribution is approximate:** a creature that loses health while something of the fighter's is
  alive counts. A `last_hurt_by` field on creatures would make it exact, but that is a World
  change and is not asked for here.

## Owner's calls, not built

- **Healing for every class:** three walks running sat low with nothing to mend. The Reaver was at 390/750, the
  Elementalist at 340/1000, and the Champion at 120/1000 for about 6.5 minutes.
- **The morph fighting beside the player:** two walks expected it ("it only follows").

## Blind play

Walks 21-23 (`walks-06-hulk.md`): Sonnet 21 and 22 as the Elementalist, Haiku 23 as the Champion,
on the rule before 30. Nobody has walked at 30 yet, and nobody has played `--morph` in the game.

## Time

- **Lead:** briefs for L, M and N; four merges (the line merged clean); two judgement calls
  (the move to seconds of fighting, and 30); my own full checks and the World measurement; the walk write-ups;
  this offer.
- **Workers:** L (Haiku) about 27 minutes, M (Sonnet) about 65, N (Sonnet) about 68; walks of 5-9 minutes each.

## I followed these principles for this

- **D1:** rough and playable first (the rig), then the game, then polish.
- **D2:** a small whole: each change merged only when it ran end to end.
- **D3:** fmt, clippy, the workspace suite and versus; screenshots, each looked at.
- **D4:** loaded in the game through the capture hook, and in `play` blind.
- **D5:** this report.
- **D6:** set aside: a person's play of `--morph`, and the web page. Not yet run, and said here.
- **D7:** the Novice's promise ("what you hold is what you see") is checked in a picture.

## Re-offer (after the engine lead's ruling)

- **Moved:** `sim::feeding` moved whole to a new crate, `crates/tend`, which depends on `sim` only and is used by
  `game::tended` and `play::morph` (worker O, 486651bb). `sim` keeps only `sim::appetite`, the fixed-point rule,
  plus `appetite::band`. There is no `Vec` or `String` from it in `sim`.
- **No change in behaviour:** `examples/meals` gives identical output before and after, and the morph tests pass
  with their assertions unchanged.
- **The bag line prints once** (bff515f2). No new screenshot was taken.
- **"Champion / sword" on `--morph` is left as it is:** that session's fighter really is a Champion with its full
  kit (`sim.camp` is `None`), so the label is true. Starting a morph session as a Novice would be a
  design change, not a fix.
- **The 32 B for `Lent` is not spent here.** With `--morph` single-player until the evolution and eaten counts
  are in the snapshot, `Lent` alone buys nothing. It comes in the next offer, in one bytes plan.
- **Checks on a3c3f201 (lead):**
  - fmt 0;
  - clippy 0;
  - the whole workspace suite 0, 261 result lines, 0 failed;
  - versus PASS 51, TIMING OK;
  - merges clean into the line.
