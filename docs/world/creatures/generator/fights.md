# The Underfall's dozen, fought: the first hunts

> Measured on 2026-12-17 on the first twelve rows. The Underfall now has 33 kinds, four awake at once.

2026-12-17. The first time the bred creatures were in a running `World`: the Underfall's baked dozen
(`bred::TABLE` rows 0 to 11) asleep at their homes, woken by a fighter, sensing, deciding, striking and struck, drawn
as boxes, and fought by the scripted hunter. This is what the hunter found. **Nothing was tuned to make a fight come
out**: every number below is what the first run gave, on a world built from the committed knobs, and the losses and
the degenerate fights are findings and are written as such.

How it is built is [`into-the-world.md`](into-the-world.md) (the map that preceded it) and
`crates/sim/src/breed/world.rs` (the code). How to rerun any of this:

```
cargo run --release -p hunt --bin bredfight -- --kind 3,7,10        # the three, Champion
cargo run --release -p hunt --bin bredfight -- --kind 4,8 --class dual
cargo run --release -p hunt --bin bredfight -- --m5 --kind 0,1,2,3,4,5,6,7,8,9,10,11
HUNT_TRACE=1 cargo run --release -p hunt --bin bredfight -- --kind 10   # the fight, every half second
cargo run --release -p hunt --bin bredfight -- --kind 3,7,10 --class elementalist   # a caster (2026-12-17, round two)
cargo run --release -p hunt --bin bredfight -- --kind 3,7,10 --novice               # bare hands, no armour
```

