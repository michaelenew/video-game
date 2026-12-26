# The first small hunt: two candidates (2026-12-26)

For a player fifteen minutes in, holding one click of a class: which existing
animal? Asked by the coordinator; nothing here is built or placed.

**First choice: the squat plated flasher (row 30). Second: the six-legged
ambusher with the sail (row 4).**

| | Row 30, the flasher | Row 4, the ambusher |
| --- | --- | --- |
| At a glance | broad, low, armoured; swells and brightens, then flashes | large, six long legs, a sail, hooves |
| Its main blow | a flash of 3.2 m, 58 frames of warning, 120 of 1000 | a charge of up to 12 m, 37 frames of warning, 90; a stomp, 33 frames, 122 |
| Teaches | **the dodge**: the one blow in the cavern that dodging answers better than walking | step off its line, strike as it recovers |
| Fear | none if you leave it: it lies in wait | it comes at you |

## One click only

Won and lost of the fights played, the middle time of the won ones in seconds,
and health lost of 1000 (750 the Reaver). The scripted player presses one
button, walks, jumps no walls, and dodges. Started 8, 16 and 24 m off. The
Elementalist uses the Fire pillar (middle): her left click alone is the Fissure
and hardly hurts anything.

| Animal, health | Player | Champion | Reaver | Elementalist | Dual mage | Blood mage |
| --- | --- | --- | --- | --- | --- | --- |
| 30, as it is, of 24 | beginner | 24/0, 28 s, 366 | 23/1, 23 s, 344 | 24/0, 11 s, 105 | **5/19**, 80 s, 1000 | 24/0, 46 s, 500 |
| | easy | 24/0, 13 s, 152 | 24/0, 12 s, 147 | 24/0, 10 s, 62 | 22/2, 37 s, 885 | 24/0, 21 s, 36 |
| | regular | 24/0, 8 s, 104 | 24/0, 8 s, 70 | 24/0, 8 s, 44 | 24/0, 19 s, 468 | 24/0, 12 s, 0 |
| **30, twice the health**, of 18 | beginner | 17/1, 52 s, 709 | 13/5, 45 s, 629 | 18/0, 15 s, 98 | **0/18** | 14/4, 84 s, 697 |
| | easy | 18/0, 24 s, 198 | 18/0, 21 s, 203 | 18/0, 14 s, 73 | **1/17** | 18/0, 41 s, 89 |
| | regular | 18/0, 13 s, 117 | 18/0, 13 s, 81 | 18/0, 13 s, 48 | 14/4, 37 s, 946 | 18/0, 23 s, 8 |
| 4, as it is, of 24 | beginner | 24/0, 47 s, 287 | 13/11, 38 s, 559 | 24/0, 31 s, 179 | **1/21**, 111 s, 1000 | 23/1, 71 s, 365 |
| | easy | 24/0, 20 s, 158 | 23/1, 17 s, 261 | 24/0, 28 s, 133 | 15/9, 60 s, 999 | 24/0, 29 s, 132 |
| | regular | 24/0, 12 s, 57 | 24/0, 11 s, 84 | 24/0, 25 s, 59 | 24/0, 31 s, 746 | 24/0, 17 s, 9 |

- **No cavern animal lasts a minute against a regular player.** Twice the
  health is my pick for row 30; at three times a beginner loses half as a
  Champion, 15 of 18 as a Reaver and 13 of 18 as a Blood mage.
- **Both must be met alone.** Company is what kills in the cavern
  ([hunts-2026-12-24-people.md](hunts-2026-12-24-people.md)).
- The Reaver has the thinnest margin, with three quarters of the health.

## The Dual mage cannot be given one click as she stands

Her left click fills one bar; with nothing to fill the other she burns, faster
the longer she fights. Against four animals that never strike (rows 0, 1, 12
and 13) a beginner with that one click lost 670 to 883 of 1000 health, all of
it to herself. It is not the animal: no choice of first hunt mends it. Either
her burn is off until she has her second click, or her first gift is both wing
autos. That is Systems' and the owner's.

## What this cannot say

The players are scripts. The owner met row 4 and beat it, and has never pressed
the dodge, so row 30 needs its key shown on the first flash ("Shift: dodge").
Nobody has watched a newcomer fight either with one click. The runs use
`tools/one-click.patch.txt` on 7bcccc61: `ONECLICK=left:0 HPX=20 bredfight`.
