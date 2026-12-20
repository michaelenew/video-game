# The caravan came down with you (wreck8)

The owner (`docs/world/backlog.md` item 3): the wreck of the caravan was 66 m
from where you wake, below the terraces; it should read as having come down in
the collapse, "closer to where you are". It is now on the landing under the
spur you wake on, and its goods lie down the way you go.

## What moved

`crates/sim/src/underfall/wreck.rs`:

| | before | now | from the wake spot (-21, 24) |
| --- | --- | --- | --- |
| the hulk (wagon) | (-37, 88) on the plain | **(-34, 34) on the landing, 36 m up** (`HULK_FLOOR` = `LANDING_Y`) | 16 m (was 66) |
| armour and weapons, pieces 0-3 | in its lee, 6-8 m from it | on the landing along the wagon's north side: (-34,30), (-37,30), (-31,30), (-45,29) | 12, 17, 12, 25 m |
| salve, piece 4 | on the plain | first terrace (27 m), (-33, 46) | 25 m |
| salve, piece 5 | on the plain | second terrace (18 m), (-33, 55) | 33 m |
| salve, piece 6 | on the plain | third terrace (9 m), (-32, 65) | 42 m |
| salve, piece 7 | on the plain | the plain's edge, (-24, 77), 11 m from the cart's trail's first piece | 53 m |

The wagon's boxes are the same boxes, lifted onto the landing (every
`y` is now over `HULK_FLOOR`; a box on the floor begins 20 cm into it). The
litter is cut to the tongue and two crates thrown clear west of it: none lies
north or east of the wagon, where the landing's stop and the way down are.
The wagon lies across the landing, bed to the north, the planked wall on the
side toward the drop, the wheel on the east end 4 m from the walking line. The
four gear pieces keep the "in its lee" idea and are a few steps from the foot
of the spur's ramp; the four salves "were thrown down the terraces", each a
tier lower, and the last by the cart's trail, which is where the story used to
begin. Every piece is within 22 m (gear) or 16 m (salves) of the walking line,
so going down is going past all of them, and the Novice who goes down gets the
armour and weapons first, as it did.

Everything that follows the wreck follows `HULK` and `HULK_FLOOR`:
`salvage::WAGON` (and so the Novice's "a wheel creaks on the caravan's wagon,
17 m to your right"), the cue "the hulk's roof" (`lures.rs`, now at
`(HULK.0, HULK_FLOOR + 3, HULK.1 + 2)`), the stops (`stops.rs` reads
`wreck::solids`, `PIECES` and `HULK` to keep clear and to find lees).

## What did not move, and why

- **The cart's trail** (`cart_trail.rs`) starts where it started, at (-17, 82)
  on the plain. It is a line found by a sight search along the way from the
  terraces' foot out, with each piece in sight of the last; the terraces hide
  everything on the plain from the landing (`docs/world/col6/README.md`), so a
  trail started up at the wagon would show nothing until the walker was on it.
  What it now starts from is the way down's foot, 11 m from the last of the
  wagon's salves. Only the comments say "the wreck".
- **The morph's cage and its six parts** (`tend::CRATE` (-36, 83),
  `wreck::PARTS`) did not move: the cage is the Systems lead's, and
  `crates/play/tests/novice_morph.rs` and `morph.rs` walk to (-34, 82) for the
  parts. The caravan's cage therefore still lies on the plain with no wreck
  round it, and `tended.rs` still says "a cage at the hulk". That is the open
  question for the owner and the Systems lead: whether the cage came down
  too.
- **The landmarks line** (`observe.rs`) names the waterfall, the crag, the
  lid hole and trees; the wagon is not on it and I did not add it.

## The tests that moved with it (the Underfall lead's own: `tests/wreck.rs`)

- The hulk's walk asserts the wall and the way off it over `HULK_FLOOR`, not
  over zero.
