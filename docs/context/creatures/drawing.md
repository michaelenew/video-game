# How generated animals are fleshed, skinned, drawn and pictured

Three separate layers: **flesh** changes the hit boxes, a **coat** colours them, a **grown skin** replaces the drawing
of the boxes. Back to [creatures](../creatures.md).

## Flesh

- `crates/sim/src/breed/build/flesh.rs`, BUILT 2026-12-24. Five rules on the built boxes: thick thigh and thin shin
  (the driving pair thickest); a haunch or shoulder where a leg meets the trunk; chest deeper than belly than hips; a
  neck that narrows; a muzzle and jaw on the head. How much is read off the genes (`Cut::of`).
- The box drawn is the box struck: hit volumes and hunts change with it.
- **Flesh applies** when the flesh gene is set or the genome matches one of the 24 hand-listed rows (`FLESHED`: 0 3 4 6 7 8 9 10 11 14 15 16 17 20 21 23 24 25 26 28 29 30 31 32), and only
  when the genome equals that row exactly (`worn_by`). Knob `bred_flesh` turns it off.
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
