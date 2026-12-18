# The ecology run: who eats whom, how many, who dies out, and where each kind lives

2026-12-18. Code: `crates/sim/src/breed/ecology.rs` (the web, the head counts, the mutants),
`ecology_place.rs` (dens and feeding grounds on the real ground), `ecology_bake.rs`, the baked result
`ecology_baked.rs` (which `homes::home` now reads instead of the lattice), the bin
`cargo run --release -p sim --bin ecology`, and `tests/ecology.rs`. Pictures: `python3 scripts/ecology-sheet.py`.
Everything is offline, integer, seeded (`ecology::PLAN`), and the same on every machine. **Nothing was added to the
pool**: counts, feeding grounds and mutants are baked static tables, read by nobody in a frame.

## What it does

The generator breeds each place's kinds one at a time. This asks whether the kinds can *live together*, with the
baked rows of a place and nothing else: 29 for the Underfall, 31 for the Wood (`world::kinds_of`).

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
(`ecology` bin; the ground, which builds two worlds, is about a second of it). 700 seasons x 29 and 31 kinds is milliseconds;
the mutants' search (trials, the generator's gates) is the rest.

## The kinds, place by place

`U00` is row 0 of the Underfall, `W07` the Wood's eighth row (`W00` is table row 29); an `m` is a mutant. Count is heads.

### The Underfall

Model run: 700 seasons, 2338 ms. Kept 16 of 29 table rows, 13 died out, 8 mutants came in (7 alive at the end), 0 died-out kinds had no mutant found.

