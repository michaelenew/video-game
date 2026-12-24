# The great trunk as a tree, on its new solids

Read /home/user/video-game/target/look20-common.md first; it binds you. Display :43 unless told otherwise. Pictures docs/world/look20/trunk/.

The coordinator, on what is drawn now: "from the lake [it] reads as a wooden TUB: even vertical staves and level hoops of orange and brown, a ruled silhouette, a drum for a head. A living trunk this size has a few great buttress roots that flare unevenly into the water, deep furrows that wander and fork, and bark colour that changes with height (wet and mossy low, pale high), never level bands ... do not lose the awe to the rule."

START: merge `origin/claude/world-underfall` into your branch. Its crates/sim/src/underfall/root.rs is the trunk's new shape, solids and drawing from one table: `shaft_radius(y, turn)` (four swells), `ROOTS[k]` with `root_length`, `root_at(r, s)`, `root_half(node, y)`, `BOUGHS[k]` with `bough_at`, and `trunk_radius(y, turn)`. Read its header and docs/world/trunk25/. You change nothing in crates/sim. Fetch again before you finish: Underfall is adding a way up (burl, two shelves, limbs) to the same file.

Use 1103c921 or later: its rough spots are mended and the roof's `geology::ROOTS` start at the boughs' ends. The solids still stand up to 0.59 m proud of the smooth face on the long root's crest and 1.1 m shy at the roots' tips by the water (21 of 4,042 samples over 0.8 m). So there the smooth function alone breaks the rule in 3: push the drawn face out or in there, or put the tip under the water, rather than loosening the test.

BUILD (crates/game/src/forms/bark.rs, numbers in crates/look/src/growth.rs, whose STEM_SOLID_HEAD, the old drum, goes):
1. One mesh for shaft and boughs from `trunk_radius`; one mesh a root from its centre line. Never a box or a taper a mesh: there are 604 solids. The solids themselves are not drawn.
2. The joins: a root swells out of the trunk over its first 20 m and its furrows run on up the shaft; a bough grows out of the shaft and on into the lid. Round off the joins between shaft, swell and bough only inwards, or up out of reach.
3. The rule: the drawn face stands at most 0.15 m outside the solids and 0.5 m inside them wherever a body or a camera reaches. Extend today's test to the roots. Where the stepped solids make that impossible on a smooth face, list the root and the distance along it for the lead; do not loosen the test. Above reach (from 66 m) up to 1.4 m is allowed.
4. Bark: no level band and no even stave. Furrows 1 to 6 m wide, unequal, wandering, forking and rejoining, gathering toward where each root leaves; plates broken at slants. Along a root the grain runs along the root.
5. Colour by height with no edge anywhere: near black, wet and mossy at the water; brown; grey and pale high up. No orange. The side toward the fall lit, the other in shade. Moss in clumps on the tops of roots and under ledges in the bark. No line where shaft meets head at 66-75 m.
ORDER, a look at each: shape in plain grey; bark; colour. Show me nothing; judge each yourself against the words above and go on.

JUDGE from the lake (-20, 590), the wake ledge (the bare bay is the whole view there), the foot at 30 m, standing on the long root, and looking up between two boughs. Same places before and after. It should make somebody stop. It is fog and dusk in there: see that it still reads as a tree and not a black shape.
COST: triangles before and after; draws; frame time in alternated runs at the foot and from the wake, or "not measured".
