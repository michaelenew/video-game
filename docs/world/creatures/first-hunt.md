# The first small hunt (2026-12-26)

**Built.** One animal, alone, on the meadow across the river from Hearth's
valley gate. It has the body of the cavern's teacher (row 30, the squat plated
flasher) and one attack, its flash. It is a kind of its own: the cavern's row
30 is unchanged and the two never share a death.

| | |
| --- | --- |
| The attack | a flash of 3.2 m, 58 frames of warning, 120 of 1000. Three do not kill |
| Health | 2.5 times the teacher's (`FirstHuntHealth`) |
| After a flash | 43 frames of recovery, its usual pause, then 420 frames standing spent, its gland dull (`FirstHuntRest`) |
| How it starts | lies still until somebody is within 8 m, or strikes it |
| Out of reach | walks up slowly, then flashes |
| Left | with nobody on their feet within 35 m of its mark it is whole again and walks home (`FirstHuntLeft`) |
| Mark | `breed::homes::FIRST_HUNT_MARK`, map (68, -46). A stand-in |

## For the other systems

- `World::first_hunt(classes)`: the valley, just out of the gate, with it laid.
- `World::begin_first_hunt()`: lay it in a valley already under way. Its death
  is cleared and the South Bank's gnawers are sent away (their hunt ends if it
  is on). Nothing happens outside the valley. A world built afresh must be
  asked again.
- `World::first_hunt_won()`: **whether it is dead**, for whoever ends the hunt.
  False until the frame it dies, true from then on.
- `--first-hunt` (`?first-hunt`) starts the game there.
- `bredfight --kind 65` fights it where it lies.

The gnawers stay away after it dies too: its carcass lies on their meadow.

No bytes were added: the pool is 512 B and `World` 26048 B, as before. A
frame with the animal awake costs about 3 microseconds more than the empty
meadow (14.5 against 11.4). An ordinary valley, versus, the Underfall and the
quarry run to the same state as before, frame for frame.

## Fights (the whole class)

`bredfight --kind 65 --by <level>`, no patch, 24 fights a cell (started 8, 16
and 24 m off, eight seeds each). Won of 24, the middle time of the won ones,
health lost of 1000 (750 the Reaver), flashes begun and landed a fight.

| Player | Champion | Reaver | Elementalist | Blood mage | Dual mage |
| --- | --- | --- | --- | --- | --- |
| beginner | 23, 65 s, 517, 7.5/4.3 | 24, 52 s, 425, 6.2/3.5 | 24, **13 s**, 15, 1.4/0.1 | 24, 56 s, 276, 6.2/3.6 | 23, **71 s**, 737, 8.0/5.4 |
| easy | 24, 28 s, 150, 3.3/1.2 | 24, 26 s, 140, 3.0/1.2 | 24, 10 s, 0, 1.2/0.0 | 24, 26 s, 38, 3.2/1.5 | 24, 33 s, 283, 3.9/2.7 |
| normal | 24, 15 s, 30, 2.0/0.2 | 24, 14 s, 35, 2.0/0.3 | 24, 7 s, 0, 1.0/0.0 | 24, 16 s, 4, 2.2/0.5 | 24, 21 s, 90, 2.2/2.0 |

The same with `--walks` (never dodges): beginner 24, 24, 24, 24, 23 won, at
66, 53, 13, 56 and 77 s. Dodging changes little: a beginner misses most of what
begins.

The middle beginner takes 56 s. **The Elementalist is far from a minute** (13
s: her fire is over in one or two flashes); the Dual mage is the slow one.

### Health, and why it also rests

A beginner's fights, won of 24 and the middle time of the won ones.

| Health, rest after a flash | Champion | Reaver | Elementalist | Blood mage | Dual mage |
| --- | --- | --- | --- | --- | --- |
| 1x, none | 17, 29 s | 11, 21 s | 24, 5 s | 19, 29 s | 21, 34 s |
| 2x, none | 2, 53 s | 0 | 24, 10 s | 9, 34 s | 0 |
| 1.5x, 420 | 24, 38 s | 24, 33 s | 24, 7 s | 24, 31 s | 24, 48 s |
| 2x, 420 | 24, 51 s | 24, 44 s | 24, 9 s | 24, 42 s | 23, 70 s |
| **2.5x, 420** | 23, 65 s | 24, 52 s | 24, 13 s | 24, 56 s | 23, 71 s |
| 3x, 480 | 24, 80 s | 22, 68 s | 24, 14 s | 24, 67 s | 22, 94 s |

