# Round 1 cut: what the genome learns first

The creature lead's call, 2026-12-17. It is made from 152 candidates (`candidates.md`, Haiku) and checked against what the genome
says today (`vocabulary-today.md`, Haiku).

The test for a survivor:

- **Unlike anything in the game.** It makes a creature no existing species or archetype can be.
- **Vocabulary, not a set piece.** It is a part or a rule the generator can combine with every other gene, not one monster.
- **Something to read.** It gives a fighter a tell, a weakness or a counter.
- **Cheap enough.** It can be built in one pass without a new engine system.

Anything that fails one of these waits, or is cut.

## Kept, in build order

### Pass A: bodies and ways of moving

What a creature *is*. Everything else hangs on it.

| # | Gene | From | Unlike today because |
| --- | --- | --- | --- |
| A1 | **Many-legged trunk.** A chain of segments with a leg pair on each. The legs step in a wave down the body (a metachronal gait). Counts go past 8 up to the bone budget. | BP-01, LK-01 | Today a body has at most 8 legs and 3 segments. |
| A2 | **Limbless on the surface.** Serpentine undulation on land, no longer forced to burrow. The same body swims as an eel in water. | MV-02, LK-03 | Today a limbless body always burrows (plan.rs:723). |
| A3 | **Swimmer.** Water is a medium: fins or paddle limbs, and it holds a depth. A water-only creature never leaves water. | LK-03, LK-09, SN-04 | Today only the hand-written Lakestilts wade. |
| A4 | **Clinger.** Feet that hold to walls and ceilings (suckers or hooks). It moves on the roof, and drops onto prey as an attack. | MV-11, LK-04, BP-16 | Nothing clings today. The Underfall is roofed. |
| A5 | **Burrow as a choice.** It burrows, travels under the ground and surfaces to bite. The ground swells as the tell. | MV-05 | Today burrowing is only a side effect of being limbless. |
| A6 | **Ball defence.** It rolls up into a ball, armoured on the outside, and can roll downhill. | BP-04, MV-07, OT-19 | Nothing defends by its shape today. |

### Pass B: senses and behaviour

How a creature *finds you and decides*. This is what the cave needs most.

| # | Gene | From | Unlike today because |
| --- | --- | --- | --- |
| B1 | **Senses are genes.** Eyes from none to sharp, sight in the dark (and blinded by light), sight of motion only, hearing, vibration through the floor (a still fighter is hidden), and smell along a trail. The brain reads through `crate::perception` rather than a perfect delayed glance. | SN-01, SN-03, SN-09, SN-10 | Today the generated brain sees everything (vocabulary-today gap 1). |
| B2 | **Ambush by stillness.** It waits unmoving, then strikes when prey is within reach. It pairs with A4 (from the ceiling) and A5 (from the ground). | BH-01 | The brain has no ambush (gap 5). |
| B3 | **Prey drives.** It flees, bolts with others, and approaches a fighter who crouches while fleeing one who stands. | BH-05, BH-11 | Generated creatures only fight. |
| B4 | **Den guard.** It holds a home, goes back to it when hurt, and fights hardest near it. | BH-03 | Only the Brackenmaw does this, by hand. |
| B5 | **Scavenger.** It is drawn to a body and carries it off. It ties to the hunter's kills already in the Underfall. | BH-08 | New role in a food chain. The ecology run needs it. |
| B6 | **Light-shy.** It hides from light and is bold in the dark. It pairs with B1's dark sight. | BH-12 | Nothing reads light today. |

### Pass C: what it does that you see

| # | Gene | From | Unlike today because |
| --- | --- | --- | --- |
| C1 | **Glow.** Faint light over the body, or one organ it dims and brightens as a lure. It is a public cue; Look draws it. | OT-20, OT-21 | The only light in a dark pit would be the creatures. |
| C2 | **Spitter.** A ranged spit, aimed and telegraphed, as a new strike kind. | OT-05 | Generated creatures have no ranged move. |
| C3 | **The magic gene.** A kind (elemental, blood, shadow, light, dark, transformation) plus the organ that shows it an animal's way. Each kind gets one expression, built from effects the classes already use: a stone or ember gland (elemental), a blood spray that heals (blood), an ink that clouds its outline (shadow), a light-scale flash (light), a light-drinking eye (dark), a limb that changes when hurt (transformation). | MG-01..10 | This is the owner's standing rule; no generated creature has it. |

## Waiting for numbers

- **Swarms and schools as one record** (OT-14, ST-01, LS-09): decided by `afford.md`.
  - Real bodies cost about 61 B and 0.45 µs each, plus a quadratic `pack::keep_apart`. The snapshot and the clock both bind at about 70 to 90 bodies.
  - A swarm drawn as one record costs about 61 B and about 0.5 µs of sim, however many animals it draws.
  - So a **swarm gene goes into Pass B as B7**: one body, drawn as many, that parts round solids and turns as one. Teeming for the eye is swarms and the Meadow. Real bodies are for what a fighter fights.
  - Making `keep_apart` linear (about 200 bodies at a quarter of the budget instead of 63) is a later engine-side job. It is noted, not taken.

## Kept for a later round

These are real, but each is a new system, or is only worth having once the above exist:

- metamorphosis mid-fight (LS-07)
- split bodies (BP-07)
- echolocation (SN-02)
- hive colonies and fungal mats (ST-01..04)
- riders and symbiosis (SY-*)
- mimics of stone or shrub (OT-01..02)
- web and line layers (ST-03, OT-08..09)
- gliders (MV-03, OT-11)
- life stages beyond size (LS-02..05)

## Cut

These were cut because they are thin as genes, or need a system out of proportion to what a player would read:

- tool and dam builders (ST-06..07)
- call mimicry (BH-07, OT-03)
- salt-licker, rain-maker, wind-fan (OT-23..27)
- gravity and ultraviolet senses (SN-08, SN-14)
- a single-band ear (SN-13)
- most single-limb oddities (LK-06, LK-10, BP-15)

## Before any of it: a guard

Bones past 40, parts past 48 and moves past 20 are dropped today without an error (build.rs:251-266, :2256). A1 runs straight into that. The first commit makes an over-budget body a hard failure in `tests/breed.rs`, so the generator can never bake a creature that silently lost its legs.
