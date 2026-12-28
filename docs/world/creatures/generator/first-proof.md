# The generator, first proof: a dozen creatures for each of two places

> The counts here are the first proof's. The table now holds 33 Underfall and 31 Great Wood kinds.

2026-12-17. The owner's ask: "build the thing that builds the thing", baked, with much more variety of body, limb and
behaviour, so the creatures do not go stale. This is the first proof that it can be done offline: a place written as a
few numbers, a grid of kinds of creature, a score in three parts, a search, and a baked table of the winners. It is built
on the vocabulary the three passes widened (`cut-round-1.md`: forms, minds, organs) and on the places research
(`places.md`).

## How to run it

```
cargo run --release -p sim --bin generate               # search, write crates/sim/src/breed/bred.rs
cargo run --release -p sim --bin generate -- --print    # the same, and print both dozens with their scores
cargo run --release -p sim --bin generate -- --dry --rounds 8000 --seed 5   # try a search, write nothing
```

The search is deterministic: one seed (`search::CONFIG`), the game's own `Rng`, integer arithmetic, no hash iteration, so
the same command writes the same file on every machine. `tests/generate.rs` holds it:

- fast (1.7 s release): every baked creature builds within the caps, is unchanged by `plan::repair`, is in the cell the
  table says, and **rescores to exactly the numbers in the table**; each rule, each term and each part of the score
  has its own test; the search is deterministic;
- `#[ignore]`d with its reason (it runs the whole search, about 25 s in release, 2 min 7 s from round 2): the committed `bred.rs` is byte for
  byte what the search writes. Run it with `cargo test --release -p sim --test generate -- --ignored`.

The contact sheets:

```
cargo build --release -p sim --bin breedcheck
mkdir -p target/contact
./target/release/breedcheck bred underfall > target/contact/bred_underfall.txt
./target/release/breedcheck bred wood      > target/contact/bred_wood.txt
python3 -I scripts/bred-sheet.py target/contact docs/world/creatures/generator/sheets
```

`breedcheck -- bred` dumps each baked genome's body as boxes; `scripts/bred-sheet.py` reuses `breed-sheet.py`'s box
drawing (the route `contact-sheet-how.md` recommends) and labels each creature with its cell, its score and its generated
description.

## The pieces

| File | What |
| --- | --- |
| `crates/sim/src/breed/habitat.rs` | `Habitat` (a place as eight numbers), the two places, the 150-cell grid, the score, what each place is asked to fill |
| `crates/sim/src/breed/search.rs` | the archive search, the one-line description, the baked table's row type and its emitter |
| `crates/sim/src/breed/bred.rs` | **generated**: the table |
| `crates/sim/src/bin/generate.rs` | runs the search and writes `bred.rs` |
| `crates/sim/src/breed/archetypes.rs` | `LAKESTILT` and `BRACKENMAW`, the two stand-ins as genomes |
| `crates/sim/tests/generate.rs` | the tests |

### A place as a few numbers

`light, water, cover, height, food, food_where, footing, magic`, each an `Fx` nought to one except `food_where` (a set:
floor, water, carcass, aloft) and `magic`. The numbers are `places.md`'s scales divided by a hundred, and each is cited
there to the file it was read from.

| | light | water | cover | height | food | food_where | footing | magic |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `UNDERFALL` (roofed, dark, wet pit under a fall) | 0.10 | 0.75 | 0.45 | 0.85 | 0.35 | water, carcass, aloft | 0.25 | none |
| `GREAT_WOOD` | 0.70 | 0.00 | 0.65 | 0.95 | 0.30 | floor, aloft | 0.60 | none |

**Magic in the ground: none, for both.** `places.md` §1 and §2 say "none stated" for each; no doc names a magic for either
place (the Underfall's crystals are light, not a magic source), so both are `Magic::None`, and a creature that carries a
magic is a little out of place in either (a term worth a twentieth of the fit). The field is there so a place that has one
can say so.

The Underfall follows the roof ruling, as `places.md` does: a sunlit Lip and Fallfield are not assumed, so light-fed
food is not on its table.

### The grid

Size band x how it feeds x how it fights, 5 x 5 x 6 = 150 cells. Every one is a function of the genes
(`habitat::cell_of`), so a creature is always in exactly one.

- **Band**, by body length: tiny under 0.6 m, small to 1 m, medium to 3 m, large to 6 m, huge over. *A change from
  `places.md`*: its tiny is "under 0.3 m", but the builder's smallest body is 0.4 m (`build::length_m` of nothing), so tiny
  here is under 0.6 m, and in practice is a swarm's member.
- **Feeding**, the label the generator assigns (`graze, browse, hunt, scavenge, filter`): the scavenger gene wins; a body
  in the water with a grinding or mandibled mouth and a mild temper filters; a grinder grazes (browses, with a raised head
  or an upright body); anything else hunts. The simulation reads the jaw's own diet and the scavenger gene and nothing
  else of it today; the table and the food term of the score read the label. `places.md`'s "small-prey" and "big-prey"
  hunter are one `hunt` here, told apart by the band.
- **Fighting**, the first that applies of: a swarm; a thrown weapon (spit, or fire); lying still (ambush, the lure); armour
  (a ball, or plates and a shell held up by a guard); runs from the large (flees); otherwise closing to strike (charge).

### The score, three parts

Everything is `Fx`; the bin prints decimals from it by integer arithmetic. Total = (8 fit + 5 plausible + 7 reads) / 20.

**(a) Fits the place** (`habitat::fit`, nought to one). The weighted mean of nine terms, scaled by half plus half the
worst of them, so one failed term (a swimmer in a dry place) cannot be rescued by passing the rest.

| Term (weight) | Rule |
| --- | --- |
| senses (6) | `perceives(g, lit)` by day and in the dark, blended by the light: by day eyes count and dark-sight is blinded (a fifth); in the dark only dark-sight has eyes, and what is left is the floor's tremor, hearing and smell (0.6 for one, 0.8 for two, 1 for three). No senses gene is the cast's omniscient glance, 0.4 anywhere. So the dark pit wants the blind that feel, and the dark-sighted; the wood wants eyes |
| water (3) | land: 1. Both: half plus half the water. Water only: 1.5 x the water, up to 1: none in a dry place |
| grip (2) | a clinger: three quarters the height plus a quarter the cover. Otherwise 1 |
| burrow (2) | a digger: 1.5 x the footing, up to 1. Otherwise 1 |
| glow (1) | one less the glow x the light: a glow is a beacon in the day |
| shy (1) | light-shy: one less four fifths of the light |
| size (3) | longer than 4 m plus 16 m of bare is hemmed in (comfort over length, at least 0.3); under a metre in bare ground is exposed |
| food (2) | its feeding against where the food is (graze: floor 1, water 0.6; browse: floor and aloft; hunt: floor and water; scavenge: carcass 1, aloft 0.6; filter: water only), less a big mouth on a poor table |
| magic (2) | none, or the place's own: 1. Any other: a half |

**(b) Plausible** (`habitat::plausible`). Not new: the plan's own plausibility (`plan::assess`: how far the sliders are
from what the body's parts want; `verdict.rs` judges the kit, not the animal, so it is (c)'s), less a penalty for each of
nine rules, few and written here, and for each trick past four. The plan's measure knows nothing of minds and organs, which
is what the rules are for.

