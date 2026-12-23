# Look 15: bred creatures' skin, and the keel's far end

## What is drawn

The Underfall's bred creatures are **boxes** in the game (`crates/game/src/wild.rs`): one box a
part, the box a blow is tested against. `bred.rs`, `grown.rs`, `coat.rs` and `anatomy.rs` do not
draw them (the grown bred body is only used offline, by the lineage renders). So the skin here is
paint on those boxes, and the shapes are unchanged. There are 33 Underfall rows, not twelve.

## Pictures

From the game, `--underfall --novice`, `SHOT_AT=-24,134,20 SHOT_FACE=90 SHOT_YAW=1.5708`,
`SHOT_BARE=1`, `SHOT_BRED=<metres>,<apart>,<rows>` (new: stands rows in a rank and holds them).
Near: 9 m from the fighter, pitch -0.28. Far: 25 m, pitch -0.14. Each tile is four rows, left to
right; each picture is cropped to the creatures.

| file | what | what is still wrong in it |
| --- | --- | --- |
| `before_near.jpg` | one flat hue a kind, at fight range | no pattern, tone or eyes; weapons the same colour as the body; hues say nothing about the animal; dark blue, navy and teal kinds sink into the floor |
| `after_near.jpg` | the skin, same cameras | patterns are soft and smeared (vertex paint, no texture); many kinds are now tan, rust or pink, so kinds are **less** told apart by colour than before; the tiny kinds are under the water and grey in both; U15 is hidden behind U14 (both pictures); tall pale crests and frills (U8, U11, U14, U29) read as boards; eyes are stuck-on discs and only read on big heads |
| `before_far.jpg` | 25 m | tiny kinds and swarm members are specks; navy and teal weak against the floor |
| `after_far.jpg` | 25 m | large and middle kinds read at least as well as before; swarm specks of the tan kinds are fainter in outline than some of the old saturated ones (U19, U27); tiny kinds still specks; patterns and eyes do not carry |
| `keel_end.jpg` | grown bodies of rows 48 and 63 (offline OBJ, not the game), before and after the keel fix | a plain software render, not the game's light; the toothed and claw parts and ribbed trunks are still crude |

`other_places.jpg`: the Pinewood's Waterfall (`--arena pinewood --open`, `SHOT_AT=772,-4`) and the
Pinewood's start, before and after. Pixels changed by more than 8 levels: Waterfall 0.37 % between
two before-runs, 0.76 % before to after; Pinewood 1.7 % and 4.8 %. Every changed pixel found in the
Pinewood is in things that move (the animal, its charge marker, the hanging pendulum), caught at a
different instant; the scenery is the same. Still wrong in it, and not this round's work: flat
green ground, a white block by the Waterfall, the animal a plain box figure, the player orange
under the charge marker.

## The kinds, one at a time (left to right in the tiles)

"Flat" means one hue, no pattern, no eyes, weapons not told from the body; every row had that.

