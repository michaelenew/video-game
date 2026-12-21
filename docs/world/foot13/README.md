# Foot, round 13 (worker FOOT)

Level data in `crates/sim/src/underfall/course.rs` (foot only). Commits `cbaee240`, `c2feb19e` on `wt/foot13`.

## What is in the tree
- **Front step**: a boulder at (1.0, 542.3), 7.9 m across at the top, top 2.45 (1.2 m over the apron), standing against the pillar's foot,
  a hop (3.4 m gap, level) from the arm's first stone. First stand of the spiral. Constants `FRONT_*`.
- **The slot** (-3.7, 557.5): a plug boulder at (-3.2, 549.4), r 2.3, top 2.45, closes the mouth of the bar of shallows that led
  into it; a second low boulder at (-3.1, 555.4), r 3.1, top 0.55 over the water, fills the pit so a faller lands on rock (`SLOT_*`, `PIT_*`).
- **Test** `a_blind_walk_north_off_the_apron_never_stands_wedged_in_water` (tests/underfall_course.rs): the real Novice, forward held and
  a jump tapped every 1.5 s, from x = -8..8 every 2 m, 60 s; never inside a 1.5 m box for 6 s in water over the knee. Fails on the old
  course (12 wedges at the slot), passes now. Other tests adapted: first-step test (front is stand 0), sight test (front is behind
  the arm's first stone from the west), cone test (pillar is behind the front step), hop tests (a first step on the apron's rim has no pad).

## Skill, apron to lookout (`skill_course`, 10 seeds, 8 game minutes) -- WORSE
| | skill 75 | skill 50 |
| --- | --- | --- |
| before (ba1fc4f9) | 10/10, median 68 s | 9/10, median 303 s |
| front + plug (cbaee240) | 6/10 | 0/10 |
| front + plug + pit rock (c2feb19e, committed) | 4/10 | 1/10 |
| plug + pit rock, no front | 5/10 | - |
| front only | 2/10 | - |
| pit rock only, top -0.1 | 7/10 | 2/10 |

Why: the bot's recovery from a fall is the bar of shallows (it walks out of the pit to the apron and tries again), and the front step's
hop lands it in the bay between the first stone and the pillar (-5.2, 552.8; waist-deep, no hoist: the engine lifts a wader only past the
waist, 0.89 m). Any stone in this corner moves where the clumsy bot ends. The committed course passes every sim test but should
not be merged before the bot or the bay is looked at. Not run: versus-check, camcheck, play tests.

## Pictures (Novice's own camera)
`a_front_step_from_the_apron.png` (SHOT_AT=1.2,533.5 face 90). `b_the_slot_closed.png` (SHOT_AT=-3,545 face 90): the body stood on a hung
stone over the spot, so it shows the foot from above, not the slot.
