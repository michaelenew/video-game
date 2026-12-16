# Systems round 1 — blind walks of cuts A and B (mixed build 6bd1218f)

| # | cut | model | slot | outcome |
| --- | --- | --- | --- | --- |
| 1 | B | Sonnet | 2 | killed Brackenmaw on bare sword; lance wasted on clock |
| 3 | A | Sonnet | 1 | maul did ~240 of 7000 then broke; bare hands useless; ended 119 hp, no heal |
| 4 | B | Haiku | 2 | juggled pack, traces expired unused, one sword hit; hunted to 15 hp, pot out of reach |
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

## Walk 3 — A, Sonnet (36,117 frames)

- Same loot in the first 11 s (mail + maul). Fought the Brackenmaw with the
  maul: two hits landed (144, 48), then "the maul's head works loose" after
  5 swings. **Bare hands did nothing visible** to a 7000 hp beast; a 120 hp
  lakestilt was killed by punches. Ended at 119/1000, mail coat used up,
  never healed.
- Verbatim: "I expected the maul to matter more." "bare hands against the
  7000-hp brackenmaw did nothing visible, so I had no way to win and no
  goal." "heal or rest. Hp only went down in the whole session." "the
  caravan wreck held a weapon that could really hurt a 7000-hp beast, and
  some hint of what the real goal is." "I swapped it for the maul without a
  warning that I would drop it."
- Would go on: "Somewhat" — the dodge timing was fun; no aim after the maul.

## Between A and B so far

The bare Novice is the hinge. In B it swings the Champion's sword at full
damage and won alone (walk 1); in A it is 40 % and was helpless (walk 3).
So B's loot did not matter and A's loot mattered but ran out. Both
Sonnet walkers asked for healing/recovery; both found loot only by turning.

## Walk 4 — B, Haiku (36,092 frames)

- Took all four finds by dropping to make room twice (dropped the lance,
  then the resin pot). Armed the traces with nothing near: expired unused.
  Mallet swing: no visible effect. One sword hit (228). Then hunted for
  25,000 frames down to **15/1000 hp**, the only heal dropped far behind.
- Verbatim: "heal, when I was at 340 hp ... Hp did not regenerate and no
  other heal was in my kit." "a resin pot or other heal sat closer to where
  a Novice gets hurt." "I would not go on as this Novice."

## Round 1, read across

| Question | A (equip) | B (lend) |
| --- | --- | --- |
| Loot understood at once? | yes, both walkers | partly; clock wasted it 2/2 |
| Loot changed a fight? | yes (maul, mail) but ran out | no (1 traces opener) |
| Bare Novice | helpless (40 %) | won alone (Sonnet) |
| Asked for healing | 1/2 | 2/2 |

All four: found loot only by turning; `goto` led them into the Brackenmaw
(rig); pinned under 6-9 m walls with a plain jump (Underfall).
Per model: Sonnet walkers fought (2/2 hurt the Brackenmaw by design of
their own); Haiku walkers barely fought (0 and 1 hits) and spent the walk
fleeing -- their reports are still usable for what they saw and wanted.
