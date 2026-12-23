# The plain on top of the Underfall: stair, way, root (round 18, Look)

Novice, Xvfb 1280x760, lavapipe, release. `*_before.jpg` is `36bb4df5`,
`*_after.jpg` this work, same commands:

`ARENA_CHECKOUT=$PWD DEMO=0 SHOT_IDLE=<png> SHOT_IDLE_EXTRA=200 SHOT_AT=x,z,y
SHOT_PITCH=p SHOT_YAW=r game --underfall --novice`

| picture | x,z,y | yaw | pitch |
| --- | --- | --- | --- |
| exit | -24,574,190.2 | 3.14 | -0.10 |
| mountain_foot | -329,599,190.2 | 4.42 | 0.12 |
| tower_foot | -90,606,190.2 | 2.86 | 0.10 |
| half_way | -185,579,190.2 | 3.09 | 0.02 |
| on_stair | -338.45,558.1,198.4 | 1.40 | -0.45 |
| way_close | -52,573,190.2 | 3.08 | -0.45 |
| root_below | -106,607,190.2 | 3.00 | 0.95 |
| root_far | -96,605.5,190.2 | 2.93 | 0.80 |
| root_ledge | -121.6,605.1,213.3 | 0.70 | 0.0 |
| g_edge | -40,547,190.2 (the rim README's command, no yaw) | | -0.38 |

## What changed (nothing in `crates/sim`)

- `forms::climb`: each step of the mountain's stair, and the rock under it,
  is one broken block in the mountain's rock: chipped edge, knocked corners,
  dark faces, pale worn top, no plank. Hung, swaying, fallen and lintel slabs
  are the same with a broken underside; the gate's jambs are rough stones.
  The tower's flight is the same block in the tower's stone.
- The rock lying by the way is the lid's broken block (`forms::field`).
- The way is a ribbon of trodden earth along `way::legs()`, in the lid's
  ground, fading into the ground's own drawn colour. The pink patches are
  not drawn.
- The swinging log is a root: a dark knee, two strands up into the trunk, a
  long tail and fibres.
- The filler boulders in the mountain's notches were already mountain rock.

## The dark green column

Not there with this code or with `36bb4df5`: the same spot and framing shows
none, as Novice or Champion, and `shelf-r3`'s pass-2 and merged pictures have
none either. It is only in that round's first `mountain_foot.png` and
`half_way.png`. **What drew it was not identified**; nothing was changed
for it.

## The old g_edge

`look17/rim/g_edge_after.jpg` looked old because it was taken on a branch from
before the new rocks and mat: `g_edge_before.jpg` here (`36bb4df5`, without
this work) already has both.

## Drawn against solid

From `the_climbs_are_drawn_where_they_are_solid`: tops within 8 cm of the
solid's top (0.45 m in from the sides); the upper 45 cm of each face within
27 cm of the solid's face. Not held: the outer 0.45 m of a top (chips, up to
about 15 cm down and in), the broken undersides of hung slabs (drawn up to
about 0.7 m above the solid's bottom), and the root below its top (tapers in).
The root's tail and strands are drawn where nothing is solid and are passed
through. The way is drawn 4 cm high over patches 6 to 8 cm high and bare lid,
so a foot is up to 4 cm off it.

## Still wrong, picture by picture

- **exit:** the way and both mountain stairs read; the stair is quieter than
  the old black planks, and its ground flight is thin at 300 m. The tower's
  flight is hidden behind the boulders, as before.
- **mountain_foot:** the blocks are all one size and evenly spaced, still a
  made flight. The rock at the right has a pinched waist, like an anvil. The
  hung slabs are small and alike.
- **tower_foot:** the flight reads but is nearly the trunk's colour; its steps
  are a neat stack. The hummocks in front fade across the fighter.
- **half_way:** the way is good near and a brown streak far off; its edges
  are soft and blocky at the ground's coarse cells. The rocks at the left are
  squat boxes.
- **on_stair:** the tops are pale and nearly plain, and run together into one
  ramp; only their chipped edges part them.
- **way_close:** the earth is one smooth brown with little grain; where the
  way forks it looks painted on.
- **root_below:** the knot is close against the trunk and hard to make out.
- **root_far:** a dark hanging thing with a tail, no longer a box of red
  wood; the knot's squared outline still shows and the strands look like two
  horns.
- **root_ledge:** the root is not in the frame (behind the trunk in its
  swing), so it is not judged from the ledge, where the walker jumped at it.
- **g_edge:** unchanged but for the way; the pale column and the flat pale
  ground are as before.

## Cost

Built once with the scene; nothing per frame, no new material or layout. The
climbs' pieces are 13,834 triangles; the way about 9,000 (by length, not counted). At the half_way
spot with `--profile`, one 55 s run each, other work on the same cores:
frame 188 ms before, 190 ms after (noise); main pass primitives 149,942 ->
151,387 (+1 %); meshes in view 828 -> 695; mesh memory 164.4 -> 165.1 MB.
(Taken before the way's last change of height, which moved no triangle
count worth naming.)

## Checks

- `cargo test --release -p look -p game`: 93 and 206 passed, 3 ignored.
- Waterfall and pinewood (`SHOT_FRAME=60 SHOT_RENDER=150`): two befores
  identical, after identical (0 pixels differ).
