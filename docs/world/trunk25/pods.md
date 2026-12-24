# The two seed pods: what the drawing has to say (for the drawing lead)

Stopgap now: `crates/game/src/pod_stopgap.rs` (a flat pear on two bar stalks). Throw it away whole, with its line in `main`.

**What a player must read from the limb, walking toward it: "jump and take hold of me."**

- **It is for hands.** Something below the body of the pod to grab, at the height the hands take it: a loop, a wing's root,
  a hanging tail. Not a smooth fruit one looks at.
- **It carries you.** It should look light and made for the air (a winged or tufted seed), so that nobody expects to drop
  with it like a stone. A held body flies 14 m/s forward and sinks 4 m/s, for as long as 16 s.
- **It hangs from the tree.** A stalk that visibly starts in the wood of the limb's end, in frame from the limb, and
  nothing across the line of the jump (run, jump, take it).
- **It is the one bright thing on the limb**: warm against the bark and against the sky, lit and shaded, seen from 30 m.

| fact | value |
| --- | --- |
| where the hands take it | `sim::glide::PODS`, map cm `(x, height, z)`: A `(-11810, 6620, 59850)` off the fork, B `(-12644, 4590, 54900)` off the low limb |
| from the wood | about 2 m out past the limb's end, 6.4 m over it (`trunk25/README.md`) |
| reach | hands within 0.9 m of the point along the floor; from chest to a little over the head |
| size | against a body about 1.8 m tall: the body of it as broad as the shoulders or more (the stopgap is 1.1 m by 1.4 m). Nothing solid: the sim collides with none of it |
| ripe | `World::pods[k] == 0`: draw it. Otherwise it was taken and counts down frames (600, ten seconds) to grown; `glide::NEVER` is no pod |
| held | `Player::glide > 0` (frames held). The pod left the limb with the body: **draw one in the hands, over the head**, turned with `Player::facing`. `World` does not say which of the two it is, and need not |
| let go | `glide` back to 0: a jump, the ground, water, a blow. The one in the hands goes; a puff or a few seeds is enough |

The hanging pose belongs to the drawing too: nothing draws a held body differently today.
