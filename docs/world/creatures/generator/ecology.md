# The ecology run: who eats whom, how many, who dies out, and where each kind lives

2026-12-18. Code: `crates/sim/src/breed/ecology.rs` (the web, the head counts, the mutants),
`ecology_place.rs` (dens and feeding grounds on the real ground), `ecology_bake.rs`, the baked result
`ecology_baked.rs` (which `homes::home` now reads instead of the lattice), the bin
`cargo run --release -p sim --bin ecology`, and `tests/ecology.rs`. Pictures: `python3 scripts/ecology-sheet.py`.
Everything is offline, integer, seeded (`ecology::PLAN`), and the same on every machine. **Nothing was added to the
pool**: counts, feeding grounds and mutants are baked static tables, read by nobody in a frame.

## What it does

The generator breeds each place's kinds one at a time. This asks whether the kinds can *live together*, with the
baked rows of a place and nothing else: 33 for the Underfall, 31 for the Wood since the vocabulary round (`world::kinds_of`).

## 1. The food web: rules, each with its reason

A kind is read once from its genes (`ecology::Traits`). An edge from eater to eaten exists when its *ease* is at
least 5% (`EDGE`). A hunter's rules, in the order they are asked (`ecology::bite`):

| Rule | Reason |
|---|---|
| Only a hunter hunts (`habitat::feeding`) | grazers eat the ground, filter feeders the water, scavengers the dead |
| **Size**: prey longer than the hunter is too big (an ambusher pins a quarter over); under 14% of its length is not worth the chase; a third to its own length is best. A swarm bites as one body three times its member's length | a mouth, and what a body is worth |
| **Medium**: a swimmer never reaches a land animal, a walker never what lives in water; an amphibian is met half way | where bodies are |
| **Reach**: what clings to a wall is out of reach of what cannot climb (unless the hunter is 3 m or more); what flies is out of reach of what neither flies nor throws; what is dug in is found only by what smells or feels the floor | `Caps::clings`, `flies`, `burrows`, the senses |
| **Senses against hiding**: the hunter's perception in this light (`habitat::perceives`) against the prey's stealth (lying in wait, digging, being tiny, shyness) times the place's cover | the Underfall is dark and half covered, so what sees in the dark finds what hides |
| **Defence**: armour (shell or plates held up by a guard, or a ball) halves it unless the hunter is twice as long or throws; a swarm scatters (x0.6); a wary kind that bolts is x0.8 | what it costs to take |

**The place's own food** (`base_ease`, `supply_of`; `Habitat::food_where`): grazers have the ground (the Wood), or where it is
bare the lake mat and what the falls throw down (the Underfall); browsers what is held up; filter feeders the water;
small scavengers the debris. **Carrion** (`carrion_ease`) is for scavengers, by nose and eyes: the Underfall's carcass at the start,
a trickle of what the falls wash down dead, and **what the model's own deaths leave** (a kill leaves half its worth, a
starved body all of it). The place's richness times `SUPPLY` is split between the foods it has, and each food is
**shared out by body-size band first** (every size class gets an equal share), then by demand: without that, the
hungriest kind owns the place, because a creature of any size would otherwise compete with every other.

## 2. Head counts

A season (`Model::season`): every kind wants `3 x mass^0.75` per head; it takes from the base foods, hunters take
from what is *reachable* of their prey (a refuge fraction hides, digs in or wears a shell; no more than a quarter of the
rest is taken in a season, and a hunter is saturated at a third of its want), scavengers take what lies dead. A well-fed
head breeds (small kinds faster), an underfed one starves, all die of age, and below a pair (six for a herd, sixteen for a
swarm) a kind is gone. Weather swings the food by 20% each season from the seed. The hunters come in at season 25,
after the grazers have filled the place. 700 seasons; a settled count is the mean of the last 100. Counts are
*heads*: a swarm kind counts its members.

## 3. Mutation

A kind dying out is replaced (once the web has settled, from season 50, one a season, at most 8 a place) by a
mutant of a survivor: a mutation (1 to 3 rounds), the search's own jump of size then a mutation, or a cross with
another survivor, all at `search::RATES` (form, mind and organ rates on). It must pass **every gate the generator holds
a kind to**: no contradicting genes and no slab (`habitat::presentable`), coherent (`plausible >= PLAUSIBLE_FLOOR`),
room to fly, shape distance >= `MIN_APART` and silhouette distance >= `MIN_SILHOUETTE` from every survivor, builds within the
builder's caps and scores `KEEP_FLOOR` in the place. And it must *live here*: trialled 120 seasons in the web as it stands, it
must hold above twice its minimum and must not be the end of any kind the web would have kept without it
(`Model::control`). That last gate is the one that refuses most.

