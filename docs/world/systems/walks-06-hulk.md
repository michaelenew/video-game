# Blind round 6: the morph and the Novice at the hulk (2026-12-16)

Build: `claude/world-systems` ac1db89d. The checks were all green, and `target/release/play` was rebuilt from it.
Two walks, both **Haiku**, so they judge whether a newcomer understands
(the one Sonnet slot was building worker K). There is no Sonnet judgement in this round.

| walk | model | scenario | frames | died |
| --- | --- | --- | --- | --- |
| 19 | Haiku | `start underfall morph reaver` | 36,103 | no (lowest 390/750) |
| 20 | Haiku | `start underfall novice` | 36,163 | no (lowest 673/1000) |

## Systems findings

**The Novice's loot works for a newcomer (walk 20).** They went from the spawn to the
wagon with `do goto`, took the mail coat, the maul and both salves,
and swapped the maul for the spear (the game said where the maul would lie).
Both salves mended at the right moment. The mail halved blows, then broke
("rings pop") after about 5 hits.

**The morph's loop is learned at the hulk (walk 19).** They picked up parts on the way and found the cage,
and the first meal let the morph out. They read the four hunger words
(stirring, restless, keen, hungry) as hunger rising with fighting, and fed a
talon at the right moment. The wing ("it can fly") was "the most interesting
thing in the game".

**The meal gap at 90 blows is long.** In walk 19, meal 2 came at frame 26,718,
about 7.4 minutes in, after roughly a dozen kills spread over long chases. The coordinator
asked for a longer gap, and this is longer. A newcomer saw one change in ten
minutes, which may be too little. The two measurements so far are about 40 blows a minute on the
herd and about 128 a minute on the Brackenmaw. Hold at 90 until a Sonnet
walk judges it. 60 is the next value to try.

**Healing: evidence for the survival question.** Walk 19, as the Reaver, sat at
390/750 for about 9,000 frames with nothing that mends: "I did not want to take more unseen hits".
Only the Novice carries salves. This is the first walk where running out of
health, not running out of food, is what ended the play. Recorded for the survival
decision. It points at mending (salves for every class, or rest), not at
hunger or thirst.

**Kill drops: not seen in the Novice walk.** Walk 20 made one kill late
and did not look for a part. Walk 19 picked up several talons from kills, so drops
work in the morph scenario.

**Wishes on our seat.**
- See the morph's hunger without asking.
- Know which way the cage is: `cage d61 R26` was not enough for them.
- Take meat from a carcass. That is a creature-lead question and an idea for later.

## For other seats

- **Creatures:** the Brackenmaw chased the Novice for about 10,000 frames, and nothing they tried shook
  it off: retreat, ledges, distance. Unseen jabs from lakestilts gave
  "-40 from nowhere you can place" six times in walk 19. The herd bolts within 3-5 m, so
  kills took thousands of frames.
- **Rig:** `do attack` loses a fleeing target every few hundred frames, and `goto` without `do`
  is "no command". `do retreat` ended at once ("14m clear") with the maw 18 m
  off, a known fault. Move names (repel, whirl, skewer) mean nothing to a newcomer.
- **Underfall:** they found a cave with water and a hole to the sky (walk 20, frame 29,194).
  The roof is already on the Underfall's list.

## Walk 21 (Sonnet, `start underfall morph elementalist`, 36,836 frames, died once)

This is the Sonnet judgement on the meal gap, and it is a **fail by class**. The
Elementalist took the Brackenmaw from 7000 to about 4056 hp across two fights
(Cataclysm, Fire pillar with burn ticks, bolts). She killed a lakestilt and
wounded others. The morph read "5 blows struck" by frame 8919, sat at "sated 0 of
4" for the whole walk, and never ate a second time. She could not work out
what feeds it.

A melee fighter lands 40-128 blows a minute, and a caster lands a few big ones.
Damage over time is not counted at all. Counting blows starves casters, just as counting
damage overfed crowds. **The rule is changing to seconds of fighting**: a
second counts if any damage of hers landed on a creature, burns included, about
60 a meal. This is worker M, `claude/world-systems-m`.

The rest of the walk is for other seats:
- **Survival:** health did not come back at 340 for about 4,000 frames.
- **Engine and Underfall:** the death woke her at the spawn and she walked on. The waking fix holds, and the morph
  survived her death.
- **Creatures:** the Brackenmaw "limps away to its den" at about 4,000 hp. The herd bolts, and running targets dodge bolts.
  A herd tagged "far" took no damage at 3-7 m.
- **Underfall:** the water column cannot be walked into, and the walk was long and empty.

## Walk 22 (Sonnet, `start underfall morph elementalist`, 36,094 frames, died once), on 729c962c: seconds of fighting

The meal rule could not be judged, because she hardly landed damage. `score` showed
bolts **16 thrown, 0 landed**, with her look pitch at -45 to -77 up close (the
rig's known look-pitch drift). Her first damage on the Brackenmaw came at frame 2589:
a 33 from a fissure. Later she landed a few cinder sprays, cataclysms and one fissure on
the herd. The morph read **6 s fought** for the whole walk and never got hungry.
A rule of seconds fought cannot feed a player who lands damage in 6 seconds out of 600.
Whether 60 is too many waits on walk 23, a melee newcomer.

Other findings in this walk:
- **Kill drops:** a young lakestilt's kill dropped a talon, and it was picked up. This is confirmed.
- **She expected the morph to fight beside her** ("it only follows"), as walk 21 did. It is a pet,
  not a fighter. Whether it should fight is a design question for the owner, not something to build yet.
- **Rig:** bolts aimed into the ground at close range (look pitch). `do dodge l` barely moves,
  while `raw a+dodge` works. `goto` said "stuck" during hitstun.
- **Creatures:** the Brackenmaw tracks at walking speed for about 5,000 frames, then limps away to its den.
- **Underfall:** an 8 m wall stands back up to the spawn plateau, against a jump of about 5 m.

## Walk 23 (Haiku, `start underfall morph champion`, 36,093 frames, no death; lowest 120/1000), on 729c962c

The Champion fought the herd hard from frame 3,317 to 6,581, killing about eight
lakestilts in about a minute. The morph went **stirring (1 of 4) at 5,006 and restless (2 of 4) at 6,546**,
then stayed at 2 for the rest of the walk. A whole herd fight is about **30 s fought**,
half a meal at 60. There was no second meal in ten minutes.

**Call (systems lead): `MorphFight` 60 -> 30.** This is one meal per real fight, judged across walks
19-23. Since the gap was lengthened, no walk has seen a second meal inside ten
minutes except walk 19's at 7.4 min. At 30 a fight like this one feeds it once, which is still
far from the old meal every 10 s that the owner wanted stopped. Kill drops gave talons
to feed it with.

**Health, third walk in a row:** 120/1000 from frame 12,581 to the end with no way to
mend. "Every fight became a risk". This is the third piece of healing evidence, after walks 19 and 21.

**Other notes:**
- **Hits:** `score` gave sword 66 thrown, 4 landed against fleeing lakestilts. The herd outruns a
  Champion (creatures).
- **Getting lost:** long walks with nothing in view; they wished for a compass or map.
- **Rig:** the walker saw an "ip_reminder" block inside several tool results. That is the
  harness, not the game's text, but the rig lead should know testers see it.
