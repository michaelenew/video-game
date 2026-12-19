# Lakestilts stage 2: the herd living (built 2026-12-07, branch `work`)

One species, **id 14** (`SpeciesId::LAKESTILTS`), a pack of two kinds (adult, young) after the Hornback
herd. Seven adults (the first is the sentinel, the pack's leader) and three young. No change to
`World`, `Critter`, `CritterKind`'s fields, `aim.rs`, `Terrain` or the Oven's shape; nothing shared was
needed. Code: `crates/sim/src/species/lakestilts/` (`mod.rs` table and knobs, `mind.rs` bodies,
`rules.rs` the frame); tests `crates/sim/tests/lakestilts.rs`; registry lines in `species/mod.rs`.

## What it does (all state in the pack's memo and `Pack::per`, none added to the world)

- **Stands, wades, drinks.** Adults stand in an arc round the young, the sentinel apart behind; a slow
  step every ~7 s. Heads go down in turns: at most half of the six adults at once (uneasy: a third).
  Sentinel down 3-9 s, up 2-7 s, drawn from the pack's dice, so it cannot be pinned. The box's top is
  the head: crown 3.6 m (sentinel 3.8), down 1.2 m, young 1.8 / 0.5; a rise or drop is 12 frames.
- **Moods:** calm, uneasy, alert, bolting. **Startle:** seen by an adult with its head up within 16 m,
  in its 200-degree field with a clear line (the blind sector takes 0.8 s); a blow on any wader but the
  sentinel; a loud move within 10 m (a drop over 2 m, a dodge, a blink or haul, anything over 9 m/s
  where every class walks 7, a blow that lands). -> **Alert** (all heads up, all turned to the startler)
  -> 2 s -> **bolts** away along the way with the most room (kept in shape), ~40 m, then uneasy 10 s,
  then calm at the far water; back to the near rim after 20 s with nobody within 25 m. A blow on the
  sentinel that it survives is an alarm only (alert 3 s, uneasy, no bolt).

## Cost of `World::advance` (best of 5 x 600 frames, Low meadow, one hunter; test prints it)

| Profile | Scene | With herd (10) | Without | Herd's share | Hornback herd (9) |
| --- | --- | --- | --- | --- | --- |
| dev (opt 1) | quiet | 20.4 us | 8.6 us | 11.8 us | 25.8 us |
| dev | walking in, startled | 13.9 us | 5.7 us | 8.2 us | 18.1 us |
| release | quiet | 14.2 us | 5.4 us | 8.8 us | 17.3 us |
| release | walking in, startled | 15.1 us | 5.4 us | 9.7 us | 15.7 us |

The herd costs 2.5-3.4 % of the 347 us step budget (`frame.md`), under the Hornback herd's. The valley
chase case is 212-242 us, so a herd beside one is still inside the 1.4-1.8x headroom, not more.
Zero allocation (counting allocator, 1,500 frames quiet, startled and bolting).

## Watch (`scripts/play.sh`, `start hunt lakestilts low_meadow champion`)

1. f60-f1260: stood 22 m off for 20 s; calm throughout, heads dipped in turns (sentinel down f68, up f249 = 3.0 s; down f529, up f945 = 6.9 s).
2. f1302: sprinted in; the nearest adult (15.2 m) had its head down, one at 16.6 m had it up.
3. ~f1313: seen -> Alert, every head up (picture `lakestilts-stage2/eye-alert-all-heads-up.png`, f1422).
4. f1433: Alert for 120 f, then Bolting; the herd ran west, away from the fighter.
5. f1731: the herd 16.5 m off and settling to uneasy; the fighter stood in its path and was shoved by nothing (no lane yet).

## Checks

`cargo fmt --all` clean; `cargo clippy --workspace --all-targets` no warning in any new or changed file (the 20
`sim` lib warnings and `game`'s one are in files this did not touch); `scripts/versus-check.sh` PASS (51 tests);
`cargo test --workspace` 216 test results, none failed (`a_frame_of_simulation_fits_its_budget` passed
first time). Principles: M5 (crowns 3.6 / 3.8 m under the 3.9 m full jump), D3 (the checks above;
`spawns.rs` in the workspace run), D4 (loaded in the play tool and looked at), D5, D6. Set aside, on the
brief's instruction that stage 2 is living before fought: M1, M2, M4, M6 (no move, no hunter plan), the
route walk and `camcheck` (no place was built).

## Not done (later stages)

The lane drift that shoves a fighter standing in a bolt; Shielding, Defending, Stampede on a take,
Mourning, Hurt; stamp, jab, shove-back and the young's flatten/bolt (there are no moves: the one row
`Bolt` exists only because `Critter::telegraph` reads a move row); the hunter's reading of the
sentinel's head; the far herd drawn from the frame number; sounds; the mote lights; "the hunter within
25 m" as a trigger (no hunter yet); a drawn model (the family cut `LAKESTILT` is not wired to the pack's
renderer, the game draws boxes). Sprint is not a game state: "loud speed" stands for it.
Changed outside the species: `crates/play/src/observe.rs` prints the mood and head; `creatures/ids.md`
frees id 15 (the young is a kind of 14).
