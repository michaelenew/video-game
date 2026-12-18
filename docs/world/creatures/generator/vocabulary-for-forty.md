# Vocabulary for forty: which body genes would open new silhouettes

Research, 2026-12-17, read-only. Nothing was built or run. Sources: `first-proof.md` (rounds 1-4),
`vocabulary-today.md`, `cut-round-1.md`, `breed/mod.rs`, `build.rs`, `shape.rs`, `habitat.rs`, `plan.rs`, `search.rs`,
`posture.rs`, and the four sheets in `sheets/`. Line numbers are `file:line` in the working tree.

The question: the search keeps 29 creatures in the Underfall and 31 in the Great Wood, against 40 asked. Which body
vocabulary would most raise the count of coherent, distinct silhouettes?

## Short answer

- The search is short of bodies that **look different**, not of candidates. Most cell-bests are rejected by
  `MIN_SILHOUETTE` or `MIN_APART` against a box quadruped already kept (`search.rs:486-503`, `dozen` at `search.rs:520`).
- Every part is a **box** (`beast.rs:154`). A silhouette is a union of boxes, so the vocabulary is about where boxes
  go: tall, wide at the top, thin, or many thin lines. Today nearly every body is a torso box, a head box and straight
  stick legs with a tail line.
- **Top three** (section 4, estimate): a **long neck with a high head**; a **working lean** (the pitch slider is live but
  capped, so most of its range does nothing); **plates on the back and head** (a sail and a frill, one part each).

## 1. What varies the silhouette today

"Fixed" means no gene moves it.

| Part | Genes and values | What moves | file:line | Fixed? |
| --- | --- | --- | --- | --- |
| Torso length | `Stance` (Level, Upright, Lowslung, Limbless) | Level 0.3 of length (0.4 with two or more pairs); Upright 0.25; Lowslung 0.45; Limbless 0.0625 | `build.rs:446-456` | Yes: a stance, not a slider |
| Torso height | `half_h` | 0.9 of half-width; 0.45 if Lowslung; 1.2 if winged | `build.rs:434-440` | Tied to width |
| Torso width | `Sliders::mass` | half-width = length x (0.06 + 0.06 mass) | `build.rs:416`, `mod.rs:427` | Only free torso axis |
| Torso segments | `Segments::thorax`, `abdomen`; `Form::trunk` (0-13) | extra body boxes; a chain of up to 13 leg-bearing boxes | `mod.rs:169-175`, `mod.rs:446`, `build.rs:797` | Trunk is the big one |
| Leg count | `limbs[4]`, one pair per station; `Form::trunk` | 0-8 legs; up to 26 with a trunk | `mod.rs:181-202`, `mod.rs:634` | Count free, positions fixed |
| Leg position | `attach[]` by stance and station | where each pair hangs | `build.rs:490-500` | Yes |
| Leg length | `LimbPair::length` (0-1 of length); wings x1.5; raptorial x0.6 | height off the floor, reach | `mod.rs:307-315`, `build.rs:508-516` | Free, only the pair's own height |
| Leg girth, build, tip | `girth`; `Build` (7); `Tip` (9) | thickness; feet draw no silhouette | `mod.rs:216-300`, `build.rs:508-527` | Thickness only |
| Neck | `HeadKind` (Forward, Raised, Low, Merged) | one fixed share per kind: 0.15, 0.2, 0.15, 0.0625 of length | `build.rs:471-476`, `build.rs:909-960` | Yes: max 0.2, no slider |
| Head | `HeadKind`, `Jaw` | size = length/20 + width/4; always one box | `build.rs:470`, `build.rs:909-918` | Yes: no shape gene |
| Crown | `Crown` (None, Horns, Crest, Feelers) | Horns: two small boxes. Crest: one small box. **Feelers: nothing** | `build.rs:976-998` | Small; Feelers invisible |
| Tail | `Tail` (None, Level, Drooping, Raised) | presence and carriage; length fixed per kind (0.4, or 0.25 if raised) | `build.rs:477-484`, `mod.rs:153-164` | Length fixed |
| Tail tip | `TailTip` (4) | thickness of the last segment only | `build.rs:1098-1101` | Yes |
| Back | `Back` (Plain, Ridge, Sacs, Burden) | Ridge: one flat box on the spine. Sacs: abdomen only. Burden: shell | `mod.rs:425-437`, `build.rs:872-889` | No hump, no sail |
| Hide | `Hide` (7) | Shell or Burden: a shell box. **Plates draw no geometry.** Feathers and Fur change only the wing's look | `mod.rs:398-412`, `build.rs:538`, `build.rs:604-608` | Plates invisible |
| Wings | `Role::Wing` on Fore or MidFore | one membrane or feather plate a side | `build.rs:508-510`, `build.rs:604-628` | Fore only |
| Medium, ball, burrow | `Form::medium`, `ball`, `burrow` | a ball changes the posture; a burrower the lift; water adds no box | `mod.rs:473-507` | Posture, not shape |
| Lean | `Sliders::pitch` | torso pitch = pitch/4 turns, **capped** at 1/20 turn for two or more legs, 1/9 for one pair, flat if Lowslung | `posture.rs:1343-1349`, cap `posture.rs:1291-1294` | Nearly: candidate 2 |
| Size | `Sliders::size` | scale only; not in the silhouette, by design | `shape.rs` | Scale-free |

