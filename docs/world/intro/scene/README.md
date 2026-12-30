# The intro's fight, playing itself: where it stands

## The approach

Menu Story plays two recorded takes. The [first](column.replay) begins at the last bend of the old trail, 895 ticks before the attack. The camera comes down behind the Recruit, follows the exchange between Dace and Maren, then follows the Recruit to the front on foot. The [subtitles](column.srt) use lines from the first scene. Skip either take with Space to wake at the wreck as the Recruit.

Rebuild the march and its track from the repository root with

```sh
COLUMN_TAPE=/tmp/column.replay cargo test -p sim --release --test column -- --nocapture
cargo run -p sim --release --example bowl_film -- /tmp/column.replay /tmp/column
```

For the approach read, use `cargo run --release -p view --example opening_read -- docs/world/intro/scene/column.replay --track docs/world/intro/scene/column.track`. This follows the runners, measures the nearest pass to the prow and compares all eight positions across the cut. The 179–345 and 656–895 sight counts are specific to the Dace line and run to the front. Adjust them when recutting the march. A clear chest ray can still leave somebody running through the rail. Watch the legs against the bow through the turn.

For a separate silent capture use `TAKE=column scripts/bowl-capture.sh /path/to/game /tmp/road`.
Move the replay and track together when updating the bundled take. Both recordings must match their end checksums and the handoff tests.

## Upper bowl take

Use `--scene bowl` or `?scene=bowl` for the live rehearsal and the playable
Recruit handoff. To direct the recorded version from the repository root, run

```sh
mkdir -p /tmp/bowl
BOWL_TAPE=/tmp/bowl/take.replay cargo test -p sim --release --test bowl_intro -- --nocapture
cargo run --release -p sim --example bowl_film -- /tmp/bowl/take.replay /tmp/bowl/take
SHOT_BARE=1 SHOT_WIDTH=960 SHOT_TRACK=/tmp/bowl/take.track \
SHOT_REC=0,4088,4 SHOT_OUT=/tmp/bowl/frame \
cargo run --release -p game -- --replay /tmp/bowl/take.replay
```

Each picture spans four sixtieths of a second. Pair the 15 fps output with
[the script excerpts](bowl.srt). To inspect only the reveal, set
`SHOT_PREROLL=2500` and `SHOT_REC=2552,3620,4`. The track starts at frame
zero even for an insert. It follows the last approach to the tail, the
five abilities, both lines and the sinking cart. It requires the 68.13 s
recording, validates the end checksum and leaves the inputs untouched.
A standalone replay stops at the recording. Menu Story continues into the existing
playable pit. Space skips the recording.

The menu assets are `bowl.replay`, `bowl.track` and `bowl.srt` beside this page.
Regenerate both data files together and retime the dialogue after any fight
change. For a native film from a built binary and a running display, use
`scripts/bowl-capture.sh /path/to/game /tmp/take` with a fresh directory.
Append `2552 3620 4 640` for a short reveal test. The script validates frame
spacing and emits a silent MP4 and inspection sheet. It needs Python with
Pillow and ffmpeg with libx264. Inspect the sheet before sharing the film.

### Review the tow

Compare the two branches in `crates/sim/tests/bowl_intro.rs`. If the gunners
and Dace sever both lines at input 3170 the quarry pulls up. The bank keeps
rising, the turf holds and the crew escapes. Cutting both after the slam
saves the crew alone. Use the same shots for a control, with the axes moving
on the actual inputs. In the main take the gunner starts reaching at 3327,
just after Maren calls for axes. One drum remains attached. Watch the cable bear on the lip. It must
lead the eye to the edge instead of disappearing straight into soil.
The cart tips before the drum reaches its limit during the drop.

The track generator checks the tow after the unlashed landing against
the heights of 495 fixed trees. Its centre ray estimates the crown from
the broadleaf model. It caught a lens looking through the near grove at the
first falling trees and a later shot hidden at tick 3489 after the line
changed the cart’s path. This is a warning about the lens, not a test of
the final image. Check the screen edges and moving copse separately.

Before approving [the camera](../../../../crates/sim/examples/bowl_film.rs),
watch the whole take with captions off, then turn sound off. Ask someone
who has not seen the setup what the crew caught and what they tried to do.
Do the trees show scale before the aerial? Can they follow the line to the
blow? Is it clear which part of the ground failed first? Check the other ride
through the very same lens. A visible tip, crest or far shelf in the prose
reader is a framing check. It cannot catch obscuring foliage or an unconvincing
motion.

## High Plane mechanics rehearsal

The fight is a separate rehearsal. Run `cargo run --release -p game -- --scene`
or open `?scene` in a web build. A number selects the tail seed. The camera
tracks the attack from the Recruit’s side. Standard Story uses the two takes above, and
`--introfilm` still plays the separate staged reference.

The port follows the complete change on `claude/world-systems-scene` through
`3a4fda42a`. This includes the Recruit camera and developer entry
(`e80684ccc`), cues that wait for the tail (`c54f38937`), the Lever and both
gunners leading a moving target (`5d394f562`). Seat zero now uses the game's
Recruit class. Predicted harpoon flights use the same world geometry and
aim routines as real shots. The crew lives outside the rollback state.

