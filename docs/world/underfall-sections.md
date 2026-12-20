# The Underfall's sections, by "up, and just out of reach"

**Corrected 2026-12-19 by the owner** (below, "The one objective"). The owner's ruling (2026-12-19, `docs/design/plans/world-engagement.md` §2g; brief: `docs/world/lead-brief.md`): the first levels reward going **up**; some climbs the Novice can make (reward at the top), some it visibly cannot yet, at least one absurd, and something visible at the top of each. Backlog 5 (the way up the fall) and 6 (magic like magnetism) are folded in. School of the place: **stone** (earth), light with dark in pairs (the crystals' glow; a dark twin for every lit thing). L1 holds: the wake spot is open ground with the climbs in sight (L2), none a corridor.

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

## The one objective (the owner, 2026-12-19, verbatim in the coordinator's order)

"This first section is an intro. It's a pit with one clear objective - get to the waterfall, ascend, escape the pit." The caravan fell in **at the wake end**, far from the fall (the wake spot is at z 24, the fall at z ~575): the cascade of rubble you wake on and the wreck on the landing beside it are the collapse. You cross the pit to the one way out: **up the fall**. Restricted free roaming: the stops and fights lie between the wake end and the fall, and nothing invites wandering off for good. Out of reach means **bonus branches** off the way out, never a gate on it. The first plan here had the Novice's reach end partway up the fall; that was wrong, and is withdrawn.

## The sections

1. **The Lip and the wake spot** (45 m over the plain): the caravan's collapse, the wreck in the first look (round 8: on the landing, 16 m off). Seen at once: the fall at the far end, and the sunlit rent over it -- where you are going.
2. **The way down** (five terraces, 9 m each): Novice; the salves lie down it.
3. **The crossing**: the cart's trail, the stops (knolls and cairns to 3.3 m, each facing the fall), the tree columns (perches; the tallest bare past their crown -- a bonus, out of reach). The fights are here. Every route leads on toward the fall.
4. **The stones in the spray and the talus** (to 3.4 m): the foot of the way out.
5. **The way out, up the fall**: below. Novice, foot to lip and out.
6. **The bonus branches**: off the way out and elsewhere in the pit, out of reach, one absurd.
7. **The roof's crystals and the rent**: not climbable; the thing to see from everywhere, light with a dark gap beside each cluster.

## The way out: one main line the Novice climbs, foot to out

All `Round` and `Turned` shapes (boulders, stalagmites, root shelves, fixed stones), winding up the fall's bank, never a staircase; every step inside the **Novice tier** (rise <= 3.0 m, gap <= 4.5 m, stands >= 3 m), with a wider resting stand every so often -- the first the **24 m lookout** (6 by 6 m, a view up to the rent). It goes from the lake's floor at the fall's foot to the lip the fall pours over and out onto the surface: the pit's only exit. **Planned reason**: the earth under the roof is magicked stone, strongest where the water cuts it, so stones grew up the fall and roots of the surface trees came down the rent; nobody built it. **Test**: the Novice (pilot) and every class in `MOVERS` walk it end to end, foot to out (`tests/underfall_course.rs`).

## The bonus branches: out of reach, never in the way

Side climbs off the main line at the **out-of-reach** rule (rise 7.6 m, gap 3.0 m: the Novice fails, the Dual mage's spring makes it): roots on the fall's face, and the magnetism rule's floating stones -- fixed in mid-air (a solid, pale and still) and bobbing (a drift, half-deflated, travel 1.5 m, light and dark in pairs half a cycle apart). Each has something visible at its top: a lit crystal and its dark twin, a cache ledge. **At least one absurd** (rises of 14 m): only the Elementalist's stones and the Dual mage's wings. Tests: the Novice fails a branch; the Dual mage makes it.

**Knobs** (`underfall/course.rs`, level data): `TIER_RISE` 300 cm, `TIER_RUN` 450 cm, `STAND` 300 cm, `LOOKOUT` 600 cm square, `REACH_RISE` 760 cm, `REACH_RUN` 300 cm, `ABSURD_RISE` 1400 cm, `BOB_TRAVEL` 150 cm, `BOB_GO` 90 frames, `PAIR_PHASE` half a period.

## Something with intent lives here (the owner, 2026-12-19; a standing principle)

"Something with intent has recently interacted with this specific place, I wonder what that thing is. And I should probably be wary." Order against the pit's randomness is a tool in the toolbox, not a quota ("2-3 of these in every place will feel flat quickly"): the Underfall gets **one** sign of intent, the builder's spiral with its den, unexplained. **One interest per place**: nearness suggests things relate, so unrelated interests are not put close together.

- **By the fall: random natural rubble and the wild course only.** The mound by the fall becomes a plain rubble pile (round 9); no ordered work there.
- **The builder's work moves far from the fall** (round 9, with the land): the spiral becomes a stop on the crossing, its own point of interest, with the den beside it. Nothing else of the kind; animals' marks (dens, nests, webs, scratches) are the Creature lead's to look into. **The maker**: a stone-school animal that sets stones with its crusted forelimbs (`docs/world/creatures/magic/stone.md` section 2, Hurl); the creature is the Creature lead's to make, a want in the offer.
- **Round 9 (done, `docs/world/land9/README.md`)**: the crag, its treads and the den moved to the neck's west bank, 350 m from the fall, as one stop on the crossing; the mound by the fall is rubble. Nothing ordered is near the fall.

## Built (round 8, `docs/world/course8/README.md`)

The course is `underfall/course.rs`: the Novice's **one main line** (a braided foot to the lookout at 24 m, then 78 hung stones winding up with a resting slab every ninth, one hop onto the lid past the notch) is the pit's exit, walked foot to lid by the Novice and every mover; the out-of-reach roots, floating stones (two bobbing light/dark pairs as drifts) and absurd bare stones are **bonus branches** off it, each ending on a ledge with a crystal pair. The mound by the fall and its three ways are as they were (interim). The spray's field of stones is replaced by the foot.

## Round 9 (`docs/world/course9/README.md`): the first step, and the cost

The foot begins on the **apron** (the land lead's dry land at the fall's foot): a broad boulder a hand over it, a plain step up, a few
low boulders that meet at their feet (no lane to wade), hung stones above them, tall spires behind and beside only. The lookout's pillar
is three stacked rocks (the camera is no longer inside it). 103 stands (was 137); the course draws at +2.9 % of the picture's vertices at
the steady state (was +11.3 %). Round 8's readings of those counters were taken before they settled.

## Next: more land on the way to the fall (the owner, 2026-12-19)

"This isn't a game about swimming." The crossing from the wake end to the fall is to be walked on land: the lake becomes pools and channels between natural land bridges, with a floating island or two (magicked stone, a drift or a solid) and stone ledge overhangs. The Novice's whole line, wake spot to lip, goes without wading, and nothing depends on walking the lake bed (swimming is the engine and Creature leads' to come). Round 9's first item.

## Built (round 9, `docs/world/land9/README.md`)

The crossing is land: 110 mounds of land bridges, pools and channels (`layout::CROSSING`), a main way along the cart's trail and over the lake and a second by the east bank, both dry and walked by the Novice (`tests/underfall_land.rs`), ending on **the apron** at the fall's foot (`layout::APRON`, centre (3, 540) m, 14 m across, 0.5-1.6 m over the lake) that the course's first step rises from. Two floating islands (one fixed, one a bobbing drift) and three ledge overhangs (`underfall/crossing.rs`). The builder's spiral and den stand on a plateau on the neck's west bank; the mound by the fall is rubble. Stops are on dry ground.