| row | wrong before (besides flat) | still wrong after |
| --- | --- | --- |
| U0 swarm | dark red specks, lower ones grey in the water | members are plain pink specks, no pattern to see |
| U1 | tiny, grey under water, hardly there | the same: the water hides the paint |
| U2 | dark comb shape, hardly there | the same |
| U3 | thin grey-blue, hardly there | the same |
| U4 | teal, close to the floor's colour | reads well; blotches soft |
| U5 swarm | orange specks | little changed |
| U6 | small and dim | still small and dim |
| U7 | smooth bright green | long neck is a plain pink-rust tube between blotches |
| U8 | crimson, frill a red board | frill is a pale board |
| U9 | pale blue-grey in the water, lost | reads much better; legs under water still grey |
| U10 | tiny yellow | dim; only the red frill shows |
| U11 | magenta, legs as posts | legs still plain, patches look like stains |
| U12 | green beetle shape, no head to find | eye gives the head; lower half grey in water |
| U13 | tiny grey | the same |
| U14 | navy, the worst against the floor | olive and clear; the frill is a board |
| U15 | hidden behind U14 | hidden behind U14: not judged |
| U16 | crimson, no face | frill covers the head from the front |
| U17 | tiny grey | the same |
| U18 | plain orange plank | banded; the bands are wide and blurry |
| U19 swarm | purple specks | orange specks, a little weaker in outline |
| U20 | green, ringed by shape only | pale, weaker rings than its shape gives |
| U21 | tiny grey | the same |
| U22 | tiny grey | the same |
| U23 | yellow-green | banded; stone part is a plain grey block (the stone tell's material) |
| U24 | purple | amber; stone parts and body run together |
| U25 | green dome, head lost against it | the shell's pattern is streaks, not rings |
| U26 | tiny | the same |
| U27 swarm | blue specks | tan specks, weaker in outline |
| U28 | tiny | the same |
| U29 | crimson under a huge slab | the light crest is a huge pale plank, the loudest thing in the place |
| U30 | teal, in the water | cream and clear; small parts crowd each other |
| U31 | yellow | dark school's parts read as violet blocks |
| U32 | purple, head a blob | eye and orange mouth give the head; body bands faint |

## The keel fix

`Contour`'s keel took a power of `sin(pi * t)`, which rounds below zero at `t = 1`: the radius was
NaN for every point past a part's far end, and the distance field read that as a flat plane across
the part's whole bounds. It is clamped before the power, and `frayed()` is gone. The other kinds
have no such power. Of 154 grown bodies, 15 change (all feathered), each by 0.1 to 3 % fewer
vertices; rows 48 and 63 show the ragged flat sheets that went. No creature in the game is drawn
with a keel today.

Mesh build time, one run each, other work on the machine: the 15 changed bodies 20.3 s before and
24.1 s after; the 139 unchanged ones 409 s and 468 s. The share of the changed ones moves 4 %,
inside that noise: no measurable difference.

## Cost

**Painting.** The Underfall's 33 kinds are 874 meshes, 313,698 vertices, 18.4 MB of mesh data
(held on the card and in main memory both). All in one frame it was about 370 ms. Now a frame
begins one kind or paints about 2,000 vertices, the awake kinds first; a kind not painted yet is
the plain box in its flank colour. A painting frame took 2.6 to 3.2 ms in the `skin_paint_report`
test (7.2 ms on a loaded machine).

**Sleeping kinds are not painted in the running game.** The simulation keeps each kind's body per
thread, so beginning a kind on a thread that has not built it costs that build (9 to 10 ms).
`place` therefore adds sleeping kinds only when its thread has built them all, and the thread it
runs on never had: warm in 0 of about 200 drawn frames, in each of two 150 s runs, so 0 of 33
were painted ahead. The awake kinds are painted all the same. With four woken at once
(rows 7, 11, 14, 29) all four were done in 22 drawn frames, worst painting frame 10.4 ms and worst
begin 7.7 ms (lavapipe, shared machine; a temporary print, not committed). That begin is the build
`place` pays anyway to draw an awake creature. So a creature shows as the plain box for a few
frames the first time it wakes. To paint ahead of time the painter would need the bodies from
somewhere that is not per thread, or `place` would have to stay on the thread that stocked the
place; neither is done.

**Pipelines.** With `--profile`, four creatures waking mid-run, then dying: every pipeline was
asked for in the first 5 s of the run, none after. The painted boxes have the soft box's vertex
layout, which `game::warm` primes at startup.

**Frame.** `--underfall --novice --profile`, the fighter's spot of the pictures, rows 7, 11, 14
and 29 awake, 120 s a run, readings after 20 s, runs A B A B then B A A B on a shared machine
(load 8 to 15), lavapipe:

| median of a run | before | after |
| --- | --- | --- |
| frame time, four runs | 590, 739, 702, 648 ms | 770, 821, 659, 487 ms |
| vertex shader invocations | 856 to 884 thousand | 870 to 923 thousand |
| meshes in view | 2,190 | 2,206 (16 eyes) |
| of those casting shadows | 150 | 166 |
| mesh memory on the card | 139.3 MB | 150 to 153 MB |

The frame times overlap: no difference can be told from this machine's noise. The four bodies'
boxes hold 36,252 vertices painted against 8,918 plain. The profiler does not count draw calls:
before, a creature's boxes were one mesh instanced; now each is its own, so up to about 100 more
draws with four awake unless the renderer's multi-draw folds them. Not measured, and not on a
real card or in a browser.

`after_merge_near.jpg` (rows 8 to 11, after merging the line at 0a40ba81): the look of
`after_near.jpg`'s third tile. Still wrong in it: the frills are pale boards, the left animal's
head is lost in its own frill, the middle one is nearly all under water, the right one's legs are
plain posts with stain-like patches.

`after_rebred_near.jpg`: the same skin on the kinds as they were bred again (the line at 6395e4b7),
from the same spot, rows 4, 7, 9, 11, then 14, 16, 18, 23, then 24, 25, 29, 32. The row notes above
are of the kinds before that. Still wrong in it: the frills are boards; rows 9, 11 and 16 are specks
under the water, and 18 is all under it and grey; the patterns are soft; row 25's shell is streaked,
not ringed; row 32 is cut off by the picture's edge.
