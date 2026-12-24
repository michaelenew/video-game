# The giant trunk: solids mended, joined to its bark (2026-12-24)

Solids: this branch, mended after the failed gate. Bark: the picture lead's
look20/trunk, merged whole at e19b2a2d, no file of theirs edited.

Pictures: `--underfall --novice`, `SHOT_AT=x,z,y` / `SHOT_YAW` / `SHOT_PITCH`.

| picture | spot | what is still wrong |
| --- | --- | --- |
| `shore.jpg` | -140,440,12 / 2.07 / 0.20 | Trees hide the roots' feet, so where the way up begins is not seen from here. |
| `lake.jpg` | -20,590,8 / 2.93 / 0.22 | The fall's mist is a flat brown sheet over the middle of the picture with a hard level top edge. |
| `wake.jpg` | the start / 1.57 | The hill, with its treads, stands before the trunk's foot and reads as a stair round it. |
| `nose.jpg` | -108,635.5,3 / 3.11 / 0.05 | Standing on the long root by the new nose: the near root is almost black, and up close no grain says wood. |

The first set was taken before the character models had loaded, and showed no
fighter; these wait 90 frames more. Looking up, the eye is in the fighter's
head and they are not drawn (shore, lake).

**Since these pictures** (the picture lead's 813ffa8c; theirs are in
`docs/world/look21/trunk`): the trunk builds in about a third of a second, in
loading; half the triangles; the wood underfoot is no longer black; the stone
that fills the west root's crotch is a burl.

Also wrong: close up the bark is large flat panels with no grain; frame time
was not measured; bark and solid differ by more than the
rule in places on roots and limbs (`docs/world/look20/trunk/README.md`).

**The page** (`page.jpg`, built at b52a19a9, before the limbs' smaller steps):
`?underfall&novice` loads and draws with no console error and no failed
request. `scripts/web-smoke.sh` with that query FAILED here all the same: its
picture is given 30 s, and on this machine, drawing in software with two
builds beside it, single frames took up to 34 s while the place was built and
about 1 s after. `page_probe.mjs.txt` is the same load with time to wait. Not
shown: how long it takes on a real card, and the rooms and menu checks.

## The hill's way: TRIED AND PUT BACK (12-24)

**Not in the game.** The commit is 1d0d155e. With the treads in, 5 of 2,676
bodies dropped on the hill had not landed after 15 s; without them 232, with no
jump on the way. Next time: a face that lets go of a body, and the front way
moved too. What was seen while it was out:

The north way up the hill at (-160, 380) is taken out (`spray::WAYS`, now two). `hill_before.jpg` and `hill_after.jpg`, from the
ledge where the player wakes; `hill_foot.jpg`, from the hill's foot (wrong: the front way's treads stand off the slope as dull blocks,
and the trees hide the fighter and the foot itself).

- **Still wrong: one stair line remains**, the front way's, slanting across the hill from the summit down to the right. It could not be
  moved (the tool that laid the treads is not in the repository) and it is the way `tests/underfall_hill_holds` holds. So the hill does
  not yet read as a natural hill; it reads as a hill with one stair on it.
- **The hill still hides the tree's foot** without any tread: the summit stands before the middle of the shaft. Worked out from the
  heights, up to about 105 m of the shaft's 135 is behind it; the picture shows about two thirds hidden. The head shows above and the
  roots' flanks either side. The hill was not moved.
- A body going off the top on the south or west now slides down the bare crag, slowly and without a jump, for up to 26 s
  (2676 drops, none held; `tests/underfall_drops.rs`).
- No plant moved: none grows where the treads were (32,713 before and after).
- Sliding on the crag, a body is neither standing nor wall sliding, so it cannot jump. Whether steering takes it off the face was not
  measured.
