# The Underfall's sections, by "up, and just out of reach"

The owner's ruling (2026-12-19, `docs/design/plans/world-engagement.md` §2g; brief: `docs/world/lead-brief.md`): the first levels reward going **up**; some climbs the Novice can make (reward at the top), some it visibly cannot yet, at least one absurd, and something visible at the top of each. Backlog 5 (the way up the fall) and 6 (magic like magnetism) are folded in. School of the place: **stone** (earth), light with dark in pairs (the crystals' glow; a dark twin for every lit thing). L1 holds: the wake spot is open ground with the climbs in sight (L2), none a corridor.

## The numbers (measured: `crates/sim/tests/underfall_reach.rs`, the lab's runway, real collision, 2.5 m run-up, airdodge included)

The Novice is the Champion's body (its kit changes the clicks, not the feet: tested equal). Walk 7 m/s.

| body | lands up to | caught up to | across at +3 m (landed / caught) | across, level (landed) |
| --- | --- | --- | --- | --- |
| **Novice** | **4.0 m** | **6.25 m** | 6.1 / 7.65 m | 8.0 m (6.2 plain, the dodge adds 1.8) |
| Champion | 4.0 | 6.25 | 6.1 / 7.65 | 8.0 |
| Blood mage | 4.0 | 6.25 | 6.2 / 7.75 | 8.2 |
| Elementalist | 5.0 | 7.25 | 7.9 / 9.1 | 9.4 |
| Shadow Reaver | 5.25 | 7.25 | 7.7 / 8.9 | 9.2 |
| Dual mage | 6.0 | 8.25 | 9.0 / 9.8 | 10.0 |
| Dual mage, spring | 7.25 | 9.25 | 19.2 / 21.6 | 22.7 |