| Kind | Diet | Eats | Eaten by | Settled count | Den | Feeding ground | Fate |
|---|---|---|---|---|---|---|---|
| U00 tiny/scavenge/swarm | scavenge | debris from above, carrion | U02, U12, U15, U30m | 0 | (-72, 88): where the first slice put it, by the wreck | (-42, 132), r 6 m: picks over the spill drifted to the far shallows, and scavenges the carcass and where U13 huge/hunt/armour dies and where U1 small/scavenge/flees dies | died out, season 460: eaten out by U15 tiny/hunt/ambush, U31m medium/hunt/ambush, U02 small/hunt/ambush |
| U01 small/scavenge/flees | scavenge | debris from above, carrion | U02, U03, U31m, U36m | 3902 | (-60, 88): where the first slice put it, by the wreck | (-42, 132), r 30 m: picks over the spill drifted to the far shallows, and scavenges the carcass and where U13 huge/hunt/armour dies and where U1 small/scavenge/flees dies | kept |
| U02 small/hunt/ambush | hunt | U01, U05, U12, U15 | U03, U36m | 156 | (-52, 76): where the first slice put it, by the wreck | (-48, 144), r 18 m: hunts where its prey feeds (U1 small/scavenge/flees, U35 tiny/scavenge/swarm, U5 small/filter/swarm) | kept |
| U03 medium/hunt/ambush | hunt | U01, U02, U05, U12 | U16, U29m | 95 | (-26, 76): where the first slice put it, by the wreck | (-48, 144), r 15 m: hunts where its prey feeds (U1 small/scavenge/flees, U36 medium/hunt/ranged, U31 medium/hunt/ambush) | kept |
| U04 large/hunt/ambush | hunt | U01, U05, U12, U14 | U13, U16, U29m | 0 | (-8, 115): where the first slice put it, by the wreck | (-12, 132), r 6 m: hunts where its prey feeds (U14 large/filter/charge, U21 large/browse/ambush, U36 medium/hunt/ranged) | died out, season 282: eaten out by U29m huge/hunt/ranged, U13 huge/hunt/armour, U16 huge/hunt/ambush |
| U05 small/filter/swarm | filter | mat and plankton | U02, U03, U31m, U36m | 629 | (0, 128): the near shallows, in the water | (0, 126), r 30 m: filters the lake mat of the bowl | kept |
| U06 large/scavenge/armour | scavenge | carrion | U13, U16, U29m | 0 | (-48, 88): where the first slice put it, by the wreck | (-42, 132), r 6 m: scavenges the carcass and where U13 huge/hunt/armour dies and where U1 small/scavenge/flees dies | died out, season 11: crowded off its food by U01 small/scavenge/flees |
| U07 huge/scavenge/charge | scavenge | carrion | U13, U16 | 15 | (-24, 88): where the first slice put it, by the wreck | (-42, 132), r 9 m: scavenges the carcass and where U13 huge/hunt/armour dies and where U1 small/scavenge/flees dies | kept |
| U08 medium/scavenge/charge | scavenge | carrion | U03, U16, U29m, U31m | 0 | (-12, 88): where the first slice put it, by the wreck | (-42, 132), r 6 m: scavenges the carcass and where U13 huge/hunt/armour dies and where U7 huge/scavenge/charge dies | died out, season 110: eaten out by U31m medium/hunt/ambush, U03 medium/hunt/ambush, U36m medium/hunt/ranged |
| U09 large/scavenge/ranged | scavenge | carrion | U13, U16, U29m | 0 | (0, 88): where the first slice put it, by the wreck | (-42, 132), r 6 m: scavenges the carcass and where U13 huge/hunt/armour dies and where U7 huge/scavenge/charge dies | died out, season 11: crowded off its food by U01 small/scavenge/flees |
| U10 large/scavenge/charge | scavenge | carrion | U29m | 187 | (-42, 132): the dry basin floor | (-42, 132), r 19 m: scavenges the carcass and where U13 huge/hunt/armour dies and where U7 huge/scavenge/charge dies | kept |
| U11 medium/scavenge/ranged | scavenge | carrion | U03, U16, U29m, U36m | 0 | (-54, 143): the dry basin floor | (-42, 132), r 6 m: scavenges the carcass and where U13 huge/hunt/armour dies and where U10 large/scavenge/charge dies | died out, season 73: eaten out by U03 medium/hunt/ambush, U04 large/hunt/ambush, U33m medium/hunt/armour |
| U12 small/hunt/charge | hunt | U15, U30m, U35m | U02, U03, U31m, U36m | 38 | (42, 108): the dry basin floor, in cover | (-48, 144), r 12 m: hunts where its prey feeds (U35 tiny/scavenge/swarm, U15 tiny/hunt/ambush, U30 small/hunt/armour) | kept |
| U13 huge/hunt/armour | hunt | U07, U14, U16, U17 | - | 8 | (18, 84): the dry basin floor, in cover | (12, 102), r 8 m: hunts where its prey feeds (U29 huge/hunt/ranged, U21 large/browse/ambush, U16 huge/hunt/ambush) | kept |
| U14 large/filter/charge | filter | mat and plankton | U13, U16, U29m | 34 | (36, 126): the near shallows, in the water | (42, 84), r 11 m: filters the lake mat of the bowl | kept |
| U15 tiny/hunt/ambush | hunt | U35m | U02, U03, U12, U30m | 486 | (36, 84): the dry basin floor, in cover | (-48, 144), r 28 m: hunts where its prey feeds (U35 tiny/scavenge/swarm, U27 tiny/graze/ranged, U0 tiny/scavenge/swarm) | kept |
| U16 huge/hunt/ambush | hunt | U03, U07, U14, U21 | U13 | 5 | (-66, 99): where the first slice put it, by the wreck | (-42, 132), r 8 m: hunts where its prey feeds (U29 huge/hunt/ranged, U21 large/browse/ambush, U14 large/filter/charge) | kept |
| U17 huge/filter/armour | filter | mat and plankton | U13 | 3 | (6, 114): the near shallows, in the water | (-26, 76), r 7 m: filters the lake mat of the bowl | kept |
| U18 large/graze/flees | graze | mat and plankton, debris from above | U13, U16, U29m | 0 | (-54, 99): where the first slice put it, by the wreck | (-52, 76), r 6 m: grazes the spill drifted to the far shallows | died out, season 7: its size class is given too little to feed even a pair |
| U19 medium/filter/charge | filter | mat and plankton | - | 363 | (-48, 162): the near shallows, in the water | (-48, 162), r 25 m: filters the lake mat of the bowl | kept |
| U20 large/hunt/armour | hunt | U01, U03, U12, U14 | U13, U16, U29m | 0 | (-42, 99): where the first slice put it, by the wreck | (-42, 132), r 6 m: hunts where its prey feeds (U21 large/browse/ambush, U36 medium/hunt/ranged, U14 large/filter/charge) | died out, season 51: eaten out by U29m huge/hunt/ranged, U13 huge/hunt/armour, U04 large/hunt/ambush |
| U21 large/browse/ambush | browse | debris from above | U13, U16, U29m | 17 | (-30, 99): where the first slice put it, by the wreck | (54, 144), r 10 m: browses the spill drifted to the far shallows | kept |
| U22 medium/browse/flees | browse | debris from above | U03, U13, U16, U29m | 0 | (-18, 99): where the first slice put it, by the wreck | (-108, 174), r 6 m: browses the spill drifted to the far shallows | died out, season 106: eaten out by U03 medium/hunt/ambush, U29m huge/hunt/ranged, U04 large/hunt/ambush |
| U23 medium/scavenge/armour | scavenge | carrion | U03, U16, U29m, U31m | 1270 | (6, 99): where the first slice put it, by the wreck | (-42, 132), r 30 m: scavenges the carcass and where U13 huge/hunt/armour dies and where U10 large/scavenge/charge dies | kept |
| U24 medium/filter/ambush | filter | mat and plankton | U03, U16, U29m | 0 | (60, 168): the near shallows, in the water, in cover | (36, 174), r 6 m: filters the lake mat of the bowl | died out, season 48: crowded off its food by U25 tiny/graze/swarm |
| U25 tiny/graze/swarm | graze | mat and plankton, debris from above | - | 4408 | (24, 108): the dry basin floor | (12, 102), r 30 m: grazes the spill drifted to the far shallows | kept |
| U26 medium/browse/ranged | browse | debris from above | U03, U13, U16, U29m | 0 | (72, 84): the dry basin floor | (70, 76), r 6 m: browses the spill drifted to the far shallows | died out, season 242: eaten out by U03 medium/hunt/ambush, U29m huge/hunt/ranged, U16 huge/hunt/ambush |
| U27 tiny/graze/ranged | graze | mat and plankton, debris from above | U02, U12, U15, U30m | 0 | (84, 198): the dry basin floor | (84, 198), r 6 m: grazes the spill drifted to the far shallows | died out, season 60: crowded off its food by U00 tiny/scavenge/swarm |
| U28 large/browse/charge | browse | debris from above | U13, U16, U29m | 0 | (-90, 102): the dry basin floor | (-90, 102), r 6 m: browses the spill drifted to the far shallows | died out, season 142: eaten out by U29m huge/hunt/ranged, U13 huge/hunt/armour, U04 large/hunt/ambush |
| U29m huge/hunt/ranged | hunt | U03, U10, U14, U21 | U13, U16 | 18 | (-66, 132): the dry basin floor, in cover | (-42, 132), r 10 m: hunts where its prey feeds (U3 medium/hunt/ambush, U21 large/browse/ambush, U14 large/filter/charge) | mutant of U20 (season 50), replaces U18 |
| U30m small/hunt/armour | hunt | U15, U35m | U02, U03, U12, U31m | 75 | (-72, 150): the dry basin floor, in cover | (-48, 144), r 14 m: hunts where its prey feeds (U35 tiny/scavenge/swarm, U15 tiny/hunt/ambush, U27 tiny/graze/ranged) | mutant of U01 (season 51), replaces U06 |
| U31m medium/hunt/ambush | hunt | U01, U05, U12, U15 | U03, U16, U29m, U36m | 385 | (-84, 162): the dry basin floor, in cover | (-48, 144), r 25 m: hunts where its prey feeds (U1 small/scavenge/flees, U35 tiny/scavenge/swarm, U15 tiny/hunt/ambush) | mutant of U16 (season 52), replaces U09 |
| U32m medium/browse/ranged | browse | debris from above | U03, U16, U29m, U36m | 136 | (-84, 138): the dry basin floor | (-48, 144), r 17 m: browses the spill drifted to the far shallows | mutant of U27 (season 53), replaces U24 |
| U33m medium/hunt/armour | hunt | U01, U05, U12, U15 | U03, U13, U16, U29m | 0 | (-102, 162): the dry basin floor, in cover | (-48, 144), r 6 m: hunts where its prey feeds (U1 small/scavenge/flees, U36 medium/hunt/ranged, U31 medium/hunt/ambush) | died out, season 274: eaten out by U03 medium/hunt/ambush, U29m huge/hunt/ranged, U16 huge/hunt/ambush |
| U34m large/scavenge/charge | scavenge | carrion | U29m | 3 | (-78, 120): the dry basin floor | (-42, 132), r 7 m: scavenges the carcass and where U13 huge/hunt/armour dies and where U10 large/scavenge/charge dies | mutant of U10 (season 61), replaces U27 |
| U35m tiny/scavenge/swarm | scavenge | debris from above, carrion | U02, U12, U15, U30m | 17133 | (-96, 126): the dry basin floor | (-42, 132), r 30 m: picks over the spill drifted to the far shallows, and scavenges the carcass and where U13 huge/hunt/armour dies and where U10 large/scavenge/charge dies | mutant of U00 (season 74), replaces U11 |
| U36m medium/hunt/ranged | hunt | U01, U02, U05, U12 | U03, U16, U29m | 172 | (-90, 180): the dry basin floor, in cover | (-48, 144), r 19 m: hunts where its prey feeds (U1 small/scavenge/flees, U31 medium/hunt/ambush, U35 tiny/scavenge/swarm) | mutant of U30m (season 107), replaces U22 |

