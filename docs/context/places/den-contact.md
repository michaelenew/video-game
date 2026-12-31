# Seeing the spear land

Use the [den comparison](underfall-exchange.md) to record `7 step`.

**2026-12-31, drawing only, based on `854d1cff0`.** A viewer of `7 step`
saw the green shots but could not place a thrust until about 7.6 seconds.
In the 800×450 capture starting at 3735 and sampled every third tick,
3837 and 3885 each showed one red picture of the guard. The spear tip
disappeared behind its leg. The second hit was at 3884. The first hit
was captured on its exact tick.

The generic mark estimated a leg root at 3837, 3884 and 4105. On the same
inputs [blade](../../../crates/sim/src/breed/world/contact.rs) reported
the haunch, haunch and shoulders. For a confirmed hand thrust against
a generated animal, [entry](../../../crates/game/src/hitfx/thrust.rs)
uses the same posed parts and capsule test, then finds the near end of
the overlap.
If the active shape is gone, the original contact estimate remains available.

A replay probe checked all eleven new points against the bounds of the
joint reported by `blade`. The geometry test covers a direct hit, a clip
and a miss.

**First drawing rejected, 2026-12-31.** On `3024ae62d` the 60 fps view
still hid the first impact at 3837 and 3839. The second contact
made a small fork at 3886. Projecting the replay at 800×450 through
`CameraRig` at 58° vertical field of view put the first entry at (407,281).
The near hind leg and its root stood up to 0.77 m closer to the camera.
[The streaks](../../../crates/game/src/hitfx.rs) now start at the same
entry and curl back and up. The leg still hides the base.

For a geometry check, sample 40 points on each streak and cast from the
eye to each point against the posed part boxes. At 3837 the estimated
visible lengths went from under a pixel each to about 16, 13 and 8 pixels.
At 3839 they went from 6, 0 and 0 to 18, 16 and 11. The grown skin and the
hunter can cover a different area. Compare the same camera and inputs
at 3837–3847, 3884–3899 and 4105. Look for contact before the spit lands,
then check that the mouth and the next warning remain visible.

**Camera review at `17772c38b`.** Same `7 step` input, native player
camera, every tick from 3816 through 3912. The first fan is visible above
the haunch at 3837 and 3839. It clears the eye and the bead on the left.
At 3886 the second fan is distinct against the raised leg. In a comparison
with `3024ae62d` a fresh viewer saw two thrusts in both takes and found
the second easier to place by the gold sparks. They still could not
reliably tell who took damage as green shots crossed the hunter.
Keep that as a separate incoming-hit question. Check the later shoulder
hit at 4105 in the next wide pass. This viewing covered two short clips,
with sound mixed from the replay. It did not test live reaction or aim.
