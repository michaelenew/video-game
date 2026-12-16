# Morph cut Z: the morph eats after the hunt, and says how hungry it is

Worker Z, 2026-12-16. Start it: `start underfall morph` (`morph-y` is the same
thing under its old name). Call: `docs/world/decisions/0109_morph_eats_after_the_hunt.md`.

**The rule is Y's, unchanged.** Caged in the wreck; the first meal is free and
is what opens the cage; after that it eats only once you have dealt
`MorphBlood` (120) damage to creatures since its last meal. Cut X (the clock)
is gone: its scenario, `Rule::Clock` and the `MorphMealGap` knob are removed
and the tuning rebaked. Waiting buys nothing, and there is no timer left to
wait out.

**What changed is that the rule can be read.** All four walkers asked why it
refused and what it wants; the rule was true and invisible.

| Walker words | Change |
| --- | --- |
| "Know why a feed is refused ('not hungry' versus 'wrong item')" (9); "see WHY it refused" (10) | A refusal now says which: *not hungry yet (sated, hunger 0 of 4) ... it is not the part; it fills as you hurt creatures.* There is one reason a part is refused -- how full the morph is -- and no part is refused for what it is, so the reply says that too. A "will not eat that" case does not exist, and none is invented. |
| "I do not know what changed" when it ate after the fight (11); "know which item the morph wants next" (12, who thought the rule was the order of parts) | The hunger is a reading, `hunger N of 4 (sated / stirring / restless / keen / hungry)`, in `obs` on the morph's line and in `morph`, and the pose follows it ("hungry, eyes on your pack: it will eat"). It starts at 0 after a meal and rises only with damage. |
| "Never dealt damage, so the morph never grew hungry again" (12); the hunger came "only at the threshold" (11) | Every step it rises is said in the reply to the blow that raised it (`the morph grows restless (2 of 4)`, then `the morph is hungry: it will eat now (4 of 4)`). Four steps (`MorphSteps`), so a newcomer sees the cause and effect inside a few blows. |

**Meal's lent virtue: kept** (a hide part is a ward, anything else an edge,
`MorphVirtue`/`MorphWard`/`MorphEdge`), applied by `play` around `advance`.

**What the virtue would need in `World`** to live in the simulation: per
fighter a `Lent` -- virtue kind (1 byte) and the frame it ends (`u32`, 4
bytes): 5 bytes, 8 aligned, so about **16 bytes for two fighters**. The edge
is a hook where a blow is credited, the ward where a hit is taken; both are
read from those two fields, so nothing else is stored. If the hunger rule
moves with it, add `fed: bool` and `blood: i32` per fighter (8 aligned): 16
more, **about 32 bytes in all**. The morph itself (genome, growth) stays
outside, as `keep` has it.

**What the place would have to hold:** the cage in the wreck in sight of the
spawn, parts lying near it (including a few easy repeats), and creatures to
hurt within a short walk of it -- in the stand-in the herd is about 110 m
away, which is a long way to carry the lesson.
