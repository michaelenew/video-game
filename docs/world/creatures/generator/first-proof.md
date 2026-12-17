# The generator, first proof: a dozen creatures for each of two places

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
- `#[ignore]`d with its reason (it runs the whole search, about 25 s in release): the committed `bred.rs` is byte for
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

Sheet: [`sheets/sheet_underfall.png`](sheets/sheet_underfall.png).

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

Sheet: [`sheets/sheet_wood.png`](sheets/sheet_wood.png).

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
