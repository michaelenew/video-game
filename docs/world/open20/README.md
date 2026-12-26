# The opening: a dying hunter gives a recruit their orders (12-23, planned)

The owner, 2026-12-23, through the coordinator: the player is a low-level recruit of a hunters' expedition with a chain of
command; the mainline path needs to be blindingly obvious. The measure: a player told nothing says, in their own words
within two minutes, what they are and where they are going (three blind walks from the real start).

`first.jpg`: today's first frame, untouched. The fall is dead centre; the wagon is low at the right, 17 m off and 9 m down.
So the hunter lies **on the wake ledge**, 3 to 4 m to the player's right, between them and the wagon, one arm toward the
fall. At the wreck they would be a speck.

- Underfall: `underfall/orders.rs`: `HUNTER` (place, heading), four fixed lines, which is due when. Nothing in the snapshot.
- Systems (asked): the panel, the same words in `play`, "caravan" out of the kit line.
- Look (asked): the figure.

What is wrong in the first frame today: the screen says "Novice" and "bare hands" and nothing of who you are or what to do;
the one line of words is about a wheel creaking; the beams of light over the gear draw the eye more than the fall does.

## Built (12-23, 21:20Z): the words

`line1.jpg`, `line2.jpg`: the first line and the longest, 1280x760, the Novice's own camera, on waking. Clear of the
crosshair, the fall and the kit's lines. Wrong: the box of `line2` touches the feet (made wider since, to be two lines);
there is no figure yet, so a voice comes from nowhere; the light posts over the gear still draw the eye to the right.

**Moving the hunter, tried and not taken (2026-12-24)**, `hunter_moved.jpg`: above where they lie now, below at (-2450, 4500, 2450). Further
right and back the arm is no clearer, the legs run off the ledge's edge into the wagon, and the figure loses the pale rock behind it.

**The heap's rocks turned, tried and held back (2026-12-24)**: `way_back_turned.jpg`, `turned_heap.patch.txt`. It reads as fallen rock at last,
and a Novice climbs it in 5 s, but the testers' walker was tuned on the square one: of ten layouts none passed `play`'s `walk_back_up`, `morph`
and `take_piece` together. Next: agree with Rig on what the walker must stand, then turn them. The first turned version also made two falls by
the far heap 1.3 m too long (`underfall_catch`), so only the heap by the wagon is to turn.
