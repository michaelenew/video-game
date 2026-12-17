# Systems offer 01: the Novice, looting, the morph's appetite (2026-12-16)

Head: `claude/world-systems` (re-offer, see below). **History rewritten** at the engine lead's request (2026-12-16): the effects hash fix moved from the kit commit into the cut commit (8ec1e2b7 -> baae76c9, 2ad5d308 -> 2ffe4a2f; each holds the hunt pins alone), every later commit re-parented with its tree unchanged, and the 128 named as `PINNED_EFFECT_SLOTS` (74ef0790). The tree differs from the first offer (52cf047f) only by that constant and these documents. It merges clean into
`claude/world-engagement-plan-x5amk6` (the line is merged in at eeb0edc7).

## What is in it

- **The Novice** (cut C, decision 0108): bare hands are a full sword
  swung once a second; the wreck behind the start holds a spear (45 landed
  blows), a maul (26), a jerkin (turns 25 %, worth 350), mail (turns 50 %,
  worth 600, the dodge rests 90 frames) and four salves (mend 350, carry 2).
  The wagon is heard from 120 m. Cuts A and B are gone from the code.
- **The kit in `World`** (the engine lead's conditions, 2026-12-16):
  `Player::kit` 6 B a seat; `keep::Loose` 8 slots; the sim refuses a mend
  with no salve, a take with nothing near, a word from a seat with no kit;
  armour is turned in `Player::wound` after the ward, in whole numbers; a
  seat with no kit is exactly what it was. The trial words and the
  double-run step are deleted.
- **The effects table cut 128 -> 96** (baae76c9, with the effects hash
  fix in the same commit: the hash still writes 128 slots,
  `PINNED_EFFECT_SLOTS`, the 32 cut ones as zeros, so the pins recorded
  before the cut hold; peak 44).
- **`--novice` in the game** (`?novice` in the browser): X takes, Z uses a
  salve, stand-in pieces under coloured columns, a kit line and the wagon
  line. One copy of the rules, in `sim::salvage` / `sim::wreck`.
- **The morph's appetite** (decision 0109, cut Z), in `play` only, 0 bytes:
  found caged in the wreck; the first meal frees it; it eats again only
  after 120 damage dealt to creatures; refusals say why; hunger read in
  four steps and announced as blows land; a meal lends a virtue 45 s.

## Evidence

- Novice: rounds 1-2, `walks-01.md`, `walks-02.md` (the wagon cue 3/3, the
  swap rule 3/3, weapons lasted the fight 2/2, a Sonnet Novice killed the
  Brackenmaw). Worker walks through `play` on the kit in `World`, replayed
  bit for bit by `score`.
- Morph: rounds 3-4, `walks-03-morph.md`, `walks-04-morph.md`. Round 4
  (Haiku 2, Sonnet 1): the rule learned 3/3 by action, 2/3 in words (round
  3: 0/4); spam held 3/3; **3/3 ran out of parts** -- kills drop none yet.

## Checks

On the re-cut head 74ef0790 (worker R): fmt exit 0; clippy exit 0; `cargo test --workspace --no-fail-fast` exit 0, 253 result lines, none failed; versus-check PASS (51), TIMING OK; `hunt --test pin` passes at the cut commit and at the kit commit each alone. The lead's own, on eeb0edc7 (the same tree less the constant):

- `cargo fmt --all --check`: exit 0.
- `cargo clippy --workspace --all-targets`: exit 0.
- `cargo test --workspace --no-fail-fast`: exit 0, 253 result lines, none failed.
- `./scripts/versus-check.sh`: PASS, 51 test names, TIMING OK.
- `world_bytes`: World 23,264 (fields 23,250).

## Cost

- `World`: 26,400 -> 23,200 (cut) -> 23,264 (kit); cap 26,624, 3,360 spare.
- Step: alternating runs of `budget.rs`, after no worse than before (worker
  F: ~107-125k ns after, 166-258k before, noisy; budget 347k). A frame with
  armour worn is a few integer operations.

## Where the bytes went (measured with `world_bytes` at each commit)

| Commit | `effects` | `loose` | `picked` | fields | `World` |
| --- | --- | --- | --- | --- | --- |
| 13470a91 (before) | 11,264 (128 x 88) | 80 (5 x 16) | 16 | 26,394 | 26,400 |
| cut | 8,064 (96 x 84) | 80 | 16 | 23,194 | 23,200 |
| kit | 8,064 | 128 (8 x 16) | 24 | 23,250 | 23,264 |

- **The cut freed 3,200 B, not the plan's 2,816.** 32 slots x 88 B =
  2,816, and **every remaining slot shrank by 4 B** (88 -> 84): an
  effect's `drank` mask is `Bits<{ words_for(MAX_EFFECTS) }>`
  (`effects.rs`), one bit per effect slot, so 128 bits (four words) became
  96 (three). 96 x 4 = 384. The plan said `Drank` stays 128 bits; it does
  not -- it follows the table.
- **The kit cost 64 B, not the plan's 96.** `Player::kit` (6 B) went into
  `Player`'s padding: `players` is 5,760 before and after. `loose` 5 -> 8
  slots is +48; `picked` grew 2 -> 3 B a slot (`Item` gained `Gear(Piece)`),
  +8; the struct's own padding +8.
- 26,400 - 2,816 - 384 + 48 + 8 + 8 = 23,264.

## Pictures

`docs/world/systems/shots/novice_open.png`, `novice_idle.png`,
`novice_look_back.png` (before the kit moved into `World`; worker F's
screenshot after showed the same kit line, read from `World`).

## What does not work

- The HUD names the Novice "Novice" now (`hud.rs`, from `Sim::camp`); the
  body is still a Champion's, so its action line still reads "sword / rush
  ready".
- X and Z were pressed in the running game by a scripted hook
  (`SHOT_NOVICE`, `shot_novice` in `main.rs`), not by a person at the
  keyboard: `shots/novice_x_before_salve_in_reach.png`,
  `novice_x_after_salve_taken_hurt.png`, `novice_z_after_salve_mended.png`.
  The browser page not loaded (wasm type-check only); offline only.
- The wreck's eight pieces fill the eight `Loose` slots: an egg or trophy
  waits for room until the Novice takes something.
- The morph lives in `play` (no `--morph` in the game yet); its virtue is
  applied around `advance`, not in the sim.
- Kills drop no part yet (worker G building it; next offer).
- The wreck lies at (-30, 2) behind the spawn; the Underfall will own where
  it lies (their table, when their hulk is final).
- `score`'s landed column reads 0 for the spear (the hunt judge).

## Lead / worker split

Approximate. Workers: all code and the worker walks -- cuts A, B, C, the mix, D, E, F,
morph X/Y and Z, about 15 hours of agent time between them. Lead: briefs,
the calls (0108, 0109), the walk records and read-across, two merges with
conflicts (morph Z onto C; the line), the full checks on the head, about
2 hours.

## I followed these principles for this

- D1: stages -- plan (briefs 01 and 02, the bytes plan, read by the engine
  lead), then rough and playable (this offer); no polish before the owner
  says it is going the right way.
- D2: a small whole -- one Novice, one wreck, one morph rule, end to end in
  `play` and in the game, before drops, the morph in the game or real art.
- D3: fmt, clippy, the workspace tests and versus-check on this head (results in the
  message); 15 blind walks over four rounds, Haiku and Sonnet, reported per
  model. Routes, camcheck, spawns and the hunter set aside: no place,
  route, start or creature was built or moved (the wreck sits on the
  Underfall's existing ground).
- D4: the game started headless in `--novice` and looked at from the
  fighter's camera (the three pictures); X and Z not pressed by a person --
  said, not implied.
- D5: this report, with decisions made on the owner's behalf (0108: the
  bare Novice swings a full sword slowly; 0109: the morph eats after the
  hunt; survival subsystem not needed yet).
- D6: this section.
- D7: not applicable -- no class kit was changed.
- L, M: not applicable; the wreck's placement passes to the Underfall.