### The Great Wood

Model run: 700 seasons, 2338 ms. Kept 16 of 31 table rows, 15 died out, 8 mutants came in (7 alive at the end), 0 died-out kinds had no mutant found.

| Kind | Diet | Eats | Eaten by | Settled count | Den | Feeding ground | Fate |
|---|---|---|---|---|---|---|---|
| W00 large/graze/flees | graze | grass and litter | W20 | 0 | (-128, -320): 15 m off a giant's trunk, in the trees | (-170, -302), r 6 m: grazes the open grass, away from the crowns | died out, season 14: crowded off its food by W22 huge/browse/charge |
| W01 huge/graze/armour | graze | grass and litter | - | 0 | (154, -440): the open clearing, 63 m from the trees | (154, -440), r 6 m: grazes the open grass, away from the crowns | died out, season 2: crowded off its food by W22 huge/browse/charge |
| W02 small/hunt/ranged | hunt | W03, W09, W13, W14 | W04, W14, W21, W24 | 0 | (-14, -284): 15 m from the trunks, among them, in cover | (-62, -314), r 6 m: hunts where its prey feeds (W3 small/scavenge/swarm, W24 tiny/hunt/swarm, W17 tiny/hunt/ambush) | died out, season 176: eaten out by W24 tiny/hunt/swarm, W35m tiny/hunt/swarm, W21 medium/hunt/ambush |
| W03 small/scavenge/swarm | scavenge | debris from above, carrion | W14, W17, W21, W24 | 10659 | (-92, -284): soft open ground, 41 m from any root | (-50, -326), r 30 m: picks over the litter under the crowns, and scavenges where W20 large/hunt/ranged dies and where W3 small/scavenge/swarm dies | kept |
| W04 large/hunt/ambush | hunt | W07, W11, W14, W21 | W20, W34m | 38 | (-104, -380): soft open ground, 40 m from any root | (-38, -368), r 12 m: hunts where its prey feeds (W23 large/browse/ambush, W33 medium/browse/ambush, W11 large/graze/charge) | kept |
| W05 large/graze/ranged | graze | grass and litter | W04, W20, W34m | 0 | (-2, -242): the open clearing, 40 m from the trees | (-2, -260), r 6 m: grazes the open grass, away from the crowns | died out, season 14: crowded off its food by W22 huge/browse/charge |
| W06 medium/graze/flees | graze | grass and litter | W04, W20, W34m | 0 | (-170, -440): the open clearing, 81 m from the trees | (-170, -440), r 6 m: grazes the open grass, away from the crowns | died out, season 49: eaten out by W04 large/hunt/ambush, W20 large/hunt/ranged |
| W07 medium/graze/charge | graze | grass and litter | W04, W20, W34m | 32 | (148, -380): soft open ground, 61 m from any root | (148, -380), r 11 m: grazes the open grass, away from the crowns | kept |
| W08 large/graze/ambush | graze | grass and litter | W04, W20, W34m | 0 | (-128, -284): the open clearing, 42 m from the trees | (-74, -296), r 6 m: grazes the open grass, away from the crowns | died out, season 14: crowded off its food by W22 huge/browse/charge |
| W09 tiny/hunt/armour | hunt | W35m, W36m, W38m | W14, W17, W21, W24 | 10 | (-2, -260): 40 m from the trunks, among them, by the way in | (16, -284), r 9 m: hunts where its prey feeds (W36 tiny/graze/armour, W35 tiny/hunt/swarm, W19 tiny/graze/ranged) | kept |
| W10 small/graze/charge | graze | grass and litter | W24, W37m | 523 | (-74, -248): 14 m off a giant's trunk, in the trees | (-122, -260), r 28 m: grazes the open grass, away from the crowns | kept |
| W11 large/graze/charge | graze | grass and litter | W04, W20, W34m | 10 | (166, -290): the open clearing, 60 m from the trees | (166, -290), r 9 m: grazes the open grass, away from the crowns | kept |
| W12 huge/graze/ranged | graze | grass and litter | - | 0 | (88, -272): the open clearing, 41 m from the trees | (70, -296), r 6 m: grazes the open grass, away from the crowns | died out, season 2: its size class is given too little to feed even a pair |
| W13 tiny/graze/ambush | graze | grass and litter | W14, W17, W21, W24 | 222 | (-146, -386): soft open ground, 62 m from any root | (-146, -386), r 20 m: grazes the open grass, away from the crowns | kept |
| W14 small/hunt/ambush | hunt | W03, W09, W13, W17 | W04, W21, W24, W32m | 108 | (-74, -320): 27 m from the trunks, among them, in cover | (-74, -320), r 16 m: hunts where its prey feeds (W3 small/scavenge/swarm, W24 tiny/hunt/swarm, W17 tiny/hunt/ambush) | kept |
| W15 huge/graze/charge | graze | grass and litter | - | 0 | (-116, -308): 15 m off a giant's trunk, in the trees | (-170, -236), r 6 m: grazes the open grass, away from the crowns | died out, season 2: crowded off its food by W22 huge/browse/charge |
| W16 medium/hunt/ranged | hunt | W09, W10, W14, W17 | W04, W20, W34m | 0 | (-104, -296): 26 m from the trunks, among them, in cover | (-92, -314), r 6 m: hunts where its prey feeds (W33 medium/browse/ambush, W21 medium/hunt/ambush, W32 medium/hunt/ambush) | died out, season 39: eaten out by W04 large/hunt/ambush, W20 large/hunt/ranged, W27 large/hunt/armour |
| W17 tiny/hunt/ambush | hunt | W03, W09, W13, W24 | W14, W21, W24, W32m | 853 | (-86, -332): 15 m from the trunks, among them, in cover | (-80, -326), r 30 m: hunts where its prey feeds (W3 small/scavenge/swarm, W36 tiny/graze/armour, W13 tiny/graze/ambush) | kept |
| W18 tiny/graze/swarm | graze | grass and litter | W09, W14, W17, W21 | 0 | (130, -440): soft open ground, 41 m from any root | (46, -440), r 6 m: grazes the open grass, away from the crowns | died out, season 398: crowded off its food by W22 huge/browse/charge |
| W19 tiny/graze/ranged | graze | grass and litter | W09, W14, W17, W21 | 0 | (-122, -392): the open clearing, 42 m from the trees | (-86, -380), r 6 m: grazes the open grass, away from the crowns | died out, season 89: crowded off its food by W22 huge/browse/charge |
| W20 large/hunt/ranged | hunt | W04, W07, W11, W21 | - | 33 | (-38, -368): 16 m from the trunks, among them, in cover | (-38, -368), r 11 m: hunts where its prey feeds (W23 large/browse/ambush, W11 large/graze/charge, W33 medium/browse/ambush) | kept |
| W21 medium/hunt/ambush | hunt | W03, W09, W13, W14 | W04, W20, W24, W32m | 72 | (-56, -314): 23 m from the trunks, among them, in cover | (-68, -320), r 14 m: hunts where its prey feeds (W3 small/scavenge/swarm, W17 tiny/hunt/ambush, W24 tiny/hunt/swarm) | kept |
| W22 huge/browse/charge | browse | grass and litter, debris from above | - | 10 | (-68, -362): 9 m off a giant's trunk, in the trees | (-68, -362), r 9 m: browses the litter under the crowns | kept |
| W23 large/browse/ambush | browse | grass and litter, debris from above | W04, W20, W34m | 20 | (-128, -440): the open clearing, 41 m from the trees | (-98, -416), r 10 m: browses the litter under the crowns | kept |
| W24 tiny/hunt/swarm | hunt | W03, W09, W10, W13 | W14, W17, W21, W32m | 2291 | (-86, -308): 23 m from the trunks, among them, in cover | (-80, -308), r 30 m: hunts where its prey feeds (W3 small/scavenge/swarm, W10 small/graze/charge, W17 tiny/hunt/ambush) | kept |
| W25 large/scavenge/ranged | scavenge | carrion | W04, W20, W34m | 110 | (-110, -278): the open clearing, 44 m from the trees | (-50, -326), r 16 m: scavenges where W20 large/hunt/ranged dies and where W3 small/scavenge/swarm dies | kept |
| W26 small/browse/flees | browse | grass and litter, debris from above | W04, W14, W21, W24 | 0 | (-98, -236): the open clearing, 41 m from the trees | (-68, -260), r 6 m: browses the litter under the crowns | died out, season 34: crowded off its food by W03 small/scavenge/swarm |
| W27 large/hunt/armour | hunt | W04, W07, W11, W21 | W04, W20, W34m | 0 | (-56, -374): 16 m from the trunks, among them, in cover | (-38, -368), r 6 m: hunts where its prey feeds (W23 large/browse/ambush, W33 medium/browse/ambush, W11 large/graze/charge) | died out, season 45: eaten out by W20 large/hunt/ranged, W04 large/hunt/ambush |
| W28 small/scavenge/ambush | scavenge | debris from above, carrion | W04, W14, W21, W24 | 0 | (-122, -374): the open clearing, 40 m from the trees | (-50, -326), r 6 m: picks over the litter under the crowns, and scavenges where W25 large/scavenge/ranged dies and where W20 large/hunt/ranged dies | died out, season 160: crowded off its food by W03 small/scavenge/swarm |
| W29 medium/scavenge/ambush | scavenge | carrion | W04, W21, W24, W32m | 1254 | (-98, -266): soft open ground, 40 m from any root | (-50, -326), r 30 m: scavenges where W25 large/scavenge/ranged dies and where W20 large/hunt/ranged dies | kept |
| W30 medium/hunt/armour | hunt | W09, W14, W17, W21 | W04, W20, W34m | 0 | (-74, -296): 39 m from the trunks, among them | (-92, -320), r 6 m: hunts where its prey feeds (W33 medium/browse/ambush, W21 medium/hunt/ambush, W32 medium/hunt/ambush) | died out, season 35: its size class is given too little to feed even a pair |
| W31m medium/hunt/ranged | hunt | W03, W09, W10, W13 | W04, W20, W34m | 0 | (-62, -284): 24 m from the trunks, among them, in cover | (-80, -314), r 6 m: hunts where its prey feeds (W3 small/scavenge/swarm, W21 medium/hunt/ambush, W32 medium/hunt/ambush) | died out, season 185: eaten out by W04 large/hunt/ambush, W20 large/hunt/ranged, W34m large/hunt/ambush |
| W32m medium/hunt/ambush | hunt | W03, W09, W13, W14 | W04, W20, W21, W24 | 60 | (-32, -278): 17 m from the trunks, among them, in cover | (-68, -320), r 13 m: hunts where its prey feeds (W3 small/scavenge/swarm, W17 tiny/hunt/ambush, W24 tiny/hunt/swarm) | mutant of W23 (season 51), replaces W12 |
| W33m medium/browse/ambush | browse | grass and litter, debris from above | W04, W20, W34m | 106 | (-152, -314): the open clearing, 40 m from the trees | (-123, -326), r 16 m: browses the litter under the crowns | mutant of W23 (season 52), replaces W15 |
| W34m large/hunt/ambush | hunt | W04, W07, W11, W14 | W04, W20 | 9 | (-140, -368): soft open ground, 43 m from any root | (-38, -368), r 9 m: hunts where its prey feeds (W23 large/browse/ambush, W33 medium/browse/ambush, W11 large/graze/charge) | mutant of W04 (season 53), replaces W00 |
| W35m tiny/hunt/swarm | hunt | W03, W09, W13, W14 | W09, W14, W17, W21 | 736 | (-80, -350): 17 m from the trunks, among them, in cover | (-80, -326), r 30 m: hunts where its prey feeds (W3 small/scavenge/swarm, W36 tiny/graze/armour, W13 tiny/graze/ambush) | mutant of W09 (season 54), replaces W05 |
| W36m tiny/graze/armour | graze | grass and litter | W09, W14, W17, W21 | 3044 | (112, -254): soft open ground, 60 m from any root | (112, -254), r 30 m: grazes the open grass, away from the crowns | mutant of W18 (season 55), replaces W08 |
| W37m medium/hunt/ranged | hunt | W03, W09, W10, W13 | W04, W20, W21, W24 | 3 | (-50, -296): 15 m from the trunks, among them, in cover | (-74, -308), r 7 m: hunts where its prey feeds (W3 small/scavenge/swarm, W24 tiny/hunt/swarm, W10 small/graze/charge) | mutant of W09 (season 56), replaces W26 |
| W38m tiny/hunt/ranged | hunt | W09, W35m, W36m | W09, W14, W17, W21 | 27 | (46, -290): 15 m from the trunks, among them, in cover | (34, -284), r 11 m: hunts where its prey feeds (W36 tiny/graze/armour, W35 tiny/hunt/swarm, W9 tiny/hunt/armour) | mutant of W02 (season 57), replaces W30 |


