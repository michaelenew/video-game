# The kits, one class at a time

For each class: what it is today, which document wins, and where its code is. Every kit document
is layered newest first: **a later dated section overrides the ones below it**, and several kits
have been rewritten three or more times, so read the top before quoting anything lower down.
Back to [classes.md](../classes.md). "Unplayed" means the owner has not been recorded playing it.

Shared per class: tutorial hall `crates/sim/src/tutorial/<class>.rs`; lingering effects
`crates/sim/src/state/lasting/<class>.rs`; clips `crates/anim/src/clips/`; model
`art/<class>/`; the ability is `moves::ability(class)` in `crates/sim/src/moves.rs` (~1725).
**[Current loadout](../intent/first-job.md)** supersedes older button descriptions below.
All key abilities are withheld in play, including standalone fights and training. The kit
lists also describe simulation moves retained for advanced hunters and rehearsals. Lever
belongs to a later stage of advancement.

## Champion

- **Today**: left, middle, right are sword, hammer, spear; three-hit string; hold any link for that
  weapon's finisher; true link on the beat; momentum; `E` Rush (braced, pole vault). BUILT,
  reworked 2026-10-12, 10-13 and 10-20 from play. The class you are when none is named.
- **Ability**: the Bear (a hammer overhead with a bear of light), BUILT 2026-12-26, unplayed.
- **Read**: [kits/champion.md](../../design/kits/champion.md), [champion.md](../../design/champion.md),
  [0015 momentum](../../design/exploration/0015_champion_momentum_and_the_charge.md).
- **Code**: `moves::champion`; `state.rs` `find_the_beat` ~8430, `brace_the_rush` ~8555,
  `World::shoulder` ~7963. Model `art/champion/`.

## Shadow Reaver

- **Today**: left finishers (Reave, Plunge, Gallows), middle three throws, right the shadow (send,
  move, Whirl); shadow blades mark, finishers cash; `Q` lotus, `E` Sentence. BUILT, unplayed (third
  pass 2026-10-12, tweaks 10-18).
- **Ability**: the Lever (cross to a body and prise; opens a cracked plate on the quarry's tail),
  BUILT 2026-12-26, unplayed.
- **Read**: [kits/shadow-reaver.md](../../design/kits/shadow-reaver.md),
  [0014 marks and throws](../../design/exploration/0014_shadow_reaver_marks_and_throws.md).
  [shadow-reaver-v2.md](../../design/shadow-reaver-v2.md) and its
  [plan](../../design/plans/shadow-reaver-v2.md) describe a leash and carry that the game does not have.
- **Known gap (REAVER-5, the owner's to rule)**: her dash, whirl and dodge still cross 50-75 m gaps
  in the lab search, so movement sections are not yet harder for her.
- **Code**: `moves::reaver`; `crates/sim/src/shadow.rs`; `aim::lever_to`. Model `art/reaver/`.

## Elementalist

- **Today**: clicks are earth, fire, wind, each a tap, a hold, an air move and a takeoff; `Q` Bolt,
  `E` Cataclysm, `F`, `R`, side button; up to three stones, and fire lights them. BUILT 2026-10-09,
  quality-of-life pass 10-18, `Q`/`E` cut a recovery 10-21.
- **[Prose play](../../world/playbook/tools/play.md), 2026-12-30.** `kit` includes instant Raise and distinguishes pushes from direct damage. `fight` can commit to Fire pillar. See [regressions](../../../crates/play/tests/fight_words.rs).
- **Aim check.** Looking at a tall creature centres its body. A ground cast can land beyond it. Compare a lower aim from the same position. Test class discovery in Story separately because the rig can stay on the roof after graduation.
- **Observed walk, `c566e1a6c`.** At frame 33605, `fight b14 10s` pushed empty air, then blamed reach at 1.5 m. Manual fire aimed lower landed for 175. With the hand waiting for its turn before casting, the replay landed at +21 and killed at +332. This measures assistance. Judge mastery from player-directed inputs.
- **Ability**: the Vise (stone fingers close on the crosshair's place), BUILT 2026-12-26, unplayed.
- **Read**: [kits/elementalist.md](../../design/kits/elementalist.md) §"On three clicks" first;
  [elementalist-v2.md](../../design/elementalist-v2.md) and [plan](../../design/plans/elementalist-v2.md)
  are the layer beneath; [0008](../../design/exploration/0008_elementalist_on_three_clicks.md).
- **Watch**: her fire pillar wins most creature fights from range (`CLASS-1`); the stone double jump
  is a timing resonance, so stone rise knobs change its height discontinuously (feel-log).
- **Code**: `moves::elementalist`; `crates/sim/src/stones.rs`, `vise.rs`. Model `art/elementalist/`.

## Blood mage

- **Today**: everything she throws claims ground; on her ground she hits harder and can swim; grey
  health and stains; `E` heart sends thralls. Clicks: thorns, spikes, scythe. BUILT; round three
  2026-11-07; played once, and largely unplayed since.
- **Ability**: the Thorns (draws blood to her hand, thorns burst out of the body), BUILT 2026-12-26.
- **Read**: [kits/blood-mage.md](../../design/kits/blood-mage.md): "Round three", then "From play",
  "The world bleeds", "The spike as a finisher", "Territory", in that order of authority.
  [0038](../../design/exploration/0038_blood_mage_the_world_bleeds.md),
  [0021](../../design/exploration/0021_blood_mage_territory.md).
  [blood-mage.md](../../design/blood-mage.md) and [plans/blood-mage-v1.md](../../design/plans/blood-mage-v1.md)
  are v1: do not build from them.
- **Code**: `moves::blood`; `crates/sim/src/ground.rs`, `state/bleeds.rs`, `thorns.rs`,
  `state/thorns.rs`; drawn by `crates/game/src/claimed.rs`. Move rows were retuned, not renamed, so
  some row names are older than what they now do (see kit §"Territory"). Model `art/blood_mage/`.

## Dual mage

- **Today**: two bars built by landing hits; her magic is aimed at herself and she dodges it onto
  them; `L`/`R` strikes with a hop, held storm/lance, `M` chain, `L`+`R` annihilation, `Q` Abyss,
  `E` Judgement. BUILT 2026-11-04, adjusted from play 11-06 and 11-08; unplayed since.
- **Ability**: the Twin lance (30 m thrust through everything), BUILT 2026-12-26, unplayed.
- **Read**: [kits/dual-mage.md](../../design/kits/dual-mage.md) from the top (spellbook and 0010
  sections are replaced), [dual-mage.md](../../design/dual-mage.md) (the mechanic),
  [0037](../../design/exploration/0037_dual_mage_the_razor_edge.md).
  [dual-mage-v2.md](../../design/dual-mage-v2.md) and [plan](../../design/plans/dual-mage-v2.md) are
  built and folded in.
- **Owed**: `Q`/`E` to become persistent (the owner; not built as far as the documents say).
- **Code**: `moves::dual`; `crates/sim/src/dual.rs`; drawn lance `crates/game/src/twinlance.rs`.
  Model `art/dual_mage/`.

## Bulwark (set aside)

- Code, fights and documents stay ([kits/bulwark.md](../../design/kits/bulwark.md),
  [bulwark-v2.md](../../design/bulwark-v2.md), `crates/sim/src/bulwark.rs`,
  `cargo run -p sim --bin weight`). No model, no ability, no picker. Do not offer or design for it
  unless the owner asks.