**Round two (2026-12-17, later the same day) is [the last section](#round-two-every-class-a-flinch-hunters-that-fight-clingers-on-the-face).**
Findings 1, 3 and 4 below were the state of the first run and are answered there; the tables above are the first run's
and are kept as they were, because the comparison is the point.

## What the hunter is, here

`crates/hunt/src/bred.rs`. The shared hunter reports on a `&'static Species` and its `Card`, and a bred creature has
neither (no `SpeciesId`, no table row), so this is the same instrument, smaller: a `BredPlan` that sees the world as it
was **15 frames ago** (`REACTION`) and nothing of the creature's mind -- its record, which is what a screen shows: where
it stands, which way it faces, which move it has begun and how far through it is -- and a `Fight` report of its own.
The fighter walks at it; when a move it has begun would reach where the fighter stands, it dodges (shift, to the side
off the line) timed to the move's first active frame; when it is not reaching, or is in the recovery of a move, it
closes and swings (aimed through `sim::aim::look_onto` at the part nearest its chest, so pitch is the camera's); it
backs off a step when a long move is about to land on it too near. It starts 24 m from the creature's home, in front of
it. Seeds change the hunter's own rolls, and the Champion's hands use none, so a seed repeats the fight exactly; the
creature's rolls are seeded by its row.

Eight things it counts per move the creature begins: **begun**, **reactable** (startup longer than 15 frames),
**in the way** (the fighter within the move's reach and a step when it began), **landed**, **answered** (in the way,
reactable, did not land).

## The three, with the Champion

| | trunk (row 3) | limbless (row 7) | spider (row 10) |
| --- | --- | --- | --- |
| what | medium, 13 legged segments, clings, rolls into a ball, drops on prey; 2.37 m long, 0.59 m high, 555 health | tiny, limbless, lives in the water, sees what moves; 0.50 m long, 0.10 m high, 275 health | huge, eight-legged, long-legged, lies in wait; 7.89 m long, 4.38 m high, 1,383 health |
| outcome | **won**, frame 629 (10.5 s) | **won**, frame 345 (5.8 s) | **won**, frame 981 (16.4 s) |
| damage to it / to the fighter | 555 / 57 | 275 / 0 | 1,383 / 0 |
| its moves begun | 3 (Curl 1, Rush 2) | 2 (Spew 1, Rush 1) | 7 (Bite 3, BellyFlop 4) |
| reactable (startup > 15) | 2 of 3 (the Curl's is 10) | 2 of 2 | 7 of 7 |
| begun with the fighter in its way | 2 | 2 | 7 |
| landed | **1** (a Rush, 57) | 0 | 0 |
| answered | 1 | 2 | 7 |
| the fighter | 10 swings, 8 landed, 1 dodge | 7 swings, 5 landed, 1 dodge | 23 swings, 19 landed, 5 dodges |

**M3, one line and a number**, for each:

- **Spider.** *A huge thing that lies in wait and answers with long readable windups (its shortest is 20 frames, the
  belly-flop 55): it is fought by reading it.* The number that makes the line true: **7 of its 7 moves were reactable and
  in the fighter's way, and 7 were answered**; the fighter took nothing.
- **Trunk.** *A low rolling thing that rushes from a standstill and curls when hurt: it is fought by dodging the Rush
  and hitting it between.* **2 of its 3 moves were reactable; the one that was not (the Curl, startup 10) hurts
  nobody; of the two Rushes, one landed** (57 of the fighter's 1,000).
- **Limbless.** *A water-dweller the size of a shoe that bites and spews at what moves: it is fought by walking up to
  it.* **2 of 2 reactable, 0 landed**; it dies in 5.8 s.

An honest reading: **the fights are lopsided, and not the creatures' fault alone.** The hunter dodges the moves it
can see begin, because every one of these creatures' startups is at least 15 frames bar the Curl (the generator's
contract made sure: `verdict`), which is M2 holding as designed -- and a fighter who reads the telegraphs takes
almost nothing. The one Rush that landed on the trunk (57 of 1,000) began while the hunter was in a swing it had
started in the beat before it saw the Rush begin (it sees 15 frames late, the Rush's tell is 26): "the bot swung into
the next move", the case the shared report counts under `busy`. Nothing here says the dozen is hard, and nothing says
it is not: **the hunter has one plan, and a person is not the hunter.**

## The others, to see how wide it goes

All Champion, 120 s limit (7,200 frames).

| row | what | outcome | time | to it / to the fighter | begun / reactable / landed |
| --- | --- | --- | --- | --- | --- |
| 4 | large, swims and wades, lies in wait (782 hp) | **won** | 10.4 s | 782 / 0 | 4 / 4 / 0 |
| 8 | tiny, limbless, guards a den, eats the fallen (272 hp) | **won** | 25.5 s | 272 / 0 | **0** / 0 / 0 |
| 1 | small, armoured, eats the fallen, runs from the large | **won** | 5.3 s | 334 / 0 | 0 / 0 / 0 |
| 2 | small, clings, drops on prey | **won** | 15.6 s | 331 / 0 | 0 / 0 / 0 |
| 5 | small swarm, swims, runs from the large | **won** | 6.0 s | 305 / 0 | 0 / 0 / 0 |
| 9 | small, six-legged, hooves, follows scent, drawn to light (313 hp) | **won** | 26.9 s | 313 / 0 | 0 / 0 / 0 |
| 11 | medium, flies, spits, runs from the large (402 hp) | **won** | 5.6 s | 402 / 0 | 0 / 0 / 0 |
| 0 | tiny swarm of 77, eats the fallen | **unresolved** | 120 s | **0** / 0 | 0 / 0 / 0, **0 swings** |
| 6 | large, broad, rolls into a ball, armoured, eats the fallen | **unresolved** | 120 s | 872 of 896 / 0 | 0 / 0 / 0 |

**Findings:**

1. **Most of the dozen never attack.** Of the twelve, the ones the generator made *scavengers, prey and den guards*
   (rows 0, 1, 2, 5, 6, 8, and 9 and 11, which are browsers and grazers that run) begin no move at all against a fighter who walks up and hits them: a scavenger "keeps out of
   fights" (B5), prey bolts or stands (B3), a den guard holds its home (B4). That is what the genes say, and the cells
   asked for them (a floor scavenger, a swarm in a carcass's lee). **They are not fights; they are things to chase.** If
   the owner wants the Underfall's floor to bite, it wants a different mix of cells, not this loader.
2. **Two unresolved, both the hunter's and the creature's together.** Row 0 (the mite swarm) runs from the fighter
   (`run_from`, the scavenger rule) faster than the hunter closes and is never struck once in 120 s. Row 6 was brought to
   24 of 896 health and then **went into the lake shallows 14 m from the fighter and stood there**; the hunter has no
   path-finding, walks straight, and stalled on the bowl's lip at (-17, 98) for the rest of the 120 s. The creature won
   nothing; the hunter ran out of ideas. This is the hunter's limit and is not tuned.
3. **A creature that is hit does not flinch.** A hit takes health and nothing else: no stagger, no poise, no
   knock-back on the creature (the breed actor has none of the three). So a fighter who is willing to stand in the
   recovery of a long move can trade blows with the spider at no cost beyond the one landing. The recovery windows are
   long (the spider's belly-flop: a 55-frame tell, 18 active, 82 to recover), so they are real openings; but **there is no way to interrupt a windup**, which the species creatures' parry-stagger does give.
4. **Only melee blows hurt it.** The fighter's swings (`state::hitbox`) hit a bred creature; its **effects, bolts, gusts,
   debris, shields and beams do not**. So the same fight, with other classes (spider, row 10):

   | class | outcome | time | to it / to the fighter |
   | --- | --- | --- | --- |
   | Champion | won | 16.4 s | 1,383 / 0 |
   | Shadow Reaver | won | 22.7 s | 1,383 / 281 |
   | Dual mage | won | 91.7 s | 1,383 / 233 |
   | Elementalist | **unresolved** | 120 s | **0** / 128 |
   | Blood mage | **unresolved** | 120 s | **0** / 384 |

   The Elementalist and the Blood mage poke with a bolt, which a bred creature cannot be hit by yet, and the spider
   begins its 23.7 m Rush 30 and 29 times against them meanwhile (landing 1 and 3). **The ranged classes are not in this slice.**
5. **Light is a stub, and it decided who could see.** The map's `Place::light` says "under a roof it is dark, anywhere
   else it is daylight", and the Underfall's lid (90 m up) is out of the roof query's reach, so the whole basin read as
   **daylight and every creature whose eyes are made for the dark was blind in it** -- nine of the twelve. They stood
   still while being killed, and two of the first runs of this table showed it. `Place for Terrain::light` now says the
   Underfall is gloom throughout (`breed_gloom`), which is what `roof.rs` says it is (daylight comes down two holes and
   nowhere else; the crystals' light is not modelled). The holes and the crystals are not in it. The spider "follows
   scent" and a trail is not kept by anything in the world, so **a fighter's scent is the one point it stands on** (a
   stub in `step_the_bred`): a nose finds a fighter within its range wherever the fighter faces.
6. **Nothing is soft.** `Part::weak` is set on no part of any of the dozen, so a bred creature has **no soft places**:
   M5's "soft-place height" is empty, and a hit does the same damage wherever it lands.

## M5: size against the whole kit

`bredfight --m5`: heights from the built body at rest (the top of the highest part box), against what the five movers
(`sim::class::MOVERS`) reach standing and at the top of a full hop.

| mover | hop apex | chest at the top of a hop | poke reaches |
| --- | ---: | ---: | ---: |
| Champion | 3.97 m | 5.22 m | 1.9 m |
| Shadow Reaver | 5.11 m | 6.36 m | 1.6 m |
| Elementalist | 5.02 m | 6.27 m | 9.0 m |
| Blood mage | 4.04 m | 5.29 m | 16.0 m |
| Dual mage | 5.97 m | 7.22 m | 6.0 m |

| row | length | height | soft places |
| --- | ---: | ---: | --- |
| 0 | 0.55 m | 0.25 m | none |
| 1 | 0.90 m | 0.52 m | none |
| 2 | 0.87 m | 0.23 m | none |
| 3 | 2.37 m | 0.59 m | none |
| 4 | 3.88 m | 2.17 m | none |
| 5 | 0.71 m | 0.28 m | none |
| 6 | 4.64 m | 3.78 m | none |
| 7 | 0.50 m | 0.10 m | none |
| 8 | 0.49 m | 0.09 m | none |
| 9 | 0.76 m | 0.51 m | none |
| 10 | 7.89 m | 4.38 m | none |
| 11 | 1.35 m | 0.90 m | none |

**The tallest (the spider, 4.38 m) is under the chest of every mover at the top of a hop (the lowest is the
Champion's, 5.22 m), so nothing in the dozen is out of any mover's reach, and nothing is a thing to climb for**; and
the smallest are shoe-sized (9 and 10 cm): a standing swing meets them through `aim::stoop` or not at all, and the
hunter killed both, so the disc-shaped swings hit them. M5's other half, "what a creature's reach does to a mover's
jump", is the creatures' own: the spider's Rush reaches 23.7 m, the fightspace reach is 25 m.

## M6, and what was not reached

The hunter's report is the table above, in the creature's own document's place (the generator has no per-creature
document yet; this file is it for the three). **Not reached:** the owner has not played any of this; the three are one
hunter's plan with one class; the swarms (rows 0, 5) are one record drawn as one body, not as 77 and 56
(`breed::swarm` is not wired in); the screenshots are boxes (`shots/`).

## Screenshots

From the fighter's own camera (`./target/release/game --underfall`, `SHOT_AT`, `SHOT_YAW`, `SHOT_FRAME`), Xvfb and
lavapipe:

- `shots/underfall-spider-1.png` -- the spider (row 10) asleep in front of the fighter in the near shallows, frame 150
  (it had woken and had not begun a move). Eight tall box legs, a box body and a tail.
- `shots/underfall-spider-closing.png` -- the same, frame 100 from nearer: its body already turned on the fighter.
- `shots/underfall-armoured-scavenger.png` -- the large armoured scavenger (row 6), grey, behind the fighter's shoulder
  at frame 120, with the Underfall's cliff and the way down behind.

They are one hue a row, lit by the Underfall's own light, and **boxes**: no hide, no eyes, no skin.

### Standards followed

I followed these principles for this: **D1-D7** (`docs/design/delivery.md`): the plan was the engine lead's grant and
`into-the-world.md`; the play check is `tests/bred_world.rs` (sizes, homes, waking and resting, rollback, cold against
warm, allocation, a change of frame), net's synctest, three hunts and three screenshots from the fighter's camera; this
is the report, with what is not real. **M1** (a body that collides, parts that can be hit, a move that telegraphs, a
creature that notices and turns, a fight the hunter can play): the hunter played all twelve: ten won, two unresolved. **M3** (a line
and a number) and **M5** (height against the five movers) as above; **M6** (the hunter's report before the owner is
asked) is this file. **M2** (no unanswerable move): every startup was at least 15 frames, and the count is printed
per fight. **L1-L13** and the camera and spawns checks are not applied: no place was built, and the Underfall was not
changed beyond its light (a stub) and what `stock` wakes. Set aside: M4 (the creature teaches a way to fight), because the
creatures here are the generator's and the hunter's plan is one.

## Round two: every class, a flinch, hunters that fight, clingers on the face

2026-12-17. The four things the first run said were not real, made real
(`git log` on the branch `fight-all`). Nothing was tuned to make a fight come out; the knobs are the ones named below
and the numbers are what a world built from them gave. Rerun with the commands at the top.

### Every class can hurt them

A path (a bolt, a shard, a gust) meets a bred creature the way it meets a creature's part: `aim::Contact::Bred`, from
`aim::first_along` and `every_along`, **a coarse sphere round the creature first (`breed::world::bound_of`), then its
body's own balls at the pose it has this frame** (`breed::world::balls`, the volumes a fighter's swing is already tested
against), so a shot and a blow agree about where a creature is. The effects (the blades, the pools, the head, the
pillars -- everything that reaches with a column, a line or a slab) go through the one door they already used for the
pack's critters, `gore_critters_by`, which now takes the dozen with them. The crosshair reads their height
(`aim::stands_at`), because the ray goes through a body to the floor behind it and a skillshot at something knee-high
raised to a fighter's middle flew over it (the trunk is 0.59 m). Nothing was added to the aim model: no ray is taken
anywhere but `aim.rs` and `math.rs`, and `tests/one_aim.rs` holds.

**Cost.** `tests/bred_world.rs::what_a_path_costs_against_the_dozen`, the spider (the biggest body) awake, release,
per path: **0.15 us** when it misses the coarse sphere (nearly every shot in a fight that is not at it), **10.5 us**
when it enters it (the body is posed, once, and every ball tried). A bolt in flight pays that once a frame; the budget
for an `advance` is 347 us.

| class | trunk (row 3) | limbless (row 7) | spider (row 10) |
| --- | --- | --- | --- |
| Champion | **won** 8.9 s; it began 3 moves, 0 landed | **won** 9.8 s; 4 begun, 0 landed | **won** 18.5 s; 8 begun, 0 landed |
| Elementalist | **won** 7.9 s; it began **0** | **won** 4.3 s; 1 begun, 0 landed | **won** 14.1 s; 4 begun, 0 landed |
| Blood mage | **won** 7.7 s; 1 begun, 0 landed | **won** 5.7 s; 2 begun, 0 landed | **won** 11.2 s; 3 begun, **1 landed** |
| Novice | **won** 22.0 s; 8 begun, 0 landed | **won** 10.3 s; 4 begun, 0 landed | **won** 37.4 s; 14 begun, 0 landed |

Every fighter ended at **1,000 of 1,000** (the Blood mage had one Rush land on the spider and drank it back: her
blows leech) -- and the first run's
`UNRESOLVED` for the two casters against the spider (the Elementalist 0 dealt / 128 taken, the Blood mage 0 / 384) is
gone.

What each class did, so the table is not a surprise:

- **The Elementalist** hurts them with what hurts monsters: the Bolt passes through, and **the fire bolt lit by shooting
  through her own pillar** is what lands (`hunt::class::cast`: "without it she does half the damage"). The first
  rerun of her was still `UNRESOLVED` for another reason, and it was the hunter's: the bred plan handed the class
  `window: None`, so she never had a window to plant a pillar in and shot her unlit bolt through the creature for 120 s.
  The plan now says how long the opening has left, as every other plan does. **That is a fix to the instrument, not to
  the creatures.**
- **The Blood mage** was `UNRESOLVED` on all three for a second hunter reason: she stopped at 5.6 m (0.7 of half her
  cast's reach) and stood in the dead band between her Sweep (reaches under that) and her Cast (needs over it plus a
  metre) for the whole run, spilling pools nobody was in. The bred plan now closes to the sweep for her
  (`sim::state::scythe_reach`). Her pools under a creature now exist (a blow that lands spills), and **her head bites a
  creature** (the head, flying, asks the same door and holds on it as it holds on the world).
- **The Novice** (`sim::salvage::Carry::novice()` on a seat: bare hands, one slow swing a `salvage_hand_rest`, no
  armour, no dodge held off) **can attack, weakly**, and is the one fighter whose win time is long: **22 s, 10 s, 37 s
  against the Champion's 9, 10 and 18**. The creatures treat her as anybody: the trunk began 8 moves against her and
  3 against the Champion (it has time to), the spider 14 against 8. **Nothing landed**, because the hunter dodges
  what it can see, and a Novice's bare hands have the Champion's dodge; **how a creature treats somebody who barely
  fights is: the same, only longer**. M4 is not asked of this table.

### A flinch

A blow worth at least `BredFlinchLeast` of the creature's health (2 %) holds it for `BredFlinchBase` frames (10) plus
`BredFlinchScale` (120) times the share of its health the blow was, at most `BredFlinchMax` (40), **and takes away
the windup it was in** -- but not a blow it has begun to throw (the active frames and the recovery stand, as a species'
flinch does not interrupt a live hitbox), and it cannot be flinched again for `BredFlinchGrace` frames (45) after,
so a stream of blows is not a lock. A flinch takes a move away; **it never shortens a tell** (M1: every `startup` is
what it was drawn as, and `reactable` counts are unchanged by it). Five Oven knobs, "Bred creatures": the rule is
`breed::world::Pool::flinch`, and it is the one door a blow goes in by, so a melee blow, a bolt and an effect flinch the
same. `Live` grew by `stun`, `grace` and `seared` (a byte each): **108 B, the pool 436 B of the 512 B ceiling, the World
25,424 B of 26,624**.

What it changed in the fights: the trunk's Champion fight is 8.9 s and not 10.5, and **the Rush that landed on the
fighter in the first run (57 of 1,000) did not**: it was a Rush begun, and a hit in its windup took the Rush away.
Nothing else in the three moved by more than the noise of one more swing.

### Hunters that pick a fight

The decide table (`breed::brain::Brain::decide`) answers a mind's genes in the order they outrank each other, and two of
its early returns swallowed a fight that nothing in the genes asked it not to have:

- **Curious** (C1) returned `Stand` for everything that was not a lit fighter, forever. A creature that has no prey's
  fear and no scavenger's restraint (`Mind::hunts`: `Fear::Fight` and not a scavenger) now goes to a light and, there or
  without one, **falls through to the rest of the table and fights what it senses**. That is rows 2 and 9.
- **The scavenger** (B5) ran from every live fighter inside its wary distance. One with a den (B4) now **guards**: the den's
  own rule above it (home, leash, return) has already sent it home or let it chase, so what reaches B5 with a live
  fighter is inside its leash, and it is fought. Row 8.

Prey is unchanged (rows 1, 5 and 11 flee, and a test walks at 11 and sees no move), and a scavenger without a den keeps
out of fights (rows 0 and 6). `tests/bred_world.rs::every_hunter_of_the_dozen_begins_a_move_against_a_fighter_it_senses`:
every row whose mind `hunts()` (2, 3, 4, 7, 9 and 10) begins a move within 20 s of waking against a fighter who walks at
it. **A fighter who walks at an ambusher is the case**: an ambusher (rows 2, 3, 4, 10) still lies still until one is in
its reach; "hunt" is a diet, and the owner's own word for what a spider does is "lies in wait".

The other rows, Champion, 120 s, after (before in brackets):

| row | what | outcome | begun / landed |
| --- | --- | --- | --- |
| 1 | small, armoured, eats the fallen, runs | won 5.3 s (5.3 s) | 0 (0) |
| 2 | small clinger, drops on prey | **unresolved**: it hangs where the hunter cannot reach, 64 of 331 dealt, 62 taken (15.6 s won) | 7 / 3 (0) |
| 4 | large, swims, lies in wait | won 9.5 s (10.4 s) | 4 / 0 (4 / 0) |
| 5 | small swarm, swims, runs | won 6.0 s (6.0 s) | 0 (0) |
| 6 | large, broad, rolls, armoured, eats the fallen | **won** 8.5 s (unresolved) | 0 (0) |
| 8 | tiny, guards a den | won 14.4 s (25.5 s) | **1** / 0 (0) |
| 9 | small, hooves, follows scent, drawn to light | won 15.3 s (26.9 s) | **7 / 1** (0), 18 of 1,000 taken |
| 11 | medium, flies, spits, runs | won 5.6 s (5.6 s) | 0 (0) |
| 0 | tiny swarm of 77, eats the fallen | **unresolved**, not once struck (the same) | 0 (0) |

Row 6 is no longer unresolved because the hunter's walk took a different line past the bowl's lip (the creature was
not changed); **that is luck, and is written as luck**. Row 2 is the clinger and is the next section; row 0 is the
same stalemate it was: a swarm that runs faster than the hunter closes.

### Clingers on the face

The engine lead asked for the roof. **The roof was looked for and is not there to use.** The Underfall's roof over the
basin is the lid, 134.7 m up (`Terrain::roof` finds it nearly everywhere; `Habitat::roof` says 135), and a creature
hung there drops 134 m in the fifteen frames of a drop and cannot be seen. The one hanging solid near a clinger's home
is the underside of a catwalk at 9.0 m over the terrace at x -24 to -18, z 40 to 64: a patch of six metres, not
where either clinger lives. **So the clingers start on a wall, high on the face of the last terrace**
(`breed::homes::perch`): five metres up a face of eight (9.0 over a 1.0 floor), a tenth of a metre off it, where
`Terrain::wall` holds a body (a test sweeps each). A clinger's *home* is still the foot of the wall and still what
wakes it (`bred_near`); a hanging creature waits there and, when a fighter is under it, **drops** (`Drop` may be thrown
from a wall as from a roof; the body falls the same way from either and is on the floor, to a blow, from the first
frame, so its landing is its body coming down on whoever is there). The ambush's distance, which was measured in the
creature's own frame (a wall is the wrong floor for that), is measured along the real one from a wall or a roof.

`tests/bred_world.rs::a_clinger_wakes_on_the_face_and_drops_on_a_fighter_walking_beneath`, both clingers (rows 2 and 3):
it wakes off the floor with its surface a wall, a Drop begins as the fighter comes under it, **and it lands on the
fighter** (health taken). **The drop is a reactable move and a clinger's reach is the length of its own body**: row 2
(a small creature) drops from 1.3 m of reach and is a good deal quicker to dodge than the spider; a fighter who
runs past it at a run is not hit, because its 46-frame tell is the whole of the answer (M1, M2).

### What is still not real

- **The hunter does not climb or look up.** Row 2's fight is `UNRESOLVED`: it drops, fights on the floor, and goes
  back up the face it was dropped from (a clinger "walks at a wall and goes up it"), where the hunter, which swings
  level, cannot reach it. A person looks up.
- **The effects take a creature once per pass by a byte** (`Live::seared`, a bit a fighter, cleared when that fighter
  has none of the once-a-pass effects out), not by the effect's own memory (`Effect::struck`, whose bits are for fighters and
  the two creatures); two blades of the same flower on one creature are one cut, as on a critter.
- **Not every ability's own code is the door.** `shoulder`, `echo_gores_the_creature`, `recall_cuts`, `bite_for`,
  the Dual mage's storm and chain, the Reaver's shadow blades and the stone-shield strikes each walk `self.monsters`
  themselves; the dozen is reached by what asks `first_along` and `gore_critters_by` (the bolt, the shard, the
  gust, the carpet, the pillar, the pools, the head, the lotus, the Elementalist's beams on the stones she makes,
  melee) and **not by those**. Which of them matter is the owner's to say; each is one call to `Pool::hurt` away.
- **Row 6 and the hunter's lack of path-finding** are as they were.
- **The ambushers still wait.** The hunt-diet rows do not stalk a fighter who is not near.

### Standards followed

I followed these principles for this: **D1-D7**: plan (the engine lead's list), the play check (`bredfight` on the same
three rows with three more fighters, and `tests/bred_world.rs`), this report with what is not real. **M1** (the flinch
cannot shorten a tell; the hunter counts reactable moves as it did), **M2** (nothing unanswerable: every `startup` is
unchanged and the counts are in the tables), **M3** (the lines above, with their numbers), **M5** (unchanged, and a creature
hung on a wall is a body at a height: the Drop reaches the floor under it). Not applied: **L1-L13** (no place was built;
the clingers' perches are level data in `breed::homes`, swept by a test).


## Round three: all twenty-nine kinds (12-17)

The table was re-bred (`first-proof.md`, round 4): **29 kinds in the Underfall**, the first four rows as before (the
mite swarm, the armoured trunk, the two clingers) and the rest new; rows 0 to 28 of `breed::bred::TABLE` are what the
pool holds (`world::KINDS`). Each fought by the Champion with the same scripted hunter, `bredfight --kind 0,1,...,28
--class champion` (120 s, one seed, the fighter alone at 24 m from the home), 2026-12-17:

**24 won, none lost, 5 unresolved.**

| row | what | outcome | time | to it (of its health) / to the fighter | begun / reactable / landed |
| --- | --- | --- | --- | --- | --- |
| 0 | tiny, a swarm of 64, sees in the dark, hears you move | **won** | 8.3 s | 269 of 269 / 0 | 0 / 0 / 0 |
| 1 | small, sees in the dark, 3 legged segments, long-legged | **won** | 5.7 s | 334 of 334 / 0 | 0 / 0 / 0 |
| 2 | small, sees in the dark, hears you move, four-legged | unresolved | 120 s | 64 of 331 / 62 | 7 / 5 / 3 |
| 3 | medium, sharp-eyed, sees only what moves, feels the floor | **won** | 8.9 s | 555 of 555 / 0 | 3 / 1 / 0 |
| 4 | large, sees in the dark, eight-legged, long-legged | **won** | 11.0 s | 784 of 784 / 0 | 4 / 4 / 0 |
| 5 | small, a swarm of 70, sharp-eyed, feels the floor | **won** | 6.0 s | 340 of 340 / 0 | 3 / 3 / 0 |
| 6 | large, sees in the dark, hears you move, broad | unresolved | 120 s | 0 of 896 / 0 | 0 / 0 / 0 |
| 7 | huge, sees in the dark, hears you move, six-legged | **won** | 12.2 s | 1158 of 1158 / 0 | 0 / 0 / 0 |
| 8 | medium, sees in the dark, feels the floor, hears you move | **won** | 7.2 s | 388 of 388 / 0 | 0 / 0 / 0 |
| 9 | large, sees in the dark, hears you move, 2 legged segments | unresolved | 120 s | 908 of 1097 / 0 | 0 / 0 / 0 |
| 10 | large, sharp-eyed, feels the floor, follows scent | **won** | 6.6 s | 680 of 680 / 0 | 0 / 0 / 0 |
| 11 | medium, sees in the dark, sees only what moves, four-legged | **won** | 9.6 s | 439 of 439 / 0 | 0 / 0 / 0 |
| 12 | small, sees in the dark, blade tail, limbless | unresolved | 120 s | 192 of 329 / 150 | 14 / 14 / 5 |
| 13 | huge, sees in the dark, broad, long tail | **won** | 15.9 s | 1970 of 1970 / 471 | 6 / 6 / 2 |
| 14 | large, sees in the dark, four-legged, swims and wades | **won** | 7.7 s | 659 of 659 / 38 | 5 / 2 / 2 |
| 15 | tiny, sees in the dark, low and flat, rolls into a ball | **won** | 14.9 s | 285 of 285 / 0 | 7 / 3 / 0 |
| 16 | huge, sharp-eyed, feels the floor, 6 legged segments | **won** | 10.1 s | 1132 of 1132 / 0 | 4 / 3 / 0 |
| 17 | huge, sharp-eyed, feels the floor, hears you move | **won** | 16.4 s | 1511 of 1511 / 638 | 6 / 6 / 2 |
| 18 | large, sees in the dark, two-legged, long tail | **won** | 10.3 s | 1080 of 1080 / 0 | 6 / 6 / 0 |
| 19 | medium, sharp-eyed, feels the floor, hears you move | **won** | 7.4 s | 387 of 387 / 41 | 3 / 3 / 1 |
| 20 | large, sees in the dark, follows scent, two-legged | **won** | 10.5 s | 882 of 882 / 0 | 6 / 4 / 0 |
| 21 | large, sharp-eyed, sees only what moves, feels the floor | **won** | 9.6 s | 764 of 764 / 0 | 4 / 4 / 0 |
| 22 | medium, sees in the dark, feels the floor, follows scent | **won** | 9.4 s | 548 of 548 / 0 | 3 / 3 / 0 |
| 23 | medium, sees in the dark, feels the floor, hears you move | **won** | 7.4 s | 405 of 405 / 0 | 0 / 0 / 0 |
| 24 | medium, sees in the dark, feels the floor, six-legged | **won** | 10.1 s | 468 of 468 / 0 | 4 / 4 / 0 |
| 25 | tiny, a swarm of 220, sees in the dark, follows scent | **won** | 84.2 s | 266 of 266 / 295 | 51 / 49 / 11 |
| 26 | medium, sees in the dark, two-legged, low and flat | unresolved | 120 s | 0 of 572 / 0 | 0 / 0 / 0 |
| 27 | tiny, sharp-eyed, feels the floor, hears you move | **won** | 14.5 s | 266 of 266 / 0 | 0 / 0 / 0 |
| 28 | large, two-legged, long tail, armoured | **won** | 7.1 s | 684 of 684 / 92 | 3 / 3 / 1 |

**Read honestly.**

- **No fight was lost.** Eleven creatures begin no move at all against a hunter that walks at them (rows 0, 1, 6 to 11,
  23, 26 and 27: prey that bolts, scavengers that keep out of fights, a den guard that runs from the large); the Champion
  simply takes them down, or cannot catch them. That is the genes saying "do not fight this", not a creature that fights
  and loses.
- **Five did not end.** **Row 2** is the clinger, unresolved as in round two (the hunter cannot look up at a face it was
  dropped from). **Row 6** is the ball that never uncurls, as before. **Row 9** (a large ball that spits, runs from nothing
  and strikes nothing) had 189 of 1,097 left at 120 s: the hunter is slow on it, not stopped. **Row 12** (small, limbless,
  blade tail) fights back and is not caught: 14 moves begun, 5 landed, 150 taken, 192 of 329 dealt in two minutes.
  **Row 26** (medium, low and flat, stinging tail, spits, runs from the large) is a fleer the hunter cannot close on, as row
  0 was in round one. All of them are the hunter (no path-finding, level swings, no looking up) before they are the creature.
- **The ones that fight do land blows**: they cost the Champion 20 to 638 of its 1,000 (row 17, the huge ball-trunk, took
  638; row 13, the huge ball, 471; row 25, the swarm, 295).
- **Swarms**: rows 0, 5 and 25 (64, 70 and 220). A swarm is one record and one body, so the hunter fights it as one:
  rows 0 and 5 are won in 8.3 s and 6.0 s. **Row 25, the 220**, fights back (51 moves begun, 11 landed, 295 taken) and
  falls at 84.2 s, the slowest win. It is drawn as 220 members (`view::wild`); the hunter hits the one body at their middle.

### Standards followed

I followed these principles for this: **D1-D7** (plan from the engine lead's list, the play check by `bredfight` on every
row and `tests/bred_world.rs`, this report with its failures), **M1/M2** (nothing here shortens a tell; the counts of
reactable moves are in the table), **M3** (the table is the check). Not applied: **L1-L13** (no place was built; the homes
are level data in `breed::homes`, held by `tests/bred_world.rs`).


## Round five: the abilities that walked `self.monsters` (12-17)

Every ability round two named as not the door now is. Each is one call to `Pool::hurt` by the volumes a blow is tested
against (`breed::world::balls`, through `World::bred_swung_at` for a swing's volume and `bred_reached` for a column, a
line or a slab), and each has a test in `crates/sim/tests/bred_abilities.rs` that fails without it (checked by running
the file against the tree before the change: six of seven failed):

| ability | what it does to the dozen | test |
| --- | --- | --- |
| The Champion's shoulder (`World::shoulder`) | the first creature its column reaches, `shoulder_damage` | `the_champions_shoulder_hurts_a_bred_creature` |
| A thrall's bite (`prey_of`, `bite_for`) | a creature is prey (`who` past the critters', `BRED_FIRST`); the bite is `Pool::hurt` and spills | `a_thralls_bite_hurts_a_bred_creature` |
| The Dual mage's chain and storm (`aim::chain_next`) | its bodies come after the critters' in the chain (bit past them; `spent` is a `u64` now, it was a `u32` that the critters' own bits already overran); the storm's burst then lands through `gore_critters_by` | `chain_lightning_finds_a_bred_creature_and_the_storm_strikes_it` |
| The Reaver's shadow blades (whirl, burst, fan) | already reached it through `gore_critters_by`; **now held by a test** | `the_shadows_blades_hurt_a_bred_creature` |
| The shadow's copy (`echo_gores_the_creature`) | the copy's volume against each body | `the_shadows_copy_of_her_swing_hurts_a_bred_creature` |
| The shadow's way home (`recall_cuts`) | each creature cut once, a bit apiece in the shadow's record (`BRED_VICTIM`) | `the_shadows_way_home_cuts_a_bred_creature_once` |
| The Bulwark's thrown shield (`shields_strike_the_quarry`) | **never ran in a place with no monster** (`creatures_here()` gated it), so no shield had ever reached one; now it runs for the dozen too, once a flight (`Met::BRED_AT`, in the spare bits of the word the two creatures use, no new byte) | `a_thrown_shield_hurts_a_bred_creature_once` |

Not reached, on purpose: the Grasp's anchor (`Contact::is_an_anchor` does not list a bred creature, so her arms do not
pull her onto one), and `trade_with_the_creature` / `trade_with_the_pack`, which are the species' own.

### The hunter, the Dual mage and the Shadow Reaver, 2026-12-17

`bredfight --class dual|reaver --kind 1,12,4` (120 s, one seed, 24 m): the trunk (row 1, an armoured segmented
trunk), the limbless (row 12, a blade-tailed snake) and the spider (row 4, large, eight-legged, lies in wait). (The
round-two rows 3, 7 and 10 are other creatures since the table was re-bred.)

| class | trunk (row 1) | limbless (row 12) | spider (row 4) |
| --- | --- | --- | --- |
| Shadow Reaver | **won** 8.7 s; it began 0 | **won** 28.4 s; 18 begun, 1 landed | **won** 15.9 s; 7 begun, 0 landed |
| Dual mage | **unresolved**, 0 of 334 dealt in 120 s | **unresolved**, 0 of 329 dealt | **won** 39.7 s; 20 begun, 2 landed, 30 taken |

The Reaver finished 750 of 1,000 against rows 1 and 4 and 732 against the limbless (her health starts at 750). **The
Dual mage's two unresolved fights are the hunter's plan and her kit, not the creature**: the plan throws her
autos (283 and 281 swings), and an orb thrown level over a body **0.16 m high** (the limbless) or **0.52 m** at three
metres (the trunk) goes over it -- a swing's dead zone is 45 degrees below the horizon and the camera cannot look
steeper at a creature this close. At six metres the same autos land on the trunk (112 dealt in a test, `tests/bred_abilities`
scaffold) and on the spider at either. It is the same limit a small body puts on any swing; her majors would answer it
and the plan does not throw them.