The **silhouette** (`shape::Silhouette`, `shape.rs:297-347`) is two 24 by 24 grids of the built boxes at rest, side and
front. Two bodies are the same animal if the grids differ by under `MIN_SILHOUETTE` = 150 of 1000 (`shape.rs:495`).
The **shape distance** (`shape.rs:255-300`, `MIN_APART` = 2.0 at `shape.rs:269`) counts legs, segments, tail, neck,
height, width, leg length, foot kinds, wings and form. It has no entry for plates, crowns, snout or back shape.

## 2. Where the kept creatures cluster

Counted by eye from the four sheets (29 Underfall, 31 Wood). **Approximate.**

| Family | About, of 60 | Shared outline |
| --- | --- | --- |
| Box torso on splayed stick legs, straight tail, red box head at the front | 20 | Four, six or eight legs; the outline is the same animal |
| Chain of segments with a leg pair each (trunk) | 9 | Two to thirteen boxes; the side reads as a line |
| Low flat armoured slab, "rolls into a ball" | 9 | `ball-body` (`habitat.rs:729`) makes them wide and low |
| Two-legged box with one tail | 9 | Long tail, one pair, head low |
| Swarm drawn as one box | 6 | A tiny quadruped, drawn once |
| Flier: membrane or feather plates on a quadruped or biped | 4 | Wings on the fore pair only |
| Limbless tube | 2 | Narrow front view, always |

What repeats: the **head** is a red box at the front of a box torso, and the neck never shows. **Tails** are straight
lines of boxes; none curls, fans, whips or clubs. **Front views** are all narrow. **Armour** (17 of 40 slots) looks plain,
because Plates draw nothing.

What is empty:

1. **Tall and narrow** in the side view: nothing stands above the torso but a biped's head.
2. **Wide at the top** in the front view: no frill, antlers, back-spread wings or raised arms.
3. **A humped or arched back**: the Ridge is flat.
4. **Many thin lines**: no tentacles, no split limbs.
5. **A long low snout**: every head is one box at the head's size.
6. **Raised fore arms**: `Build::Raptorial` exists (`mod.rs:235-236`) but no kept row reads as arms.
7. **A tilted body**: nearly every standing row is level.

## 3. Ranked candidates

Cost: S = a few lines; M = a new box layout or a posture rule; L = a new limb structure and a budget problem. Caps: bones
40 (`beast.rs:47`), parts 48 (`beast.rs:50`), moves 20 (`build.rs:2292`). An over-budget body is rejected by the search
(`build.rs:2418-2420`).

1. **A long neck with a high head.** Make the neck a slider in place of the four fixed shares, up to about 0.6 of length.
   Opens tall and narrow (region 1). Cost **S-M**: `build.rs:471-476` becomes a slider; the neck stays two bones and a
   head (`build.rs:921-923`), so the bone count does not change. Entries: a rule `long-neck-low` (a neck over 0.4 of
   length on a Lowslung or Limbless body, penalty 1/5, `habitat::RULES`); `neck-ball` in `CONTRADICTIONS`; wants in
   `HeadKind::wants` (`plan.rs:296-300`).

2. **A working lean.** The pitch slider is already a gene, but capped: the torso starts at pitch/4 turns and is held to
   1/20 turn for two or more legs (about 18 degrees) and 1/9 for one pair (about 40 degrees)
   (`posture.rs:1291-1294`, `1343-1349`). For a quadruped, every pitch above about 0.2 gives the same body; for a biped,
   above about 0.44. Opens a tilted side outline on every existing family, including the 20-row quadruped cluster.
   Cost **S**: raise or rescale the cap in `level_pitch_most`, then check the balance solver against the sheets. No new
   gene, no bytes. Risk: every creature above the cap changes, so the table is re-baked and `tests/generate.rs` and
   `tests/breed.rs` re-run. Entries: none new; check `clinger-body` (`habitat.rs:696`).

3. **Plates on the back and head: a sail and a frill.** `Back::Sail`, one thin box standing about 1.5 times the half-height
   over the spine; `Crown::Frill`, one flat box behind the skull as wide as the torso. One part each (`build.rs:872-886`,
   `build.rs:985-996`). Opens tall and thin (sail) and wide at the top (frill): regions 1 and 2. Cost **S**: two enum
   variants (`mod.rs:366-375`, `425-436`). Entries: `CONTRADICTIONS` gets `sail-burrower`, `sail-ball`, `frill-ball`.

