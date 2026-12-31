# How generated animals are fleshed, skinned, drawn and pictured

Three separate layers: **flesh** changes the hit boxes, a **coat** colours them, a **grown skin** replaces the drawing
of the boxes. Back to [creatures](../creatures.md).

## Flesh

- `crates/sim/src/breed/build/flesh.rs`, BUILT 2026-12-24. Five rules on the built boxes: thick thigh and thin shin
  (the driving pair thickest); a haunch or shoulder where a leg meets the trunk; chest deeper than belly than hips; a
  neck that narrows; a muzzle and jaw on the head. How much is read off the genes (`Cut::of`).
- The box drawn is the box struck: hit volumes and hunts change with it.
- **Flesh applies** on the stand, to a genome with the flesh gene, or on an exact match including size with one of 24 rows in `FLESHED`. See `worn_by` in the [builder](../../../crates/sim/src/breed/build/flesh.rs). Turning off `bred_flesh` disables all three.
- `breed::build::fleshed_body(g)` builds any genome with flesh on for inspection.
- Why some rows stay thin (each kind of a place must differ in outline) and the rulings:
  [README](../../world/creatures/notes/flesh/README.md), [numbers.md](../../world/creatures/notes/flesh/numbers.md).
- Not the same thing: `fleshed()` in `crates/game/src/bred.rs` adds detail to the grown anatomy, not to hit boxes.

## Grown skin

- `crates/game/src/bredskin.rs` (bake, load, joints) over `crates/game/src/bred.rs` (`anatomy_of`: genes read as hide,
  jaw, crown, limb ends) and `crates/game/src/grown.rs`; joints posed by `crates/view/src/bred.rs`. BUILT.
- Files: `crates/game/assets/bred/<row>.bred`, for `BAKED` = 3, 4, 7, 17, 24, 25, 26, 29, 31 (Underfall) and 65 (first hunt).
- `./scripts/bake-bred.sh [rows|all]` grows them offline (about seconds a body). See the stale-bake fault on the main
  page before committing what it writes.
- About 0.7 MB a file for the browser. Some kinds were left out because the skin looks as their boxes do
  ([look.md](../../world/status/look.md), offer 17; [PLAN](../../world/look18/grown/PLAN.md); pictures in
  `docs/world/look18/grown/`, `docs/world/look19/grown/`).
- **Frill collar** (BUILT). `flesh::collared` and `flesh::collar_plate` keep a whole collar behind the skull on frilled bodies with the flesh gene. Check `BredCollarRoot`, `BredCollarLean` and `BredHeadHeavy` when judging the profile.
- **Horned collars** (BUILT). [Wear](../../../crates/look/src/brood/collar.rs) on the frill, horn, face and hoof follows the skin weights in `bredskin::wear_collar` on load. Check the [backlit charge](../../world/creatures/generator/calibration.md#2026-12-30--a-horned-collar-against-the-sun) and the return to guard at all three mesh resolutions. The unlit eye and the spent pose remain separate.

## Boxes and colour (every other body)

- `crates/game/src/wild.rs`: draws each part of the built body as one box, posed from the snapshot; resting and dead
  bodies too; stone parts glow through a windup; floor marks for stone attacks (`crates/view/src/wild.rs`).
- `crates/look/src/brood.rs`: coat from the genes (hide colour, school colour, pale belly, bone weapons, eyes). Every
  kind's coat is baked in `brood_coats.rs` by `cargo run -p look --example bake_coats`; see them all with
  `cargo run --release -p look --example brood`.
- School colours and windup swell: `crates/look/src/magic.rs`; what it still wants:
  [look-wants.md](../../world/creatures/magic/look-wants.md).

## Sheet and picture tools

**For judging an animal use only a picture with its grown skin.** The box sheets are for debugging bodies.

| Picture | Command | Shows |
| --- | --- | --- |
| In the game | `SHOT_BRED=metres,apart,kind,...` with `scripts/screenshot.sh` (see `crates/game/src/main.rs`) | up to four Underfall rows, skin if baked |
| Stand line-up | `./scripts/stand-line-up.sh out.jpg U12 11:3` (ON BRANCH claude/world-first-hunt) | any row or fresh seed, skin grown first, daylight, fighter beside |
| Table sheets | `scripts/bred-sheet.py` | boxes, one sheet a place |
| Silhouettes | `scripts/bred-silhouettes.py` | side outlines |
| Before and after a builder change | `scripts/bred-before-after.py` | boxes, three views |
| Lineages, motion | `scripts/breed-sheet.py`, `scripts/breed-motion.py` | boxes across generations; moves and gaits |
| Magic | `scripts/magic-sheet.py`, `scripts/magic-places.py` | school looks |
| Ecology | `scripts/ecology-sheet.py` | food web and den map |

The box scripts read `breedcheck` dumps; each script's header gives the commands. Committed sheets:
`docs/world/creatures/generator/sheets/`, `docs/world/creatures/magic/`.
How to draw a moving animal well (the Lakestilts' recipe):
[animal-look-and-motion.md](../../world/playbook/animal-look-and-motion.md).

## Reviewing a charge on its skin

In the 2026-12-30 pose review, a synthetic charge on the shipped 65 skin
showed two separate problems. Use a fresh `Live` with full health, `act = 3`,
the charge index from `world::moves_of` and `act_a` advancing from zero.
Read `world::boxes` and skin by all four weights, as in
[the contact test](../../../crates/game/src/bredskin/contact.rs).
The diagnostic used approximate lighting, with no eye meshes or ground.

- The brow horn pointed 40° up through the run while the skull pointed
  11° down. Skipping head levelling left the same run and raised the horn
  to 41° even at rest. The skin now carries both full-length spikes with
  the skull, raised 6° at their roots relative to the baked pose. Only
  `horn` on a frilled head gets this treatment. It is decoration in
  [strike](../../../crates/sim/src/breed/strike.rs). The striking `horns`
  on other animals and the first hunt's striking muzzle keep their boxes.
- A pawing shin twisted thin as it passed vertical. `build::frame`
  changes which side faces out on a vertical leg. For a box either sign
  works, but the skin averages with neighbouring joints. The leg skin now
  keeps its lateral axis on the same side of the moving haunch as at rest.
  [The pose check](../../../crates/view/src/bred.rs) follows the shins through
  a charge and verifies the boxes still occupy the same volume. Compare
  the width above the foot on either side of vertical in the client.

In the new charge at the move's listed reach the first horn rose 12°
above level, then pointed down 22° at recovery tick 204 (ticks from
move start). On the finest grid, vertices bound over half to either horn
cleared the flat floor by at least 43 cm throughout recovery. To check
the pass, step a standing capsule in from ahead in 1 cm increments
on each live frame. Sample lateral offsets from −1.2 to 0.8 m every
20 cm. On centre the muzzle reached it first. At a graze the nearest
horn vertex entered the capsule by up to 8 cm before muzzle or limb
contact, within the contact test's 12 cm allowance. This samples
standing hunters on level ground only.

The [runtime](../../../crates/game/src/bredskin.rs) and the contact test
both align the legs before constructing skin joints. For a wider check,
repeat the synthetic pose sweep for all ten baked kinds at each move's
listed reach. On 2026-12-30 this covered 63 moves and 5,317 poses, including
2,837 in recovery. The number of turns over 120° between consecutive
lateral axes on named limb segments fell from 151 to 5, including 48 to
zero in the first charge. Three remained on kind 7 and two on kind 25.
The correction deliberately leaves splayed limbs free to turn.
