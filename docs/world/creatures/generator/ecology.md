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
  a died-out kind last, as a relict at the place its body suits (it keeps its row, because the pool has no way to remove one; since 2026-12-22 the Underfall has none, and `world::RELICTS` keeps any that a re-bake lets die asleep).
- **Constraints the tests of the other halves of the game put on a den**, each kept because a test of the existing homes or of the chase fails without it: a table row's
  den has room to be met in (a body can stand three metres off every way; no prop within three and a half metres for a hunter; no water within twelve
  metres of a hunter's); the Underfall's hunters keep east of the basin's middle (a hunter woken by a fighter walking out from the middle
  faces it, and `tests/chase_ends.rs` stands the fighter beside it); the two clingers take the terrace's flanks (a clinger hangs five metres up its face,
  and `bred_world.rs` asserts the four nearest homes are the four awake); and nobody sleeps within 50 m of the Great Tree's foot
  (`budget.rs` stands there and a fight is not to be made dearer by what it wakes).
  And **the wreck keeps who slept there**: the table rows whose lattice home lay within 50 m of the hulk stay at it, and no other den is put within 50 m of it, because
  `crates/play/tests/morph.rs` (the cage and its parts) fails otherwise, for a reason I did not find: it passes with those creatures awake by the hulk and
  fails with them moved, and the walk's timing differs by about 190 frames.
- **The den rule** (2026-12-23, [`../den-rule.md`](../den-rule.md)): in the Underfall no huge creature that fights at home dens within 30 m of a way
  (`WAY_OFF`). It is the last step: one put there by the rules above is moved to the open ground up the crossing (`Ground::wilds`), and nobody else moves for it.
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
re-baked: 33 rows in the Underfall, 31 in the Wood, 64 together): the Underfall keeps 10 of 33 rows and loses 23, the Wood 12 of 31 and loses
19 (round 5's table: 16 of 29 and 16 of 31). With the 8 mutants each, 16 kinds live in the Underfall at the end (6 hunters, 10 others: one
hunter to 1.7 others) and 18 in the Wood (7 and 11: one to 1.6), against 23 and 23 (10 to 13 and 12 to 11: one to 1.3 and one to 0.9) before.
**The web is thinner than the table**: the Underfall has 12 hunting rows in 33 (8 in 29 before), and the web feeds fewer of what it kept; its die-offs
before season 50 went from 4 to 11. A bigger, more varied table has more kinds the model's food cannot carry, which is the model saying so, not the
bodies being worse (the causes are in the table). The settled head counts of some tiny scavenger kinds run to hundreds of millions (the model's carrion
has no ceiling for a body that eats a gram a head): they are model units, not a prediction, and a ratio of heads is dominated by them, so the
figures above are kinds.

## The kinds, place by place

`U00` is row 0 of the Underfall, `W07` the Wood's eighth row (`W00` is table row 33); an `m` is a mutant. Count is heads.

### The Underfall

Model run: 700 seasons, 996 ms. Kept 10 of 33 table rows, 23 died out, 8 mutants came in (6 alive at the end), 0 died-out kinds had no mutant found.

