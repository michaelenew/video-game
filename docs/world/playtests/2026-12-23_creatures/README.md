# Fourteen blind walks among the creatures, 2026-12-23

Three questions from the coordinator, three first-time players each, ten minutes of game time a walk,
no hints. Each walk's report and own words are beside this file. The first seven were played before the
mends below; two (slot 1 `run4`, slot 2 `run4`) after them; three more, on
2026-12-23 after 15:19, are "The second round". The testers play through a text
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
all the same, against a steep bank that all but stops a body (below). The snap has no
mark and is what hit the first walker, three times. **Too hard bare-handed: not answered**; everybody
swung once or twice, touched nothing (mended: mostly the tool's fault) and ran, for three to five blows.
**With the wreck's spear and jerkin: a good fight.** The third (after the mends) speared it at its den,
was taken to 328 health by stomps and rakes, and won with two blows left on the shaft, one of
the two things they named as unexpected and a reason to go on.

## (c) A caster in the lake: do the shots and the longer warning read?

**The warning was not there** for the first two: the hunter was in the shallows and gave the land's
(mended). The third had all 75 frames, stayed where they were, and was hit.
**Shots read as useless for the Elementalist** (14 a bolt of 7000: "7000 health against hits of 14 to 208
did not tempt me") **and as confusing for the Dual mage** (the meters, the drain and the wings: died
once with the drain running unseen). **The Blood mage is the other way round**: left click held,
it took 6,300 from the hunter in under a minute in the water and came out at full health.

## The second round: two bare-handed Novices and an Elementalist, told nothing

Slot 1 and slot 2 `run5` played with the mends below; slot 2 `run6` also with the new pictures (fighters
in the game's pose, the player in every picture).

**Is it too hard bare-handed? It is not fought bare-handed.** Both Novices read the amber mark, dodged the
first pounce clean, swung once (one landed 38 of 7000, one was 2.9 m short) and left for good: "gave up on
fighting it". Neither died; it cost them 80 to 400 health over minutes of being followed, until it gave the
chase up. So it is a thing to run from, which is fair, and long, which was dull. Whether fists can beat it
is a question only the scripted hunts answer (23 of 40).
**Do they find the wreck's spear? Late, and by luck.** One saw the wagon's line after 5,563 frames and
stood at it after 14,178 (four minutes); the other woke beside it at 41,497, after falling down the hole.
The first took the spear and jerkin, the second the jerkin and the maul. Neither went back for the
Brackenmaw. Both lost time to the help's "a wreck behind you", which is true of another start (mended).

**The Elementalist: it is the class against its hide, not the water.** Her bolt is 55 before the hide and
15 on it, at any range with the fade off; the fade takes it to 13 at 5 m, 11 at 10 m and 9 to 11 beyond. For
comparison the Blood mage's sweep is 144. The walker hit it for 141 and 208 with Cataclysm, let the bot fight for
4,000 frames and had it down to 4,843 before dying to a pounce from behind: "I would not go back to
slugging the brackenmaw". Ten pounces hit them over the walk, four from off the
screen.

**New faults**: all three went down the hole in the roof, at least two without meaning to. **That was the
testers' picture and not the game's** (`hole/`: what a walker saw on the step before, the game from the same
place, and the picture as it is now): the roof, the hole's sides and the pit's floor were all one grey, and
the words never spoke of a drop. The roof was "bare" and "grey" there for the same reason: the game's is
turf with trees on it; nothing says what a
class change costs, or how to raise a stone; the walk to the great fall stops as "slow" at the lake (all
who asked). One walker got up the tower, the first to do it.

## The third round: two Novices with the new pictures

Slot 1 `run6` (the shore) and slot 2 `run7` (the plain), after the pictures had trees, the player and the roof's
hole in them.

- Neither took another figure for themselves, and the place was "a huge roofed cavern with its own forest". The one who
  reached the roof looked down the hole from its rim and jumped on purpose.
- **Fists were tried and worked**: a 3 m crawler killed bare-handed for 63 health; the Brackenmaw punched once for 128
  as it lay open after its pounce.
- **The Brackenmaw was fought by choice**, at last: with a maul of three blows and then fists, for half a minute,
  from 948 health to a death, leaving it at 4,826 of 7,000 (part of that the maul's). The other met it with a maul at its den
  and stopped at 569 health when the maul broke. Neither called it unfair. Both used the bot's `fight`, which trades blows.
- Still not found: the first step up the mountain. Still "flat green with nothing on it": the roof, whose pines the
  game draws from its own code and the testers' picture cannot read.
- New faults, mended: leaves and trunks between the camera and the player (the game cuts them away); the first line
  said a piece on the ground "cannot be taken", which is for somebody with a class.

## Mended from the nine

| Fault | Mend |
|---|---|
| Gave up a chase at 91% and let itself be killed | turns on a blow unless beaten (`thread.rs`) |
| Land's short pounce at a swimmer | the long one, by her water too (`maw_swims.rs`) |
| The camera inside the Underfall's cliffs | they hold it off like any cliff (`view/tests/camcheck.rs`) |
| `look at` then a punch went under it, or was thrown mid-turn | level close to; turn, then click (`play/tests/placed.rs`) |
| `score` told of a fight nobody played | says this start has no score |
| The blue figure not known to be the player | the start says so; and since the second round the pictures show them (a level look had left them out) |
| `get away` refused with a creature within 8 m | runs (`placed.rs`) |
| `do attack` swung 30 s at nothing | steps nearer, then says it cannot reach |
| Orange specks nobody could name | "a swarm, dozens moving as one" |

## Left for others

- **Shelf**: the first step up the mountain and the tower. Everybody who reached the top went to one or
  both and nobody got on: slabs that begin over a jump, with no sign of where. The commonest complaint of
  the nine. And the top is bare between the waterfall and the mountain.
- **Underfall**: the channel by (1.8, 291.7) has a bank 1.7 m high at about 45 degrees. It can be walked (measured
  by Underfall: 1.01 where the limit is 1.05), in the band where a slope takes three quarters of the pace; a dodge
  up it goes 0.4 m. If a dodge ought to carry up a slow slope, that is a rule of the simulation's, not this bank's.
- **Creature**: a scratch counts as hurt (it "limps away" at 6999 of 7000); the Blood mage in the water (above); the resting hunter does not stir when somebody
  stands beside it; nothing changes when it falls; small creatures give no sign of having died.
- **Systems**: the Dual mage's drain needs a louder warning, and the wings a word on how to use them;
  the Blood mage's own costs read as hits "from nowhere".
- **Rig**: `climb` ends at once under the mountain without a reason that helps; `go` gives up at the lake
  on the way to the fall; what a coloured beam means.

## The best of it

Climbing out through the roof into open sky, named by nearly everybody, and the first sight of the
falling water with stones winding up it. All said they would go on, for the places rather than the fights.
