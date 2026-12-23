# Nine blind walks among the creatures, 2026-12-23

Three questions from the coordinator, three first-time players each, ten minutes of game time a walk,
no hints. Each walk's report and own words are beside this file. The first seven were played before the
mends below; the last two (slot 1 `run4`, slot 2 `run4`) after them. The testers play through a text
tool with still pictures, and much of the swinging is its bot's: they can judge what reads, and much
less how it feels in the hand.

## (a) Bare hands on the first creature met: does it react, does it read?

**It reacts late, and the fight could not be seen.** Creatures stood still until a player was within a
few metres, then wound up a rush or a drop that hit for 30 to 94. Two punched the 0.9 m crawler: 64 a
hit, one had it from 331 to 11. Neither could tell what was happening, because the crawler keeps to the
cliff and the screen went grey (mended). Nobody knew whether a small creature had died or left.

## (b) A Novice and the Brackenmaw on land: fair, readable, too hard?

**Readable: yes, for the pounce.** Its amber mark on the floor was understood at once and two of three
dodged the first one. Later ones thrown from off the screen landed. The third dodged in time and was hit
all the same, against a bank that stops a body and does not look as if it does (below). The snap has no
mark and is what hit the first walker, three times. **Too hard bare-handed: not answered**; everybody
swung once or twice, touched nothing (mended: mostly the tool's fault) and ran, for three to five blows.
**With the wreck's spear and jerkin: a good fight.** The third (after the mends) speared it at its den,
was taken to 328 health by stomps and rakes, and won with two blows left on the shaft: "Killing the
brackenmaw with 2 spear blows left" was one of their two best moments.

## (c) A caster in the lake: do the shots and the longer warning read?

**The warning was not there** for the first two: the hunter was in the shallows and gave the land's
(mended). The third had all 75 frames, stayed where they were, and was hit.
**Shots read as useless for the Elementalist** (14 a bolt of 7000: "7000 health against hits of 14 to 208
did not tempt me") **and as confusing for the Dual mage** (the meters, the drain and the wings: died
once with the drain running unseen). **The Blood mage is the other way round**: left click held,
it took 6,300 from the hunter in under a minute in the water and came out at full health.

## Mended from these

| Fault | Mend |
|---|---|
| Gave up a chase at 91% and let itself be killed | turns on a blow unless beaten (`thread.rs`) |
| Land's short pounce at a swimmer | the long one, by her water too (`maw_swims.rs`) |
| The camera inside the Underfall's cliffs | they hold it off like any cliff (`view/tests/camcheck.rs`) |
| `look at` then a punch went under it, or was thrown mid-turn | level close to; turn, then click (`play/tests/placed.rs`) |
| `score` told of a fight nobody played | says this start has no score |
| The blue figure not known to be the player | the start says so |

## Left for others

- **Shelf**: the first step up the mountain and the tower. Everybody who reached the top went to one or
  both and nobody got on: slabs that begin over a jump, with no sign of where. The commonest complaint of
  the nine. And the top is bare between the waterfall and the mountain.
- **Underfall**: the channel by (1.8, 291.7) has a bank 1.7 m high at about 42 degrees: a wall to feet, a slope
  to the eye. A dodge into it goes 0.4 m, and `get away` ran a player into it and stopped.
- **Creature**: a scratch counts as hurt (it "limps away" at 6999 of 7000); the Blood mage in the water (above); the resting hunter does not stir when somebody
  stands beside it; nothing changes when it falls; small creatures give no sign of having died.
- **Systems**: the Dual mage's drain needs a louder warning, and the wings a word on how to use them;
  the Blood mage's own costs read as hits "from nowhere".
- **Rig**: `get away` refuses with a creature on top of the player (seven of the nine); `climb` ends at once
  under the mountain without a reason that helps; `do attack` swings for 30 s out of reach and does not
  say so; what a coloured beam means.
- **Look**: orange specks on the plain nobody could name; the player is hard to pick out in the water.

## The best of it

Climbing out through the roof into open sky, named by nearly everybody, and the first sight of the
falling water with stones winding up it. All said they would go on, for the places rather than the fights.
