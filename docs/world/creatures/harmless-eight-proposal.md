# The eight harmless animals of the cavern: a proposal (2026-12-24)

**Partly built** (2026-12-24: the mites and the lone curious scavengers eat what is killed; the rest not verified). Eight of the cavern's 33 animals are no danger to anybody
([hunts-2026-12-24-people.md](hunts-2026-12-24-people.md)). Harmless is not the fault. The question is what makes meeting each one worth something.

![The eight, as the boxes a blow is tested against, 20 m and 5 m from the eye; the dark bar is a 1.8 m person](harmless-eight-sheet.png)

The pictures are shapes only, without the game's skins. For the three swarms that is also what the game draws, by its drawing code: **each member is one plain box** 8 to 14 cm across,
hanging anywhere from the floor to 2 m up.

## The eight

Champion, one animal alone, 8 fights each. "Hurt" is damage taken of 1000, a regular player / a beginner.

| Animal (row) | Size, long x high | Health, speed | Attacks begun / landed a fight, beginner | Hurt | Why it is harmless | Proposal | Time |
|---|---|---|---|---|---|---|---|
| Mite swarm (0), 224 | 0.4 x 0.2 m each by design, spread 6 m | 262, 1.2 m/s | none | 0 / 0 | never moves at all | eats your kills | 1 h, tried |
| Spindly scavenger (1) | 0.6 x 0.3 m | 293, 1.3 m/s | none | 0 / 0 | runs, slowly | leads you to a lair | 1.5 h |
| Glowing spider swarm (5), 57 | spread 9 m | 293, 1.4 m/s | 6.4 / 1.4 | 23 / 43 | one rush, 3% of health; dies in 4 s | a wind-up you can see | 2 h |
| Hoofed den guard (9) | 0.5 x 0.3 m | 272, 2.2 m/s | 4.6 / 3.6 | 20 / 108 | small hits; dies in 8 s | what it guards heals you | 1.5 h |
| Sail-backed scrap picker (12) | 0.4 x 0.2 m | 259, 1.1 m/s | none | 0 / 0 | hides, shuffles 1.6 m at most | take it out | 0.5 h |
| Long-necked spitter (13) | 1.0 x 0.75 m | 343, 1.6 m/s | none | 0 / 0 | runs before it is in its own range | spits back | 1 h, tried |
| Taloned crawler swarm (19), 94 | spread 8 m | 313, 2.1 m/s | 6.4 / 1.2 | 0 / 40 | one rush; dies in 4 s | thins as you hit it | 2.5 h |
| Armoured stone roller (22) | 1.4 x 0.6 m | 413, 2.0 m/s | 9.0 / 2.5 | 28 / 90 | dies in 9 s | leave it | 0 |

Times are an agent's working time, with tests; a game build for screenshots is extra.

## One at a time

**Mite swarm (0).** It lives by the wreck, 12 m from the spindly scavenger and 19 m from a 4.5 m ambusher. It "eats the fallen" and is "drawn to
light", but **nothing in the game ever marks a fighter as carrying a light**, and the light rule answers "stand" before the eating rule is asked. So it
stands for ever. *Proposal:* let it go to a carcass it sees. Your kill then draws a cloud over it. *Tried and undone:* one line in `breed/brain.rs`; the
mites covered a scavenger dead 12 m off in about 15 s and a small ambusher 28 m off in about 25 s. No snapshot bytes. *Could go wrong:* it sees only ahead
of itself, so a kill behind it may go unnoticed; an animal that now moves may move a determinism pin. *Measure:* the share of kills within 30 m that the mites reach.

**Spindly scavenger (1).** Walk at it and it runs straight away from you, 22 m in the test, until you catch it. Its "herd" does not exist: the code
hands every animal an empty list of mates (`breed/world.rs`, `mates: &[]`). *Proposal:* what it bolts toward is the lair of the big ambusher 31 m from it
(row 29). Chasing the little one walks you into the big one. About ten lines, filling that list for this row alone; no bytes (lairs are a table).
It should stop once the ambusher is dead. *Could go wrong:* a beginner loses to that ambusher often, and may call it a cheat; it pulls only half toward the
lair and half away from you, so it may not arrive. Not tried. *Measure:* from 20 chases, how often the chaser ends within the ambusher's reach.