| Kind | Diet | Eats | Eaten by | Settled count | Den | Feeding ground | Fate |
|---|---|---|---|---|---|---|---|
| U00 tiny/scavenge/swarm | scavenge | debris from above, carrion | U02, U36m, U38m | 15175 | (-42, 132): the dry basin floor | (-42, 132), r 30 m: picks over the spill drifted to the far shallows, and scavenges the carcass and where U13 huge/hunt/ambush dies and where U9 small/scavenge/charge dies | kept |
| U01 small/scavenge/flees | scavenge | debris from above, carrion | U27, U36m, U38m, U40m | 0 | (-60, 88): where the first slice put it, by the wreck | (-42, 132), r 6 m: picks over the spill drifted to the far shallows, and scavenges the carcass and where U13 huge/hunt/ambush dies and where U9 small/scavenge/charge dies | died out, season 649: eaten out by U38m medium/hunt/ambush, U36m medium/hunt/ambush, U40m small/hunt/swarm |
| U02 small/hunt/ambush | hunt | U00, U09 | U36m, U40m | 1264 | (-52, 76): the foot of the last terrace, under its wall, in cover | (-48, 144), r 30 m: hunts where its prey feeds (U9 small/scavenge/charge, U0 tiny/scavenge/swarm) | kept |
| U03 medium/hunt/ambush | hunt | U00, U02, U09, U10 | U36m, U40m | 0 | (-2, 76): the foot of the last terrace, under its wall, in cover | (-48, 144), r 6 m: hunts where its prey feeds (U9 small/scavenge/charge, U0 tiny/scavenge/swarm, U2 small/hunt/ambush) | died out, season 463: its size class is given too little to feed even a pair |
| U04 large/hunt/ambush | hunt | U10, U14, U27, U31 | U13, U27 | 0 | (-24, 138): the near shallows, in the water | (-24, 132), r 6 m: hunts where its prey feeds (U31 large/graze/ranged, U39 medium/graze/charge, U14 medium/browse/ambush) | died out, season 56: eaten out by U27 medium/hunt/swarm, U13 huge/hunt/ambush, U23 huge/hunt/ranged |
| U05 small/filter/swarm | filter | mat and plankton | - | 2696 | (6, 126): the near shallows, in the water | (0, 126), r 30 m: filters the lake mat of the bowl | kept |
| U06 large/scavenge/charge | scavenge | carrion | U13 | 69 | (-54, 143): the dry basin floor | (-42, 132), r 14 m: scavenges the carcass and where U13 huge/hunt/ambush dies and where U9 small/scavenge/charge dies | kept |
| U07 huge/scavenge/ranged | scavenge | carrion | U13 | 0 | (-84, 138): the dry basin floor | (-42, 132), r 6 m: scavenges the carcass and where U6 large/scavenge/charge dies and where U13 huge/hunt/ambush dies | died out, season 411: eaten out by U13 huge/hunt/ambush |
| U08 medium/scavenge/charge | scavenge | carrion | U13, U27, U40m | 0 | (-84, 102): the dry basin floor | (-42, 132), r 6 m: scavenges the carcass and where U6 large/scavenge/charge dies and where U13 huge/hunt/ambush dies | died out, season 28: crowded off its food by U00 tiny/scavenge/swarm |
| U09 small/scavenge/charge | scavenge | debris from above, carrion | U02, U36m, U38m, U40m | 7770 | (-66, 132): the dry basin floor | (-42, 132), r 30 m: picks over the spill drifted to the far shallows, and scavenges the carcass and where U6 large/scavenge/charge dies and where U13 huge/hunt/ambush dies | kept |
| U10 medium/scavenge/ranged | scavenge | carrion | U27, U36m, U38m, U40m | 1862 | (-72, 150): the dry basin floor | (-42, 132), r 30 m: scavenges the carcass and where U6 large/scavenge/charge dies and where U13 huge/hunt/ambush dies | kept |
| U11 medium/hunt/ranged | hunt | U02, U09, U10, U14 | U13, U27 | 0 | (42, 108): the dry basin floor, in cover | (-42, 132), r 6 m: hunts where its prey feeds (U39 medium/graze/charge, U36 medium/hunt/ambush, U14 medium/browse/ambush) | died out, season 66: eaten out by U27 medium/hunt/swarm, U13 huge/hunt/ambush, U23 huge/hunt/ranged |
| U12 large/scavenge/ranged | scavenge | carrion | U13 | 0 | (-84, 162): the dry basin floor | (-42, 132), r 6 m: scavenges the carcass and where U6 large/scavenge/charge dies and where U13 huge/hunt/ambush dies | died out, season 7: crowded off its food by U00 tiny/scavenge/swarm |
| U13 huge/hunt/ambush | hunt | U06, U14, U27, U31 | - | 43 | (24, 84): the dry basin floor, in cover | (-42, 132), r 12 m: hunts where its prey feeds (U31 large/graze/ranged, U39 medium/graze/charge, U14 medium/browse/ambush) | kept |
| U14 medium/browse/ambush | browse | debris from above | U13, U27, U40m | 37 | (54, 144): the dry basin floor, in cover | (54, 144), r 12 m: browses the spill drifted to the far shallows | kept |
| U15 medium/scavenge/flees | scavenge | carrion | U13, U27, U40m | 0 | (-66, 99): where the first slice put it, by the wreck | (-42, 132), r 6 m: scavenges the carcass and where U6 large/scavenge/charge dies and where U13 huge/hunt/ambush dies | died out, season 27: eaten out by U27 medium/hunt/swarm, U22 medium/hunt/armour, U11 medium/hunt/ranged |
| U16 medium/browse/charge | browse | debris from above | U13, U27 | 0 | (-96, 126): the dry basin floor | (-90, 96), r 6 m: browses the spill drifted to the far shallows | died out, season 69: eaten out by U27 medium/hunt/swarm, U13 huge/hunt/ambush, U23 huge/hunt/ranged |
| U17 large/scavenge/flees | scavenge | carrion | U13, U27 | 0 | (-42, 99): where the first slice put it, by the wreck | (-42, 132), r 6 m: scavenges the carcass and where U6 large/scavenge/charge dies and where U13 huge/hunt/ambush dies | died out, season 7: crowded off its food by U00 tiny/scavenge/swarm |
| U18 large/browse/charge | browse | debris from above | U13 | 0 | (72, 84): the dry basin floor | (70, 76), r 6 m: browses the spill drifted to the far shallows | died out, season 14: crowded off its food by U31 large/graze/ranged |
| U19 medium/hunt/charge | hunt | U00, U09, U10, U27 | U13, U27, U40m | 0 | (72, 108): the dry basin floor, in cover | (-48, 144), r 6 m: hunts where its prey feeds (U9 small/scavenge/charge, U0 tiny/scavenge/swarm, U40 small/hunt/swarm) | died out, season 59: eaten out by U27 medium/hunt/swarm, U13 huge/hunt/ambush, U40m small/hunt/swarm |
| U20 small/browse/charge | browse | debris from above | U27, U36m, U38m, U40m | 0 | (84, 198): the dry basin floor | (84, 198), r 6 m: browses the spill drifted to the far shallows | died out, season 35: crowded off its food by U00 tiny/scavenge/swarm |
| U21 large/hunt/armour | hunt | U09, U10, U14, U27 | U13, U27 | 0 | (12, 90): the dry basin floor | (-42, 132), r 6 m: hunts where its prey feeds (U39 medium/graze/charge, U14 medium/browse/ambush, U9 small/scavenge/charge) | died out, season 52: eaten out by U27 medium/hunt/swarm, U13 huge/hunt/ambush, U23 huge/hunt/ranged |
| U22 medium/hunt/armour | hunt | U00, U09, U10, U27 | U13, U27, U40m | 0 | (36, 96): the dry basin floor | (-48, 144), r 6 m: hunts where its prey feeds (U9 small/scavenge/charge, U0 tiny/scavenge/swarm, U40 small/hunt/swarm) | died out, season 67: eaten out by U27 medium/hunt/swarm, U40m small/hunt/swarm, U13 huge/hunt/ambush |
| U23 huge/hunt/ranged | hunt | U06, U13, U14, U31 | U13 | 0 | (-54, 132): the dry basin floor, in cover | (-42, 132), r 6 m: hunts where its prey feeds (U13 huge/hunt/ambush, U31 large/graze/ranged, U39 medium/graze/charge) | died out, season 112: eaten out by U13 huge/hunt/ambush |
| U24 medium/browse/ranged | browse | debris from above | U13, U27, U40m | 0 | (-96, 150): the dry basin floor | (-26, 76), r 6 m: browses the spill drifted to the far shallows | died out, season 116: eaten out by U40m small/hunt/swarm, U27 medium/hunt/swarm, U13 huge/hunt/ambush |
| U25 tiny/hunt/ranged | hunt | nothing | - | 0 | (12, 102): the dry basin floor | (-2, 76), r 6 m: nothing here is its food: it keeps where it fell | died out, season 27: nothing here is food to it |
| U26 large/browse/flees | browse | debris from above | U13 | 0 | (-60, 110): where the first slice put it, by the wreck | (96, 132), r 6 m: browses the spill drifted to the far shallows | died out, season 14: crowded off its food by U31 large/graze/ranged |
| U27 medium/hunt/swarm | hunt | U10, U14, U31, U34m | U13, U36m, U40m | 132 | (42, 84): the dry basin floor, in cover | (-42, 132), r 17 m: hunts where its prey feeds (U31 large/graze/ranged, U39 medium/graze/charge, U37 large/browse/charge) | kept |
| U28 huge/browse/ambush | browse | debris from above | U13 | 0 | (-90, 180): the dry basin floor, in cover | (-48, 144), r 6 m: browses the spill drifted to the far shallows | died out, season 30: crowded off its food by U00 tiny/scavenge/swarm |
| U29 huge/browse/ranged | browse | debris from above | U13 | 0 | (-96, 204): the dry basin floor | (-96, 204), r 6 m: browses the spill drifted to the far shallows | died out, season 30: crowded off its food by U00 tiny/scavenge/swarm |
| U30 large/hunt/ranged | hunt | U06, U10, U14, U27 | U13 | 0 | (-84, 150): the dry basin floor, in cover | (-42, 132), r 6 m: hunts where its prey feeds (U31 large/graze/ranged, U39 medium/graze/charge, U37 large/browse/charge) | died out, season 68: eaten out by U13 huge/hunt/ambush, U23 huge/hunt/ranged, U35m huge/hunt/ranged |
| U31 large/graze/ranged | graze | mat and plankton, debris from above | U13, U27 | 42 | (-78, 120): the dry basin floor | (-42, 132), r 12 m: grazes the spill drifted to the far shallows | kept |
| U32 small/browse/swarm | browse | debris from above | U27, U36m, U38m, U40m | 0 | (108, 192): the dry basin floor | (108, 192), r 6 m: browses the spill drifted to the far shallows | died out, season 30: crowded off its food by U00 tiny/scavenge/swarm |
| U33m medium/hunt/ranged | hunt | U00, U02, U09, U10 | U13, U27, U36m, U40m | 0 | (90, 168): the dry basin floor, in cover | (-48, 144), r 6 m: hunts where its prey feeds (U9 small/scavenge/charge, U0 tiny/scavenge/swarm, U36 medium/hunt/ambush) | died out, season 225: its size class is given too little to feed even a pair |
| U34m medium/scavenge/ranged | scavenge | carrion | U27, U36m, U38m, U40m | 24 | (78, 180): the dry basin floor | (-42, 132), r 10 m: scavenges the carcass and where U6 large/scavenge/charge dies and where U13 huge/hunt/ambush dies | mutant of U10 (season 51), replaces U17 |
| U35m huge/hunt/ranged | hunt | U06, U13, U14, U31 | U13 | 0 | (-42, 156): the near shallows, in the water, in cover | (-30, 132), r 6 m: hunts where its prey feeds (U13 huge/hunt/ambush, U31 large/graze/ranged, U39 medium/graze/charge) | died out, season 446: eaten out by U13 huge/hunt/ambush |
| U36m medium/hunt/ambush | hunt | U00, U02, U09, U10 | U40m | 412 | (50, 76): the foot of the last terrace, under its wall, in cover | (-48, 144), r 26 m: hunts where its prey feeds (U9 small/scavenge/charge, U0 tiny/scavenge/swarm, U38 medium/hunt/ambush) | mutant of U02 (season 53), replaces U26 |
| U37m large/browse/charge | browse | debris from above | U13, U27 | 12 | (72, 156): the dry basin floor | (-108, 174), r 9 m: browses the spill drifted to the far shallows | mutant of U13 (season 54), replaces U15 |
| U38m medium/hunt/ambush | hunt | U00, U09, U10, U34m | U27, U36m, U40m | 489 | (-102, 168): the dry basin floor, in cover | (-48, 144), r 28 m: hunts where its prey feeds (U9 small/scavenge/charge, U0 tiny/scavenge/swarm, U40 small/hunt/swarm) | mutant of U03 (season 55), replaces U25 |
| U39m medium/graze/charge | graze | mat and plankton, debris from above | U13, U27 | 97 | (84, 144): the dry basin floor | (12, 102), r 15 m: grazes the spill drifted to the far shallows | mutant of U14 (season 56), replaces U08 |
| U40m small/hunt/swarm | hunt | U02, U09, U10, U14 | U27, U36m, U38m | 171 | (-108, 186): the dry basin floor, in cover | (-42, 132), r 19 m: hunts where its prey feeds (U9 small/scavenge/charge, U14 medium/browse/ambush, U2 small/hunt/ambush) | mutant of U05 (season 57), replaces U28 |