| Rule | Says | Cost |
| --- | --- | --- |
| filter-hunter | a filter feeder does not stalk, spit or hold a den | 0.25 |
| huge-swarm | a swarm is many small things: its members' lengths together under 120 m | 0.30 |
| scavenger-brawler | a scavenger is not fierce (aggression under 0.75) and does not lie in wait | 0.20 |
| ball-swimmer | a ball that lives only in water has nothing to roll on | 0.25 |
| burrow-aloft | a digger does not fly, nor live only in water | 0.25 |
| clinger-giant | nothing over 4 m hangs from a roof by a foot | 0.25 |
| finless-swimmer | a body that lives only in water is limbless, or its limbs end in fins | 0.15 |
| blind-moth | a creature drawn to light has to see it | 0.20 |
| shy-glower | a creature that shuns light does not carry one, unless it is a lure | 0.15 |
| tricks | a creature is built to a few ideas: each sense, form gene, grip, behaviour and organ is a trick; each past four costs 1/16. Without it the search gives everything every sense, since nothing charges for a gene | 0.0625 each |

**(c) Fights and reads well** (`habitat::reads`, from `verdict::judge`, the bestiary contract's own measures; M2 of
`monster-design.md`). The weighted mean, in twentieths, of: every damaging move's tell at least a human reaction long (6);
none unanswerable (4); a kit of three to six damaging moves (4; a creature that flees is allowed one, or none); not all the
same question, no two cocked alike (3); every move punishable after it lands (2); a threat at more than one range (1).
M1, M3, M5 and M6 are about a creature the hunter can fight and its document; none of that exists for a genome, so they
are not applied (see below).

### The search

A quality-diversity archive, one slot per cell, per place, plus one slot per cell a place is asked to fill. Start from the
eleven of the cast and the twenty-three examples (`archetypes::EXAMPLES`). A candidate is made from a parent (from the
seeds three times in ten, otherwise from an archive) by one of four operators: mutation (one to three steps of
`cross::mutate`), crossing with a partner (`cross::breed`), a new size (size is a slider that moves a third of a step a
generation, and a band is a jump), or the transplant of a whole form, mind or organ from an example. **Mutation rates:
`mutation_form` 1/8, `mutation_mind` 1/14, `mutation_organ` 1/10 are on**; the usual rates for sliders and limbs;
`mutation_minor` and `mutation_major` raised from 1/200 and 1/400 to 1/40 and 1/80, since a search wants a different jaw
or plan more often than an egg's lineage does. Each candidate is `plan::repair`ed (the crossings already did, and again),
rejected if `build::budget` overflows (none did in the committed run), and offered to both places' archives, where it takes
a slot if it scores better there. The two parts of the score that do not depend on the place are worked out once; and the
dear one, `verdict::judge` (about 5 ms, with `build::budget` another 4), is asked only of a candidate whose best possible
total could beat a slot it competes for, which spares 93 % of them.

A place's dozen is: first the cells it was asked to fill (`places.md` §3: six for the Underfall, five for the Wood, each
with its niche: a clinger, a swimmer), then the best of the rest, no more than three of one way of fighting beyond those
asked for, four of one size, four of one way of feeding. The two stand-ins are on the Underfall's sheet and in the table
beside its dozen.

## The two dozens

Score is the total (fit / plausible / reads). Descriptions are generated from the genes (`search::describe`).
"Asked" marks a cell `places.md` asked the place to fill.

### The Underfall

| Cell | Description | Score |
| --- | --- | --- |
| tiny, scavenge, swarm (asked: carcass-fed mite swarm) | tiny, a swarm of 168, sees in the dark, armoured, eats the fallen | 0.965 (0.94 / 0.96 / 1.00) |
| small, scavenge, flees (asked: blind floor scavenger) | small, sees in the dark, armoured, eats the fallen, bolts with its herd | 0.955 (0.94 / 0.92 / 1.00) |
| small, hunt, ambush (asked: wall clinger) | small, sees in the dark, hears you move, clings to walls and roof, drops on prey | 0.849 (0.79 / 0.82 / 0.94) |
| medium, hunt, ambush (asked: ceiling ambusher) | medium, sees in the dark, hears you move, clings to walls and roof, drops on prey | 0.890 (0.79 / 0.90 / 1.00) |
| large, hunt, ambush (asked: deep-pool ambusher) | large, sharp-eyed, follows scent, lives in the water, lies in wait, drawn to light | 0.865 (0.72 / 0.92 / 1.00) |
| small, filter, swarm (asked: shallow-water filter feeder) | small, a swarm of 61, sees in the dark, feels the floor, swims and wades, rolls into a ball, armoured | 0.921 (0.91 / 0.84 / 1.00) |
| small, scavenge, charge | small, sees in the dark, hears you move, eats the fallen | 0.980 (0.96 / 0.98 / 1.00) |
| medium, filter, charge | medium, sees in the dark, follows scent, lives in the water | 0.979 (0.96 / 0.98 / 1.00) |
| medium, scavenge, charge | medium, sharp-eyed, feels the floor, hears you move, follows scent, armoured, eats the fallen | 0.974 (0.99 / 0.91 / 1.00) |
| huge, filter, armour | huge, sees in the dark, swims and wades, rolls into a ball, armoured | 0.949 (0.89 / 0.97 / 1.00) |
| tiny, browse, flees | tiny, sees in the dark, follows scent, armoured, runs from the large | 0.943 (0.87 / 0.99 / 1.00) |
| tiny, browse, ambush | tiny, sees in the dark, hears you move, armoured, lies in wait | 0.939 (0.87 / 0.97 / 1.00) |

The stand-ins (below), scored in the Underfall: **Lakestilts** (medium, filter, flees) 0.713 (0.72 / 0.64 / 0.75) and
**Brackenmaw** (large, hunt, ambush) 0.879 (0.79 / 0.86 / 1.00).

Sheet (the dozen, as drawn then; round 4 replaced the file with [`sheets/sheet_underfall_1.png`](sheets/sheet_underfall_1.png) and `_2`).

### The Great Wood

| Cell | Description | Score |
| --- | --- | --- |
| large, graze, flees (asked: fast grazer of the clearing) | large, sharp-eyed, feels the floor, follows scent, bolts with its herd | 0.974 (0.95 / 0.98 / 1.00) |
| huge, graze, armour (asked: turtle-shelled browser) | huge, sharp-eyed, feels the floor, hears you move, rolls into a ball, armoured | 0.960 (0.92 / 0.96 / 1.00) |
| small, hunt, ranged (asked: branch-dwelling spitter) | small, sharp-eyed, hears you move, follows scent, limbless, spits | 0.916 (0.80 / 0.99 / 1.00) |
| small, scavenge, swarm (asked: leaf-litter swarm) | small, a swarm of 175, sharp-eyed, follows scent, limbless, eats the fallen | 0.876 (0.74 / 0.92 / 1.00) |
| large, hunt, ambush (asked: trunk stalker) | large, sharp-eyed, feels the floor, follows scent, armoured, lies in wait | 0.909 (0.79 / 0.97 / 1.00) |
| tiny, graze, charge | tiny, sharp-eyed, feels the floor, hears you move, follows scent | 0.987 (1.00 / 0.95 / 1.00) |
| medium, graze, charge | medium, sharp-eyed, feels the floor, hears you move, follows scent | 0.984 (0.99 / 0.96 / 1.00) |
| tiny, browse, charge | tiny, sharp-eyed, feels the floor, hears you move, drawn to light | 0.943 (0.87 / 0.99 / 1.00) |
| medium, browse, swarm | medium, a swarm of 31, sharp-eyed, hears you move, follows scent, armoured | 0.937 (0.86 / 0.98 / 1.00) |
| tiny, browse, flees | tiny, sharp-eyed, follows scent, armoured, bolts with its herd | 0.936 (0.85 / 0.98 / 1.00) |
| small, browse, ambush | small, sharp-eyed, feels the floor, hears you move, armoured, lies in wait | 0.936 (0.86 / 0.96 / 1.00) |
| small, hunt, ambush | small, sharp-eyed, hears you move, follows scent, armoured, lies in wait | 0.918 (0.81 / 0.98 / 1.00) |

