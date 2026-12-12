# Body route 2: are body families the cheap way to many bodies?

Measured 2026-12-06, one worker, branch `worktree-agent-a31e945d27b6acfea`.
Code: `crates/sim/src/family/{mod,entries}.rs`, `tests/family.rs`,
`examples/family.rs` (run `cargo run --release -p sim --example family -- <dir>`).
Pictures: `body-route-2/*.png`, drawn from the built boxes by
`tools/draw_parts.py` (now takes `IN.parts OUT TITLE [frames]`).
Nothing is registered: no `SpeciesId`, no `COUNT`, no `World`, `aim.rs`,
`Terrain` or Oven change. One line added to `sim/src/lib.rs` (`pub mod family;`).

## Short answer

Yes for the **body and its walk** (family about 12 active minutes, the next
species a 42-line table). No for **everything else** (moves, clips, hunter plan,
look, sound, mood, a place), which I did not touch. Verdict at the end.

## What a family is here, in this machinery

- A **`Cut`** (`family/mod.rs`): 40 integers (cm, thousandths of a turn,
  percent): leg links, girths, body box, three neck links and their S, head, bill,
  and the gait (cycle, duty, lift, sway, bob, how far it drinks and dips).
- **Const fns** `bones(&Cut)`, `parts(&Cut)` build the same `beast::Bone` /
  `Part` / `Leg` tables a species file writes by hand: 16 bones, 15 parts, 2
  breakable shanks, the neck chain, mirror pairs. A macro `cut_species!` makes
  the statics and a real `species::Species`, so `Rig::build`, `part_to_world`
  and the break flags work unchanged. Precedent: the Warden reading the
  Ridgeback's tables; here the tables are a function of numbers.