### The Great Wood

Model run: 700 seasons, 996 ms. Kept 12 of 31 table rows, 19 died out, 8 mutants came in (6 alive at the end), 0 died-out kinds had no mutant found.

| Kind | Diet | Eats | Eaten by | Settled count | Den | Feeding ground | Fate |
|---|---|---|---|---|---|---|---|
| W00 large/graze/flees | graze | grass and litter | W28 | 0 | (-170, -302): the open clearing, 61 m from the trees | (-170, -302), r 6 m: grazes the open grass, away from the crowns | died out, season 242: eaten out by W28 huge/hunt/charge |
| W01 huge/graze/armour | graze | grass and litter | - | 0 | (154, -440): the open clearing, 63 m from the trees | (154, -440), r 6 m: grazes the open grass, away from the crowns | died out, season 192: crowded off its food by W23 medium/browse/flees |
| W02 small/hunt/ranged | hunt | W11, W21, W35m | W11, W21, W26, W32m | 273 | (-92, -284): soft open ground, 41 m from any root | (-44, -296), r 22 m: hunts where its prey feeds (W11 small/hunt/ambush, W35 tiny/graze/flees, W12 small/browse/charge) | kept |
| W03 small/scavenge/swarm | scavenge | debris from above, carrion | W02, W11, W16, W21 | 0 | (-80, -350): 17 m from the trunks, among them | (-74, -338), r 6 m: picks over the litter under the crowns, and scavenges where W28 huge/hunt/charge dies and where W24 small/scavenge/charge dies | died out, season 30: crowded off its food by W24 small/scavenge/charge |
| W04 large/hunt/ambush | hunt | W15, W16, W23, W26 | W28 | 0 | (-98, -350): 16 m from the trunks, among them, in cover | (-80, -350), r 6 m: hunts where its prey feeds (W15 large/browse/flees, W26 medium/hunt/ranged, W24 small/scavenge/charge) | died out, season 88: eaten out by W28 huge/hunt/charge |
| W05 medium/graze/charge | graze | grass and litter | W26, W28 | 0 | (-2, -242): the open clearing, 40 m from the trees | (-2, -260), r 6 m: grazes the open grass, away from the crowns | died out, season 39: eaten out by W28 huge/hunt/charge, W26 medium/hunt/ranged, W04 large/hunt/ambush |
| W06 small/graze/charge | graze | grass and litter | W26, W32m | 0 | (-170, -440): soft open ground, 81 m from any root | (-170, -440), r 6 m: grazes the open grass, away from the crowns | died out, season 253: crowded off its food by W23 medium/browse/flees |
| W07 medium/graze/armour | graze | grass and litter | W26, W28, W32m | 0 | (-98, -266): the open clearing, 40 m from the trees | (-74, -296), r 6 m: grazes the open grass, away from the crowns | died out, season 51: crowded off its food by W23 medium/browse/flees |
| W08 small/graze/flees | graze | grass and litter | W16, W26, W32m | 0 | (88, -272): the open clearing, 41 m from the trees | (70, -296), r 6 m: grazes the open grass, away from the crowns | died out, season 95: crowded off its food by W23 medium/browse/flees |
| W09 large/graze/charge | graze | grass and litter | W28 | 0 | (-170, -236): the open clearing, 105 m from the trees | (-170, -236), r 6 m: grazes the open grass, away from the crowns | died out, season 178: eaten out by W28 huge/hunt/charge |
| W10 medium/graze/ambush | graze | grass and litter | W26 | 78 | (-104, -416): 14 m off a giant's trunk, in the trees, in cover | (-146, -386), r 14 m: grazes the open grass, away from the crowns | kept |
| W11 small/hunt/ambush | hunt | W02, W24, W35m | W02, W21, W26, W32m | 4362 | (-134, -290): soft open ground, 40 m from any root | (-110, -314), r 30 m: hunts where its prey feeds (W24 small/scavenge/charge, W35 tiny/graze/flees, W12 small/browse/charge) | kept |
| W12 small/browse/charge | browse | grass and litter, debris from above | W02, W11, W16, W21 | 0 | (-104, -380): the open clearing, 40 m from the trees | (-68, -362), r 6 m: browses the litter under the crowns | died out, season 38: crowded off its food by W24 small/scavenge/charge |
| W13 medium/graze/flees | graze | grass and litter | W26, W28 | 0 | (130, -440): the open clearing, 41 m from the trees | (46, -440), r 6 m: grazes the open grass, away from the crowns | died out, season 42: eaten out by W28 huge/hunt/charge, W26 medium/hunt/ranged, W04 large/hunt/ambush |
| W14 medium/browse/charge | browse | grass and litter, debris from above | W26, W28 | 0 | (-104, -248): the open clearing, 44 m from the trees | (-68, -260), r 6 m: browses the litter under the crowns | died out, season 51: eaten out by W28 huge/hunt/charge, W26 medium/hunt/ranged, W04 large/hunt/ambush |
| W15 large/browse/flees | browse | grass and litter, debris from above | W28 | 31 | (-134, -422): the open clearing, 43 m from the trees | (-98, -416), r 11 m: browses the litter under the crowns | kept |
| W16 medium/hunt/armour | hunt | W24 | W26, W28, W32m | 480 | (-128, -320): 15 m from the trunks, among them, in cover | (-123, -326), r 27 m: hunts where its prey feeds (W24 small/scavenge/charge, W12 small/browse/charge, W27 medium/hunt/ambush) | kept |
| W17 tiny/hunt/charge | hunt | W35m | W02, W11, W21, W32m | 0 | (112, -254): soft open ground, 60 m from any root | (112, -254), r 6 m: hunts where its prey feeds (W35 tiny/graze/flees) | died out, season 26: nothing here is food to it |
| W18 medium/hunt/flees | hunt | W02, W11, W16, W23 | W26, W28 | 0 | (-116, -308): 15 m from the trunks, among them, in cover | (-110, -314), r 6 m: hunts where its prey feeds (W24 small/scavenge/charge, W32 medium/hunt/ambush, W16 medium/hunt/armour) | died out, season 70: eaten out by W28 huge/hunt/charge, W26 medium/hunt/ranged, W04 large/hunt/ambush |
| W19 tiny/hunt/ranged | hunt | nothing | W02, W21 | 0 | (-32, -242): 14 m off a giant's trunk, in the trees, in cover | (-20, -236), r 6 m: nothing here is its food: it keeps where it fell | died out, season 26: nothing here is food to it |
| W20 medium/browse/ranged | browse | grass and litter, debris from above | W26, W28 | 0 | (112, -374): the open clearing, 40 m from the trees | (16, -410), r 6 m: browses the litter under the crowns | died out, season 49: eaten out by W28 huge/hunt/charge, W26 medium/hunt/ranged, W04 large/hunt/ambush |
| W21 small/hunt/charge | hunt | W02, W11, W35m | W02, W26 | 220 | (-44, -296): 10 m off a giant's trunk, in the trees, in cover | (-44, -296), r 20 m: hunts where its prey feeds (W11 small/hunt/ambush, W35 tiny/graze/flees, W2 small/hunt/ranged) | kept |
| W22 huge/graze/charge | graze | grass and litter | - | 7 | (130, -320): 16 m off a giant's trunk, in the trees | (166, -290), r 8 m: grazes the open grass, away from the crowns | kept |
| W23 medium/browse/flees | browse | grass and litter, debris from above | W26, W28, W32m | 167 | (-152, -344): soft open ground, 40 m from any root | (-123, -326), r 18 m: browses the litter under the crowns | kept |
| W24 small/scavenge/charge | scavenge | debris from above, carrion | W11, W16, W26, W32m | 19966 | (-74, -332): 18 m from the trunks, among them | (-74, -338), r 30 m: picks over the litter under the crowns, and scavenges where W28 huge/hunt/charge dies and where W24 small/scavenge/charge dies | kept |
| W25 large/hunt/armour | hunt | W02, W16, W23, W24 | W28 | 0 | (-128, -338): 15 m from the trunks, among them, in cover | (-122, -320), r 6 m: hunts where its prey feeds (W24 small/scavenge/charge, W16 medium/hunt/armour, W26 medium/hunt/ranged) | died out, season 55: eaten out by W28 huge/hunt/charge, W04 large/hunt/ambush |
| W26 medium/hunt/ranged | hunt | W02, W10, W11, W16 | W28 | 90 | (-152, -314): soft open ground, 40 m from any root | (-122, -320), r 15 m: hunts where its prey feeds (W24 small/scavenge/charge, W16 medium/hunt/armour, W32 medium/hunt/ambush) | kept |
| W27 medium/hunt/ambush | hunt | W02, W11, W16, W24 | W16, W26, W28, W32m | 0 | (-68, -272): 17 m from the trunks, among them, in cover | (-110, -314), r 6 m: hunts where its prey feeds (W24 small/scavenge/charge, W11 small/hunt/ambush, W35 tiny/graze/flees) | died out, season 644: eaten out by W16 medium/hunt/armour, W32m medium/hunt/ambush, W26 medium/hunt/ranged |
| W28 huge/hunt/charge | hunt | W15, W16, W23, W26 | - | 215 | (-74, -368): 18 m from the trunks, among them, in cover | (-68, -362), r 20 m: hunts where its prey feeds (W15 large/browse/flees, W26 medium/hunt/ranged, W33 large/graze/flees) | kept |
| W29 medium/scavenge/armour | scavenge | carrion | W26, W28 | 1146 | (-2, -260): 40 m from the trunks, among them, by the way in | (-62, -332), r 30 m: scavenges where W28 huge/hunt/charge dies and where W24 small/scavenge/charge dies | kept |
| W30 large/scavenge/armour | scavenge | carrion | W28 | 0 | (-56, -320): 22 m from the trunks, among them | (-62, -332), r 6 m: scavenges where W28 huge/hunt/charge dies and where W29 medium/scavenge/armour dies | died out, season 182: crowded off its food by W24 small/scavenge/charge |
| W31m medium/scavenge/armour | scavenge | carrion | W26, W28 | 9 | (-68, -308): 33 m from the trunks, among them | (-62, -332), r 9 m: scavenges where W28 huge/hunt/charge dies and where W29 medium/scavenge/armour dies | mutant of W29 (season 50), replaces W17 |
| W32m medium/hunt/ambush | hunt | W02, W11, W16, W23 | W26, W28 | 102 | (-80, -260): 21 m from the trunks, among them, in cover | (-110, -314), r 16 m: hunts where its prey feeds (W24 small/scavenge/charge, W11 small/hunt/ambush, W16 medium/hunt/armour) | mutant of W27 (season 51), replaces W19 |
| W33m large/graze/flees | graze | grass and litter | W28 | 11 | (148, -380): the open clearing, 61 m from the trees | (148, -380), r 9 m: grazes the open grass, away from the crowns | mutant of W09 (season 52), replaces W03 |
| W34m large/scavenge/charge | scavenge | carrion | W28 | 288 | (-62, -290): 29 m from the trunks, among them | (-62, -332), r 22 m: scavenges where W28 huge/hunt/charge dies and where W29 medium/scavenge/armour dies | mutant of W24 (season 53), replaces W12 |
| W35m tiny/graze/flees | graze | grass and litter | W02, W11, W21, W32m | 2796 | (124, -242): soft open ground, 72 m from any root | (112, -254), r 30 m: grazes the open grass, away from the crowns | mutant of W23 (season 54), replaces W05 |
| W36m medium/hunt/armour | hunt | W02, W11, W16, W24 | W26, W28, W32m | 0 | (-98, -308): 16 m from the trunks, among them, in cover | (-110, -314), r 6 m: hunts where its prey feeds (W24 small/scavenge/charge, W11 small/hunt/ambush, W16 medium/hunt/armour) | died out, season 369: eaten out by W28 huge/hunt/charge, W26 medium/hunt/ranged, W32m medium/hunt/ambush |
| W37m medium/scavenge/ranged | scavenge | carrion | W26, W28 | 0 | (-50, -278): 17 m from the trunks, among them | (-62, -332), r 6 m: scavenges where W34 large/scavenge/charge dies and where W28 huge/hunt/charge dies | died out, season 608: eaten out by W28 huge/hunt/charge, W26 medium/hunt/ranged |
| W38m small/graze/charge | graze | grass and litter | W26 | 929 | (-74, -242): 16 m off a giant's trunk, in the trees | (-122, -260), r 30 m: grazes the open grass, away from the crowns | mutant of W21 (season 57), replaces W07 |

