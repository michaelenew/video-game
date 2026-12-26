# The Lakestilts on the Underfall (built 2026-12-07, branch `work`)

The herd (7 adults, 3 young, species 14) stands on the lake's shallow rim in `--underfall`, homed there.
No change to `World`'s shape, `Terrain`, `aim.rs` or the Oven's shape was needed.

## Where and how
- `sim::underfall::stock` (mod.rs, new) musters the pack at `HERD_HOME` = map (0, 352): knee-deep water
  (-0.8 m; the shallows run z 328-388, x +-150), 335 m from the Lip's rail and 120 m under it, 160 m
  past the foot of the way down (z 189). Facing the way down; sentinel to the lake side, in the shallows.
  `World::hunt_all` calls it for the Underfall (one `if`), so `--underfall`, a restart and `arrive` all start with it.
- The herd is a pack, so `hunting()` is true there. Two valley hooks would have given it up (`reframe` calls
  `calm()` once nobody is in the Lip, `step_roam` sends it "home" to the Lip's middle: first run, it walked
  to z 283). Both now return early for the Underfall (`valley/open.rs`, `valley/roam.rs`): one place, no
  doors, nothing to hold or give up. Behaviour of the Underfall without a herd is unchanged.
- Play tool: `start <arena> [class]` (crates/play/src/lib.rs) starts a place on its own (`start underfall`).

## The first sign: drawn-only data (`underfall/signs.rs`)
29 three-toed prints (55 cm) from just past the foot (z 182) to the shallows (z 324), 3 feathers, 1 pale patch
at the water's edge: a const table in centimetres. No collision, nothing in the snapshot, no frame reads it
(zero sim cost). Drawn-only because a mark needs neither: the ground and the herd already carry the rest.
Nothing draws it: the game has no decal pattern for a map. **For the Picture lead**: a flat quad per `Sign`
at (x, z) on the land, `yaw` a 16-bit turn, `size` cm.

## Cost of `World::advance`, best of 5 x 600 frames (us; the test prints it)
| Profile | Scene | With herd | Without | Herd |
| --- | --- | --- | --- | --- |
| release | Lip, 330 m off | 40-43 | 5-6 | 35-37 |
| release | shore, 60 m off | 42-43 | 8-11 | 31-35 |
| release | shore, 30 m off (seen) | 42-43 | 6-8 | 35-36 |
| dev (opt 1) | Lip / 60 m / 30 m | 43 / 44 / 43 | 7 / 9 / 10 | 36 / 35 / 34 |

Meadow herd was 9-10 us; here 35 us. Callgrind: 59 % of a frame is `Terrain::relief_at` (123 calls a frame,
`downhill`/`resolve` for ten bodies) and 55 % of that the land's height function. The map's land is evaluated
per body per frame with no cache; the meadow has a flat floor.

## Ten bodies at 120 m up: acceptable?
Yes now, no scheme needed yet; a far tier is the first thing to buy when the hunter lands. `pack.rs` has no far
or sleep tier: every present body is stepped and resolved every frame (only decisions are staggered,
`ThinkEvery`), and `distance` only matters to the Lakestilts' own sight, every 60 frames. So the herd costs the
same on the Lip as at the shore: +35 us = 10 % of the 347 us step, Underfall total ~42 us (12 %). The 1.4-1.8x
headroom (`frame.md`) is the valley chase, which never shares a frame with this map; the Underfall's worst
frame is herd + hunter + fighters. A far tier (no fighter within ~150 m: step bodies every 4th frame, or hold
them) would save ~25 us; a cache for land height would save it for every critter everywhere.

## Walk (`start underfall champion`; keys and looks, 0.25 s steps)
- f0: all ten on the screen from the Lip (obs at f0; `eye-from-the-lip.png`: pale specks under the crosshair).
- f3000: at the foot (z 189; `eye-foot-of-the-way.png`). The way takes 50 s on foot.
- f4335 -> f4350: all heads up at once (alert), nearest adult 11 -> 9 m. Not at 28 m (the shore edge) or 16 m:
  the rule is head-up adult within 16 m in its field.
- f4440 still up; f4500 all eight running: the bolt, two seconds after the alert.
  (`eye-shore-herd-bolting.png`.)

## Checks
See the report; tests in `crates/sim/tests/underfall_herd.rs`: rim 1,200 frames, signs, zero allocation, determinism, cost.

## Review (creature lead, 12-07)

- **Fixed:** a death on the Underfall woke you in Hearth. The herd makes `hunting()`
  true, so an all-down round took the lost-hunt path, and the Underfall has no seam
  to wake at. The loss handler now stands fighters back up on the cairn there and
  keeps the herd (`state.rs`, test `a_death_on_the_underfall_stands_you_back_up_there`).
- **Open, for the engine:** with a herd present `peaceful()` is false on the Underfall,
  so the cairn full-heal, fast travel to a cairn and the parking of absent fighters
  are off there. Killing the whole herd counts as a hunt won (`valley.credit`,
  trophies) and removes it for the session. The fix is a pack that *lives* in a place
  not counting as a hunt, which is `hunting()` -- shared ground, not mine.
- The determinism test runs one script twice; it is not a rollback test. The
  startled allocation run does not assert the herd bolted.
