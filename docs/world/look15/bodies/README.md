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

Not measured by profile. Per box the draw call is the same; a painted box has up to 1,014
vertices (the old soft box 91), and each creature that stands as one body draws up to four more
small spheres for its eyes. Skins are built the first frame a place keeps its creatures (33
kinds in the Underfall); that load time was not measured. Nothing is allocated in a fight.