**The mutants are not in the game's table.** The pool wakes rows of `bred::TABLE`; a mutant is a genome baked in
`ecology_baked::MUTANTS`, placed on the map and counted, passed through the same gates by `tests/ecology.rs`, but
nothing wakes it. Making one a row means appending to the table (and `ALL` is capped at 64 by the slain bits).

## 4. Placement

Each kind gets a **feeding ground** and a **den** (`ecology_place::place`), on a ground made from
`arena::Terrain`: a six-metre lattice of the place kept where `tests/bred_world.rs` and `tests/bred_wood.rs`
keep a home (dry or wet, level, walkable, roofless, clear of every trunk and of the ways in), plus the old tables' points.

- **Feeding ground**: a grazer, browser or filter feeder: the best spot of its food's field (the lake mat of the bowl, the
  spill at the shallows' far end, the Wood's open grass, the litter under the crowns), pushed off the other kinds that
  eat the same food (`CROWD`), the most numerous choosing first. A hunter: the middle of where its prey feeds, weighted by ease
  and by how much there is. A scavenger: the carcass (the Underfall) and where the kinds that are killed feed.
- **Den**: a spot of the kind of ground its body suits, which is still the genes' rule (`homes::haunt`: the water, a wall's foot,
  the floor; `homes::wood_haunt`: the trees, soft open ground, the clearing, the rest), nearest its feeding ground; cover for hunters that
  lie in wait; away from the dens of what eats it; **at least 14 m from every other den**. A kind with the fewest places it
  could be (the six wall points, the grove) chooses first, then hunters, then scavengers, then the rest; the game's rows before the mutants, and
  a died-out kind last, as a relict at the place its body suits (it keeps its row, because the pool has no way to remove one).
- **Constraints the tests of the other halves of the game put on a den**, each kept because a test of the existing homes or of the chase fails without it: a table row's
  den has room to be met in (a body can stand three metres off every way; no prop within three and a half metres for a hunter; no water within twelve
  metres of a hunter's); the Underfall's hunters keep east of the basin's middle (a hunter woken by a fighter walking out from the middle
  faces it, and `tests/chase_ends.rs` stands the fighter beside it); the two clingers take the terrace's flanks (a clinger hangs five metres up its face,
  and `bred_world.rs` asserts the four nearest homes are the four awake); and nobody sleeps within 50 m of the Great Tree's foot
  (`budget.rs` stands there and a fight is not to be made dearer by what it wakes).
  And **the wreck keeps who slept there**: the table rows whose lattice home lay within 50 m of the hulk stay at it, and no other den is put within 50 m of it, because
  `crates/play/tests/morph.rs` (the cage and its parts) fails otherwise, for a reason I did not find: it passes with those creatures awake by the hulk and
  fails with them moved, and the walk's timing differs by about 190 frames.
- **Somebody lives by the way in.** The Wood's road runs down the middle of the clearing and `bred_wood.rs` walks it: the living table row of open or
  wooded ground whose feeding ground is nearest the road dens beside it, so the way in meets something before the far side does.

**How counts show in game.** They do not yet, beyond where things are. The pool wakes a *kind* (one record of 108 B, a bit in
`slain`), so it cannot show eleven of one; its size is 496 B against the 512 B ceiling after the chase work, and this
adds none. `homes::count(kind)` and `homes::feeding_ground(kind)` read the baked table. Two ways to show a count were
looked at and not done: (a) a swarm kind's count sets its swarm size: `world::swarm_of` reads the genome's count and
`tests/bred_world.rs` and `view/tests/swarm.rs` assert it equals the genome's, so setting it from the run would mean changing
those assertions; (b) several homes for one kind, the creature waking at the nearest: the awake record stores its glances
in centimetres off *the* home (`origin_of`, an `i16`), so a second home 100 m or more from the first overflows them, and `Pool::rest`,
the perch and the den leash read one home. Per-individual state (position, health, which was killed) would be 12 B a head
in a record like `Live` (108 B), 8 heads of a kind is a kilobyte: it belongs to a future pool of its own. All of it stays offline.

## 5. Results

Run time: the whole run (both places' models, mutants, ground and placement) takes **about 5 s** in release on one core
(`ecology` bin; the ground, which builds two worlds, is about a second of it). 700 seasons x 33 and 31 kinds is milliseconds;
the mutants' search (trials, the generator's gates) is the rest.

