# Morph cut X: a companion with a stomach on a clock

Worker X, 2026-12-16. Start it: `start underfall morph-x`.

**The lean: the morph is a creature, and it is fed like one.** It is found
(a limp blob under a split crate in the caravan's wreck: walk to it and it
takes to heel), and it eats on its own time.

**When it eats.** The first meal is free. After that it will not eat again for
`MorphMealGap` (Oven, 30 s of game time) -- by the clock, whatever you have
done in between. Feeding it the same easy part ten times in a row is one
meal and nine refusals; the only way to feed it more is to wait, and so to
carry what you find a long way before you use it.

**When it will not.** It turns its head from the part and the part stays in
your pack. Nothing counts down and no line says when: a morph that has
eaten lies by your foot and does not look at your pack; a hungry one follows
with its head turned to it. That posture is the whole signal, and it is the
same posture that discovers feeding.

**Discovery, with no tutorial line.** The wreck holds a few parts (stand-ins
for what creatures will drop). A newcomer walks into one (walking into things
takes them up) and from then on the morph's own line in `obs` changes: it
follows *nosing at your pack*. A player who has `bag` and `feed` in front of
them and a creature pointing at a thing in their pack does the obvious
thing. The place would have to hold: the morph in the wreck, parts lying
within sight of it, and a pack that is visible somewhere.

**What feeding gives.** Its look only -- the owner's v1 reward ("each trophy
makes a clear difference", 0022 §12): a first egg starts it as that
creature's young, each part after is one visible step. The clock is the
brake; the reward is the sight. Nothing is lent to the fighter.

**Where it lives.** `sim::appetite` (the rule, pure), Oven knobs "Morph",
`play`'s `morph.rs` (the wreck, the heel, `bag`/`feed`). Zero `World` bytes.
