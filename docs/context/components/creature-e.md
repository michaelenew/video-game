# Components: creature (part e, the Underfall's crossing fighters)

The five bred kinds the Underfall crossing is fought with; format in [the catalogue](README.md). Sources read 2027-01-02: the Underfall lead's message, `places/underfall-exchange.md`, `creatures/fight-sheet.md`.

### ford-hunter
- is: A big six-legged hunter waiting in the shallows of the first ford that pulls prey in, rushes, stomps with a raised foot and slams its rear, each of which floors a fighter who is hit. It chases a walker who ignores it. Could be the model for a fight whose danger is read from the floor.
- aka: kind 4, the ford hunter, the six-legged hunter, the first ford animal, the stomp
- kind: creature
- state: BUILT; the chase and the floor marks are ON BRANCH claude/underfall-threat; backing away from it is not yet punished
- lives: `crates/sim/src/breed/homes.rs`; [crossing fights](../places/underfall-exchange.md); [fight sheet](../creatures/fight-sheet.md)

### den-guard
- is: A large scavenger holding the far lip of the second crossing at its den that charges and belly-flops, either of which floors a fighter. It chases and shows its lane and landing the way the ford hunter does.
- aka: kind 7, the den guard, the den fight, the scavenger at the den
- kind: creature
- state: BUILT; the chase and the floor marks are ON BRANCH claude/underfall-threat
- lives: `crates/sim/src/breed/homes.rs`; [crossing fights](../places/underfall-exchange.md); [contact at the den](../places/den-contact.md)

### spitter
- is: A small ranged hunter near the den that spits stones and bites up close but is too small to knock anyone down. Its shot is aimed ahead of a walking target, so it can make a fighter watch two animals at once.
- aka: kind 17, the spitter, the stone spitter, the led shot
- kind: creature
- state: BUILT; the led shot is ON BRANCH claude/underfall-threat
- lives: `crates/sim/src/breed/homes.rs`; [crossing fights](../places/underfall-exchange.md)

### armoured-swimmer
- is: A small plated swimmer off the far bank where the sand narrows that conjures stones and rushes from the water. It wounds and staggers but cannot floor a fighter, and it ambushes and chases along the shore.
- aka: kind 22, the armoured swimmer, the plated swimmer, the shore ambusher
- kind: creature
- state: BUILT; no pictures yet of its floor marks
- lives: `crates/sim/src/breed/homes.rs`; [crossing fights](../places/underfall-exchange.md)

### far-shore-hunter
- is: A large charger grazing the far shore that rushes hard, floors any class it hits, and throws stones. Could be the crossing's last hard test.
- aka: kind 23, the far shore hunter, the far-shore charger
- kind: creature
- state: BUILT; no pictures yet of its floor marks
- lives: `crates/sim/src/breed/homes.rs`; [crossing fights](../places/underfall-exchange.md)

### ledge-charger
- is: A tall grazer-ambusher (about 4.5 m long, 2.8 m tall) that guards the lookout's shelf over the lake: it charges along a lane that runs off the lip, and a fighter who sidesteps sends it over the edge into the water. Could be the template for any fight won by using the terrain's edge rather than by damage.
- aka: kind 29, the ledge animal, the shelf animal, ledge fight animal, lookout shelf animal
- kind: creature
- state: ON BRANCH claude/underfall-threat: built and tested; open rule: a charge that connects should stop at the lip, not yet true on the land shelf
- lives: [the lookout's shelf](../places/underfall.md); `crates/sim/tests/underfall_ledge.rs` (on the branch)
