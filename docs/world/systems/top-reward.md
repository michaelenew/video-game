# What the top of the climb gives (2026-12-22)

The evidence, walkers who got out: "the top of the cavern had something on it" (round 12, its wish, after about
10,000 frames on an empty top); "Found nothing on top: 'flat and empty'" and "I did not expect the cave to have a
way out at all" (round 14, `claude/world-underfall`). Both round 14 walkers walked to the mountain and could not
climb it. No walker asked for a class, a pet or a power: they asked for *something there*.

The owner's bar for a lure: "something you get the moment you overcome it", and "a sight of the next pull".

## Five ideas

| | First ten seconds: sees, does, gets | Leads to | Cost | Fails if | Walkers |
| --- | --- | --- | --- | --- | --- |
| **A. Your first class** (built) | A broken rock by the way out; stood by it, five lines, one a class. Pick and take, or walk off. New buttons at once | Fight the pit again with a real kit; later the subclass | 0 World bytes; salvage, input, play, one HUD list; a day | The five lines mean nothing to a newcomer; nothing up there to use the buttons on | For: something there. Silent on classes |
| **B. The morph changes at first daylight** | The morph comes out, stops, changes for good | Feeding it up there; the next meal | New morph rule, art for the change; a flag in the seat | No morph (the plain Novice start has none): nothing happens. Reads as a cutscene | None |
| **C. Something found** | A thing by the rock: a horn blade that never breaks. `take` | Better fights on the way on | 0 bytes (a spare code in the kit); art | It is a ninth wreck piece; after the salves it is shrugged at | For: something there |
| **D. A power of movement: the seed pod** | A pod on the rim; take it, step off, sail down over the pit | The mountain, the tree crowns | Novice glide: movement rules, new knobs, camera; several days | It takes you back into the pit you just left | Falls are what they fear (round 12: 524 hp in one) |
| **E. A place that keeps you** | The rock lights; die later and wake here, not at the Lip | Safe exploring of the surface | A checkpoint bit; no healing (the owner's call) | Nothing is felt at the moment of arriving | Round 14: one fell back down the shaft |

## Recommendation: A, then the next pull

**A.** It is the owner's stated direction ("The novice is what will eventually play this section. Advancing from
this section will quickly let them advance from novice"; "a shared novice, then a fast first class"), it is the
only one that changes what the player can do for the rest of the game, and it is the cheapest to try. The others
are smaller rewards that could stand beside it later (E is the best second: it costs little).

It is **not enough alone**: it gives the "something you get", not the "sight of the next pull". That stays the
place's job (a far thing that can be reached).

## As built (2026-12-26): the camp, in place of the rock

The broken rock's offer and its list are gone (the first hour's plan, step 3). The relief party's camp stands by
the climb-out: a captain in the way, five hunters round a fire behind him, one a class. Every mark is in
`crates/sim/src/underfall/camp.rs`. Walk up to a hunter, hear their line, `X` then `X` again.

- **Rule**: `World::may_step_up(seat, class)`: a Novice within that hunter's radius, and nowhere else.
- **Rig**: `take` asks, `take` again becomes; `start underfall top novice` starts on the climb's exit, facing the camp.
- **Offered**: the five movers, each with today's whole kit. Not the Bulwark.
- **Decline**: walk away. **Taking is once.** Weapon, armour and salves stay behind; health keeps its share.
- **Kept** through death, Restart and the valley word. No World bytes.
- **Next**: the dark screen and the town start in `sim::wreck::Camp::after_the_choice`.

## Wants

- **Underfall lead**: the real camp's marks, in `underfall/camp.rs`.
- **Someone**: a first fight on the surface, to try the new buttons on.
