# Are the cavern's animals too easy for a person? (2026-12-24)

**For a beginner, no; for anybody who has learned the buttons, yes.** `bredfight --by <player>` plays the scripted hunter as well
as a person would, not as well as a script can: it sees a move a third to three quarters of a second late, misses some
altogether, dodges early or late, aims a little off and lets openings go. The five players are the sparring bot's own
(`hunt::duel::Level`). 33 kinds, 16 fights a pair (8 for the script), one animal, nobody else about.

| Player | | Champion | Reaver | Elementalist | Dual mage | Blood mage | Novice, bare hands |
|---|---|---|---|---|---|---|---|
| Beginner | won / lost / out of time, of 528 | 449 / 62 / 17 | 404 / 98 / 26 | 526 / 2 / 0 | 276 / 127 / 125 | 418 / 55 / 55 | 419 / 83 / 26 |
| | seconds, damage taken of 1000 (750 the Reaver) | 38, 319 | 40, 335 | 13, 97 | 67, 410 | 37, 262 | 42, 339 |
| Regular ("normal") | | 528 / 0 / 0 | 528 / 0 / 0 | 528 / 0 / 0 | 507 / 13 / 8 | 519 / 0 / 9 | 515 / 1 / 12 |
| | | 11, 70 | 13, 52 | 7, 29 | 27, 161 | 10, 9 | 19, 115 |
| The script, of 264 | | 264 / 0 / 0 | 264 / 0 / 0 | 264 / 0 / 0 | 260 / 0 / 4 | 263 / 0 / 1 | 264 / 0 / 0 |
| | | 8, 32 | 14, 37 | 7, 13 | 33, 43 | 9, 7 | 19, 39 |

- **The spread is wide and follows size.** Rows 14, 26, 29, 31 and 32 beat a beginner more often than not (14 and 26 nearly always), 7 and 23 often.
  Rows 0, 1, 5, 9, 12, 13, 19 and 22 are no danger to anybody.
- **The Elementalist is the odd one**: a beginner with her loses 2 fights of 528 and is done in 13 s. **The Dual mage is the
  other**: a beginner with her loses a quarter and does not finish another quarter.
- **"Nobody lost", in the older tables, was not measured**: the Underfall stands a dead fighter up, whole, in the same frame,
  and the tool did not see it. It does now. For the script itself it turns out to have been true: 0 lost of 1,584.
- The script now dodges a burst when it lands, at the end of its strike, not as it begins. Row 29's flash hit it in the
  tail of its own dodge; that was most of what "29 hits twice as hard" was.

**What this cannot say.** These players are guesses at a person, made for a sparring bot, and nobody has set them against a real one. They never panic,
never run away, never meet two animals at once, know every button from the first frame, and always want the fight.

## How to find out without the owner

1. **Blind walkers fight three animals of three sizes**: `start underfall_plain <class>` stands them by three. Time stops while they think, so they
   are quicker than a person and blinder: they answer "did you see it coming, did you want to go on, why did you
   leave", not "is it too hard". Three walks, one night. A start beside a chosen row would be better (Rig's: about a line in `play`).
2. **Set the five players against real tapes.** The game records a match's inputs; `hunt`'s replay tool reads a fighter's reactions and
   hits off a tape. One recorded hour of anybody playing says which of the five they are, and the table above then says what they would lose to.
   This is the only one of the three that measures a person.
3. **Then tune to a chosen line**, which is the owner's: for example, "a regular loses one in five to the great ones and none to the small".
