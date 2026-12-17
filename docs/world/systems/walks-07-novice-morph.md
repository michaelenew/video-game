# Blind round 7: the Novice with the morph at the hulk (2026-12-16)

Build: `claude/world-systems` cf15b8f6, `start underfall novice morph`, with `MorphFight` 30.
This is the coordinator's ask (c): one Sonnet walk and one Haiku walk, reported per model.

| walk | model | frames | died | meals (frame) | morph at the end |
| --- | --- | --- | --- | --- | --- |
| 24 | **Sonnet** | 36,693 | no (lowest 301) | 904, 5826, 18423, 21140, 34285 | grown, winged, sprung, lent Edge and Ward |
| 25 | **Haiku** | 36,169 | no (lowest 545) | 911, 24303, 34173, 36139 | 99% grown, flies, leaning lakestilts |

## Sonnet (walk 24): does it work? Yes.

- **The opening loop works end to end.** On the way to the cage they picked up parts and wreck
  pieces without trying. They freed the morph with a tooth and swung the maul until it broke, then took the spear.
  They used both salves at the right moments. The mail and the jerkin share one slot, and the game said so.
- **The meal gap at 30 s fought is right for a Novice who fights.** Meals came every 2-3 minutes of play,
  each after real fighting. A spam-feed was refused ("not hungry"), and the reply taught the rule.
- **It found a pattern against the Brackenmaw:** back off on the windup, hit in the opening, about 130 a
  cycle without being hit, taking it from 6131 to 4442. "Felt like a real discovery." They would go on.
- **Our fault:** at a wreck piece, `take` sometimes says "taking ... on the next frame" and has to be
  issued again (frames 554, 701, 717). This is the rig's `take_any` walking to a piece and then needing a second `take`.
  Fix: take on arrival, as a part is.

## Haiku (walk 25): does a newcomer understand it? Mostly.

- They read the loop with no help:
  - looted;
  - freed the morph;
  - used four salves at sensible health (810, 715, 635, 545). The wreck holds four pots, two carried at a time, and they came back for the second pair.
  - fed it talons from their own kills. The morph reached 99%.
- **The gap was long early:** from the first meal at 911 to the second at 24,303. For about 20,000 frames
  they were being chased by the Brackenmaw or walking, not fighting. The rule did its job: no fighting, no meal.
  The newcomer's wish was to *see* why: "a short line told me the morph's hunger state in the obs list".
- **Next for us:** put the hunger word in `obs` beside the morph's line, so it is seen without typing `morph`.

## Both walks wished for

- **To see the morph change and fight:** "I never saw it hit anything", and it stood 3 m from the Brackenmaw
  and did nothing. This is already with the owner, after walks 21 and 22. Not built.
- **A map, or a bearing to the herds and the den:** this is for the Underfall lead.

## Replay mismatch (walk 25, `score`)

`score` printed "DOES NOT REPRODUCE: this build ended somewhere else than the game did". The likely cause
is ours: the lent virtue is applied by `tend` *after* `advance`, so a replay of the inputs alone does not see it.
This is exactly the engine lead's reason for moving the morph into World. Worker S is building that now
(`bytes-plan-morph.md`); the check is that `score` reproduces a morph walk after S.

## For other seats

- **Rig:** `do attack` with nothing near walked the Sonnet tester 2,213 frames into the den. `do approach` walked the Haiku tester 3,275
  frames. Far wakes interrupt attacks. `do retreat` stopped at "14m clear" with the maw still on them.
- **Creatures:** the Brackenmaw hounds a Novice for thousands of frames. It is out of a Novice's reach
  (about 40 blows to take 830 of 7000), and the herd bolts.
- **Underfall:** long walks of 3,000-6,000 frames to the herds; the way west ends in cliffs.