Sheet (the dozen, as drawn then; round 4's are [`sheets/sheet_wood_1.png`](sheets/sheet_wood_1.png) and `_2`).

### Faults of the sheets (all of them, under each)

- **Box bodies at rest**: the builder's boxes (`breed::build::body`), not the game's grown skin, and no pose. Shapes the
  grown skin fills or trims will look different.
- **No colour**: parts are coloured by tag (torso, head, limb, foot, tail), not by the game's palette; no eyes, no hide.
- **An isometric view**, not the fighter's camera; the camera the player judges by needs the game.
- Not drawn: a swarm is the one body it is drawn from (the 168 are a record's draw); a ball is not curled up; an organ's
  glow, gland or spit is not drawn as light or as a shot; armour, hide, senses and behaviour are in the label only. The
  larger creatures' labels say armour where the picture shows an ordinary body.
- The scale is per creature (a 1 m / 0.25 m / 0.1 m bar says which); a tiny creature and a huge one are drawn the same size.

## The two hand-written stand-ins, as close as the vocabulary allows

`archetypes::LAKESTILT` and `BRACKENMAW`, in the table beside the Underfall's dozen with their own scores. Neither is in
`CAST` or `EXAMPLES` (their counts are pinned) and neither is in the world; the species tables
(`crates/sim/src/species/lakestilts`, `brackenmaw`) are what the game fights.

**The Lakestilts' adult.** A level body 1.4 m long on one pair of long thin spindle legs that kick, a raised head, a
grinder (it grazes), sharp eyes and ears, feeds in water as well as wading (`Medium::Both`), and bolts with its herd
(`Fear::Flock`). The generator classes it medium / filter / flees, because a grinder in the water with a mild temper
is how it labels a feeder from water, which is what `places.md` calls the filter/grazer. It scores 0.71, the lowest in the
table: plausibility 0.64 (the plan's own measure of those legs on a level body, not looked into further) and reads 0.75. **It cannot be:**

- **its height**: the crown is 3.6 m and the body's top is 0.8 m; neck length is not a gene and the limbs are at most as
  long as the body;
- **the beak jab** (a 0.7 m spike): a grinder has no strike, so it kicks and has no jab; a beak would make it a hunter in
  the grid;
- **the pack**: seven adults and three young are a `PackDecl`, a genome is one creature; the young are not a life stage;
- **the sentinel**: one adult with a job, standing apart, with its head up and down at no fixed beat; the head-down
  drinking rhythm; the mourning; the alert (every head up, the legs' ripple) which is a mood and not a fear;
- **the charge** the sentinel makes at a fighter who stays near the young; the flute calls.

**The Brackenmaw.** A level body 5.5 m long, a low head, a level tail with a club, a ridge of plates, four column legs
with hooked claws on the fore pair, fangs, sharp dark sight and scent, a den at a leash of eight lengths, and it lies in
wait (`ambush`). Large / hunt / ambush: the cell `places.md` asks for. It scores 0.88. **It cannot be:**

- **the withered left foreleg, and only ever striking from its right**: a genome's limbs are pairs, left and right the
  same; the whole fight (circle to its left, the 65 percent of hits from the left half) is that asymmetry;
- **the heron's neck** that uncoils to reach: the head is carried low, and the neck is not a gene with a length;
- **the slow turn to its left**, the stalk-and-freeze, the feeding (slow, a minute and more), the spore puff, the musk, the
  Shoulder Check, Shake-off, Rear-up Stomp and Guard Sweep: moves the builder derives from the body (not looked at here) and
  not these; the take of a young wader (a species rule);
- its blue-black and fern-green mottle: no colour.

## What the generator cannot do yet

- **It has not seen a fight.** The score reads the kit through `verdict::judge` (tells, answers, lookalikes, ranges) and the
  place through a formula. Nothing runs the creature's brain in the place, against the hunter (`cargo run -p hunt --bin
  fight`), so M1, M3, M5 and M6 of `monster-design.md` are not met: no fight line, no win rate, no size against the movers'
  reach. A baked creature is a candidate to be built and hunted, not a finished one.
- **Reads discriminates little.** Nearly every candidate that stands up has a kit that reads (1.00 on all but a few of the
  twenty-four), so fit and plausibility choose between them. A harder test of a kit, or the hunter's report, would
  decide more.
- **Nothing in the score is a place's own geography.** A place is eight numbers and a set of food sources: not where the
  carcass is, which wall is the lip, where the den is, how deep a pool. The ceiling and the wall are not told apart for a
  clinger (both are "height"). The roof, the crystals' light, the spray and the shallows are not read.
- **No pressure on the body's minors.** Hide, crown and back have no fit term, so the search keeps what the seeds had:
  "armoured" is in many of the twenty-four because the Ridgeback and the Siegeshell are seeds. A place with ice or rock
  would want a hide.
- **The grid is by label.** Feeding is a function of the jaw, the scavenger gene and the medium; nothing in the sim makes a
  "graze" creature eat grass or a "filter" creature feed from water. The food term is a rough table.
- **Tiny is a swarm's member.** The builder cannot make a body under 0.4 m, so `places.md`'s under-0.3 m cells (Motes, a
  Gloamgrub) are out of its reach, and the swarm's count and spread are mutated, not chosen for a place.
- **Draw is untested here.** A swarm of 168 and the many-legged trunk are in the vocabulary because `afford.md` priced them;
  nothing here proves a table's worth of them in one place fits the frame budget.
- **One seed, one search.** The table is one run. A second seed gives a different dozen of similar quality; the dozen's
  selection of "the best of the rest" is by total only, with the caps above for variety, so a reader wanting
  specific creatures should change what a place is asked to fill, not rerun the seed.
- **The magic gene is never won**: no place has magic in its ground, so a magic costs fit and the search drops it (not
  one of the twenty-four has one). It will win in a place that has one. Likewise a lure (a glow), which has no term to earn it.
- **It writes a table and nothing reads it.** Nothing in the world loads `breed::bred::TABLE`; it is read by the sheets
  and the test. The next job is `game::bred` taking a baked row as a species.

## Run time

On this machine (4 cores, one used), release: the `generate` bin takes **about 24 s** for the committed search (40 000
rounds; 40 034 candidates, 37 408 spared the measuring, none over budget, 140 of 150 cells filled in each place, 6 of 6
and 5 of 5 wanted cells filled); the bin builds in about 27 s; the fast tests take 1.7 s; the `--ignored` test, which
reruns the search, takes 24 s. In debug the search is many minutes: use `--release`.
Without the spare test (every candidate measured) a candidate costs about 10 ms (2 000 rounds took 20 s), so the same search would take about 400 s.

## Standards followed

I followed these principles for this: **D1-D7** (`docs/design/delivery.md`) for the report and the checks; **L1-L13** and
**M1-M6** are for a place or a creature built to be loaded, and nothing here is loaded in the game: M2's contract is the
(c) part of the score, M1, M3, M5 and M6 are set aside, on the ground that the thing built is the builder and not a
creature, and are the next step for any row of the table that is taken into the game.

## Lead's verdict on the first two sheets (12-17)

The machine works: two places in, a dozen out each, same seed same file, 24 s. The variety the owner asked for is **not** there yet. Looking at the sheets:

- **The new vocabulary barely shows.** No trunk (many-legged chain) won a cell. The "clings to walls and roof" winners are bulky quadrupeds with no suckers and no low, flat body. The water dwellers are ordinary four-legged walkers. Only the wood's two limbless bodies look new.
- **Near-duplicates.** Wood tiny/graze/charge and medium/graze/charge are the same shape at two sizes; large/graze/flees and huge/graze/armour likewise. In the Underfall, several are the same slab-torso with a big head and stubby feet.
- **Slab bodies.** Many winners are a wide grey box with lumps; "armoured" wins everywhere because the Ridgeback and Siegeshell seed the search and nothing pushes back.
- **"Reads" is saturated at 1.00**, so it chooses nothing.

Round 2 therefore: a variety term across the dozen (a body-shape distance, penalising a near-copy of a winner already kept); shape rules in the fit, so a gene brings its body (a clinger is low and flat with gripping feet, a swimmer has fins and a long tail, a burrower is narrow); seed the search from every example so each form starts in play; cap the armour seeds; and make "reads" measure something that varies (telegraph spread, kit variety, silhouette).


## Round 2 (12-17): variety

The owner's ask was "much more variety in the types of body, limb, behavior, etc to prevent staleness", and the verdict
above said the first dozens were not it. Round 2 changes the generator so the dozens are visibly different animals.
Same two places, same seed, same grid; the sheets in `sheets/` are redrawn.

### What changed

| # | Change | Where | Test (`tests/generate.rs`) |
| --- | --- | --- | --- |
| 1 | **A variety term.** A body is a `Shape`: walking legs, segments, limbless, tail and its tip, neck, height/width/leg length as shares of its length, the set of kinds of foot, wings, form. `shape::distance` is the sum of their differences; **size is not in it**, so a near-copy at another size is a distance of nearly nothing. The dozen is chosen **greedily**: the asked-for cells first (the most constrained first), then the best of the rest, each candidate at least `MIN_APART` (2.0) from every body kept, and raised a little (up to 0.12 of the total) the further it is from them. A floor keeps variety from rescuing a bad creature: 0.75 total for the rest, 0.60 for an asked-for cell. At most four of one body plan | `breed/shape.rs`, `search::dozen` | `no_two_of_a_dozen_are_near_copies_and_a_dozen_has_four_plans`, `the_dozen_is_chosen_for_variety_not_just_for_score`, `a_near_copy_at_another_size_is_no_distance_from_what_it_copies` |
| 2 | **A gene brings its body.** Five new plausibility rules: a clinger is low (top under 0.45 of its length), flat (wider than tall) and every walking foot holds (sucker or hook); a body in water is an eel (limbless) or finned with a tail of 0.3 of its length (a wader, in water and out, may have legs half its length instead); a burrower is narrower than 0.45; a ball is a trunk, or armoured and at least half as wide as long; over six metres the legs are a fifth of the length. **The slab** (torso both deeper than 1.5 and wider than 3 times its longest leg; a ball is exempt) costs 0.25 plausibility. The five rules are in `habitat::RULES` and the cast breaks none; the slab is **not** one of them, because the hand-drawn Mireback is a little of one and the cast test says the cast breaks no rule. `plan::repair` is **not** changed: a rule that scores can be worked around by the search, and one that repairs would alter the cast, which must rebuild exactly | `habitat::RULES`, `habitat::slab` | `every_rule_fires_on_the_combination_it_names_and_not_on_the_cast` (now fourteen), `a_gene_brings_its_body_and_the_examples_that_show_it_are_not_broken_by_it`, `the_slab_is_penalised_and_the_ball_is_allowed_to_be_one` |
| 3 | **Seeded from every example.** `search::seed_weights`: each of the twenty-three examples at full weight, the unarmoured cast at full weight, the armoured cast (Ridgeback, Siegeshell) at a sixteenth. The archive is also **keyed by body plan** (ball, trunk, limbless, flier, biped, quadruped, six-legged, eight-legged) as well as cell, so the best trunk, limbless body or ball of a cell is kept beside the quadruped that scores a little higher; parents are chosen plan first, then a parent of that plan, so the rare plans are parents as often as the common one | `search::seed_weights`, `Archive`, `pick` | `every_example_seeds_the_search_and_the_armoured_cast_seeds_it_least`, `every_body_plan_is_one_the_archive_keeps_apart` |
| 4 | **"Reads" varies.** Six parts became nine, still twentieths: M1 (tells at least a human reaction long) is still the heaviest at 6; answerable 3, kit size 2, not all one question 2, punishable 1, ranges 1; new: **spread of tell lengths** 2 (shortest to longest damaging tell, up to three reaction times), **kit variety** 2 (distinct kinds of move, up to five, and distinct deliveries: swept, area, thrown), **silhouette** 1 (the shape's distance from the nearest of the cast, 3.5 being wholly its own). `Reading` carries its delivery now | `habitat::Reads`, `verdict::Reading` | `reads_discriminates_and_still_rewards_a_tell_a_human_can_react_to` |
| 5 | **Re-bake and redraw.** `generate` re-run, `bred.rs` rewritten, both sheets redrawn; the description line now says the body (legs, low and flat, long-legged, long tail and its tip, feet) | `bred.rs`, `sheets/`, `search::describe` | `every_baked_creature_is_whole_and_scores_what_the_table_says`, `the_committed_table_is_what_the_search_writes` (ignored, 2.5 min) |

`reads` across the baked twenty-four now runs from 0.82 to 0.97 (it was 1.00 for nearly all); fit 0.56 to 0.97; the new
parts cost the totals a little, which is what a score that discriminates does. One more cap came out of looking at the
first bake of round 2, in which two thirds of both dozens were still armoured: **`ARMOUR_CAP` (5 a dozen)**, on the choice of
the rest (the asked-for cells come first), with its own test.

### The Underfall's dozen

Five body plans: flier, six-legged, eight-legged, quadruped, limbless. "Asked" marks a cell `places.md` asked for.

| Cell | Plan | Description | Total (fit / plausible / reads) |
| --- | --- | --- | --- |
| tiny, scavenge, swarm (asked) | flier | tiny, a swarm of 176, four-legged, long tail, talons, flies, spits, eats the fallen | 0.86 (0.97 / 0.73 / 0.82) |
| small, scavenge, flees (asked) | six-legged | small, six-legged, broad, long tail, finned, hooves, armoured, eats the fallen, bolts with its herd | 0.88 (0.97 / 0.74 / 0.86) |
| small, hunt, ambush (asked: wall clinger) | eight-legged | small, eight-legged, long-legged, hooked feet, hangs by hooks from walls and roof, armoured, glows, drops on prey | 0.76 (0.69 / 0.65 / 0.93) |
| medium, hunt, ambush (asked: ceiling ambusher) | quadruped | medium, four-legged, low and flat, long tail, sucker feet, clings to walls and roof, drops on prey | 0.86 (0.78 / 0.89 / 0.94) |
| large, hunt, ambush (asked: deep-pool ambusher) | limbless | large, club tail, limbless, lives in the water, lies in wait | 0.86 (0.79 / 0.93 / 0.90) |
| small, filter, swarm (asked: shallow-water filter feeder) | eight-legged | small, a swarm of 34, eight-legged, broad, finned, talons, hooves, swims and wades, armoured | 0.85 (0.91 / 0.82 / 0.82) |
| medium, scavenge, charge | quadruped | medium, four-legged, armoured, eats the fallen | 0.95 (0.96 / 0.98 / 0.93) |
| large, scavenge, charge | quadruped | large, four-legged, stinging tail, hooves, armoured, eats the fallen | 0.94 (0.95 / 0.94 / 0.92) |
| small, browse, charge | flier | small, six-legged, broad, hooves, flies | 0.91 (0.88 / 0.94 / 0.92) |
| large, browse, ambush | flier | large, four-legged, long-legged, flies, lies in wait | 0.89 (0.85 / 0.90 / 0.92) |
| medium, hunt, ranged | quadruped | medium, four-legged, low and flat, blade tail, talons, spits, lies in wait | 0.88 (0.80 / 0.99 / 0.89) |
| large, browse, ranged | limbless | large, limbless, spits, drawn to light | 0.87 (0.85 / 0.86 / 0.90) |

The stand-ins are rescored under the new rules: **Lakestilts** 0.67 (0.72 / 0.64 / 0.62), **Brackenmaw** 0.84
(0.79 / 0.86 / 0.89).

### The Great Wood's dozen

Six body plans: quadruped, ball, limbless, flier, six-legged, eight-legged.

| Cell | Plan | Description | Total (fit / plausible / reads) |
| --- | --- | --- | --- |
| large, graze, flees (asked) | quadruped | large, four-legged, long tail, hooves, drawn to light, bolts with its herd | 0.93 (0.90 / 0.99 / 0.91) |
| huge, browse, armour (asked: turtle-shelled browser) | ball | huge, broad, hooves, rolls into a ball, armoured, guards a den | 0.87 (0.81 / 0.85 / 0.97) |
| small, hunt, ranged (asked: spitter) | limbless | small, long tail, limbless, spits, lies in wait | 0.89 (0.79 / 0.98 / 0.93) |
| small, scavenge, swarm (asked: leaf-litter swarm) | ball | small, a swarm of 22, low and flat, rolls into a ball, armoured, eats the fallen | 0.78 (0.56 / 0.98 / 0.88) |
| large, hunt, ambush (asked: trunk stalker) | flier | large, six-legged, long-legged, flies, lies in wait | 0.89 (0.76 / 0.98 / 0.96) |
| medium, graze, charge | six-legged | medium, six-legged, broad, long tail, hooves, armoured, drawn to light | 0.96 (0.95 / 0.95 / 0.96) |
| medium, graze, ranged | eight-legged | medium, eight-legged, broad, hooves, armoured, spits | 0.96 (0.95 / 0.96 / 0.95) |
| large, graze, ambush | eight-legged | large, eight-legged, long tail, talons, hooves, armoured, lies in wait | 0.93 (0.95 / 0.92 / 0.91) |
| tiny, hunt, flees | eight-legged | tiny, eight-legged, long-legged, burrows, bolts with its herd | 0.89 (0.79 / 0.96 / 0.95) |
| small, browse, charge | flier | small, six-legged, broad, hooves, flies | 0.91 (0.88 / 0.94 / 0.92) |
| large, browse, ranged | flier | large, four-legged, broad, long tail, talons, flies, spits, drawn to light | 0.88 (0.82 / 0.95 / 0.91) |
| medium, hunt, charge | quadruped | medium, four-legged, low and flat, long tail, sucker feet, clings to walls and roof | 0.87 (0.77 / 0.94 / 0.93) |

Sheets (round 4 redrew them as `sheets/sheet_underfall_1.png`, `_2`, `sheet_wood_1.png`, `_2`).
What the pictures show that the first ones did not: the spider-shaped clinger (eight long legs on a narrow waist, hooks),
the low flat clinger with suckers (in both places), the eel (limbless, club tail), the segmented caterpillar-like
limbless bodies, the winged bodies, the balls, the six- and eight-legged walkers beside the quadrupeds. No two bodies of a
dozen are within 2.0 of each other (the nearest pairs are 2.09 in the Underfall and 2.29 in the Wood); the first proof's
pairs were a size apart.

### Run time

`generate` takes **about 2 min 7 s** in release on this machine (one core; it was 24 s): 40 034 candidates, 26 881
spared the measuring, none over budget, 140 of 150 cells filled, the asked-for cells 6 of 6 and 5 of 5. It is slower for
a reason worth knowing: the archive holds a slot per cell **and body plan** (up to eight times the slots), so a candidate
could take a slot far more often and the spare test spared half as many (67 % against 93 %), so more of them are measured at
about 10 ms. The `--ignored` test that reruns the search takes the same; the fast tests take 3 s. For trying a
change, `generate -- --dry --rounds 10000` is 46 s.

### What is still not real

- **The bodies are still boxes, and some are still slabs.** The slab penalty catches the extreme ones; the Wood's
  medium graze/charge and graze/ranged walkers and the Underfall's medium scavenge/charge and hunt/ranged are still a grey
  block on thin legs on the sheet. Five of each dozen are "armoured" (the cap), against sixteen of twenty-four in the first
  bake of round 2: seeding the armoured cast less did not stop mutation keeping what it found, and the cap is a patch.
- **No trunk (`form.trunk`) is in either final dozen**, and neither is a ball in the Underfall (the armour cap took it);
  an earlier bake had a trunk in each place before the floors went in, so it is a plan the search can make, which the
  scoring now places below the others. The limbless segmented bodies read like one on the sheet. I did not look into
  why further.
- **Several wins are stacks of genes.** "Eight-legged, long tail, talons, hooves, armoured" is a creature with a
  lot of parts and a random head: the tricks cost is a sixteenth a trick past four, and the dozens still hold three or four
  with a long list. The variety term cannot say a combination is incoherent, only that it is unlike the others.
- **Fliers are over-represented** (three in the Underfall, three in the Wood): a wing is a cheap way to be unlike a walker,
  and "flies" with four legs is a flier that stands; whether they fly where the place lets them is not read (a roof, a
  canopy, the Underfall's fall).
- **The shape distance is my guess**, weights and all. It separates a spider from a quadruped from an eel and cannot tell
  that two eight-legged bodies with different proportions are still the same animal to the eye; the Wood has two. 2.0 is
  an eyeballed threshold the table clears at 2.09.
- **Reads still ignores the fight**: the new parts measure the kit's tells, kinds and the body's difference from the cast,
  not whether the creature is fun to fight (M3, M5, M6 are still not applied). Its silhouette part rewards being unlike
  the cast, which is variety wearing a different hat.
- **The ball and the swarm are drawn as one box** (a ball is not curled up; a swarm of 22 is one body); the sheet's
  "small / scavenge / swarm" ball in the Wood is a wide box with legs, which is the description, not the picture.
- Everything in "What the generator cannot do yet" above still holds, except that reads no longer saturates.

### Standards followed

I followed these principles for this: **D1-D7** for the plan, the checks and this report; **L1-L13** and **M1-M6** apply
to a place or creature built to be loaded and nothing here is loaded in the game, so they are set aside as before; M1 (a
tell at least a human reaction long) stays the heaviest part of the reads score.

## Lead's verdict on round 2 (12-17)

Better, and good enough to offer as a first proof. Each dozen now shows five or six body plans: spiders on hooked feet, a flat sucker-footed clinger, a limbless eel, segmented limbless spitters, winged six-legged bodies, a broad ball. The closest pair of bodies is two shape units apart, where round 1's were a size apart.

Still wrong, in the order I'd fix them:
1. **Gene stacks.** Many winners carry everything ("eight-legged, finned, talons, hooves, armoured"): hooves and fins on one spider read as noise. Plausibility needs a cost per contradiction (hooves with talons, fins on a land walker), not just per trick past four.
2. **Slabs remain**: the wood's medium graze charge and graze ranged, the Underfall's small scavenge flees and medium hunt ranged are a big grey box with a box head. The slab cost (0.25) is too light.
3. **No trunk** won a cell. The many-legged chain is the most unlike anything in the game and it should have a place in at least one dozen.
4. **Fliers in a roofed pit**: three Underfall winners fly. Fine under a 85-high roof if the place says so, but nothing checks it.
5. "Reads" still ignores the fight: the hunter has not fought one.
6. `generate` now takes about 2 min, up from 24 s.


## Round 3 (12-17): coherence

The second lead's verdict listed six faults. Round 3 fixes the first four, keeps everything else, and brings the run
time back down. Same two places, same seed, same grid; the sheets in `sheets/` are redrawn from the new bake.

### What changed

| # | Fault | Cause and change | Tests (`tests/generate.rs`) |
| --- | --- | --- | --- |
| 1 | **Gene stacks** | A written table of thirteen contradicting pairs, `habitat::CONTRADICTIONS` (below); each costs 0.3 plausibility, and the search keeps no creature that has one (`habitat::presentable`), because a creature that costs can still win a cell no clean one reaches. A creature has one walking foot and at most one other kind: three kinds is itself a pair (`foot-medley`) | `every_contradiction_fires_on_the_pair_it_names_and_costs`, `the_cast_and_the_examples_that_show_one_gene_contradict_nothing`, `no_winner_carries_a_contradicting_pair_or_too_many_kinds_of_foot`, `the_search_keeps_no_creature_that_contradicts_itself` |
| 2 | **Slabs** | Round 2's slab was a leg-length ratio, and none of the slabs on the sheet met it: they are wide, deep torsos on long legs (width 0.67 to 0.80 of the length, depth 0.31 to 0.36). It is now `Shape::bulk`, width times depth as shares of the length, and a body over `SLAB_FROM` (0.20) is a slab: it costs 0.3 plausibility, rising to 0.7 by twice that, and is never kept. A ball is allowed to be short and wide up to `SLAB_FROM_BALL` (0.32; the Pillbug is 0.31), no longer exempt: round 2's "huge ball" was a brick | `the_slab_is_penalised_and_the_ball_is_allowed_to_be_one`, `the_slab_costs_more_the_more_of_one_it_is`, `no_winner_exceeds_the_slab_threshold` |
| 3 | **No trunk** | **A scoring fault, not seeding or caps.** `plan::assess` counted a trunk's one pair as one pair of legs: "weak legs" (the strength of one pair against the weight of the whole body) and "one pair where a level body wants two". The Centipede example scored plausibility 0.21; trunks sat at 0.45 to 0.78 in the archive against 0.9 for a walker, and the variety bonus (at most 0.12) could not make that up. A trunk now carries its strain over its segments (strength times the chain) and wants no second pair: 0.21 to 0.67. Nothing is forced: a trunk wins a cell in the Underfall and the Wood on the score | `a_chain_of_legs_is_not_penalised_for_having_one_pair`, `a_trunk_wins_a_place_in_at_least_one_dozen` |
| 4 | **Fliers under a roof** | `Habitat::roof` (metres of clear air): the Underfall's is 135 (`SHELF_UNDER` = `LIP_Y` + 90, `underfall/layout.rs`); the Wood's is `OPEN`. A new tenth term of the fit, **air**: a walker asks nothing; a flier needs `FLIGHT_ROOM` (40) of its own lengths of air (a 3.4 m flier fills the Underfall) and loses half its reach under a roof (`ROOFED_BELOW` 300 m). A roofed place's dozen keeps at most one flier (`search::plan_cap`); balls are capped at two, from the same wish for variety | `a_flier_needs_the_air_to_fly_in`, `the_roofed_dozen_has_at_most_one_flier_and_only_where_its_height_permits` |
| 5 | **Speed** | See "Run time" | `the_committed_table_is_what_the_search_writes` (ignored) |

**The Underfall's light stays 10.** The coordinator's ruling is that the pit is roofed and sunlit only through two holes
and the roof's crystals. Look's baked field says the same: `look::cave` makes the ambient 40 against the open sky's
130 (`AMBIENT_BRIGHTNESS`), turns the sun off except as `DAYLIGHT_LUX` in the two shafts (`lightwell`), and the crystals
(`sim::underfall::crystals`, about 1265 clusters) are the rest. A hundred-point scale where the open sky is 100 gives
10 for the holes and the crystals together, so `habitat::UNDERFALL.light` is unchanged; the only edit to the place is
the new `roof` field, with its source in a comment.

### The contradiction table

Each pair is a function in `habitat::CONTRADICTIONS` and costs `CONTRADICTION_COST` (0.3). Three more pairs from the
examples in the ask were already rules (`habitat::RULES`): a filter feeder with a spitter, a den or an ambush
(`filter-hunter`), a swarm too big for its members (`huge-swarm`), a blind creature drawn to light (`blind-moth`).

| Pair | Why |
| --- | --- |
| `hoof-grip`: a hoof with a talon, sucker or hook | a hoof is for running and a talon, sucker or hook is for holding: one body has one |
| `fins-on-land`: a fin on a body with no water medium | a fin pushes water: a body with no water medium has nothing to push |
| `fin-hoof`: a fin with a hoof | a fin and a hoof are a swimmer's foot and a runner's: neither is both |
| `heavy-wings`: wings with plates or a shell on a body of a metre or more | wings lift a light body: armour on one over a metre long is too heavy to fly |
| `swarm-den`: a swarm that holds a den | a swarm is spread over a place and has no home to hold |
| `ball-wings`: a ball with wings | a ball rolls up and a flier spreads: it is not both |
| `swimmer-wings`: wings on a body that lives only in water | a body that lives only in water has no air to open its wings in |
| `trunk-wings`: a chain of legged segments with wings | a chain of leg-bearing segments is carried on its legs: it does not fly |
| `shy-curious`: shuns light and is drawn to it | a creature cannot both shun light and be drawn to it |
| `hooved-flier`: wings with a hoof | a hoof is for the ground; a flier's feet are for perching or holding |
| `armoured-clinger`: a roof-hanger with plates or a shell | a body that hangs from a roof by a foot does not carry a shell or plates |
| `digger-hoof`: a burrower with a hoof or a fin | a burrower digs with claws, not a hoof or a fin |
| `foot-medley`: more than two kinds of foot (`MAX_TIP_KINDS`) | a body has one kind of walking foot and at most one other, not three kinds |

The cast and all twenty-three examples break none. The pairs are written for the stacks round 2's dozens had (every
one of "eight-legged, finned, talons, hooves, armoured", "six-legged, finned, hooves, armoured", "flies with hooves"
breaks at least one); they are a list of what has been seen, not a theory of animals, and the next dozen will show
what is missing.

### The slab threshold

`SLAB_FROM` is 0.20 of `wide x deep`. The round 2 slabs on the sheet measured 0.21 to 0.29; the cast is under 0.18
except the **Mireback (0.32)** and the **Siegeshell (0.41)**, two hand-drawn slabs (the Gecko, flat by design, is
0.17); a walker on long legs is 0.12 at most. A ball's threshold is 0.32, above the Pillbug's 0.31. The cast is never
scored, so the Mireback and Siegeshell stay; the test says so and checks every other cast member is under the line.

### The two dozens

"Asked" is a cell `places.md` asked for. Totals are fit / plausible / reads.

**The Underfall: 7 body plans** (trunk, quadruped, ball, limbless, six-legged, eight-legged, flier).

| Cell | Plan | Description | Total |
| --- | --- | --- | --- |
| tiny, scavenge, swarm (asked) | trunk | tiny, a swarm of 77, sees in the dark, 4 legged segments, eats the fallen | 0.85 (0.94 / 0.86 / 0.73) |
| small, scavenge, flees (asked) | trunk | small, sees in the dark, 3 legged segments, long-legged, talons, armoured, eats the fallen, runs from the large | 0.90 (0.94 / 0.89 / 0.86) |
| small, hunt, ambush (asked: wall clinger) | quadruped | small, sees in the dark, hears you move, four-legged, long tail, sucker feet, clings to walls and roof, drops on prey, drawn to light | 0.76 (0.80 / 0.53 / 0.87) |
| medium, hunt, ambush (asked: ceiling ambusher) | ball | medium, sharp-eyed, sees only what moves, feels the floor, 13 legged segments, low and flat, sucker feet, clings to walls and roof, rolls into a ball, drops on prey | 0.78 (0.70 / 0.68 / 0.94) |
| large, hunt, ambush (asked: deep-pool ambusher) | quadruped | large, sees in the dark, four-legged, long-legged, swims and wades, lies in wait | 0.87 (0.78 / 0.95 / 0.92) |
| small, filter, swarm (asked: shallow-water filter feeder) | quadruped | small, a swarm of 56, sees in the dark, hears you move, four-legged, long tail, swims and wades, armoured, drawn to light, runs from the large | 0.84 (0.91 / 0.73 / 0.83) |
| large, scavenge, armour | ball | large, sees in the dark, hears you move, broad, long tail, rolls into a ball, armoured, eats the fallen | 0.93 (0.95 / 0.88 / 0.94) |
| tiny, filter, charge | limbless | tiny, sees in the dark, sees only what moves, limbless, lives in the water | 0.92 (0.94 / 0.89 / 0.92) |
| tiny, scavenge, charge | limbless | tiny, sees in the dark, hears you move, long tail, limbless, guards a den, eats the fallen | 0.91 (0.96 / 0.86 / 0.88) |
| small, browse, charge | six-legged | small, sharp-eyed, feels the floor, hears you move, follows scent, six-legged, long tail, hooves, drawn to light | 0.87 (0.88 / 0.90 / 0.85) |
| huge, hunt, ambush | eight-legged | huge, sharp-eyed, follows scent, eight-legged, long-legged, long tail, lies in wait | 0.86 (0.72 / 0.98 / 0.94) |
| medium, graze, ranged | flier | medium, sees in the dark, hears you move, four-legged, long-legged, club tail, flies, spits, runs from the large | 0.85 (0.73 / 0.91 / 0.94) |

The stand-ins are unchanged: Lakestilts 0.67, Brackenmaw 0.84. **One flier**, a 1.4 m body: forty of its lengths are
56 m of air against the roof's 135, so its height permits (the first version of this bake kept a 3.7 m flier, which needs
148 m; `habitat::room_to_fly` now refuses it a place in a roofed dozen).

**The Great Wood: 7 body plans** (flier, ball, limbless, six-legged, eight-legged, quadruped, trunk).

| Cell | Plan | Description | Total |
| --- | --- | --- | --- |
| large, graze, flees (asked) | flier | large, sharp-eyed, hears you move, four-legged, long-legged, long tail, flies, guards a den, runs from the large | 0.91 (0.91 / 0.92 / 0.92) |
| huge, graze, armour (asked) | ball | huge, sharp-eyed, feels the floor, 4 legged segments, low and flat, rolls into a ball, armoured | 0.90 (0.91 / 0.97 / 0.86) |
| small, hunt, ranged (asked: spitter) | limbless | small, sharp-eyed, follows scent, limbless, spits, lies in wait | 0.90 (0.79 / 1.00 / 0.95) |
| small, scavenge, swarm (asked) | six-legged | small, a swarm of 119, sharp-eyed, hears you move, six-legged, long-legged, long tail, eats the fallen | 0.84 (0.75 / 0.95 / 0.86) |
| large, hunt, ambush (asked: trunk stalker) | eight-legged | large, sharp-eyed, hears you move, eight-legged, burrows, lies in wait, bolts with its herd | 0.87 (0.77 / 0.88 / 0.97) |
| large, graze, ranged | quadruped | large, sharp-eyed, follows scent, four-legged, long tail, hooves, spits | 0.93 (0.91 / 0.97 / 0.93) |
| medium, graze, charge | limbless | medium, sharp-eyed, feels the floor, follows scent, long tail, limbless | 0.93 (0.95 / 0.98 / 0.87) |
| huge, hunt, charge | trunk | huge, sharp-eyed, hears you move, 2 legged segments, long-legged, burrows | 0.89 (0.76 / 0.96 / 0.98) |
| tiny, hunt, armour | ball | tiny, sharp-eyed, feels the floor, broad, long tail, hooves, rolls into a ball, armoured, drawn to light | 0.89 (0.80 / 0.95 / 0.94) |
| small, browse, charge | eight-legged | small, sharp-eyed, feels the floor, eight-legged, long tail, hooves | 0.88 (0.85 / 0.91 / 0.89) |
| large, scavenge, ranged | flier | large, sharp-eyed, four-legged, flies, spits, eats the fallen, drawn to light | 0.85 (0.70 / 0.98 / 0.94) |
| tiny, scavenge, swarm | eight-legged | tiny, a swarm of 97, sharp-eyed, feels the floor, eight-legged, long-legged, eats the fallen, drawn to light | 0.83 (0.75 / 0.92 / 0.87) |

Sheets (round 4 redrew them as `sheets/sheet_underfall_1.png`, `_2`, `sheet_wood_1.png`, `_2`). Read
off the pictures: the gene stacks are gone (the busiest bodies carry one foot kind and a tail), the millipede on the
Underfall's roof is the most unlike anything in the cast, the limbless bodies and the stick-legged trunks read as
different animals from the walkers, and none is a grey brick on legs (the ball at 4.6 m and the tiny ball in the Wood are
the closest). 140 of 150 cells are filled in each place, every asked-for cell is filled (6 of 6, 5 of 5), the nearest two bodies in a dozen are at least `MIN_APART`
(2.0) apart, and `tests/breed.rs` is green with the cast rebuilt exactly.

### Run time

`generate` takes **about 21 s** on four cores and **50 s on one** (`taskset -c 0`), from 2 min 7 s. Two changes, neither
touching the output's quality:

- the kit was worked out twice for every candidate, once for the budget and once for the reads, and is most of the cost
  of either (4.3 ms of about 10): `habitat::measure` works it out once (`verdict::judge_kit`, `habitat::read_kit_with`),
  which is the same number from the same code;
- the search measures a batch of 48 children at a time on as many threads as the machine has (`search::BATCH`,
  `measure_all`, `std::thread::scope`) and offers the results to the archives in the order they were bred, so the table is
  the same on one thread and on eight. A batch's children are bred from the archive as it stood when the batch began,
  which changes the table a little from round 2's (nothing is lost by it: the same counts, scores and cells), but not
  between machines. `sim` has still no dependency and no I/O, but it now asks the OS how many threads it has
  (`std::thread::available_parallelism`); say so if that is not wanted and `BATCH` can stay with `threads = 1`.

A creature that cannot reach a dozen's floor (`KEEP_FLOOR`, `WANT_FLOOR`) no longer takes a slot it could not use, which
spares a few hundred more measurings.

### What is still weak

- **The variety is by shape, and some of it is one shape.** The Underfall has two limbless worms and two stick-legged
  trunks that are close cousins to the eye (3 and 4 segments), and the Wood has four spiders on thin legs (eight-legged,
  a trunk of four segments, a six-legged swarm member, a tiny swarm): different to the shape distance, near cousins to
  the eye. `MIN_APART` is an eyeballed
  threshold.
- **The ceiling is not a place.** `roof` says there are 135 m of air; the clinger's ceiling and the Wood's canopy are
  still one number (`height`). A flier's room is a gate (`room_to_fly`, 40 lengths of air) and a half-weight on a roof, both guesses; the
  flier that survives is a 1.4 m one whose air term is still under 1, because a roof costs wings their reach.
- **Several wanted cells are filled by the least bad, not a good one.** The Underfall's wall clinger scores
  plausibility 0.53 (a long-tailed quadruped with suckers, drawn to light, which is a bat-gecko, not a mite) and the
  ceiling ambusher is a rolled millipede (0.68). Both are above `WANT_FLOOR` (0.6 total), and nothing better exists in
  the vocabulary for the cell.
- **The contradiction table is a list of what was seen.** Thirteen pairs and the three rules; a new gene will bring new
  nonsense. The search also drops every candidate that has one outright, so a pair that is a bit too strict is a part
  the generator will never use (a hoof with a hook is forbidden; a hoofed climbing goat is not a creature here).
- **The balls are bricks, still, up to 0.32** (the tiny ball in the Wood is a red box), and **a ball is the plan where
  the "armour" cells win**, so the cap of two is a patch.
- **Reads still ignores the fight.** M3, M5 and M6 of `monster-design.md` are not applied; nothing here has been
  hunted. The sheets are still boxes at rest.
- Everything under "What the generator cannot do yet" in the first proof still holds, except that a trunk is now in play.

### Standards followed

I followed these principles for this: **D1-D7** (`docs/design/delivery.md`) for the plan, the checks and this report
(the dozens were read off the sheets, the cause of the missing trunk found before it was fixed, and the run time
reported); **L1-L13** and **M1-M6** apply to a place or creature built to be loaded, and nothing here is loaded in the
game, so they are set aside as before, on the coordinator's brief: the standing rule about "the Underfall's light" was
followed by reading Look's own field rather than guessing.


## Round 4 (12-17): about forty a place, and twins cut by silhouette

Three changes to the offline selection (`breed::search::dozen`, which now chooses a place's table rather than a dozen),
one new measure (`breed::shape::Silhouette`), and a re-bake. Nothing here runs in a frame.

### The silhouette

`shape::distance` is a count (legs, tails, tips) and two bodies can agree on every count and still be the same crawler
with a different number of feet. A **silhouette** is what a person takes for "the same animal": the built parts' boxes
looked through along `z` (the side) and along `x` (the front) at rest, onto a 24 by 24 grid scaled by the body's longest
extent -- so a body at any size has the same grid, which is the owner's "the same animal at two sizes" -- the side one
standing on its lowest point from the nose, the front one centred across. Two silhouettes are compared **with a one-cell
tolerance**: the share of the filled cells of the two that have no filled cell of the other within one cell of them
(a torso a cell higher or a leg a cell over is the same body; legs where there were none, or half the depth, is not),
side and front averaged, in thousandths (`silhouette_distance`). Exact at the cell centres (a line through each cell and
the three slabs of each box), no float, built once per candidate for the selection.

**The threshold, `MIN_SILHOUETTE` = 150 of 1000**, was set from the dozen the owner looked at. The two worms (rows 7 and 8)
were 2 apart (the same body), the two stick-legged trunks (0 and 1) 92, a thirteen-segment millipede and either worm 41
and 65, the huge spider and the flier 111; after those five the next closest pair of the round-3 dozen was 198. A first
forty bred at 100 still held a stick-legged crawler group at 101, 122, 126 and 142 (four rows of one animal on the sheet,
three to five segments), so **150 is the first threshold above the whole group**. It costs creatures: the same search
keeps 37 and 36 at 100, 32 and 35 at 130, 29 and 31 at 150, 28 and 26 at 170 (Underfall and Great Wood). `tests/generate.rs` holds
it for every pair of every place's table (`no_two_of_a_dozen_are_near_copies...`) and for a search of its own
(`the_dozen_is_chosen_for_variety...`), and that one animal at two sizes is under it and the cast's plans are over it.

### Forty, and what the search found

`habitat::PER_PLACE` is 40. The share caps written for a dozen (three of one way of fighting, four of one size, four of
one way of feeding, five armoured, three of one plan, two balls) are kept at the same share of forty (`search::of_forty`:
10, 13, 13, 17, 10, 7); a flier in a roofed place stays one, since that is about the roof and not a share. **A plausibility
floor of 0.5 is new** (`PLAUSIBLE_FLOOR`): with forty to a place the last picks were bodies whose genes contradict each
other, carried by a high fit and a high read (0.32, 0.49); the dozen's own least was 0.53.

**The committed run keeps 29 in the Underfall and 31 in the Great Wood**, not 40. The search stops when no candidate in
the archive is at once in a cell not yet used, under the share caps, above the floors, at least `MIN_APART` from every
body kept (2.0 of the shape distance) and `MIN_SILHOUETTE` from every silhouette. In an earlier run (threshold 100, before the
plausibility floor, 38 kept in the Underfall), the candidates left standing when it stopped were turned back by cells
already used (249), the shape distance (172), plan caps (134), armour (124), the share caps (89), the score floor (32) and
the silhouette alone (9). More rounds do not help (100,000 found
36 and 38): the archive holds the best of each cell and plan, and the cells that are left hold near-copies of what is kept.
`LEAST_PER_PLACE` is 24, so a re-run that finds a little less is not a failure and one that finds a good deal less is.
The Underfall's kinds are now `world::KINDS` (counted off the table), no longer a dozen.

### What is still weak

- **The silhouette is at rest and from two sides.** A thin-legged centipede at three segments and one at five differ by
  six cells of legs and read as one animal on the sheet (rows 1 and 17 of the Underfall); a trunk is the plan the metric
  is worst at, because its legs are thin and its torso a line.
- **Fewer than forty.** 29 and 31 are what coherent, distinct creatures the vocabulary makes at this threshold; more
  needs more genes (new bodies), not more search.
- The sheets are still boxes at rest, isometric, and a swarm is the one body it is drawn from.

Sheets: [`sheets/sheet_underfall_1.png`](sheets/sheet_underfall_1.png), [`sheets/sheet_underfall_2.png`](sheets/sheet_underfall_2.png),
[`sheets/sheet_wood_1.png`](sheets/sheet_wood_1.png), [`sheets/sheet_wood_2.png`](sheets/sheet_wood_2.png) (twenty to a sheet, five rows of four;
the Underfall's last holds the two stand-ins in orange).

### Standards followed

I followed these principles for this: **D1-D7** (plan, the checks, this report with its numbers and what is weak) and
**D6** (the owner's brief set the count at "about 40", and the count is 29 and 31; that is reported, not hidden).
**L1-L13** and **M1-M6** apply to a place or creature built to be loaded; none is, here (the pool is the next section of
`into-the-world.md`).
