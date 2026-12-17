# Walks, round 5: the morph with kill drops (2026-12-16)

Build: `claude/world-systems` 3ce591b5 merged (kill drops, worker G),
`target/release/play`. Prompt only `start underfall morph <class>`.

## Walk 16 -- Sonnet, reaver, slot 3

Did not die; stopped at frame 36,827, hp 252/750. Killed the Brackenmaw
(3,064) and many lakestilts.

| Question | Evidence (frame: what the walker said) |
| --- | --- |
| Rule learned? | 417: "fills as you hurt creatures"; fed "each time" hunger reached 4 of 4 in the Brackenmaw fight. |
| Drops seen and used? | **Yes.** 3,064 the Brackenmaw "dropped a claw"; 3,094-7,050 "fed the dropped talons to the morph". |
| Loop closes? | **Yes, and then some: 25 meals** by 31,087 (`score`). "The feed-when-hungry loop gave me a reason to keep fighting." |
| Morph changed? | **No, visibly.** "The morph stayed 'young hornback' after 25 meals"; "100% grown". Would go on "if the morph visibly changed." |
| Pickup | 4,598, 5,597, 28,979, 29,561, 30,307: `goto`/`attack` stopped 1.4 m short of a dropped part, which is taken at 1.2 m; five times by hand. |
| Wishes | Walk onto a part to take it; be told what the morph is turning into; buff messages that say what they are; the first `obs` to point at the parts behind. |
| Other seats | Could not get back to the start ledge (8 m climb, 20,155, 22,731) -- before the Underfall's rubble flights were merged. Far herds bolt faster than you close. |

## Walk 17 -- Haiku, champion, slot 1

Did not die; stopped at frame 36,026, hp 760/1000. Never fought the
Brackenmaw; killed many lakestilts.

| Question | Evidence (frame: what the walker said) |
| --- | --- |
| Rule learned? | 548: refused, "fills as I hurt creatures". "Not obvious at first." Then fed each time hunger cycled "restless, keen, hungry". |
| Drops used? | **Yes.** 2,672 fed "a lakestilts talon"; "kept killing lakestilts ... feeding talons whenever the morph was hungry". |
| How often? | 10 meals by 5,907 (under 2 minutes of play), "grown 100%" and still formless. |
| Pickup | 4,555: `take` at 1.7 m from a talon answered with the Novice's no-loot line; `goto` "arrived" 1.6-2.5 m off a part; stepped on with `raw w`. |
| Wishes | A map or compass; hunger shown before feeding; `take` for parts; growth and meals on screen. |
| Bored | 5,158-8,580 and 25,312-33,854: "aimless wandering ... no clear goal". |

## Walk 18 -- Haiku, reaver, slot 2

Two runs: died at 15,759 (the Brackenmaw, in a pit), then **could not
move after waking** and restarted; run 2 to 21,687. hp 410/750 at the end.

| Question | Evidence (frame: what the walker said) |
| --- | --- |
| Rule learned? | 417: refused, "it is not the part; it fills as you hurt creatures"; fed at "hungry 4 of 4" after hits. |
| Drops used? | **Yes.** 6,761-7,756 talons picked up "by walking onto them" and fed. |
| How often? | **12 meals by 7,756** (about 2 minutes of play), 100% grown. Then "hungry, nothing in your pack" for 13,000 frames. |
| Changes seen? | Liked them: "egg -> hornback, feather -> wing, talon -> walk/sprung, tooth -> head/crowned ... a good hook". But "It has grown smaller" on a talon at 100%. |
| Bag | 6,355 and 6,559: "fed the egg by mistake ... bag indices shift after each feed"; the egg restarted the morph as a young hornback. |
| **Frozen after waking** | 15,909-16,474: woke at the spawn (-21,24) and "w, s, a, d, jump, dodge and goto all returned 'stuck: no way on from here: 0 landings tried from 1 places'". |
| Replay | 18,087 `score`: "DOES NOT REPRODUCE" (the morph's lent virtue is applied by `play` outside the sim; known). |
| Wishes | Heal; bag items that keep their numbers; the morph ordered to fight or guard; hunger with a visible effect. |

## Read across (Haiku 2, Sonnet 1)

- **Drops close the loop** 3/3: every walker fed on kills.
- **It eats far too often** 3/3: 25 meals (Sonnet), 10 by frame 5,907 and
  12 by 7,756 (Haiku) -- a meal every ~10 s of fighting. The owner's
  "only every so often" is not met: the gap (120 damage dealt) was sized
  when food was scarce. It must be several times longer.
- **Growth stalls** 2/3: "young hornback, 100% grown" through 25 meals;
  formless at 100% after 10. Lakestilt and Brackenmaw parts have no
  genome and are eaten as the Gnawers base (worker G's stopgap), so a
  grown morph fed only on the hunt's parts has nowhere to go.
- **Pickup**: 2/3 had `goto` stop 1.4-2.5 m from a part taken at 1.2 m;
  `take` does not take parts.
- **Bag numbers shift** after each meal: 1/3 fed the egg by mistake twice.
- New fault: **frozen after waking at the spawn** (1/1 death). Not
  diagnosed; raised with the coordinator.
- Healing asked for 2/3 (the morph scenario has no salve).
