# Systems round 1 — blind walks of cuts A and B (mixed build 6bd1218f)

| # | cut | model | slot | outcome |
| --- | --- | --- | --- | --- |
| 1 | B | Sonnet | 2 | killed Brackenmaw on bare sword; lance wasted on clock |
| 2 | A | Haiku | 1 | took all four pieces in 11 s; never attacked; hit 4x, armour turned ~300 |

## Walk 1 — B, Sonnet (36,044 frames, ~10 min game time)

- Took lance, mallet, resin pot; dropped mallet for traces (full pack of 2).
- **Lance armed at once, ran out unused** (20 s clock while walking). Mallet
  never used. Traces (E rush) used once to open the fight.
- Killed the Brackenmaw on the sword alone (dodge / wait for "open" / hit),
  lowest hp 660, mended to full by the pot afterwards. Killed a lakestilt.
- Then stuck in the basin under 6-9 m walls; could not return to the high
  ledge where the rest of the loot lay. (Underfall's, and the Novice floor:
  a plain jump does not get back up.)
- Wishes, verbatim: "know up front what a 'lent' item does and how long it
  lasts, before I use it. The lance ran out unused." "swap pack items
  without dropping them." "`obs` listed loot in all directions, not only the
  screen." "find a way back up out of the basin."
- Would go on: yes — "Dodge, wait for 'open', then hit felt good."
- Read: the loot barely mattered to the outcome — the Novice's bare sword
  won. The lend clock punished, it did not tempt.

## Walk 2 — A, Haiku (36,215 frames)

- Looted all four pieces in the first 11 s, swapping as it went (jerkin ->
  mail, spear -> maul). Swung the maul once at nothing. **Never attacked a
  creature.** Spent the walk fleeing the Brackenmaw and getting pinned in
  8 m wall pockets; `goto` kept routing it through the creature.
- Hit 4 times for 65-75 each: the mail coat visibly at work ("armour turned
  75"); 660/1000 at the end.
- Wishes, verbatim: "use the q/e/rmb buttons, when I looked at the gear and
  saw 'not yours yet'". "the armour showed its wear on the buttons, not just
  in text". "make 'do dodge' last like a real dodge" (rig: `do dodge` ends
  after 2 frames; `raw x+dodge 6` gives the real 21-frame dodge).
- Faults seen: start line prints class "champion"; `score` credited "Hammer
  thrown 1" it never did (the maul's shockwave counted as the Champion's
  throw?) and "DOES NOT REPRODUCE" (A's armour lives in `play`, known).
- Read: A's loot was easy to find and take, and the swap rule was
  understood; but a Haiku walker without a fight tells nothing of whether
  the weapons matter.