4. **A long head and snout.** A head-length slider that stretches the head box forward (a crane's, an anteater's). Opens a
   long low side outline (region 5). Cost **S**: `head_half` is one scalar (`build.rs:470`); give the head box its own
   forward extent at `build.rs:918` and `963`. Entries: none new.

5. **Plates drawn.** Give `Hide::Plates` a row of boxes along the back. Armour is 17 of 40 slots (`search.rs:465-468`);
   today those bodies look plain. Opens the armoured family in side view. Cost **S-M**: a loop over the torso, up to about
   six more parts. Entries: none new.

6. **Feelers drawn.** `Crown::Feelers` has no geometry (`build.rs:998`). Two thin sticks on the head give a thin-line top
   at no byte cost. Cost **S**. Entries: none.

7. **Antlers by shape.** `Crown::Antlers`: two branching tines a side, four bones and four parts, in place of the two
   Horns boxes (`build.rs:976-984`). Opens a wide top in the front view (region 2). Cost **M**: four bones against a cap of
   40, and a 13-segment trunk already uses all 40 (`mod.rs:441-446`), so antlers on a long trunk overflow and are
   rejected. Entries: `antlers-burrower`, `antlers-ball`.

8. **A hump.** `Back::Hump`, one box mid-torso about twice the Ridge's height. Overlaps the Ridge in side view, so the gain
   is smaller than the sail's. Opens region 3. Cost **S** (`build.rs:872-886`). Entries: none.

9. **Tail length and a fan or plume tip.** A tail-length slider in place of the fixed 0.4 and 0.25 (`build.rs:477-484`),
   and `TailTip::Fan`, one broad flat box at the end (tips today change thickness only, `build.rs:1098-1101`). Opens long
   whips and wide fans at the rear. Cost **S** (length) and **M** (fan: a new box and its cost on the kit,
   `build.rs:2506-2510`). Entries: `fan-burrower`, `fan-clinger`.

10. **Raised, forward arms at rest.** Draw the `Raptorial` pair held up and forward, the mantis's pose, not folded at the
    chest (`build.rs:1334`, `2551`). Opens region 6. Cost **M**: a rest pose and a balance change for a biped with raised
    arms. Entries: `raised-arms-low` (raised arms need a body held up on two or more pairs).

11. **Bat wings from the shoulders.** A wing pair on the back, not the fore stations (`plan.rs:517` allows wings only at
    Fore and MidFore). Opens a wide top in front view. Cost **M-L**: a new station and posture; the one-flier cap in a
    roofed place (`search::plan_cap`) still applies. Entries: `dorsal-wings-ball`.

12. **Tentacles, or split limbs.** A limb pair splits into two or three thin sub-limbs. Opens many thin lines (region 4).
    Cost **L**: two or more bones and parts per limb; the 40-bone cap binds any trunk or four-pair body, so this costs the
    most segments and needs a budget rule. Entries: `tentacle-hoof` and `tentacle-column`.

Considered, not ranked: a **stilted body** (lift is already set by the longest pair, `shape.rs` `Shape::of`, but
`huge-legs` and the plausibility wants keep the search away from it); a **hood on a limbless body** (the frill on a
Limbless body, niche).

## 4. What the top three would yield (estimate, low confidence)

**Estimate, not measured.** Nothing was run.

- The dozen takes one creature per cell (`search.rs:585`), and round 4 fills about 140 of 150 cells
  (`first-proof.md`). So about 140 cell-bests exist, and about 30 survive the gates. The rest are near-copies of a
  quadruped or a trunk. New vocabulary helps by making a rejected best distinct, not by adding cells.
- Round 4's stop reasons (100-threshold run): 249 turned back by used cells, 172 by shape distance, 9 by silhouette alone.
- Estimated gain per place, each candidate on its own:
  1. long neck: **+2 to +4** (opens the tall outline nothing kept reaches);
  2. working lean: **+2 to +5** (splits the 20-row quadruped cluster without a new family);
  3. sail and frill: **+2 to +4** (one tall and one wide family, both empty).
- Together: **+6 to +12** per place, so **about 35 to 43** from 29 and 31. The lean is the most certain, since it acts on
  an existing gene; the neck and plates are guesses about which silhouettes survive the 150 threshold.
- Per byte: the lean costs nothing in the genome, the plates are one part each, the neck is one slider.

## 5. Before building

- Run `cargo run --release -p sim --bin generate` after each candidate and read the count per place. A candidate that adds
  fewer than two is not worth its rules.
- `tests/generate.rs` (`no_two_of_a_dozen_are_near_copies...`) and `tests/breed.rs` (no overflow for any archetype) must pass.
- Look at each new body on the contact sheet (`contact-sheet-how.md`) before it is counted.
