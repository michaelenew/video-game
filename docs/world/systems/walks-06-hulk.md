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
