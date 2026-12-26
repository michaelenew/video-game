# Systems cut A: the Novice is the clicks, and the wreck is what you hold

Worker A, 2026-12-16. Start it: `start underfall novice-a`.

**The lean: looting changes what your clicks do.** The Novice is the
Champion's body with almost nothing bound: move, jump, crouch, one dodge, and
**one click** that is a poor plain swing (the Sword, only 40% of its damage
lands bare-handed). `rmb`, `mmb`, `q`, `e` do nothing -- they are what a class
will be. The caravan's wreck lies on the Lip behind the spawn, four things,
each a felt difference:

| Thing | Slot | What changes |
| --- | --- | --- |
| guard's spear | weapon | the click becomes the Spear: reach 3.4 m, slower (10/3/14), full damage; ~14 swings, then the shaft splinters |
| wheelwright's maul | weapon | the click becomes the Hammer: 20/4/26, full damage, ~7 swings, then the head works loose |
| boiled jerkin | body | 25% of every hit is turned, ~300 damage, then it splits |
| mail coat | body | 50% of every hit is turned, ~600 damage -- and the next dodge is not ready for 90 frames after one |

**Found:** lying on the Lip, in sight from the spawn if you turn round (the
spawn looks at the drop; the wreck is behind it). **Taken:** walk within 3 m,
`take`. **Swapped:** `take` in a full slot sets the old thing down where you
stand. **Lost:** wear -- a weapon by swings, armour by damage turned -- and
the Novice is bare again, which is the loop that sends you back to the wreck
and then down to the creatures for more. No item is ever on the wire as
anything but the click it makes.

**Where it lives (no `World` bytes taken: 0).** `sim::novice::Kit` is two
pure functions: `press` turns the buttons the player sent into the buttons a
Novice's hands have (and remaps `lmb` to the weapon's own button), `soak`
gives back the share of a hit the armour turned. The kit is the player's own,
like `game::bag`, outside the world. Seven Oven knobs, family "Novice", all
appended. `play` (`crates/play/src/loot.rs`) holds the wreck, `take`, `gear`
and the `loot` lines of `obs`; it applies the kit around the frame.

**Not done, said plainly:** armour and bare-hand damage are applied *around*
`advance` by the player's own game, in `play`; wiring them into the game's
own frame and sending the kit's choice as an input (as `Destination::Feed`
sends an item) is the netcode step left. The wreck is a table in `play`, not
a thing the game draws. The morph in the wreckage is not in this cut. A
Novice is nowhere in versus: it is a flag of a `play` session, not a `Class`.