**Glowing spider swarm (5).** It wades in the near shallows, 24 m from a 3.9 m ambusher. Its one attack is a rush with a 28-frame wind-up, and, from
reading the drawing code, the cloud shows nothing in those frames but a turn. That falls short of "every threat is announced". *Proposal:* the cloud
draws tight and brightens through the wind-up, then pours at you and spreads out again. All worked out from the move's frame number: no bytes. Touches
`breed/swarm.rs`, `breed/world.rs` (`swarm_in`), `game/wild.rs`. *Could go wrong:* the area a blow hits shrinks with it, which is a fair opening but a
change; the three swarms share the code. *Measure:* blind walkers say whether they saw it coming.

**Hoofed den guard (9).** It sits on a den and does attack (a rush and a spray of spines), but each takes 2 to 3% of your health. Killing it, or anything
else bred, gives nothing that I found. *Proposal:* its den holds a clutch, drawn there; kill the guard and every fighter within 10 m gets a quarter of their
health back. It is then worth a detour before a big fight, which matters: what kills people here is company, and arriving hurt. Health is already in the
snapshot: no bytes. Touches the death in `Pool::hurt`'s callers and the drawing of its home. *Could go wrong:* a second life for every run (it dies once
a world, so only one); it is the first reward in the cavern, which is the owner's call. *Measure:* wins in company with and without the detour.

**Sail-backed scrap picker (12).** A forearm long, sees only movement, shuns light, runs from anything big. At 20 m it is a few pixels. Nine lairs are
within 45 m of its own, and only **four animals can be awake at once**, so near its home it takes a place from something worth seeing. *Proposal:* take it
out of the cavern (mark it extinct in `RELICTS`, `breed/world.rs`; the test that says none are extinct changes with it). No bytes. *Could go wrong:* that
corner, already one where players lose to the neighbours, gets a little harder; the food web counts 107 of them. *Measure:* which four are awake there.

**Long-necked spitter (13).** It has a 10 m spit it has never used: it runs from anyone within 14 m, so it is never both calm and in range.
*Proposal:* between 5 and 10 m it turns and fights instead of running. *Tried and undone:* it spat once a fight and hit 8 of 8, for 19 of 1000; a regular's
fight went from 5.6 to 6.0 s, a beginner's was unchanged at 18.8 s. So it works, and is small: a quarry that answers back, not a danger. To be more it would
need to run again after spitting (not tried). Two or three lines in `breed/brain.rs`; no bytes. *Could go wrong:* other animals that flee and have a
ranged move get it too unless limited to this row. *Measure:* spits a fight.

**Taloned crawler swarm (19).** A hunter that hears you and feels the floor; 94 boxes, one pool of health, gone in four swings all at once. *Proposal:*
**it dies piece by piece**: the number drawn follows its health, the rest drop and lie, and these crawlers, which have legs and no wings, stay on the floor
instead of hovering. Each swing then visibly clears some. Drawing only (`breed/swarm.rs`, `view/wild.rs`, `game/wild.rs`); no bytes, since the count is
health over full health. The same serves the mites and the spiders. *Could go wrong:* the blow area stays the full disc while few are left; lying boxes
may read as litter. *Measure:* screenshots at full, half and a quarter health from the fighter's camera; the frame budget.

**Armoured stone roller (22).** It swims, curls into a ball, and calls up a stone that hits for 44, and it lands: 14 of 27 on a beginner. In company a
beginner takes a third of their health and 3 of 8 fights run out of time. A regular kills it in 9 s. *Proposal:* **leave it.** It is a full animal with a
real move and a look of its own at 20 m. If anything it wants more health, which is tuning, after the owner has met it.

## Ranked, by what a player gains for the work

1. **Crawlers thin as you hit them** (19). Every fight with any of the three swarms changes; they are the plainest "blocks" of the eight.
2. **Mites eat your kills** (0). One line, tried, and the cavern is seen to live off what you do.
3. A wind-up you can see (5). 4. Scavenger leads to the lair (1). 5. The guard's clutch (9). 6. Take out the scrap picker (12). 7. The spitter spits (13).
8. Leave the stone roller (22).

**Do first: 1 and 2.** Together they make the swarms something to watch and something to hit. Third would be 5, sooner if a rush with no visible wind-up
is judged a broken rule rather than a missing nicety.

## What is measured, and what is not

Measured: fights by the scripted players (`bredfight`, Champion, 8, 14, 20 and 26 m, twice each, alone and in company), a walk-up to each animal from 20 m,
the two tries above, the lair distances, the pictures' sizes. Read from the code and not measured: the empty mate list, that nothing marks a light, what a
swarm shows in its wind-up, that nothing is given for a kill. Not done: other classes (the earlier report has all of them), the game itself on screen,
any try of the other six proposals.
