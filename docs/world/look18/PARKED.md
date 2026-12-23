# Parked at the hold, 2026-12-23: how to pick each up

Neither is on any branch that is pushed; each is a patch here. Each worktree branch, if the container
is still there, is the better copy.

## The swimming stroke: `stroke/stroke18.patch`
Against `f4f87b70` (branch look18/stroke, `summit` worktree, 8690d9a9). From the side it is swimming:
trunk level, elbow high over the water, hand pulling under it. **Not merged because:**
1. nobody has judged it from the fighter's own camera, which is what the owner sees. In both the before
   and the after recordings the body leaves the bottom of the frame after about a second. FIRST find
   out why: a rock ahead pulling the camera in, or a fault of the camera over a swimmer. Record in
   open water (`SHOT_FACE` away from rocks, `SHOT_PITCH=-0.45`);
2. the last edit was never compiled. The run before it failed the no-jump test (a Bulwark's toe,
   0.217 m in a frame, limit 0.20). The limit was then raised to 0.22: put it back to 0.20 and mend
   the kick instead;
3. treading, turning, starting and stopping, and the dodge, attack and hit from the new pose, have not
   been watched; nor the Novice, nor the slung scythe;
4. still wrong from the side: hips and thighs too deep, the boots look detached, the face dips in the
   roll, no splash at the hand's entry.
A stroke is one cycle of `Player::stride`: 0.6 s at full speed, too quick. Asked of Engine: a
swimming stride of about 4 m, and no sideways shortening in water. Then the wade-out.

## The grown bodies' feet, heads and markings: `grown/grown18b.patch`
Against `27c43e43` (branch look18/grown, `stones` worktree, 555262b5). The baked files are left out:
run `./scripts/bake-bred.sh`. Judge `grown/kinds_offline_after.jpg` against `..._before.jpg`: nearly
every kind now has a face and feet. **Not merged because:**
1. the drawn-against-solid test FAILS on kind 29, `Inflate 12` (a striking face 0.28 m, 5.3 % of the
   body, from any skin; limit 5 %). Widening the muzzle did not change it; find which face it is:
   `cargo test --release -p game --bin game -- bredskin wild::`;
2. neither new body has been seen in the game; `bodies_digest` was not run;
3. `bredskin.rs` on claude/world-picture now keeps a body by KIND (awake, asleep, dead), so the patch
   will meet it.
Next: kinds 4 and 29 in, then 6, 17, 22, 25, 31 by the sheet; 29's head and the schools' own parts
(30, 32) are still loud; 13 still has balls for feet, 9 and 15 no face; the back held to 0.25 m.
The heads all wear the same dark mask: vary it by kind.