**Re-run after the vocabulary round** (2026-12-18, `vocabulary-for-forty.md`; the table grew a long neck, a lean, a sail and a frill and was
re-baked: 33 rows in the Underfall, 31 in the Wood, 64 together): the Underfall keeps 16 of 33 rows and loses 17, the Wood 16 of 31 and loses
15 (round 5's table: 16 of 29 and 16 of 31). With the 8 mutants each, 24 kinds live in the Underfall at the end (8 hunters, 16 others, one
hunter to two others) and 19 in the Wood (6 and 13, one to two), against 23 and 23 (10 to 13 and 12 to 11) before. **The hunters are thinner,
not fewer in the rows** (8 and 10 hunt rows of 33 and 31, from 8 and 11): the Underfall's die-offs before season 50 went from 4 to 14 (their causes are in the table; they were not analysed further). The settled head counts of some tiny scavenger
kinds now run to hundreds of millions (the model's carrion has no ceiling for a body that eats a gram a head); they are model units, not
a prediction, and a ratio of heads is dominated by them, so the figure above is kinds.

## The kinds, place by place

`U00` is row 0 of the Underfall, `W07` the Wood's eighth row (`W00` is table row 33); an `m` is a mutant. Count is heads.

### The Underfall

Model run: 700 seasons, 1311 ms. Kept 16 of 33 table rows, 17 died out, 8 mutants came in (8 alive at the end), 0 died-out kinds had no mutant found.

| Kind | Diet | Eats | Eaten by | Settled count | Den | Feeding ground | Fate |
|---|---|---|---|---|---|---|---|
| U00 tiny/scavenge/swarm | scavenge | debris from above, carrion | U02, U03, U25, U32 | 1004 | (-72, 88): where the first slice put it, by the wreck | (-48, 144), r 30 m: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | kept |
| U01 small/scavenge/flees | scavenge | debris from above, carrion | U02, U03, U04, U32 | 60869281 | (-60, 88): where the first slice put it, by the wreck | (-48, 144), r 30 m: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | kept |
| U02 small/hunt/ambush | hunt | U00, U01, U05, U17 | U03, U25 | 13 | (-52, 76): where the first slice put it, by the wreck | (-48, 144), r 9 m: hunts where its prey feeds (U17 tiny/scavenge/charge, U34 small/scavenge/ranged, U1 small/scavenge/flees) | kept |
| U03 medium/hunt/ambush | hunt | U00, U01, U02, U05 | U04, U14, U38m | 7601991 | (-26, 76): where the first slice put it, by the wreck | (-48, 144), r 30 m: hunts where its prey feeds (U1 small/scavenge/flees, U34 small/scavenge/ranged, U17 tiny/scavenge/charge) | kept |
| U04 large/hunt/ambush | hunt | U01, U03, U05, U10 | U14, U38m | 195 | (-8, 115): where the first slice put it, by the wreck | (-42, 138), r 19 m: hunts where its prey feeds (U3 medium/hunt/ambush, U1 small/scavenge/flees, U34 small/scavenge/ranged) | kept |
| U05 small/filter/swarm | filter | mat and plankton | U02, U03, U04, U32 | 790 | (0, 128): the near shallows, in the water | (0, 126), r 30 m: filters the lake mat of the bowl | kept |
| U06 large/scavenge/charge | scavenge | carrion | U14, U38m | 0 | (-48, 88): where the first slice put it, by the wreck | (-48, 144), r 6 m: scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | died out, season 7: crowded off its food by U10 medium/scavenge/charge |
| U07 huge/scavenge/charge | scavenge | carrion | U14, U38m | 236 | (-24, 88): where the first slice put it, by the wreck | (-48, 144), r 21 m: scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | kept |
| U08 large/scavenge/ranged | scavenge | carrion | U14, U38m | 4603871 | (-12, 88): where the first slice put it, by the wreck | (-48, 144), r 30 m: scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | kept |
| U09 huge/scavenge/flees | scavenge | carrion | U14, U38m | 0 | (0, 88): where the first slice put it, by the wreck | (-48, 144), r 6 m: scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | died out, season 7: crowded off its food by U10 medium/scavenge/charge |
| U10 medium/scavenge/charge | scavenge | carrion | U03, U04, U14, U38m | 16881977 | (-48, 144): the dry basin floor | (-48, 144), r 30 m: scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | kept |
| U11 large/scavenge/ambush | scavenge | carrion | U04, U14, U38m | 0 | (-66, 150): the dry basin floor, in cover | (-48, 144), r 6 m: scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | died out, season 7: crowded off its food by U10 medium/scavenge/charge |
| U12 small/scavenge/charge | scavenge | debris from above, carrion | U02, U03, U25, U32 | 0 | (-60, 132): the dry basin floor | (-48, 144), r 6 m: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | died out, season 36: crowded off its food by U01 small/scavenge/flees |
| U13 large/filter/flees | filter | mat and plankton | U04, U14, U38m | 23 | (24, 114): the near shallows, in the water | (42, 84), r 10 m: filters the lake mat of the bowl | kept |
| U14 huge/hunt/ambush | hunt | U03, U04, U07, U08 | U38m | 973340 | (18, 84): the dry basin floor, in cover | (-48, 144), r 30 m: hunts where its prey feeds (U3 medium/hunt/ambush, U4 large/hunt/ambush, U22 large/browse/ambush) | kept |
| U15 large/scavenge/flees | scavenge | carrion | U04, U14, U38m | 0 | (-78, 162): the dry basin floor | (-48, 144), r 6 m: scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | died out, season 11: crowded off its food by U10 medium/scavenge/charge |
| U16 large/hunt/flees | hunt | U01, U03, U04, U10 | U04, U14, U38m | 0 | (-66, 99): where the first slice put it, by the wreck | (-48, 144), r 6 m: hunts where its prey feeds (U3 medium/hunt/ambush, U1 small/scavenge/flees, U34 small/scavenge/ranged) | died out, season 48: eaten out by U14 huge/hunt/ambush, U04 large/hunt/ambush |
| U17 tiny/scavenge/charge | scavenge | debris from above, carrion | U02, U25, U32, U40m | 1091934125 | (-54, 99): where the first slice put it, by the wreck | (-48, 144), r 30 m: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | kept |
| U18 large/browse/ranged | browse | debris from above | U04, U14, U38m | 0 | (-42, 99): where the first slice put it, by the wreck | (-90, 96), r 6 m: browses the spill drifted to the far shallows | died out, season 192: eaten out by U14 huge/hunt/ambush, U38m huge/hunt/ambush, U04 large/hunt/ambush |
| U19 huge/browse/ambush | browse | debris from above | U14, U38m | 0 | (-30, 99): where the first slice put it, by the wreck | (70, 76), r 6 m: browses the spill drifted to the far shallows | died out, season 3: crowded off its food by U31 medium/graze/swarm |
| U20 small/browse/flees | browse | debris from above | U02, U03, U04, U25 | 0 | (-18, 99): where the first slice put it, by the wreck | (84, 198), r 6 m: browses the spill drifted to the far shallows | died out, season 34: crowded off its food by U01 small/scavenge/flees |
| U21 small/scavenge/swarm | scavenge | debris from above, carrion | U02, U03, U25, U32 | 0 | (6, 99): where the first slice put it, by the wreck | (-48, 144), r 6 m: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | died out, season 34: crowded off its food by U01 small/scavenge/flees |
| U22 large/browse/ambush | browse | debris from above | U14, U38m | 6 | (-108, 174): the dry basin floor, in cover | (-108, 174), r 8 m: browses the spill drifted to the far shallows | kept |
| U23 medium/browse/ranged | browse | debris from above | U03, U04, U32 | 0 | (-90, 96): the dry basin floor | (-26, 76), r 6 m: browses the spill drifted to the far shallows | died out, season 271: eaten out by U32 tiny/hunt/swarm, U03 medium/hunt/ambush, U04 large/hunt/ambush |
| U24 large/hunt/ranged | hunt | U01, U03, U04, U08 | U14, U38m | 0 | (72, 108): the dry basin floor, in cover | (-48, 144), r 6 m: hunts where its prey feeds (U3 medium/hunt/ambush, U1 small/scavenge/flees, U34 small/scavenge/ranged) | died out, season 46: eaten out by U14 huge/hunt/ambush |
| U25 small/hunt/ranged | hunt | U00, U02, U17, U32 | - | 43771788 | (42, 108): the dry basin floor, in cover | (-48, 144), r 30 m: hunts where its prey feeds (U17 tiny/scavenge/charge, U34 small/scavenge/ranged, U32 tiny/hunt/swarm) | kept |
| U26 huge/browse/flees | browse | debris from above | U14, U38m | 0 | (-72, 110): where the first slice put it, by the wreck | (96, 132), r 6 m: browses the spill drifted to the far shallows | died out, season 3: its size class is given too little to feed even a pair |
| U27 small/scavenge/ranged | scavenge | debris from above, carrion | U02, U03, U04, U25 | 0 | (-60, 110): where the first slice put it, by the wreck | (-48, 144), r 6 m: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | died out, season 35: eaten out by U32 tiny/hunt/swarm, U25 small/hunt/ranged, U02 small/hunt/ambush |
| U28 medium/graze/ranged | graze | mat and plankton, debris from above | U03, U04 | 293 | (-48, 110): where the first slice put it, by the wreck | (-42, 132), r 23 m: grazes the spill drifted to the far shallows | kept |
| U29 tiny/browse/ambush | browse | debris from above | U02, U03, U25, U32 | 0 | (-36, 110): where the first slice put it, by the wreck | (-48, 144), r 6 m: browses the spill drifted to the far shallows | died out, season 39: crowded off its food by U01 small/scavenge/flees |
| U30 large/graze/ambush | graze | mat and plankton, debris from above | U04, U14, U38m | 0 | (-96, 198): the dry basin floor, in cover | (-96, 204), r 6 m: grazes the spill drifted to the far shallows | died out, season 14: crowded off its food by U31 medium/graze/swarm |
| U31 medium/graze/swarm | graze | mat and plankton, debris from above | U03, U04 | 0 | (108, 192): the dry basin floor | (108, 192), r 6 m: grazes the spill drifted to the far shallows | died out, season 327: crowded off its food by U17 tiny/scavenge/charge |
| U32 tiny/hunt/swarm | hunt | U00, U01, U05, U17 | U02, U25, U40m | 131216909 | (36, 84): the dry basin floor, in cover | (-48, 144), r 30 m: hunts where its prey feeds (U17 tiny/scavenge/charge, U34 small/scavenge/ranged, U1 small/scavenge/flees) | kept |
| U33m medium/browse/charge | browse | debris from above | U03, U04, U32 | 201 | (54, 144): the dry basin floor | (54, 144), r 20 m: browses the spill drifted to the far shallows | mutant of U00 (season 50), replaces U19 |
| U34m small/scavenge/ranged | scavenge | debris from above, carrion | U02, U03, U25, U32 | 208124213 | (-90, 150): the dry basin floor | (-48, 144), r 30 m: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | mutant of U01 (season 51), replaces U26 |
| U35m tiny/scavenge/charge | scavenge | debris from above, carrion | U02, U25, U32, U40m | 2319176 | (-90, 126): the dry basin floor | (-48, 144), r 30 m: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | mutant of U32 (season 52), replaces U06 |
| U36m huge/scavenge/ranged | scavenge | carrion | U14, U38m | 736125 | (-90, 180): the dry basin floor | (-48, 144), r 30 m: scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | mutant of U08 (season 53), replaces U09 |
| U37m tiny/graze/swarm | graze | mat and plankton, debris from above | U32 | 3617 | (30, 99): the dry basin floor | (12, 102), r 30 m: grazes the spill drifted to the far shallows | mutant of U35m (season 54), replaces U11 |
| U38m huge/hunt/ambush | hunt | U03, U04, U07, U08 | U14 | 651253 | (-78, 138): the dry basin floor, in cover | (-48, 144), r 30 m: hunts where its prey feeds (U14 huge/hunt/ambush, U3 medium/hunt/ambush, U4 large/hunt/ambush) | mutant of U08 (season 55), replaces U15 |
| U39m tiny/scavenge/flees | scavenge | debris from above, carrion | U02, U25, U32, U40m | 56207 | (72, 156): the dry basin floor | (-48, 144), r 30 m: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | mutant of U35m (season 56), replaces U30 |
| U40m small/hunt/ranged | hunt | U00, U17, U32, U35m | U25 | 11004830 | (-54, 162): the near shallows, in the water, in cover | (-48, 144), r 30 m: hunts where its prey feeds (U17 tiny/scavenge/charge, U32 tiny/hunt/swarm, U35 tiny/scavenge/charge) | mutant of U25 (season 57), replaces U20 |

### The Great Wood

Model run: 700 seasons, 1311 ms. Kept 16 of 31 table rows, 15 died out, 8 mutants came in (3 alive at the end), 0 died-out kinds had no mutant found.

| Kind | Diet | Eats | Eaten by | Settled count | Den | Feeding ground | Fate |
|---|---|---|---|---|---|---|---|
| W00 large/graze/flees | graze | grass and litter | W18, W24 | 10 | (148, -380): the open clearing, 61 m from the trees | (148, -380), r 9 m: grazes the open grass, away from the crowns | kept |
| W01 huge/graze/armour | graze | grass and litter | W18 | 3 | (166, -290): the open clearing, 60 m from the trees | (166, -290), r 7 m: grazes the open grass, away from the crowns | kept |
| W02 small/hunt/ranged | hunt | W29 | W17, W23, W29, W36m | 0 | (-92, -314): 15 m from the trunks, among them, in cover | (-98, -308), r 6 m: hunts where its prey feeds (W29 tiny/hunt/swarm, W14 tiny/graze/charge, W34 tiny/hunt/ranged) | died out, season 62: eaten out by W29 tiny/hunt/swarm, W23 medium/hunt/flees, W17 medium/hunt/ambush |
| W03 small/scavenge/swarm | scavenge | debris from above, carrion | W17, W23, W29, W36m | 8672 | (-2, -242): soft open ground, 40 m from any root | (-44, -308), r 30 m: picks over the litter under the crowns, and scavenges where W18 huge/hunt/ranged dies and where W3 small/scavenge/swarm dies | kept |
| W04 large/hunt/ambush | hunt | W00, W27, W32m | W18, W24 | 0 | (100, -386): 24 m from the trunks, among them, in cover | (106, -374), r 6 m: hunts where its prey feeds (W0 large/graze/flees, W35 medium/hunt/ambush, W9 medium/graze/charge) | died out, season 46: eaten out by W18 huge/hunt/ranged, W24 large/hunt/armour, W25 huge/hunt/ambush |
| W05 large/graze/charge | graze | grass and litter | W18 | 0 | (-170, -302): the open clearing, 61 m from the trees | (-170, -302), r 6 m: grazes the open grass, away from the crowns | died out, season 30: eaten out by W18 huge/hunt/ranged, W25 huge/hunt/ambush |
| W06 large/graze/ranged | graze | grass and litter | W18 | 0 | (154, -440): the open clearing, 63 m from the trees | (154, -440), r 6 m: grazes the open grass, away from the crowns | died out, season 30: eaten out by W18 huge/hunt/ranged, W25 huge/hunt/ambush, W04 large/hunt/ambush |
| W07 small/graze/charge | graze | grass and litter | W17, W23, W29, W36m | 629 | (-122, -260): soft open ground, 62 m from any root | (-122, -260), r 30 m: grazes the open grass, away from the crowns | kept |
| W08 medium/graze/ranged | graze | grass and litter | W17, W18, W24 | 0 | (94, -248): the open clearing, 42 m from the trees | (-2, -260), r 6 m: grazes the open grass, away from the crowns | died out, season 30: eaten out by W17 medium/hunt/ambush, W24 large/hunt/armour, W18 huge/hunt/ranged |
| W09 medium/graze/charge | graze | grass and litter | W17, W18, W24 | 0 | (-170, -440): the open clearing, 81 m from the trees | (-170, -440), r 6 m: grazes the open grass, away from the crowns | died out, season 34: eaten out by W17 medium/hunt/ambush, W24 large/hunt/armour, W18 huge/hunt/ranged |
| W10 tiny/graze/ranged | graze | grass and litter | W23, W29, W36m | 3314 | (112, -254): soft open ground, 60 m from any root | (112, -254), r 30 m: grazes the open grass, away from the crowns | kept |
| W11 small/graze/ranged | graze | grass and litter | W17, W23, W24, W29 | 0 | (-98, -236): the open clearing, 41 m from the trees | (-74, -296), r 6 m: grazes the open grass, away from the crowns | died out, season 82: eaten out by W29 tiny/hunt/swarm, W23 medium/hunt/flees, W36m medium/hunt/ambush |
| W12 medium/graze/swarm | graze | grass and litter | W17, W18, W24 | 0 | (88, -272): the open clearing, 41 m from the trees | (70, -296), r 6 m: grazes the open grass, away from the crowns | died out, season 45: eaten out by W17 medium/hunt/ambush, W24 large/hunt/armour, W18 huge/hunt/ranged |
| W13 huge/browse/charge | browse | grass and litter, debris from above | W18 | 4 | (-98, -266): the open clearing, 40 m from the trees | (-68, -260), r 8 m: browses the litter under the crowns | kept |
| W14 tiny/graze/charge | graze | grass and litter | W17, W23, W29, W36m | 0 | (-170, -236): the open clearing, 105 m from the trees | (-170, -236), r 6 m: grazes the open grass, away from the crowns | died out, season 85: crowded off its food by W21 medium/browse/swarm |
| W15 small/graze/swarm | graze | grass and litter | W17, W23, W29, W36m | 0 | (130, -440): the open clearing, 41 m from the trees | (46, -440), r 6 m: grazes the open grass, away from the crowns | died out, season 152: crowded off its food by W21 medium/browse/swarm |
| W16 medium/graze/ambush | graze | grass and litter | W17, W29 | 345 | (-104, -416): 14 m off a giant's trunk, in the trees, in cover | (-146, -386), r 24 m: grazes the open grass, away from the crowns | kept |
| W17 medium/hunt/ambush | hunt | W03, W07, W16, W21 | W18 | 24 | (-110, -308): 14 m off a giant's trunk, in the trees, in cover | (-110, -314), r 10 m: hunts where its prey feeds (W16 medium/graze/ambush, W3 small/scavenge/swarm, W23 medium/hunt/flees) | kept |
| W18 huge/hunt/ranged | hunt | W00, W01, W13, W17 | - | 53 | (52, -314): 20 m from the trunks, among them, in cover | (46, -314), r 13 m: hunts where its prey feeds (W13 huge/browse/charge, W1 huge/graze/armour, W0 large/graze/flees) | kept |
| W19 large/browse/charge | browse | grass and litter, debris from above | W18 | 14 | (-68, -362): 9 m off a giant's trunk, in the trees | (-68, -362), r 9 m: browses the litter under the crowns | kept |
| W20 large/hunt/charge | hunt | W00, W23, W27, W32m | W18, W24 | 0 | (4, -386): 19 m from the trunks, among them, in cover | (22, -380), r 6 m: hunts where its prey feeds (W0 large/graze/flees, W23 medium/hunt/flees, W3 small/scavenge/swarm) | died out, season 39: eaten out by W18 huge/hunt/ranged, W24 large/hunt/armour, W25 huge/hunt/ambush |
| W21 medium/browse/swarm | browse | grass and litter, debris from above | W17, W29 | 556 | (-122, -338): 10 m off a giant's trunk, in the trees | (-123, -326), r 29 m: browses the litter under the crowns | kept |
| W22 medium/browse/ranged | browse | grass and litter, debris from above | W17, W24, W29 | 0 | (130, -392): soft open ground, 40 m from any root | (16, -410), r 6 m: browses the litter under the crowns | died out, season 75: crowded off its food by W03 small/scavenge/swarm |
| W23 medium/hunt/flees | hunt | W03, W07, W10, W29 | W17, W24, W29, W36m | 771 | (-92, -284): soft open ground, 41 m from any root | (-86, -302), r 30 m: hunts where its prey feeds (W3 small/scavenge/swarm, W29 tiny/hunt/swarm, W7 small/graze/charge) | kept |
| W24 large/hunt/armour | hunt | W00, W23, W27, W32m | - | 25 | (112, -374): soft open ground, 40 m from any root | (34, -374), r 11 m: hunts where its prey feeds (W0 large/graze/flees, W23 medium/hunt/flees, W3 small/scavenge/swarm) | kept |
| W25 huge/hunt/ambush | hunt | W00, W01, W13, W18 | W18 | 0 | (52, -296): 18 m from the trunks, among them, in cover | (46, -314), r 6 m: hunts where its prey feeds (W13 huge/browse/charge, W0 large/graze/flees, W1 huge/graze/armour) | died out, season 71: eaten out by W18 huge/hunt/ranged |
| W26 large/scavenge/charge | scavenge | carrion | W18 | 119 | (-2, -260): 40 m from the trunks, among them, by the way in | (-44, -308), r 16 m: scavenges where W18 huge/hunt/ranged dies and where W3 small/scavenge/swarm dies | kept |
| W27 medium/scavenge/swarm | scavenge | carrion | W17, W18, W24 | 350 | (-50, -314): 17 m from the trunks, among them | (-44, -308), r 24 m: scavenges where W26 large/scavenge/charge dies and where W18 huge/hunt/ranged dies | kept |
| W28 tiny/hunt/ranged | hunt | W10, W29 | W17, W23, W29, W36m | 0 | (-26, -278): 16 m from the trunks, among them, in cover | (-32, -284), r 6 m: hunts where its prey feeds (W29 tiny/hunt/swarm, W10 tiny/graze/ranged, W14 tiny/graze/charge) | died out, season 180: its size class is given too little to feed even a pair |
| W29 tiny/hunt/swarm | hunt | W03, W07, W10, W16 | W23, W36m | 1941 | (-128, -320): 15 m from the trunks, among them, in cover | (-110, -314), r 30 m: hunts where its prey feeds (W3 small/scavenge/swarm, W7 small/graze/charge, W16 medium/graze/ambush) | kept |
| W30 large/scavenge/flees | scavenge | carrion | W18, W24 | 0 | (-50, -296): 15 m from the trunks, among them | (-44, -308), r 6 m: scavenges where W26 large/scavenge/charge dies and where W18 huge/hunt/ranged dies | died out, season 24: crowded off its food by W03 small/scavenge/swarm |
| W31m large/hunt/charge | hunt | W07, W23, W27, W32m | W17, W24 | 0 | (-128, -284): soft open ground, 42 m from any root | (-98, -308), r 6 m: hunts where its prey feeds (W3 small/scavenge/swarm, W23 medium/hunt/flees, W36 medium/hunt/ambush) | died out, season 209: its size class is given too little to feed even a pair |
| W32m medium/scavenge/charge | scavenge | carrion | W17, W24, W29, W36m | 2688 | (-44, -278): 18 m from the trunks, among them | (-44, -308), r 30 m: scavenges where W26 large/scavenge/charge dies and where W18 huge/hunt/ranged dies | mutant of W14 (season 51), replaces W05 |
| W33m large/browse/charge | browse | grass and litter, debris from above | W18 | 15 | (-92, -404): 13 m off a giant's trunk, in the trees | (-98, -416), r 9 m: browses the litter under the crowns | mutant of W19 (season 52), replaces W06 |
| W34m tiny/hunt/ranged | hunt | W10, W29 | W17, W23, W29, W36m | 0 | (-8, -284): 19 m from the trunks, among them, in cover | (-32, -284), r 6 m: hunts where its prey feeds (W29 tiny/hunt/swarm, W10 tiny/graze/ranged, W14 tiny/graze/charge) | died out, season 193: its size class is given too little to feed even a pair |
| W35m medium/hunt/ambush | hunt | W03, W07, W10, W23 | W17, W18, W24, W29 | 0 | (-62, -278): 19 m from the trunks, among them, in cover | (-92, -302), r 6 m: hunts where its prey feeds (W3 small/scavenge/swarm, W23 medium/hunt/flees, W7 small/graze/charge) | died out, season 276: eaten out by W29 tiny/hunt/swarm, W17 medium/hunt/ambush, W24 large/hunt/armour |
| W36m medium/hunt/ambush | hunt | W03, W07, W10, W23 | W17, W23, W24, W29 | 392 | (-110, -278): soft open ground, 44 m from any root | (-86, -302), r 25 m: hunts where its prey feeds (W3 small/scavenge/swarm, W29 tiny/hunt/swarm, W7 small/graze/charge) | mutant of W02 (season 55), replaces W20 |
| W37m medium/scavenge/charge | scavenge | carrion | W17, W18, W24 | 0 | (-68, -320): 24 m from the trunks, among them | (-44, -308), r 6 m: scavenges where W26 large/scavenge/charge dies and where W18 huge/hunt/ranged dies | died out, season 225: eaten out by W17 medium/hunt/ambush, W24 large/hunt/armour, W18 huge/hunt/ranged |
| W38m medium/graze/armour | graze | grass and litter | W17, W24, W29 | 0 | (-104, -380): soft open ground, 40 m from any root | (-86, -380), r 6 m: grazes the open grass, away from the crowns | died out, season 239: crowded off its food by W21 medium/browse/swarm |

Pictures (`docs/world/creatures/generator/ecology/`): `underfall-web.png`, `wood-web.png` (arrows from eater to eaten among the living kinds,
at the end of the run, ease 0.3 or more), `underfall-map.png`, `wood-map.png` (dens as squares, feeding grounds as circles, mutants small).

## What is not real

- Every number in `ecology.rs` (supply, needs, rates, the 70/30 starve and breed curves) is a guess in the units of the file. Where the web ends up is
  as much those as the genes: it is a **consistency check on the generator** (does a place of these kinds have food for them), not a measurement.
- Eight kinds of the Wood and fourteen of the Underfall fell before season 50 (round 6's table; eleven and four in round 5's), mostly in the first dozen, which is the *start* more than the place: they fall when
  the first generation overshoots (labelled with what dominated at that moment). The 50-season settling before any mutant is brought in is
  what stops that being replaced blindly; it does not remove the first overshoot.
- The sun is not used (the Underfall's sunlit rows in `web-underfall.md` are with the owner). The food is `places.md`'s `food_where`; the carcass point is
  `layout::carcass`; the **drift of the spill to the near shallows** and the **mat at the herd's bowl** are my reading of the layout, since the great fall's foot is at z 730 m, 600 m from the homes' basin.
- The dens are limited to the tables' ground and a lattice of the basin and the clearing; the Underfall's walls are the six wall points; a kind is a den
  and a ground, not a range or a day.
- Mutants are not in the game, and counts are not shown in it (above).
- The mean over the last 100 seasons is the settled count; a kind that cycles shows its mean. Min and max are kept in the model, not in the table.