Run `cargo test --release -p sim --test scene -- --nocapture` for all six seeds
at three rest timings. Each combination is run twice to compare checksums.
The current take runs for 54 seconds. On the first slam the crew closes
for ordinary attacks and risks a counterroll. Only after the tail gets
another attack does the Elementalist pin it. The shown seed also runs a
control with only Dace’s first sweep jump removed. The reader reports
swing starts and contacts separately and splits tail damage at Vise input
and pin. The test checks that all five hunters start their abilities, the plates come
off, both irons hold, the cart moves and the eight riders stay aboard.
Camera direction, dialogue, the collapse and the transition into playable
Story remain [open](../../../context/first-hour/intro-scene.md).

## Recording the fight

Run `SCENE_TAPE="$PWD/opening.replay" cargo test --release -p sim --test scene -- --nocapture`.
This saves the ordinary timing of the shown seed. The recorder stores the
quarry's starting random state and all eight players' input bytes. It reads
back the text, checks the inputs, replays without the crew and compares the
state checksum on every frame. To watch the take in the game, use
`cargo run --release -p game -- --replay opening.replay`. The tape is input
for camera work. It contains no camera cuts or dialogue.

## Read both cuts of the same take

Run `cargo run --release -p view --example opening_read -- opening.replay`.
Append `--recorded-look` to compare the original camera. The first section
reports the Recruit's experience and the brief insert over the cart. The
audit separates observations hidden from the camera. A half-angle of 29°
and the engine's sight checks are estimates. They cannot establish what
rendered bodies obscure or how a first-time viewer reads the shot.

### Compare the ride with one input removed

Run `SCENE_TAPE="$PWD/ride.replay" UNLASHED_TAPE="$PWD/unlashed.replay" cargo test --release -p sim --test scene -- --nocapture`. Read each tape with the command above. The control reuses all eight input streams except the Recruit’s single Lash at input frame 1213. The other hunters still lash. Playback checks the control’s state at every frame.

The Recruit waits 4.6 m aft, 0.8 m to the side, within the same mast reach available to a player. The line snaps taut at 23.80 s. At this position the turning cart changes deck velocity by 1.211 m/s against a 1.2 m/s throw threshold. The centre alone changes by 1.176 m/s. The unlashed Recruit clears the stern at 24.00 s and lands at 24.20 s. Someone closer to the mast can still catch the edge. The lashed take follows the cart. Its later running slams land about 36–49 m ahead. The reader measures horizontal distance to the nearest striking section from cart centre.

### Earlier camera trials, before the exchange

Two independent readers of the original prose saw an unexplained pin.
The Recruit was running toward the cart when the sweep began. Later the
cart obstructed the Elementalist even when the lens turned to her. On the
original seed 2 recording, `view::rehearsal` followed the sweep and lifted the
camera five metres above and three metres to the side of the Recruit for
the Vise. The attack first enters view at 2.23 s instead of 4.03 s. The
caster, ridge origin and target plate stay in the sight estimate for all
48 frames from onset to pin, up from zero. The slam lands at 6.07 s,
before the Vise appears at 6.57 s. The pin follows at 7.35 s. The view
returns to the shoulder at 7.72 s, before the Bear at 7.93 s.

In that earlier take the Lever and Thorns began only two frames apart. The ride repeated four
blows while a lashed Recruit lost no health in the half-second after each.
It ends with the tail submerged and cart stopped. The reason for the stop
is unclear on screen and the pass has not collapsed. Check the pacing,
stakes, causal links and the real rendered view before cutting the film.

## What the take demonstrates and what it still lacks

- `World::intro_scene` sets the cast, cart, two hauling lines, tail position
  and starting luck. The tail starts with full plates and health for eight.
  No script sets damage, a hit, a broken plate, a successful harpoon or an
  escape. The extra timing trials change three rest values with ordinary
  tuning inputs. The recorded take has no such edits.
- `Crew` knows exact positions, plate state and cues. It can predict the next
  segment of the tail's current motion and test an iron's prospective flight.
  This is a skilled automated crew with more precise information than a
  player. Only their input bytes enter the fight. The camera can follow the
  recording without repeating that prediction.
- The ability check looks for the Vise, Bear, Lever, Thorns and Twin lance
  effects owned by their casters, plus the tail's hold, plate and towing
  changes. It does not assign every plate loss to a particular attacker.
  Resolve the lance contact, show each contribution clearly and verify the
  actual ability costs and player controls before treating this as final.
- In the High Plane rehearsal the opponent is the simulated quarry’s working tail. Its hidden
  approach, burst, strikes, run and descent are state changes on a flat
  rehearsal ground. Use the upper bowl take to check the moving bank, the break, the fall and
  the playable handoff. `--introfilm` is a staging reference only.

## Archived handoff from 2026-12-26

The timings, observations and unrun checks below describe the original branch.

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