Pictures (`docs/world/creatures/generator/ecology/`): `underfall-web.png`, `wood-web.png` (arrows from eater to eaten among the living kinds,
at the end of the run, ease 0.3 or more), `underfall-map.png`, `wood-map.png` (dens as squares, feeding grounds as circles, mutants small).

## What is not real

- Every number in `ecology.rs` (supply, needs, rates, the 70/30 starve and breed curves) is a guess in the units of the file. Where the web ends up is
  as much those as the genes: it is a **consistency check on the generator** (does a place of these kinds have food for them), not a measurement.
- Eleven kinds of the Wood and four of the Underfall fell before season 50, mostly in the first dozen, which is the *start* more than the place: they fall when
  the first generation overshoots (labelled with what dominated at that moment). The 50-season settling before any mutant is brought in is
  what stops that being replaced blindly; it does not remove the first overshoot.
- The sun is not used (the Underfall's sunlit rows in `web-underfall.md` are with the owner). The food is `places.md`'s `food_where`; the carcass point is
  `layout::carcass`; the **drift of the spill to the near shallows** and the **mat at the herd's bowl** are my reading of the layout, since the great fall's foot is at z 730 m, 600 m from the homes' basin.
- The dens are limited to the tables' ground and a lattice of the basin and the clearing; the Underfall's walls are the six wall points; a kind is a den
  and a ground, not a range or a day.
- Mutants are not in the game, and counts are not shown in it (above).
- The mean over the last 100 seasons is the settled count; a kind that cycles shows its mean. Min and max are kept in the model, not in the table.
