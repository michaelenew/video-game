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

## What the owner's own replay shows

`docs/world/playtests/2026-12-23_owner/ledge-grabs_champion_945483d.replay`, 18 minutes as a Champion, played back on its own build (945483d) with
the end checksum matching. Most of it is climbing; about three minutes are fighting. **Thin: one person, one class, one evening, four
fights. It cannot set a number.** What it does show:

- **They never dodged.** The dodge button was not pressed once in 18 minutes, in or out of a fight. The scripted players all dodge, a beginner too. Either
  they had not found it or they did not want it; ask before anything else.
- **So a reaction time cannot be read off it.** With no dodge there is no answer to time.
- **Falls did most of their damage: 2,260 of 3,217.** They dropped from the edge above into the shallows by the first hunt and lost 694 of 1000 on landing, twice
  running, then 468 on a third drop. (18 m/s, into about half a metre of water.) No blow did as much: the worst was 180.
- **So both deaths, in the first 70 seconds, were of somebody who began the fight with 306 health**, among the Brackenmaw, row 4 and row 5 at once. They
  still took the Brackenmaw from 7000 to 3370.
- **Alone against one cavern animal they are no beginner.** Of 20 blows begun with them in the way while they were playing, 4 landed
  (row 4: 3 of 11, row 15: 0 of 5, row 24: 1 of 4), by walking and jumping out of it. The beginner takes 17% from row 4 and 67% from row 15; the regular 15%
  and 38%. (Row 5 rushed at them 55 times for 10 hits, nearly all while they stood idle for minutes; not counted.)
- They killed rows 4, 15 and 24.

**What follows.** For one animal at a time the *regular* row of the table is nearer to them than the beginner's, and it says they win every one. What killed
them was a long drop and then several animals together, and nothing here measures a crowd: the tables are one animal, nobody else about.

The reader is `tape_fights.rs.txt` beside the replay: put it in `crates/hunt/examples/` on a checkout of the replay's build.

## In company, and without a dodge

The replay said both, so both were measured (`bredfight --crowd`, `--walks`): 33 kinds, 12 fights a class and kind, begun 8 to 38 m off, 396 a class.
**In company**: every other kind of the cavern is alive where it lives, at most four awake at once (the game's own limit), and the
player turns to whichever is striking or nearest. Lost, of 396, and damage taken of 1000:

| Regular player | Champion | Reaver | Elementalist | Dual mage | Blood mage | Novice, bare hands |
|---|---|---|---|---|---|---|
| alone with it | 0, 74 | 0, 56 | 0, 33 | 8, 165 | 0, 13 | 0, 120 |
| alone, never dodges | 0, 84 | 0, 76 | 0, 39 | 13, 181 | 0, 7 | 6, 162 |
| **in company** | **13, 222** | **27, 179** | 0, 93 | **54, 347** | 0, 22 | **36, 314** |
| in company, never dodges | 16, 251 | 30, 199 | 0, 100 | 71, 374 | 0, 20 | 49, 369 |

| Beginner | Champion | Reaver | Elementalist | Dual mage | Blood mage | Novice |
|---|---|---|---|---|---|---|
| alone with it | 59, 331 | 85, 338 | 0, 101 | 90, 395 | 43, 267 | 63, 347 |
| alone, never dodges | 60, 333 | 82, 335 | 0, 103 | 88, 400 | 46, 276 | 61, 354 |
| **in company** | **143, 623** | **221, 574** | 8, 203 | **155, 559** | **109, 521** | **138, 638** |
| in company, never dodges | 150, 635 | 227, 574 | 11, 210 | 156, 567 | 114, 541 | 156, 649 |

- **Company is what makes the cavern hard.** It triples what a regular Champion takes, and more than doubles a beginner's losses.
- **The dodge is worth next to nothing here.** Walking aside and jumping as the blow lands does as well: a regular Champion takes 84 instead of 74. So
  the owner loses little by never using it, and nothing in the cavern teaches it. Whether it should is a design question.
- **Which places are dangerous is not which animal is**: a regular who goes for row 18, 12, 16, 10 or 21, each harmless or nearly so alone, loses
  11 to 22 fights of 72 there, to their neighbours. Rows 26 (20) and 28 (8) are the big ones that turn deadly in company.
- **Still nobody but a Dual mage loses to one animal**: the great ones, alone, beat a regular in 8 fights of 2,376.

**Read with care.** About one fight in six in company ended by the clock (two minutes) with the chosen animal alive, the player busy with the others; it is
counted as neither won nor lost. The player in company goes for the nearest and never leaves, which a person would. The herd, the Brackenmaw and the
falls are not in it. Measured on the bodies of 402c5935.

## How to find out more without the owner

1. **The first hunt itself**: the Brackenmaw with rows 4 and 5 beside it, begun at 306 health and at 1000, to say how much of the
   owner's two deaths was the fall.
2. **Blind walkers fight three animals of three sizes**: `start underfall_plain <class>`. Time stops while they think, so they say whether they
   saw it coming and wanted to go on, not whether it is hard.
3. **More replays, of anybody**: the Esc menu saves one. One recorded hour of fights would say which player they are.
4. **Then tune to a chosen line**, which is the owner's: for example, "a regular loses one in five to the great ones and none to the small".
