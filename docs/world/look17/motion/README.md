# The swim poses in motion, and this month's sounds, judged

**Nobody has heard the sounds. Everything said about them is read from the
WAV files and a sheet of spectrograms.** The motion was judged by eye from
still frames in sequence; no tool here prints a swimmer's joints, so no joint
step is measured.

No code was changed. The game is `target/motion_game`.

## How it was taken

The Underfall's lake at `-30,548,3`, a Champion, `SHOT_SLOW=1` (one
simulation frame a picture) with `SHOT_RENDER` over a run of pictures. Blows
are `SHOT_STRUCK`, which sets the state only: **no knockback, impact freeze,
sound or effect**, so a real blow has more to carry its moment than these
show. Dodges and attacks are `SHOT_PRESS`. "Behind" is the fighter's own
camera (`SHOT_YAW=0` with `DEMO=1`); "side" is `SHOT_PORTRAIT=0,90,4,1.1`, or
for the two `attack-*-side` sheets the fighter's camera a quarter turn round.
In every sheet the number is **frames from the first frame of the state**
(+0), at 60 a second. `swim-motion-half-speed.mp4` plays it all at half speed.

## Findings, most noticeable first

### 1. Back dodge: spins round twice and shows as a knot

`dodge-back-behind.jpg`, `dodge-back-side.jpg`.

- Right: the splash and the start of the throw are immediate.
- Wrong: the body turns half round about the vertical at **+1..+3**, dives at
  the camera, and turns back at **+22..+25**, head and feet changing ends on
  screen. From +26 it is a small upright knot again. From behind, **+4..+20
  is a coil of the weapon in front of a shape with no readable head, arms or
  legs**. This is the tumble.
- Why: `view::interp::dive_yaw` turns a swimmer to face its travel, so
  backward is 180 degrees: 45 a frame in (over 4), 30 a frame out (over 6).
- Smallest fix: in `dive_yaw`, give no yaw when the travel is mostly
  backward, and in `view::play::swim_dodge` draw that case as a shove
  backward (leaning back, legs kicking in front, arms left ahead). The pose
  input already has `travel`. `view/tests/swim.rs` checks `dive_yaw` and
  would need the new case.

### 2. The moment of a hit does not read

`light-hit-*.jpg`, `heavy-hit-*.jpg`.

- Right: no pop, no foot or hand snap, and both come back to the tread
  smoothly.
- Wrong: **+0 and +1 are the tread, unchanged.** The change shows at +3 and is
  full at about +5. The light hit (14 frames) is a small straightening up
  from the side and a slight shift from behind; easy to miss altogether.
- Why: `swim_hit` is at its most thrown-back on the first frame, but
  `Crossfade` (`view/src/play.rs`, `length: 6.0`) eases into it over 6 frames,
  while the throw is already decaying.
- Smallest fix: in `Crossfade::blend_into`, a 2-frame fade when the new shape
  is a swimmer's `HitStun` or `Stagger`. Then raise the light row of
  `KNOCKED` (24 lean, 35 arms) if it is still faint.

### 3. Stagger: a scarecrow from behind, little from the side

`stagger-behind.jpg`, `stagger-side.jpg`. Confirmed weak.

- Right: no pop on the way in.
- Wrong: from behind, **+18..+42 is both arms straight out level (a T-pose)**,
  swaying slowly. It reads as balancing, not as hurt. From the side the head
  tips back and an arm comes up, gently. The legs never move. It leaves in
  about 4 frames (+42..+45), the one quick thing in it. The roll's phase is
  `sim_frame % 40`, so each stagger starts at a different point of it.
- Smallest fix, all in `swim_stagger` and `knocked`: arms 40 down to about 15
  and one up as the other drops with `reel`; bend the elbows; roll from the
  frames since the stagger began, period about 24; kick the legs out of step.

### 4. Forward dodge from behind, and the wake

`dodge-forward-behind.jpg`, `dodge-left-behind.jpg`.

- Right: the left dodge reads well (flat, head first, +4..+22) and turns back
  cleanly enough (+23..+26). Right was not captured; it is the mirror.
- Wrong: forward, seen from behind, is a foreshortened lump with one leg
  hanging; nothing says it is flat or fast but the water. The wake is two
  rows of identical pointed pieces, like zips, which spread like wings behind
  a forward dodge and are still there after the body has stopped (+36).
- Smallest fix: lift the legs toward the surface in `swim_dodge` so they show
  behind the trunk; in `game/src/splash.rs`, vary the wake pieces' size and
  spacing and fade them sooner.

### 5. Heavy hit: a frozen backbend

`heavy-hit-*.jpg`.

