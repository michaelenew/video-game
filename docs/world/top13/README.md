# The top of the climb (round 13, part TOP)

The end of the course up the fall: the lid's top by the fall's hole, where
the course's last stone (`course.rs`, `exit`, at (-24, 574) m) leaves the
pit. Round 12's first walker to escape walked three minutes across a flat,
empty top. Level data only (`crates/sim/src/underfall/summit.rs`, joined into
the plan in `mod.rs` after the roof); no message, item or system.

## What was built (map metres; lid top 190 m)

| Solid | Where | Size |
| --- | --- | --- |
| The lip over the fall's hole | x -4..4, z 574..585, top 191 m, underside 186 m | slab, 10 m out over the hole from the north rim |
| The stop's ledge | x -33..-26, z 574..584, top 191.5 m | stone, 7 by 10 m, 1.5 m up from the exit |
| The cairn (3 boxes) | centred x -30, z 579; reaches 197.5 m | 2.6 m, 1.8 m and 1 m boxes, stepped |
| Two standing stones | z 582.5..583.2; x -33 and x -27 | 7.5 m and 8.5 m tall |
| The far tower (2 boxes) | centred x -200, z 1150, on the plateau NW of the stop | 3 m shaft to 250 m, 4 m cap to 253 m (about 600 m out) |

Nine solids, all plain boxes (no round rock), under the twelve the drawing
budget allows. The lit crystal and its dark twin that already stand on the lid
at the notch (`course::lip_crystals`, x -21.5 and +21.5, z 582) are the stop's
neighbours; nothing here moves them.

## Pictures (Novice, lit camera, Xvfb 1280x760, lavapipe, release)

Command: `DEMO=0 SHOT_IDLE=<png> SHOT_IDLE_EXTRA=200 SHOT_AT=x,z,y SHOT_FACE=deg SHOT_PITCH=p
game --underfall --novice`, with `DISPLAY` and `WGPU_BACKEND=vulkan`.

- `a_view_down.png`: standing on the lip's tip, (0, 575, 191), facing -z (270),
  pitch -0.9. The slab juts out over the hole; below it the dark lake and the
  pit walls at the sides and the bottom edge; across the hole, the lid's far
  inner wall. `SHOT_FACE=270 SHOT_PITCH=-0.9`.
- `b_far_tower.png`: standing on the stop's south-west corner, (-32, 576, 191.5),
  facing 106, pitch 0.08. The cairn and the two standing stones in front; the
  tower is the grey column on the horizon to the right of the crosshair.
  `SHOT_FACE=106 SHOT_PITCH=0.08`.

## Checked

- `crates/sim/tests/underfall_summit.rs` (6 tests, all pass):
  - the Novice hops from the course's exit onto the ledge (1.5 m up);
    every mover in `MOVERS` makes the same hop;
  - a sight from the lip's tip (standing, 160 cm eye) down the hole to the
    lake at (0, 0, 400) is clear;
  - a sight from the stop's eye to the tower's cap (front point) is clear;
  - the top is nine solids, all boxes, under twelve;
  - the lip's tip is over the open hole (`rent::open_to_sky`).
- `crates/sim/tests/knobs.rs`: `summit.rs` added to `LEVEL_DATA` with a reason.

## Not checked, and known faults

- **The Lip is not visible from the view spot.** The near roof
  (`roof::near`) is solid over the Lip, so a sight from the fall's hole to the
  wake spot (-21, 24) is blocked; the new hole (over the Lip) is the way that
  shows it. Not measured; it follows from the roof's boxes.
- **The tower is walkable.** The lid's top is one plateau at about 190 m, and
  the land beyond its edges is 181 to 186 m, so nothing cheap cuts it off. It
  is a sight, not a place; whether the next place is reached that way is the
  next round's question.
- The tower was 950 m out first and was not drawn from the stop at that range
  (`b` was a hut-like stub at 32 m tall); it is now 600 m and 63 m tall. The
  stop eye is on the ledge's corner: the cairn stands in the middle and
  blocks a sight from there.
- The lip is one pale box on the pale lid; in `a_view_down` it reads as a
  platform rather than rock. The look lead's material call.
- The cairn and stones are drawn as rounded boulders by `game::forms`, not as
  stacked stone.
- Not run: the browser build, the desktop game's full play, the Novice's
  walk from the foot to the top (the course test covers the hops; the stop is
  one more).

## Principles followed (level-design.md, delivery.md)

- **L2, the goal is seen before it is reached**: the tower is in sight from the
  stop (tested), so the next thing is seen from the end of the climb.
- **L9, nothing is a picture**: every solid here collides as it looks; the
  tower and the cairn are real boxes a body can walk up to.
- **L10, judged from the fighter's camera**: both pictures are establishing
  views, placed by hand with `SHOT_AT` (labelled so). They are not the evidence
  that the top works; the tests above and a walk from the foot are.
- **L13, a thing that blocks a way commits**: the stop's ledge is a 1.5 m step
  (jump or walk round); the lip and the tower are not on any way.
- **D1, D3, D5**: planned, checked as listed above, reported with the faults.
- Set aside: none. The per-check results are in the report that carries this file.
