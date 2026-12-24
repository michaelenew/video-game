# The Underfall's roof, drawn from its geology

From the wake ledge, `game --underfall --novice` at the spawn (`SHOT_IDLE`,
`SHOT_IDLE_EXTRA=200`), 1280x760.

## The fringe along the old rim

`fringe.jpg`, cut to the sky: above, before; below, after. The hairs, branching
roots, lumps of turf, vines and ropes of water the lid hung the whole way round
its old rent are gone. Within 16 m of a hole's edge a few short roots and a
rope of water stay.

Still wrong in it: the roof's own rim is now a bare ragged line, and the roof
inside it is flat: nothing yet draws the folds, the cracks or the roots of
`sim::underfall::geology`.

## The great crystals by habit (half done, not offered)

Burst, Spar, Comb and Curtain (`geology::GREAT`) each have their own blades
and a glow laid along them; the lesser clusters are fewer-sharded, shorter
and, along the seams, of unlike lengths.

`burst_from_below.jpg`, from under the greatest (`SHOT_AT=8,225,20
SHOT_PITCH=0.75`), above before, below after. Still wrong: smaller and weaker
than before; the middle blade, seen end on, is a pale flat shard; the other
blades are lost in the glow; the small ones along the seam still read as beads
on a string; the roof behind is flat.

`from_the_wake_ledge_looking_up.jpg` (`SHOT_AT=-21,24,100 SHOT_PITCH=0.22`,
after). Still wrong: **the four habits cannot be told apart from here**. The
burst is one bright spot, the combs, spars and curtain are specks, and the
strung ones are evenly spaced dots. Great ones need to be drawn two or three
times larger against this distance, with brighter long blades.

## Next

- Crystals: the sizes and brightness above; runs with gaps (the table's, or
  drop every few in the drawing).
- Folds: `folds-wip.patch` (against `forms/cavern.rs`; apply it, and add
  `cavern::under(x, z)` to a cluster's height in `crystal.rs`'s `at_of` in
  place of the flat `at.y` alone). It builds. From the wake ledge only the
  east fold showed, as a dark broken wedge. The middle of the roof seen from
  there looks to be `forms/lid.rs`'s underside, which has its own `lift` and
  would need the table's too.
- Cracks, roots from the table, the light measured, the frame cost: not begun.