- Every piece is on **its own floor** (the landing's 36, a terrace's, the
  plain's), not just within 12 m of the hulk: the gear within 12.5 m of it,
  the salves within 50 m. It is walked **to** from the hulk's foot by a body
  that only walks and holds one jump (a fall off a terrace costs nothing); it
  is walked **back** only for the four on the landing, because a tier is
  never climbed back. That the Novice can get back up to the hulk from
  everywhere it can go is `no_traps.rs::the_novice_can_get_back_to_where_it_came_to`
  (it asks for the hulk's roof, and passes): the ramps are the way up.
- New: `the_pieces_are_by_the_way_down` (each piece within 22 m of the walking
  line, the four gear pieces within 30 m of the wake spot).
- The walk starts at (hx - 1.3, hz - 4.3), not (hx - 1, hz - 4): the rock of
  the way down is tiled in slices and a point exactly on a seam has no floor
  under it for `ground_under` (it reads the plain 35 m down), which put the
  old start under the landing.

`tests/underfall_stops.rs::every_tread_of_the_stair_has_a_stop` caught the
first try: the wagon's litter lay where the landing's one stop stands (it
chooses the nearest clear spot to the middle of the tread), so it was dropped
and the stop is back (at (-36, 26)); the gear pieces were put round it, not in
it.

## Pictures (the Novice's camera, `--underfall --novice`, Xvfb and lavapipe, release build)

- `wake_first_look.png`: `SHOT_OPEN`, the same shot as
  `docs/world/col6/wake_first_look.png`. The wagon is in the first frame at
  the bottom right: the bed, the posts, the planked wall, the wheel's spoke
  as a pale line. The pale and orange beams beside it are the armour and the
  weapons; the green one is a salve on the first terrace. The corner is
  tight (the wagon's own top is 3 m of timber over a drop, and the Lip's spur
  hides the landing straight ahead: the landing is 9 m under you and the
  terraces under it are hidden, as before, except by what stands up).
- `goods_down_the_terraces.png`: `SHOT_AT=-27,34,37 SHOT_YAW=1.85
  SHOT_PITCH=-0.28`, on the landing: the wagon 7 m to the right, and the
  first terrace's salve as a green beam going down in front of the fall. The
  second and third terraces' beams are below the camera's floor from there.

## Other leads' tests that fail because of the move (not edited, reported)

All four are in `play`, and all four walk to where the wreck used to be:

- `crates/play/tests/novice_morph.rs`: `a_piece_and_a_part_are_taken_by_name_and_the_morph_is_fed` (line 59, `take spear` after walking to (-30, 66) and (-34, 82): "the guard's spear is 50 m off, and `take` reaches 30 m") and `one_take_by_name_walks_to_a_piece_and_takes_it` (line 132, 52 m).
- `crates/play/tests/take_piece.rs`: `one_take_of_a_piece_walks_and_takes_it_though_a_part_wakes_the_walk` (line 33, "the wheelwright's maul is 36 m off").
- `crates/play/tests/take_after_death.rs`: `after_a_death_the_novice_still_takes_the_loot` (line 27: `do goto -29 92` to stand by a piece, then `obs` has no `(take)`).

Each says "the pieces are on the plain near (-30, 90)"; they now need to start
from the landing (the pieces are at (-34, 30) and along the way down). Nothing
else in the workspace fails.

## Plain faults

- The wagon is a corner of the first picture, not its subject: it is at the
  edge of a 58-degree frame (17 m off, about 40 degrees to the right) and
  its lowest third is under the Lip's edge. Moving it nearer the middle
  puts it on the walking line or on the landing's stop.
- The pieces on the second and third terrace, and the one on the plain, are
  not in the first look: the terraces hide them. They are seen from the
  landing's front edge (one beam) and from each tier going down.
- The morph's cage is still on the plain (above).
- The Brackenmaw's distance to the pieces: no test asserts one that I found
  (grep of `tests/` for 33-42 m); its den and loop are not moved.
