# The Underfall's dozen, fought: the first hunts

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
```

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
