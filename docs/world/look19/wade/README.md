# Wading

Up the Underfall's shelving shore and back in (map z = 470, from x 19, dry,
to x 43, 2.6 m deep), drawn off the depth alone (`view/src/wade.rs`). Champion
unless said. Every second simulation frame at 30 pictures a second, so real
speed. `in` walks from the bank into the deep and stops; `out` treads, then
comes back up.

| depth | what is drawn |
|---|---|
| ankle | the walk |
| to the waist | knees lifted high, the swinging foot clear of the water |
| waist and over | legs pushed through and not lifted, arms held up, trunk leaning and turning with the step |
| 1.6 m to 2.6 m | standing eases into the crawl, or into treading |

The feet keep the walk's places along the ground, on `Player::stride`.
Treading: the head is put at the water for every build and bobs 17 cm, the
hands scull at the surface, the legs go wide and round, and a small ring is
left at a hand every 24 frames. A wader leaves a ring at a footfall where the
shins break the surface. A swimmer who fights keeps the old hips, so blows
are drawn where they were. Attacks, guard, dodge and hits in the shallows are
not touched. No climb is drawn at a bank: the simulation puts the body on top
in one frame.

## Pictures, and what is wrong in each

- `before_behind_in.mp4`, `before_behind_out.mp4`: the line as it was: a run
  along the bed to chin depth, then the crawl at once; coming out, the run
  again.
- `after_behind_in.mp4`: wrong -- from the fighter's camera the water is so
  dark and the legs so dim under it that the high knees hardly show; on this
  shore the knee-deep stretch lasts under a second at full pace; the reeds
  stand between the camera and the legs at the bank.
- `after_behind_out.mp4`: wrong -- the same; treading, legs and arms are
  spread wide and near symmetrical, which can read as a star floating more
  than a body working to stay up; the water is clear so the head at the
  surface is not told from behind.
- `after_side_in.mp4`, `after_side_out.mp4`: filmed before the last change to
  the treading arms and legs. Wrong -- the side camera is under the surface
  while she swims, so the waterline cannot be judged; the arms held up at
  chest depth reach forward, a little like a sleepwalker; the camera starts
  inside the reeds.
- `robe_behind_in.mp4`, `robe_behind_out.mp4` (Elementalist): wrong -- the
  robe hides the legs, so the knees and the egg-beater are not seen at all and
  she reads as gliding; treading, the robe hangs stiff with pointed hems; very
  dark under water.
- `pairs-shins.jpg`, `pairs-waist.jpg`, `pairs-treading.jpg`: two pictures a
  second apart, the line above and this below. Wrong -- shins: the first of
  the pair catches the lifted knee poorly and the two rows are near alike;
  waist: the arms up are the whole difference seen; treading: from behind the
  change is modest (hands at the surface and their rings), since clear water
  already showed the old arms. No before film from the side was made.

## Not done, and still wrong

- No splash at the shins beyond the small ring; nothing when a knee comes out
  of the water.
- Between 1.6 and 2.6 m a fighter standing is drawn upright, but an attack
  there is drawn with the level swimmer's legs, as before, so starting one
  tips the body forward over the usual fade.
- The Novice (`--novice`) was drawn with the Champion's body and showed
  nothing different; not filed.
- The stretch was watched on one shore. Hovering at the line was tested, not
  watched. Attacks in the shallows were not watched.
- The Blood mage's slung scythe on the reticle and her robe's points under
  water are not done.

## Cost

CPU for one fighter's pose, release, measured with a game running beside it
(so high): dry run 1 us (unchanged), knee 5 us, waist 54 us, easing into the
swim 158 us, crawl 50 us (as before), treading 48 us.