With no rest, the flashes follow each other almost without a pause, and no
health gives a beginner nine in ten as every class. If seven seconds of
standing still is too much, 2.5x with 360 frames keeps everyone but the Dual
mage (18 of 24).

## The ground

The South Bank is flat only from about x 40 to 80, z -34 to -60. East of that
it climbs the valley wall: the middle of the 110 m strip in the first hour's
plan is 17 m up a slope no fighter can climb. The mark is on the flat part,
52 m from the gate. Nothing else that would fight comes within 45 m of it
(Riverside's herd is peaceful and 60 m off).

## Pictures

From the player's own camera, all with `--first-hunt`.

- [From the yard](first-hunt/from_yard.jpg), just out of the gate: it can be
  seen over the river, small (about 48 m).
- [At 10 m](first-hunt/at_10m.jpg): purple and yellow, plain against the grass.
- [Mid-warning](first-hunt/mid_warning.jpg): the gland lit and the ring of the
  flash on the ground.

## Where it stopped (2026-12-26)

The owner put the challenge courses first; the first hunt waits.

**Built** (on `first-hunt`, at the mark (68, -46)): everything above.

**On the branch `first-hunt-wip`, unfinished**: the exhausted look (pose,
gland and body colour, a short sound, a read-only `world::spent_cue`), the mark
moved, the Riverside herd away, and a `DEMO=1` hunter for filming. Its sim and
view tests passed. The game crate was never compiled with it, so the look has
not been seen.

**Next**:

1. The exhausted look: build it, look at it, and run the checks.
2. The mark at (47, -47), facing 45 degrees from +x toward +z, with the player
   waking at (64.5, -8) facing 256. Not clear for 15 m on today's ground: a
   tree trunk 11 m off, a stone block at 14.6 m, and the river's dip to 1 m at
   about 11 to 15 m west.
3. The Riverside herd away with the gnawers, from `begin_first_hunt()`.
4. The beginner Dual mage's lost health, split into flash and her own burn.
5. The film of one fight, and the stills.
6. The gate.

Beginners at the new mark (47, -47), 24 fights a class, health and rest as
above. The only level measured there.

| | Champion | Reaver | Elementalist | Blood mage | Dual mage |
| --- | --- | --- | --- | --- | --- |
| won | 24 | 23 | 24 | 23 | 24 |
| median of wins | 68 s | 53 s | 13 s | 68 s | 72 s |
| health lost | 570 | 466 | 5 | 442 | 692 |
| flashes begun/landed | 7.6/4.8 | 6.2/3.9 | 1.4/0.0 | 8.1/5.0 | 7.3/4.8 |

## History: the candidates, one button

**The owner changed the lesson on 2026-12-26** (`docs/world/first-hour/direction.md`
at eba501d2 on `origin/claude/world-engagement-plan-x5amk6`): the player has the
whole class at this hunt, not one button. These were the figures for one.

Row 30 as it was (its whole kit), and row 4, the sail-backed ambusher, the
second candidate. Won and lost of 24, one button, beginner:

| Animal | Champion | Reaver | Elementalist | Dual mage | Blood mage |
| --- | --- | --- | --- | --- | --- |
| 30 | 24/0, 28 s | 23/1, 23 s | 24/0, 11 s | 5/19, 80 s | 24/0, 46 s |
| 30, twice the health, of 18 | 17/1, 52 s | 13/5, 45 s | 18/0, 15 s | 0/18 | 14/4, 84 s |
| 4 | 24/0, 47 s | 13/11, 38 s | 24/0, 31 s | 1/21, 111 s | 23/1, 71 s |

The one-button patch is `tools/one-click.patch.txt`.

The local branch `first-hunt-wip` is kept as `first-hunt/wip.patch.txt` (`git apply` it over this branch).

**Measure again once Systems' change is on the line** (`claude/world-systems-special`,
told 2026-12-26): a Champion's well-timed press will pay up to 1.3 times on bred
animals, where it paid nothing extra, and the Reaver's full tally about a tenth
more. The Champion's and the Reaver's rows here, and the quarry's hunts, are
from before it.
