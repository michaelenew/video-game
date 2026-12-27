# The menace pass (2026-12-27)

The generator made bodies that read as boxes on stilts (the true-scale sheet, `docs/world/first-hour/first-hunt/
generator_sheet_before.png`, and the game's own pictures, `ingame_sheet_daylight_*.jpg`). This pass adds genes that
make a body read as dangerous from the front. It is a pass like `Form`, `Mind` and `Organ`: `Genome::menace`, and
`Menace::NONE` for the cast and every baked row, so **no existing body, fingerprint or baked table moves**
(`tests/menace.rs`; the baked files only gained a `menace: Menace::NONE,` line a row).

| Gene (`breed::Menace`) | Meaning | Where it acts |
| --- | --- | --- |
| `narrow` 0..3 | a deep narrow trunk, a little longer (0 is the rule that makes a low body four times as wide as deep) | `build::proportions` |
| `hump` 0..3 | shoulders that many quarters of the body's depth over the hips | the three trunk boxes, `build::build_body` |
| `carry` 0..3 | head carried low, heavier, on a longer, thicker neck | neck and head |
| `long_head`, `jaw` 0..3 | a longer head; a deeper longer lower jaw | head, jaw |
| `horns` 0..2, `horn_len`, `horn_rise`, `horn_out` | pairs of horns, their length (in head lengths), rise and spread | `horn` parts |
| `tusks`, `tusk_curve` | tusks forward and up past the snout | `tusk` parts |
| `spines`, `spine_height` | spines along the back, tall at the shoulders | `spine` parts |
| `beak` | a beak plate leading the head | `beak` part |

The weapon parts (`horn`, `tusk`, `spine`, `beak`, and `claw` by name, no gene yet) are **decoration**
(`strike::decoration`): drawn, never hit, so a body that carries them fights as it did. The game draws them to a
point (`look::brood::taper`, tested) and pale (`Part::Bone`).

Varying them: `cross::mutate_menace` and the crossover in `cross::breed` change the genes only at
`Rates::mutation_menace`, which is nought in the committed search (`search::RATES`) and in every lineage;
`search::RATES_MENACE` and `search::run_menace_on` turn them on for a new search, whose table is not the committed
one. The first hunt's quarry is the teacher's body with these genes set (`world::quarry_genome`).

Not done: claw parts and the genes' search score (a "threat read" in `shape.rs`); see the report of this round.
