# Shelf lead -- status (ACTIVE from 2026-12-22, on line head 86e4b7ca)

- Job now (coordinator, 12-22): make the first minutes after climbing out of the Underfall worth it, by the owner's method (lure rounds, blind walks, start dense, natural shapes, intricate ground, build by rule then tune).
- Done earlier: S0 premise "the Moorings" (decisions/0002), accepted on 7 conditions, written for the old Underfall; evidence in docs/world/shelf-s0/. Now a source of lures, not a spec, until play says otherwise.
- Round 1: eight lures + the mountain BUILT (crates/sim/src/shelf/, tests/shelf.rs; 596 solids, 23 drifts; results shelf-r1/results.md); `start shelf` scenario at the climb-out; play sees and walks the roof (f09e1107). sim 2257 pass. Blind walks: this session predates the play servers, so a child cloud session ("Shelf round 1: blind walks") runs them (haiku novice slot 1, sonnet champion slot 2) -> shelf-r1/walks/. DONE 12-22 (plus a first pair on the older build): no lure paid anybody, three of four fell into the pit within 13 s; results.md "For the cut". Then the cut.

- Agreed with the Underfall lead (12-22): arrival is the waterfall exit at (-24, 574), feet y 190.2, facing ~west. Theirs: x > -36 (exit stone, hole, rim, spur, three broken rocks). Mine: everything else on top, incl. RISE (NW boulders) and PEAK (the two-horned mountain ~360 m west, top y 273) from summit.rs, moved to my own file; they delete theirs in the same step. Keep: a pull visible from the exit, walkable ground from it, a clear sight from the spur tip into the pit. Evidence: both blind walkers who got out went straight to the mountain, found it unclimbable, called the top "flat and empty".

- From Systems (12-22): the Novice takes their first class at the first broken rock by the exit, `underfall::summit::BROKEN[0]` (~(-26.8, 565), y 190; the Underfall's ground). It is where the player stops first on top, so what is seen from there is the Shelf's next pull. Lands on the line after the Underfall's rounds 14-15.

- Line merged at 0886386c (12-22; the Underfall's new climb and summit). Both theirs (summit::RISE/PEAK) and the Shelf's copy (shelf::peak) now stand on this branch: before the offer, check for a doubled mountain/landmark and tell the Underfall lead when ours is in so they delete theirs. Keep BROKEN[0] (-26.8, 565; the Novice's first class) in clear sight of the exit.

## Needs from other seats
- Look lead (12-22): draws the mountain and the top's ground from underfall::summit::PEAK/RISE; swaps to shelf::peak::PEAK (same 12 rows, TALL = 8) once ours is on the line -- whoever of Look/Underfall reaches the line second makes the swap; tell Look the head. When the round is ready for looks, send Look the pieces in the order players notice them, with a picture of each.
- Engine lead: land (a height field) on top of the roof -- today the roof's top is one flat plate at y 190 and only rock solids can go on it (land is one height per point, and that point is the cave floor). Until then, natural shapes are built from solids.
- Creature lead: the top's animals from the generator once the place is described (light, water, cover, height, food, magic).
