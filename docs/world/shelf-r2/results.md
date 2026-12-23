# Shelf round 2: cut short, round 1 closed

The fleet is winding down, so this round did the start check, the cuts and the
close only. **Not built:** the mountain climb, the stair's start, the reward,
the way across, lure cues (brief items 2, 3, 4, 6). Nothing of them was begun.
**The mountain still cannot be climbed and nothing on the Shelf pays anything.**

## Step 0: the start is right; the falls were not the scenario's

`start shelf` faces west (yaw 180). Held forward from it for 10 s, a Champion
walks 48 m over the lid without falling. The planned pair fell after turning
round: the Champion did `look 0 -10` then `raw w 60` (yaw 0 is east, the pit),
the Novice `look +89` then `raw w 90` (toward -z, also the pit). Both replay to
a fall at HEAD. The "same press moved 1.5 m" at f09e1107 was a 20-frame press,
not a 60 to 90 frame one, so the line merge did not change anything. The
scenario is unchanged.

**For the Underfall lead (their ground, x > -36, not changed):** the climb lets
a player out at (-24, 574), about 3 m from the edge of the great fall's notch
(east, and toward -z). The last hop comes from (-16.6, 569.4), so a player
arrives heading about bearing 148 (west, a little +z) and walking on is safe
(walked: to (-32.9, 578.0), no fall). Turning back and pressing forward falls.

**For whoever owns `play`:** `look <yaw>` is absolute, and two walkers wrote
`look 0 <pitch>` before walking. It may have been read as "level, ahead"; it
turns them to face the hole.

## What stays

| part | what | state |
| --- | --- | --- |
| mountain | two horns, 360 m west | cannot be climbed |
| A3 Hanging Stair | 12 swaying slabs, landing and gate | no way onto it: the lowest slab is 14 m up |
| S3 peg | 44 m stump, spiral of ledges | has a first step now; above the first ledge unproven |
| A1 Tumble | ridge of rock | ground on the way |
| S2 tussock mat | dense ground | ground cover |

**Deleted:** the drover, the hawser, the bobbers and the welling (files, their
test feet, their `knobs.rs` rows). Git keeps them.

**The peg's first step:** a rock on the ground, top 3 m up, one spiral step
before the first ledge (6 m). Every mover, on real input, jumps from the ground
onto it and from it onto the first ledge (`tests/shelf.rs`). The ledges from
12 m up were lowered to rise at most 3.7 m each: the line's new
`tests/underfall_steps.rs` found one a Novice could not make.

**Also fixed, both from the line's round 14 summit rocks meeting the Shelf:**
- The Tumble's east end stood across the Underfall's walk to its open ground
  (`underfall_summit`, every mover stopped at (-50.7, 548.3)). The ridge now
  leaves that line clear (`tumble::PASS`).
- The no-traps flood spawned inside a summit boulder's foot, and called one
  boulder's top a trap. A real Dual mage walks off it to the lid every way; the
  test now tries that (`walks_off`).

## One mountain

The mountain is raised once. `shelf::put` skips any rock already on the plan,
and `summit::put` runs first, so no Underfall file changed and
`the_mountain_stands_once` holds it. Play's `mountain` landmark is one.

**When ours lands:**
- Underfall lead: take `.chain(&PEAK)` out of `summit::solids()` (ours is then
  raised with no other change) and set `the_top_is_twenty_five_rocks` to 13.
  Delete `PEAK` only after the Look lead no longer reads it, and point
  `PEAK_HEAD`'s sight test at the Shelf's table.
- Look lead: read `sim::shelf::peak::PEAK` (and `TALL`) in place of
  `summit::PEAK`. Same numbers.

## Costs

- The Shelf's table: 430 solids and 13 drifts (round 1: 596 and 23). 12 of the
  solids are the mountain, not added a second time, so 418 on the plan are new.
  Tumble 229, mat 96, peg 88 (1 drift), stair 5 (12 drifts).
- Step time: the frame budgets ran alone and passed (`TIMING: OK`). The log
  gives no per-place figure.
- Build time: about 38 min of building this session, most of it the cold warm.
  No `BUILD ALERT` line (longest single build 472 s).

## Gate

Line head merged: `0a40ba81` (`claude/world-engagement-plan-x5amk6`). The first
run failed on one test of ours (`underfall_steps`, the peg). After the fix:

```
gate: format ok, 6 s
gate: lint ok, 67 s
gate: browser check ok, 52 s
gate: tests ok, 893 s
test-all: PASS: 3129 passed, 0 failed, 37 ignored in 329 programs
gate: frame budgets ok, 30 s
TIMING: OK
gate: PASS in 929 s at 8ecedc35
```

## Pictures (`shots/`), and what is wrong with them

- `exit.png`: the peg, the mountain with its stair and gate, and the Tumble all
  show from the exit. But the lid is one flat pale plate with hard-edged
  lighter patches. The Tumble is a tray of like-sized rounded lumps. The trees
  are bare cones and squares on posts. A large flat lilac slab fills the left
  edge (not identified).
- `peg_foot.png`: **the first step does not read as a step.** It looks like one
  more lump of the trunk's foot. The trunk is stacked drums of the same lump.
  The fighter is faded by the camera's near fade.
- `stair_foot.png`: the worst. The horn is a stack of smooth truncated cones,
  plainly lathe-made. The slabs are identical dark planks in a regular ladder
  that ends far above the ground. The plaque is a small dark box on bare floor
  and leads to nothing.

## Still wrong or not done

- No climb, no reward, no sight of a next pull: the owner's main ask is unmet.
- No lure cues, so a walk's log still cannot say what was on screen.
- No blind walk since the cuts.
- The peg above its first ledge is not proven climbable by any mover, and has
  no catch: falls from high ledges hurt.
- The pit still pulls harder than anything on top.
