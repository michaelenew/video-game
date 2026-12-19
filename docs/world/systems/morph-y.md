# Morph cut Y: it eats what you have earned, and lends it back

Worker Y, 2026-12-16. Start it: `start underfall morph-y`.

**The lean: the morph is caged in the wreck, and it eats after blood.**

**When it eats.** The first meal is free (it is how it gets out). After that
it eats only if you have done `MorphBlood` (Oven, 120) damage to creatures
since its last meal -- a fight between every feeding. Ten easy parts in the
pack are worth one meal and a hunt; to feed it again you go and hit something.
The brake is what you did, not how long you stood still.

**When it will not.** It sniffs the part, lets it drop and goes back to its
place: the part is still yours. No number, no timer in the text.

**Discovery, with no tutorial line.** The morph is not at heel. It is in a
cage on its side in the wreck, in sight of the spawn when you turn round, and
the cage tells you only what is true: *still* when you come with empty hands,
*rattling, something straining toward what you carry* when you come within
`MorphSense` with a part in your pack. Feeding is how you open it -- the first
meal grows it out of the bars -- so the discovery and the first feeding are one
act. Later it follows. The place would have to hold: the cage, parts lying
in the wreck near it, and the wreck in sight from the spawn.

**What feeding gives.** The part's virtue, lent for `MorphVirtue` (Oven, 45 s):
a hide part (feather, plate, shell, pelt, chitin) is a **ward** -- it turns
`MorphWard` (30%) of every hit; any other (a tooth, horn, claw...) is an
**edge** -- your blows land `MorphEdge` (40%) harder. The through-line is the
owner's: an animal's part is a rule of its kind, and the player who carries it
plays by that rule for a while. The look still changes as in v1. A virtue
lapses, and the next meal needs fresh blood, so the loop is hunt -> feed ->
fight with it -> hunt.

**Where it lives.** `sim::appetite` (the rule and the virtue, pure), Oven knobs
"Morph", `play`'s `morph.rs` applying the ward and edge around the frame as
`loot_a` does armour. Zero `World` bytes. Not done: the virtue is applied by
play around `advance`, not sent as an input.
