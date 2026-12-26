# The intro's fight, playing itself: where it stands

Paused 2026-12-26. Branch `claude/world-systems-scene`.

## What works

- `sim::scene` (`crates/sim/src/scene.rs`): eight scripted players outside the
  `World`, pressing only what a player can. `World::intro_scene(seed)` is the
  stage. `--scene` / `?scene` watches it from the recruit's camera.
- All five abilities, both irons into the quarry, everybody lashed, the ride.
- `cargo test -p sim --test scene -- --nocapture` passed on six tail seeds, each
  at the tail's usual rest and at a quarter less and more (18 runs).

## The timeline (seed 2, the one shown)

| Seconds | What happens |
| --- | --- |
| 1.0 | the tail bursts out; the haulers drop their lines |
| 2.55 | it sweeps (this seed); 4.8, it slams |
| 6.1 | Elementalist: the Vise; 7.3 held (plate 12 cracked by the stone) |
| 7.35 | Dace: the Bear; 7.9 plate 10 cracked |
| 7.7 | the cart is open (opened by an axe hand from 3.25) |
| 7.9 | Reaver: the Lever; Blood mage: the Thorns |
| 8.7 | plate 10 off, on the Lever's wrench |
| 9.6 | plate 12 off, on Maren's Twin lance |
| 9.9 | both irons fast; the recruit lashes |
| 12.3 | the tail tears free and runs; all eight lashed by 12.7 |
| 15.4 | the cart is dragged |
| 38.6 | the tail is spent and goes under |

Other seeds are slower: irons fast between 9.8 and about 28 s.

## What does not work, or differs from the script

- **No film.** `drill.mp4` and `ride.mp4` were not made. The last game build of
  the merged tree was stopped, so `--scene` has not been run with the Lever.
- **The plate comes off on the Reaver's Lever, not on Maren's lance.** The paw
  leaves 51 of the plate's 255 and the wrench takes more. The lance takes off
  the second plate (the one the Vise cracked); the Thorns go into the socket.
- A skillshot aimed at the tail from close goes over it (the crosshair's ground
  spot is raised to the middle of a body that tall), so the script aims the
  lance and the Thorns at the ground just short of it.
- The Twin lance damages the plate nearest where its line starts, behind her,
  not where it strikes.
- From the deck one socket often hides the other; after 45 frames both gunners
  may put their irons in the same one.
- The camera of `--scene` shows the ordinary HUD.
- Not run since the last merges: the other tests of `sim`, then `view`, `game`,
  `anim`, `manual`, `hunt`, `versus-check`, `check --workspace`.

## Starting conditions set by the stage

Nothing about the quarry's rules or numbers is changed, and no plate is scarred
or health altered. Set in `World::intro_scene` and the constants above it:

- the cart at (-80, -94) heading +x, shut, on the High Plane;
- the tail under the ground at (-41, -64), off to one side so the engines see
  its flank;
- the column's places ahead of the cart, the two axe hands already holding
  hauling lines;
- the recruit with a Novice's kit;
- the tail's luck: seed 2.

## What was next

Build the game, film beats 1 to 3 and beat 4 from fixed cameras (drill: eye
(-82, 17, -52) at (-53, 1, -80); ride: eye (-2, 52, -6) at (2, 0, -90)), look at
them and fix what is wrong, then the long checks.
