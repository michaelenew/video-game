# Systems round 2 — cut C, with cut A as the control (build f6e13cc9)

| # | cut | model | slot | outcome |
| --- | --- | --- | --- | --- |
| 6 | C | Sonnet | 3 | wagon found at once; spear+mail+2 salves; **killed the Brackenmaw** (spear broke near the end, bare hands finished it); healed twice; lowest 407 |
| 7 | C | Haiku | 1 | wagon found at once; maul+mail+1 salve; never hit the Brackenmaw; chased 16,000 frames, **died** at f26834 |
| 8 | C | Haiku | 2 | wagon found at once; swap warnings read; maul killed 4 lakestilts incl. the leader, lasted; mend refused 'not hurt enough'; 790 hp at end |
| 5 | A (control) | Haiku | 2 | geared in 17 s; never attacked; hunted and **died** at f12137, no heal |

## Walk 5 — A control, Haiku

- Loot found at f420 by turning (A has no wagon cue). Took all four, the
  swap rule read clearly ("set the spear down").
- Never attacked. `goto` walked it into the Brackenmaw three times; pinned
  by walls; mail coat broke; killed by a rake from behind at 60 -> 0 hp.
  First death of either round.
- Verbatim: "Heal. Trying to recover HP after frame 8817; no salve or rest
  found." "The loot, the herd and the dodge/armour mechanics read clearly."
- Rig: HUD label showed the Brackenmaw at 112 m while `obs` hid it (line of
  sight); `goto` into the creature again.

## Walk 6 — C, Sonnet (36,126 frames)

- Walked straight to the wagon (the cue worked: "I walked to the wagon,
  frame 0 to 217"). Spear, mail, salve. `take` grabbed the jerkin when it
  meant the salve (nearest wins) and set the mail down; swapped back.
- First exchange took 519 off the Brackenmaw. Retreated, mended 615->965,
  came back later: spear carried the fight from 5272 to ~1900, cracked,
  splintered; **bare hands finished it** (1928 -> dead). Mended after.
  The whole arc 0108 asked for: gear decides it, runs out late, bare Novice
  not helpless, heal used at the right moments.
- "Killing the 7000-hp brackenmaw with a spear that broke, then with bare
  hands, was the best moment."
- Wishes: pick which item `take` grabs; see blows left without `gear`;
  compare a piece before swapping. Stuck: dropped a 9 m ledge, could not
  get back to the wagon or the maul (Underfall); long empty walk to the
  lake; look pitch drifting to the ground (rig).

## Walk 7 — C, Haiku (26,834 frames, died)

- Wagon and loot found at frame 0-217 (cue worked). Took jerkin, salve,
  spear, maul (set spear down), mail (set jerkin down): ended with the
  maul, not the spear. One salve only (took one of the wagon's).
- `goto` walked it into the Brackenmaw (again). 0 blows landed on it; one
  maul hit on a lakestilt. Mended once (557 -> 907) at the right moment.
  Then the Brackenmaw shadowed it at 1-7 m for ~16,000 frames, pouncing
  every ~135 frames, until a wall pocket and a pounce killed it.
- Verbatim: "heal more than once. I had only two salve pots, and both were
  used" (it had one). "the brackenmaw could be lured off by something, or
  ended its hunt once I was far enough away." "the wreck showed what each
  piece of gear does before I walked over to it."
- Would go on "as a Champion with a plan, not as a Novice" -- "It was
  mostly running from one creature".
- Read: the loot and the mend worked as meant; what killed the walk is the
  Brackenmaw's hunt that a Novice who will not fight cannot end (creatures),
  `goto` into it (rig), and wall pockets (Underfall).

## Walk 8 — C, Haiku (36,027 frames)

- Wagon at f337 by `goto` from the start line's cue. Took all, "each take
  set down the previous piece, and the game warned me of that." Ended with
  maul + mail. Avoided the Brackenmaw (3 close calls via `goto`, rig).
- Fought the lakestilt herd with the maul: killed three young and the
  herd leader; the maul cracked with ~3 blows left after all that -- a
  weapon lasting a fight and more. "the earthbreaker is satisfying".
- Tried the salve at 790 hp and was refused ("not hurt enough"); wished
  the threshold showed in `gear`.
- Would go on: yes.

## Round 2, read across

| | C/Sonnet (6) | C/Haiku (7) | C/Haiku (8) | A/Haiku control (5) |
| --- | --- | --- | --- | --- |
| Found the wreck without luck | yes | yes | yes | no (turned) |
| Gear decided a fight | yes (Brackenmaw) | no fight | yes (herd) | no fight |
| Weapon lasted the fight | yes, broke at the end | -- | yes | -- |
| Mend used well | twice | once | refused, sensibly | none existed |
| Died | no | yes (chase) | no | yes (chase) |

Per model: Sonnet fought the Brackenmaw and won; Haiku walkers avoided it
or fled it -- one fought the herd instead. Every death in eight walks came
from the Brackenmaw's unending hunt with `goto` steering into it and wall
pockets, never from a gear or mend fault.

Wishes on C, verbatim, in count: pick which item `take` grabs (1); know
what a piece does before walking over / compare before swapping (2); blows
left without `gear` (1); the mend threshold shown (1).