- **The gait is not a baked clip.** A clip is one species at one set of
  proportions; baked rows (`species/*/baked.rs`, from `crates/anim`, f32) cannot
  follow a cut. `family::walk(cut, phase, cycle)` places each foot from the cycle
  phase (slide back at body pace on the ground, smoothstep with a hump in the
  air) and solves two links to meet it, the Siegeshell's method
  (`siegeshell/gait.rs`; this makes a third copy of `acos_turns`, which wants to be
  `math`'s). The cycle length is the species' `gait_stride` knob, so feet do not skate.
  `family::reach` draws the neck out toward a drinking line and pitches the body
  over its hips until the bill tip hits a height: the page's "dips to drink".
- Fixed point, `Copy`, no allocation, no float in `src` (`no_floats` passes);
  `knobs.rs` passes (cut data in integer struct fields is not flagged; one
  `Fx::ratio(1, 4)` was and became `half(half(ONE))`).

## The three entries (`family/entries.rs`, 136 lines for three)

| Entry | Lines | Page | Measured |
| --- | --- | --- | --- |
| Lakestilt adult | 44 | head 5.2 m, belly 3.0, body 3.0-3.9, neck 1.8, bill 0.7 | head 5.23, belly 3.03, body top 3.93; dips to 0.80 m water |
| Lakestilt young (own entry) | 42 | head 2.4, legs 1.3, body 1.3-1.8, neck 0.8, bill 0.2 | head 2.37, belly 1.30, body top 1.80; dips to 0.40 m |
| Reedgrazer (invented, ~2.5 m, short neck, heavy) | 42 | none (invented) | head 2.49, belly 1.20; browses reeds at 1.40 m; cannot reach the floor |

`tests/family.rs` (5 tests, pass): well-formed bodies; each cut's size against its
page within 0.1-0.25 m; four cycles walked in the sim at the cycle's own pace:
a planted foot moves under 4 cm in the world, no foot sinks, a swing lifts at
least 70% of its set lift, feet never cross; walk is a pure function of
(cut, phase) and closes on itself; the neck reaches what each page asks.

## Do the pictures read as their page's animal? (honest)

- **Adult (`wader_adult.png`, `wader_adult_reach.png`)**: reads as a heron or
  stilt: egg-box body high on two thin bent legs, S-neck, spike bill. The neck is
  three straight boxes, so the S is a polyline, not a curve. The drinking pose
  reads as a drink but is stiff: the whole body tips about 47 degrees and the
  neck is a straight pole. **Wading** is only a higher foot lift (40 cm); there is
  no water here, so the ripples and the 0.8 m immersion are not shown. Wings
  are folded boxes, so "wings half-out" (defending) is not a pose this family has.
- **Young (`wader_young.png`)**: the same animal at its own proportions (bigger
  head against body, blunt short bill); reads as a leggy chick-like wader. I
  judged its silhouette and numbers, not each frame.
- **Reedgrazer (`grazer.png`)**: reads as a heavy, short-necked bird or moa-like
  biped: a big box on short, backward-bending legs with a broad bill. It does not
  read as a *lake grazer* by itself; nothing in the boxes says reeds or water
  (that is paint and place). The legs bend backward like a bird's, so a
  mammal-like heavy grazer is not what this family makes; it is a different family.
- All pictures are hulls of boxes, the table's own shape. The game grows a smooth
  skin over such a table (`grown.rs`); I could not run that here (no GPU), so
  these are the floor of how it looks, not the ceiling.
## Time (`date -u`)
- 14:58 start; 15:00 docs read.
- 15:00-15:05 family code and entries written, then the first build. **About 5
  minutes lost** waiting on a build lock because I had left a background
  `--tests --release` build running; killed it, rebuilt only the example.
- 15:10 first run: heights right (adult 5.23 m on the first try, grazer 2.49 m);
  reach failed; 15:10-15:16 three fixes (body dip, neck line, search); 15:16
  tests; 15:17 clippy clean (the sim crate's own existing warnings are not mine).
- **Family**: about 12 active minutes (design, 536-line `mod.rs`, gait, reach,
  two fix rounds). **Second species, marginal**: about 3 minutes, one table,
  zero new code, no iteration of its own. **Young, marginal**: about 3 minutes plus
  one retune (head 2.25 to 2.37 m). The first picture came 12 minutes in.
- Lines added: `mod.rs` 536, `entries.rs` 136, test 190, example 166 (bench and
  dump), `lib.rs` 1. The family is about 400 lines of real code (a species file
  is 570-870 plus 700-1,000 of animation, machinery.md section 1).
## Cost
- **Per frame, a walking body** (release, this machine): walk pose 0.41-0.46 us;
  pose plus `Rig::build` 1.4-1.5 us, against 1.6 us for the Ridgeback's baked clip
  plus rig (24 bones). The budget is about 347 us an advance; a family body is
  0.4% of it. No heap use in the path (a `Pose` is 496 B on the stack); the
  `budget.rs` allocation check was **not run** on it, since it is not in a `World`.
  `reach` is 1 us.
- **Snapshot**: 0 bytes per species (static tables, as machinery.md section 2).
  A live body is still a `Monster` (216 B); the stride accumulator already there
  drives the phase. A family changes nothing about the 432 B spare.
- **Build time**: `cargo build -p sim --release` after a touch of the sim crate
  is about 45 s whether or not the family is in it; I could not separate the
  const tables from noise. The cold 4m50s is mostly my own lock wait.
  Per species, static: `Species` 328 B, `Cut` 160 B.

## What this does not cover (so do not read it as the whole cost)

- **No moves, no clips, no hunter plan, no look, no sound, no mood.** The
  Lakestilt page asks for six moves (jab, stamp, buffet, trumpet, stampede,
  shove-back), a flatten and a bolt for the young, and moods. A family needs a
  move kit with the same cut-by-proportion idea (reach and telegraph from the
  neck length, say); I did not build one. That is the large unmeasured part.
- **Not registered**: the entries use the Ridgeback's `SpeciesId` only because
  `Rig::build` reads `scale` through the id and `SPECIES_CELLS` is indexed by it
  (an id past `COUNT` would panic). Registering means ids, `COUNT`, a knob row of
  about 640 cells each (`oven.rs`), `tuned.rs` and `tests/species.rs` for every
  one, which is the shared-edit cost machinery.md section 7 warns of, and it does
  not shrink with families.
- Turning while walking is unchecked. One gait only (a run is a second function).
  A cut cannot add a part: wings-out, a crest, a pouch are family work.
## Estimates
- **First species of a new family** (skeleton, gait, one entry, picture): 8-12
  worker-hours for a simple body plan, from this 12 minutes of code plus the
  judging, tuning and a quadruped's four-leg gait, which is harder than a biped's.
  Add 8-16 more h if it needs its own move kit. (This is my estimate, not measured
  past the biped.)
- **Each further species cut from an existing family**: 0.5-1 h for the body and
  picture if it truly is a re-proportioning (measured here: about 3 minutes of
  data entry, plus looking at the picture), **3-6 h for the page's own
  moves, tuning and hunter plan** (not measured). A species that needs a new part
  or a new gait is back at family cost.
- **Sixty species**: from `web-A.md`, 30 are small life (critters or lights, not
  bodies) and 30 are grazers, hunters, great ones. The body kinds in it: two-leg
  wader or stalker (Longshank, Boneshrike, Stiltmates), low or long quadruped
  (Frondhauler, Dapplecat, Shearjaw, Mossback, Chalkhopper, Lichenhauler), great
  quadruped or biped (Highmane, Bonebrooder), flier (Tatterwing, Slatewing,
  Shaftcrow), many-legged (Veilweaver), worm or limbless (Gulletworm), great
  swimmer (Plungemaw). Sixty species of mixed kind need about **6-8 families**
  (biped wader, heavy quadruped, low quadruped, flier, many-legged, limbless,
  swimmer, optionally a hopper), plus **8-12 hand-made one-offs** (the great ones
  and the oddest). The small life goes to the critter table, not to families.
## Verdict (6 lines)
1. A body family is cheap for the body and its walk: one family 12 minutes, the next species 3 minutes of data, 0 new code, 0 snapshot bytes, 1.4 us a frame.
2. Proportions came out right on the page numbers without iteration (5.23 vs 5.2 m, 2.49 vs 2.5 m), and a young is just another entry.
3. It reads as the page's animal only in silhouette: boxes, a straight-pole neck, no water, no wings out; the invented grazer reads as a bird biped, not as a lake grazer.
4. A family had to grow when species 1 asked (the drink needed a body dip); anything outside the family's parts or gait costs family-level work, not entry-level.
5. The real cost is not here: moves, clips, plans, looks, sound and registering ids stay per species, so "sixty bodies cheap" is true only of sixty bodies, not sixty creatures.
6. Plan about 7 families and 10 hand-made, and decide whether the young and the grown entries share a move kit before building a second family.