(Catch: the hands take a ledge up to 2.25 m over the jump's apex, and a body climbs it. A tread is landed on, a wall is caught.) Tools, from `sim::envelope`: Champion vault apex 7.2 m; Reaver send 9.0 m, dash jump +7.4 m; Elementalist stone column 25.9 m (two: 44.7 m), updraft 9.4 m.

## The rule's two gaps (run = edge to edge; the test asserts the margins)

- **Novice tier: rise 3.0 m, run 4.5 m** = 75 % of what the Novice lands (4.0 m) and 74 % of its width there (6.1 m). Made by the Novice and every mover (the Blood mage lands 6.2 m across at +3 m, the least).
- **Out of reach: rise 7.6 m, run 3.0 m** = 122 % of the Novice's best (6.25 m caught), 82 % of the Dual mage's with her spring (9.25 m); the Novice fails it, the Dual mage makes it (plain jump and catch gets 8.25 m: 92 %, so only she, and only just, before a tool). **Absurd: rise 14 m**: 4 m or more past every jump and spring; only the Elementalist's stones and the Dual mage's wings go there.

## The sections

1. **The Lip and the wake spot** (45 m over the plain): the start. Absurd, seen at once: **the Shelf** (the lid, 90 m over the Lip, 135 m over the lake), its rent letting the sky down; at its edge the fall's lip. Nobody goes there; the sunlit rent is the thing visible at the top.
2. **The way down** (five terraces, 9 m each, the fall free): Novice; reward: the open basin and the wreck below.
3. **The wreck and the cart trail** (bed 1.6 m, wall 3.4 m): Novice; reward: the salvage and the line that leads to the fall.
4. **Stops** (knolls and cairns to 3.3 m): Novice; reward: a view, each facing the fall.
5. **Tree columns** (branches every 3.5 m, 4 m apart): Novice; reward: the perch, a view of the fall or a crossing to a terrace. The tallest are bare past their crown: visibly more tree than a Novice can climb.
6. **The stones in the spray** (to 3.4 m): Novice; the foot of the fall's course.
7. **The way up the fall (new)**: below. Novice to a lookout, then not yet, then absurd.
8. **The hill** (the dome, shoulders and the den): see the recommendation.
9. **The roof's crystals and the second hole** (the new hole over the Lip): not climbable at all; the thing to see (light with a dark gap beside each cluster).

## The way up the fall: one course, four tiers (backlog 5 and 6)

Built from the stones' own rule, all `Round` and `Turned` shapes (no boxes), from the lake's floor at the fall's foot up its east bank, the fall flowing over it (it need not be a pure drop: roots and stones break it). **Planned reason for a course**: the fall is the old collapse's own spill; the earth under the roof is *magicked* stone, and the magic is strongest where the water cuts it, so the stones *grew* up the fall, nobody built them. Nothing creature-made; the den is, and it is the hill's.

- **Tier 1, foot cluster (0 to 24 m)**: stalagmites and boulders of many sizes, 8 steps of at most 3.0 m rise and 4.5 m gap, each stand 3 by 3 m or more (the sizes 2 to 8 m across, the tallest a few metres over the next). Novice makes it all, every mover too. **Reward at its top (24 m): a lookout stand 6 by 6 m** in the spray's light, with a view up the fall to the lid and the rent, and a thing to find (a lit crystal and its dark twin; a small cache). A Novice stops here, and sees what is above.
- **Tier 2, roots (24 to ~60 m)**: the rock gives way to **roots** of the surface trees hanging down the rent, laid as turned boards on the fall's face, each 7.6 m over the last with a 3.0 m gap: **out of reach** (Dual mage with her spring; the others when a class has their tools). Visible and plainly climbable by something, not by the Novice yet. A root stands where the next is in view; a ledge above bears a lit crystal.
- **Tier 3, floating stones (60 to ~110 m)**: the magnetism rule. Fixed in mid-air (a **solid**, magicked firm: pale, still) and **bobbing** ones (a **drift**, half-deflated: `sim::drift`, travel 1.5 m, a slow go of about 90 frames, a long stay) that sink when stood on. Light and dark in pairs, half a cycle apart (one rises as the other falls). Spacing at the out-of-reach rule, so they too are for a mover with a tool.
- **Tier 4, the lip (110 m to the lid)**: single rises of 14 m, the **absurd**: a chain of bare stones to the notch the fall pours off, at its edge something lit, large and seen from the Lip.

**Knobs** (to go in `underfall/course.rs`, level data, in the units above): `TIER_RISE` 300 cm, `TIER_RUN` 450 cm, `STAND` 300 cm, `FOOT_STEPS` 8, `LOOKOUT` 600 cm square, `REACH_RISE` 760 cm, `REACH_RUN` 300 cm, `ABSURD_RISE` 1400 cm, `BOB_TRAVEL` 150 cm, `BOB_GO` 90 frames, `PAIR_PHASE` half a period. The test file holds the first two pairs and their margins (80 % of the Novice, 120 % of its best, 85 % of the Dual mage with her spring).

## The hill: recommendation

**Reshape: keep the dome, the two shoulders and the den, and retire the crag and its three tread-ways.** Planned reason (backlog 5): the hill is the **spoil of the collapse**, the heap the big earth thing threw up when the ground gave way (the opening, backlog 3), and the den is where something burrowed into it. It is natural, walkable, and it stays as a place to be. The crag's 58 m wall and 76 treads are the "golden shrine": what it did (a way to 80 m, in sight of the fall) the course now does at the fall, as the owner pictured it. Costs: the crag mound in `layout::mounds`, the treads in `spray.rs` (`tests/fall_way.rs` loses its three ways and keeps the dome, the den and the atlas-floor test), 125 boxes freed for the course.

## Built (round 8, `docs/world/course8/README.md`)

The course is `underfall/course.rs`: the Novice's **one main line** (foot, lookout at 24 m, a winding line of hung stones with resting slabs, one hop onto the lid)
is the pit's exit, and the out-of-reach roots, floating stones (bobbing pairs as drifts) and absurd bare stones are **bonus branches** off it. The mound by the
fall and its three ways are as they were. The spray's field of stones is replaced by the foot.
