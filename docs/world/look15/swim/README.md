# A swimmer who fights

The smallest set of [swim-attack-pose.md](../../water-bodies/swim-attack-pose.md),
drawn in `view`. All pictures are in the Underfall's lake at `-30,548,3`, the
player pressing keys by `SHOT_PRESS` with `DEMO=1`, stopped by `SHOT_FRAME`.
"Before" is the game at `aca5e847`.

A move's furthest drawn hand is 0.45 m from where the same move draws it on
land (the Dual mage's Judgement; `view/tests/swim.rs`). That is the ride
under way, and the body leaning. The shoulders give the lean back to the arms,
so the direction of a swing is kept. No hit volume was drawn over a picture to
check it.

## swing-from-the-fighter.jpg

Top, the Champion's air hammer; bottom, the Blood mage's sweep. Left to right:
before the attack, during it as it was, during it now, after it. The first and
last are the tread, which did not change.

1. Champion treading: the legs fade out in the water, so the scull is hard to
   see.
2. Hammer, before the change: the legs are drawn up in the air move's curl.
3. Hammer, now: from behind, the lean is along the view and hardly shows. The
   picture is nearly the same as 2.
4. Champion after: the hammer hangs under the water, pale and easy to lose.
5. Blood mage treading: the robe's hem smears under the surface.
6. Sweep, before the change: the haft crosses in front of the body.
7. Sweep, now: from behind it cannot be told from 6.
8. Blood mage after: as 5.

## swing-and-dodge-from-the-side.jpg

Left as it was, right now. Camera turned a quarter turn (`SHOT_YAW=1.5708`).

1. Hammer, before: knees bent under an upright trunk, as in the air.
2. Hammer, now: the body lies along the water with the legs trailing. The head
   looks a little down, and nothing shows water being pushed.
3. Dodge, before: a tucked ball, sunk.
4. Dodge, now: flat, arms ahead. The weapon at the hands draws as a small coil
   over the head, and there is no splash or wake to say how fast it is.
5. Sweep, before: upright, legs in the air move's pose.
6. Sweep, now: leans, but only slightly. A treading swimmer is nearly upright,
   so this still reads close to standing.

## dodge-from-the-fighter.jpg

Left as it was, right now, the same frame.

1. Before: a ball seen from behind.
2. Now: seen feet first it is a small shape, and reads as flat mostly by being
   short. The kick is in the water and barely visible.

## Not pictured

A hit, a stagger and a hold in the water: the settings used here drive only
player one, and nothing in the lake struck them. The tests hold their poses;
nobody has looked at them in the game. A dodge to the side or back was not
pictured either.