Pictures (`docs/world/creatures/generator/ecology/`): `underfall-web.png`, `wood-web.png` (arrows from eater to eaten among the living kinds,
at the end of the run, ease 0.3 or more), `underfall-map.png`, `wood-map.png` (dens as squares, feeding grounds as circles, mutants small).

## What is not real

- Every number in `ecology.rs` (supply, needs, rates, the 70/30 starve and breed curves) is a guess in the units of the file. Where the web ends up is
  as much those as the genes: it is a **consistency check on the generator** (does a place of these kinds have food for them), not a measurement.
- Seven kinds of the Wood and eleven of the Underfall fell before season 50 (round 6's table; eleven and four in round 5's), mostly in the first dozen, which is the *start* more than the place: they fall when
  the first generation overshoots (labelled with what dominated at that moment). The 50-season settling before any mutant is brought in is
  what stops that being replaced blindly; it does not remove the first overshoot.
- The sun is not used (the Underfall's sunlit rows in `web-underfall.md` are with the owner). The food is `places.md`'s `food_where`; the carcass point is
  `layout::carcass`; the **drift of the spill to the near shallows** and the **mat at the herd's bowl** are my reading of the layout, since the great fall's foot is at z 730 m, 600 m from the homes' basin.
- The dens are limited to the tables' ground and a lattice of the basin and the clearing; the Underfall's walls are the six wall points; a kind is a den
  and a ground, not a range or a day.
- Mutants are not in the game, and counts are not shown in it (above).
- The mean over the last 100 seasons is the settled count; a kind that cycles shows its mean. Min and max are kept in the model, not in the table.

## 6. The Underfall's table lives (2026-12-22)

The Underfall's committed run is **33 of 33 kept, 0 died out, 0 mutants** (the Wood's is as it was: 12 kept, 19 died out, 8 mutants).
It is not luck of the seed: `search::underfall_that_lives` runs this model on the chosen table and replaces each kind it lets die with
one the web carries (`Web::admits`, the mutants' trial over 300 seasons), until none dies. See `opening.md`, "Re-stocked", for why
the old table lost 16 and what the rule keeps (the wanted cells, the magic shares, the look spread, the builder).
