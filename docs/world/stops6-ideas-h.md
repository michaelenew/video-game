# Stops, round 6: rules (ideator H)

Status: ideas only, nothing built. Read-only pass; the lead commits.
Sizes: Novice (walk 7 m/s, held jump 4.0 m high, about 6.3 m long). Steps kept at 3.5 m or less, gaps at 5.5 m or less. Rewards are only up, a view, a shortcut, shelter, or knowledge.

**One constraint first.** A drift cannot come and find a player. Its position is a function of the frame number only (CLAUDE.md, `sim::drift`), so "some come find them" is not met by a moving box. The only thing in the sim that can come to a body is a creature, and creatures are the creature lead's. The rules below therefore make stops that are *placed to be found*, and leave the coming-to to the creature lead.

## The rules

**R1. Backbone cairns.** Walk the way line from the wake spot to the fall's foot. Every 60 m, take the nearest knoll of the table's own boulders (highest local `height` within 8 m) and stack it into a two-tier cairn. Reads: the way line, `height`, the boulder habit. Knobs: spacing 60 m, search radius 8 m, tier rise 2.5-3 m. Sees: a cairn on each bend, each the next thing to climb toward. Does: climbs two tiers, sees the next cairn. Made of: 2 boulder layers plus the table's own boulders. Boxes: about 3 per cairn, roughly 30 for the route. Test: every point on the route is within 30 m of a stop, and each stop reaches the next by MOVERS' plain jumps (`tests/stops_backbone.rs`).

**R2. Stone hops on the wet edge.** Boulders in the shallows where `damp` is 300-700 and the water edge is 2-10 m off. Reads: `damp`, distance to the edge, the way line. Knobs: cell 380, spacing 3-4.5 m, tops 0.5-2.5 m. Sees: a broken line of stones into the water. Does: hops to the fall's foot without wading. Made of: hard boulders from the existing kind. Boxes: about 25 per 100 m of shore. Test: a dry route to the fall's foot exists, every hop at most 5.5 m (`tests/stops_hops.rs`). Overlaps stops4 #1; this rule is its table version.

**R3. Log bridges over wet channels.** Where `damp` runs in a narrow line (under 6 m across) with dry banks, lay one hard log across at 1.5 m over the water. Reads: `damp` ridge, `height` on both banks, `Log` kind. Knobs: channel width 6 m, log girth 0.8-1.2 m, bank height difference up to 1.5 m. Sees: a fallen trunk across a channel. Does: crosses dry, a shortcut past the shallows. Made of: one hard log. Boxes: 1 per channel, about 4 per route. Test: every wet channel the route crosses has a log within 3 m, and the crossing is walked (`tests/stops_bridge.rs`).

**R4. Log stair up a bank.** Where the land slopes 25 degrees or more but under the climb limit, within 20 m of the way line, lay big logs as steps, one per 1.0-1.5 m rise. Reads: `height` slope, the way line, `Log` habit. Knobs: rise per step 1.0-1.5 m, steps 2-4 per bank, girth 0.6-1.0 m. Sees: a stair of trunks up a bank. Does: climbs one step per jump. Made of: 2-4 hard logs. Boxes: 2-4 per bank. Test: each bank's top is reached by a Novice's jump chain (`tests/stops_stair.rs`).

**R5. Lee alcoves under boulder faces.** Under a boulder lean where `lee` is over 700, add a low lintel to shelter a body: a flat box 1.8 m up, 2 m wide, over a floor. Reads: `lee`, boulder faces, `rock`. Knobs: `lee` threshold 700, lintel height 1.8 m, width 2 m. Sees: a dark notch under a boulder. Does: stands out of the rain of spray and off the line of sight. Made of: rock boxes. Boxes: 2 per alcove, about 10 in the route. Test: every alcove is reachable, and its floor is out of `lee`-shadow's sight line from the way (`tests/stops_alcove.rs`).

**R6. Lookout knolls.** Where `height` has a local maximum within 80 m of the way line, build a two-tier knoll (boulders). Reads: `height` maxima, distance to the way line. Knobs: search 80 m, tiers 2.5 m, the view must show the fall's foot. Sees: a knoll above the plain. Does: climbs for a view of the fall's foot and the lake. Made of: boulders. Boxes: 4-6 per knoll. Test: the fall's foot is in `on_screen` from each top (`tests/stops_view.rs`).

**R7. Sign stands.** Wherever four or more teeming signs (bones, shed scales, drag marks, prints) fall within 15 m of one another, put one flat-topped boulder, 1.0 m high, at the cluster's edge so a body can stand and see over it. Reads: the teeming table's sign kinds, cluster counts. Knobs: cluster size 4, radius 15 m, stand height 1.0 m. Sees: the signs from above. Does: stands and reads the cluster. Made of: one boulder. Boxes: 1 per cluster, about 6 in all. Test: each cluster has a stand within 4 m (`tests/stops_sign.rs`). Knowledge reward only; the creature lead decides what the signs mean.

**R8. Crystal shelves.** Under a crystal cluster that hangs 8 m or more over the floor (the crystal table), a rock shelf 3 m up under the cluster's lowest point. Reads: `crystals` table height and density. Knobs: min head 8 m, shelf 3 m, clusters per 60 m. Sees: a lit shelf under glowing rock. Does: climbs a shelf to be under the light. Made of: 2 rock boxes. Boxes: 2 per shelf, about 8. Test: each shelf is within 5 m of a cluster, and reachable from the floor by one jump (`tests/stops_crystal.rs`). The sim reads a pure table, which is allowed.

**R9. Rest landings on long climbs.** Where the land climbs more than 10 m over 40 m of way line, put one flat landing every 10 m of rise, 3 m wide. Reads: the way line's `height` gain, `rock`. Knobs: rise per landing 10 m, width 3 m. Sees: a landing in a climb. Does: stops and breathes before the next rise. Made of: one box per landing. Boxes: 1 each, about 6. Test: no gap between landings exceeds 3.5 m of rise (`tests/stops_rest.rs`).

**R10. Scatter of the fallen.** Along the way line where the wreck's pieces lie within 40 m, a hard shelf from the heap's rubble (`debris` heap) at a dry edge. Reads: the wreck's `PIECES`, the debris table. Knobs: 40 m, shelf 2.25 m. Sees: rubble with a flat top. Does: stands over the wreck. Made of: rock boxes from `debris`. Boxes: 3 per shelf. Test: each piece has a shelf within 6 m (`tests/stops_wreck.rs`).

## Ranked by density for cost

1. **R1 backbone cairns**: about 30 boxes, reaches every bend, and the other rules hang off it.
2. **R3 log bridges**: 1 box each, about 4 on the route, and each is a shortcut.
3. **R7 sign stands**: 1 box each, cheap knowledge, and the teeming table already supplies the places.
4. **R2 stone hops**: about 25 boxes per 100 m, but it is the same as stops4 #1 and needs its test first.

## Build first

- **R1 backbone cairns**: the route's spine. Every other stop is judged by whether it is within 30 m of this.
- **R3 log bridges**: cheapest route shortcut, with a test that the crossing is walked.

R4 (log stair) and R6 (lookouts) are the next two if the first pair tests well.

## Notes for the lead

- The "come find them" half is not a rule of the table: drift positions are frame-only, so the creature lead must own any stop that comes to a body.
- Nothing above adds a kind, an item or a creature. R7 and R8 read the teeming and crystal tables; both are pure, so no new sim state.
- Test files named above are proposals, not present in the tree.