- Right: much more than the light one; the arm and the arch read at once from
  either side.
- Wrong: **+6..+12 hardly moves**, then a slow straightening to +32. It reads
  as a stretch or a wave more than a blow. The legs stay together and rigid.
  The head goes back against the other arm and the weapon coil; from behind
  it is hidden at +6..+12. Whether it passes through them cannot be told from
  these frames.
- Smallest fix: as 2, then let the legs trail forward with `amount` in
  `knocked`, and ease the head back less (30 to 18).

### 6. Attacks: the body does little, one weapon snap

`attack-light-*.jpg` (air sword, left click), `attack-heavy-*.jpg` (air spear,
right click).

- Right: the sword cut pitches the whole body into it from the side; both
  return to the tread without a body pop; the trails read.
- Wrong: from behind the two differ by the weapon alone; the body hardly
  moves. The sword's blade is mostly hidden behind the body at +9..+12.
  **The spear jumps to upright in one frame at +26 to +27** as the move ends
  (seen in both views). Not checked whether it does the same on land.
- Smallest fix: the carried weapon's change at the end of recovery is the
  thing to ease; where that is decided was not traced.

### 7. Held: nearly a still

`held-behind.jpg`, 60 frames.

- Right: arms come in smoothly (+2..+5) and go out smoothly.
- Wrong: the legs and trunk do not move for a second; only the head turns, on
  the 30-frame loop of `Clip::Grabbed`. Nothing says who holds or that the
  fighter struggles. No side view was taken.
- Smallest fix: `over_the_tread` already keeps the tread's legs; add a kick
  and a small roll of the trunk for `Held` alone.

**A held block cannot happen in the water**: the simulation gives no guard to
a swimmer (`sim/src/state.rs`, `want_guard ... && !fighting`), so there is no
pose to judge. The held pictures are a hold on the fighter, not a block.

## Sounds

`sound-sheet.jpg` is `cargo run --release -p sound --example sheet`, this
tree; the water row is the sixth. Levels are of the WAVs before the game's
volume and distance: peak and loudest 50 ms, full scale 1.

| Sound | Peak | Loudest 50 ms | Length | First sample |
| --- | --- | --- | --- | --- |
| Shot into water | 0.75 | 0.22 | 0.45 s | 0.31 |
| Swimmer's dodge (`Dive`) | 0.60 | 0.19 | 0.60 s | 0.22 |
| Run-out, at the surface | 0.39 | 0.15 | 0.42 s | 0.00 |
| Run-out, 3 m down | 0.30 | 0.11 | 0.42 s | 0.00 |
| Wading step | 0.26 | 0.04 | 0.54 s | 0.00 |
| Footfall, stone | 0.26 | 0.07 | 0.13 s | 0.01 |
| Blow on flesh, weight 0.2 | 0.45 | 0.06 | 0.20 s | 0.15 |
| Blow on flesh, weight 0.5 | 0.67 | 0.11 | 0.30 s | 0.18 |
| Blow on flesh, weight 0.9 | 0.90 | 0.26 | 0.40 s | 0.18 |
| Morph's gulp (`Wet` 0.6) | 0.60 | 0.24 | 0.24 s | 0.04 |
| Waterfall at its foot (loop) | 0.70 | 0.24 | 12 s | loops |

- **Loudness**: a shot going into water is as loud as a heavy blow (between
  weight 0.7 and 0.9 by the 50 ms figure, twice a middling one). Every shot
  is the same, whatever threw it. Likely too loud against the blows; 0.45
  peak would sit near a middling hit.
- **Telling them apart**: the run-out (bubbles) is plainly different. The shot
  and the dodge look nearly alike on the sheet (a broad wash with a rising
  note); the dodge is darker and longer, which may not be enough by ear. A
  dodge deeper than 0.6 m plays the run-out's bubbles.
- **Clicks**: no sound ends on a step (all end at 0). The shot and dodge
  splashes start at full burst with no attack ramp, as the blows do; on water
  that may sound like a tick. A 3 ms ramp in `slap` (`sound/src/patch.rs`)
  would remove it.
- **Many at once**: `game/src/sound.rs` plays at most 12 a tick. By
  calculation, a near, centred source reaches the mix at about 0.6 of the
  WAV (volume 0.8, rodio's 0.75 an ear), and identical splashes started on
  one frame add in step: two shots peak near 0.9 of full scale, **three would
  clip** (about 1.35). Two heavy blows (1.2) would too, so this is not new
  with water. Whether the mixer limits it was not tested.
- **Under the fall**: the roar at its foot is as loud in 50 ms (0.24) as a
  splash, so splashes there are likely buried.
