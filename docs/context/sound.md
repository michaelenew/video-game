# Game sound

[Look and sound](look-and-sound.md) · [Sound design](../design/sound.md) · [Opening](first-hour/intro-scene.md)

The [sound lead](coordinating.md#standing-responsibilities) owns sound in live play and authored sequences across the game.

Find or make the right effects, mix them and listen in context. Keep each decision,
source and remaining problem here. Every contributor changing
an audible action must check its sound and update this page. Give an action weight,
distance, surface and a distinct consequence. The player should hear danger with time to
respond, recognise a successful defence and hear when something gives. Leave room for
the surprise. A louder or busier track alone won't solve it.

## Before changing anything

- Play the existing take. Listen eyes closed, then check sync in motion. Identify the
  object and action, what sounded wrong, where it happened and what drowned it out.
- Trace the cue to two adjacent sim states in `crates/sound/src/cue.rs`. Share it between
  live play and replay. No soundtrack keyed to elapsed seconds or camera cuts.
- Follow [sound design](../design/sound.md) for original synthesis from game numbers.
  If considering external material, check licence and the repo's no-recordings direction
  first. Record origin, redistribution terms, edits and dependencies before adoption.
  No music or paid services needed for this pass.
- Check one effect in isolation, repeated with different loads, then in the fight. Compare
  old and new at a common playback level. Check the quiet parts, the loudest overlap,
  near and wide cameras, stereo and mono. Count voices, clipped peaks and dropped cues.
  Keep a short A/B audition. A checksum, a waveform or a passing test cannot judge timbre.
- Recheck in the live game with environmental audio. Record what was actually heard and
  what still needs ears. Keep generated WAVs and film out of git.

## Opening and supporting gameplay

[Owner priority](intent/intro-review.md) • Improve the opening cutscene and the gameplay
actions that support it first. The owner found the effects poor across successive cuts.

### First diagnosis

In the 3069 + 3687 tick recording, all 1640 travel cues were stone steps. Several people
hit the same phase, making a marching drum. 404 more step cues in the bowl included
regular clods. A clear 1760 Hz notification dominated the Champion's defence. The cart's
line sounded a fixed note on pulls. No distinct roof break, then over eleven seconds
between reload and the next cue on the descent. The review mix independently normalised
each shot, raising the quiet travel to hit levels.

### Shared effects and sources

This pass uses original synthesis only. No imported recordings, models, paid library or music.
`crates/sound/src/foley.rs` builds a contact from bands of turbulence, a cloud of
independently timed fragments, short excitation of inharmonic modes and a few delayed
reflections. One object takes one voice. A seed from the event, seat or drum varies
successive contacts. Long debris beds for the two unique breaks are seeded by the bowl
datum, prepared during game loading alongside the waterfall and reused. Rendering the
roof cold in the middle of a fight cost tens of milliseconds in the test environment.

- The upper convoy gets staggered turf contacts, friction from moving runners, timber and
  fittings, and air driven by horizontal speed or actual descent. Keep the loaded cart
  audible between footfalls. A group haul rotates which feet are heard.
- `cue::quarry_tail` uses the attack's full warning window and the direction of the
  wind-up. In the bowl the draw scrapes, the roll ratchets, the rear holds a breath
  before falling. The burst breaks out on the end of its real warning.
- `cue::earth` selects the fastest moving plate touching the upper ground every twelve
  ticks, using `quarry::ground_contact` like the visible furrow. The moving back
  pushes up a low surge each time it crosses another 34 metres. Each displaced trunk
  tears at the root, then its crown crashes where it comes down. Stopping the back
  silences the surge but trees already tipping can finish falling.
- Hearing the back does not imply that the roof has failed. Only a real breach adds
  the seam cracking beneath the plate slam. It starts at the simulation contact and
  sheds fragments down the shaft. Short grinding slides follow at points inside
  the lip using the same `failure_delay` as the ground. A miss must leave them silent.
- A loaded line parts at its own drum with a short wood blow, the whip of released
  tension and the mount jumping. Slack releases carry no loaded recoil. A checked
  stroke on the other drum must leave the line silent.
- As a taut rope pays out, listen for the drum accelerating, slowing and reaching
  its stop. One pulse every three metres couples the rhythm to line speed. A last
  wrap reaching `cart_line_end` transfers the load to the mount. This is distinct
  from a slack line going taut or the pawl taking up slack.
- Once the breach exists and the sled passes below the upper pasture datum, the
  trailing skid sheds dirt. Stop the running friction there. Horizontal movement
  can persist during the fall. Preserve wind over the deck as descent takes over.
  Half-overlapping sine envelopes keep the wind from pulsing at the grain rate.
- A repelled tail, a newly struck fighter and their parry together produce the steel
  Clash. Ordinary parries keep the chime. The prose harness prioritises Clash over a plate
  hit in the same tick. Vise closing, Lever entry and wrench, plate loss, securing a rider,
  firing, biting, pulling taut and parting all read the live transitions.
- `Cue::gain` shares distance and priority by material between game and review.
  Fighter air is quieter to leave room for contact. The live outdoor spatial scale avoids
  a second severe loss from the audio engine on wide shots.

## Repeatable listening check

Run from the repo root. Use `cargo test -p sound` and the game sound and tell narrator tests.
Then exercise the [recorded gameplay](first-hour/intro-scene.md).

```sh
cargo run -p sound --release --example opening_fx -- column /tmp/column.wav
SOUND_TRACE=1 cargo run -p sound --release --example opening_fx -- bowl /tmp/bowl.wav
SOUND_SOLO=3266 cargo run -p sound --release --example opening_fx -- bowl /tmp/break.wav
```

Optional third argument is a folder of matching replay and track pairs. Trace lists actual
ticks, distance, gain and pan. Solo keeps only events **starting** on that tick, including
their tails up to the end of the take. Find a fresh tick after a re-record. The fixed
stereo review gain preserves the difference between takes. Join at unity. Remove any old
travel volume adjustment. Peak before the soft limiter can exceed 1. Measure the encoded
result too. The offline camera pan approximates the spatial sink. Opening mixes omit the
waterfall and dialogue. Live frame batching can change the twelve-start budget.

## Listening for the crew's choices • 2026-12-30 • e059b1a19

Follow [the recorded opening](first-hour/intro-scene.md). What did the crew
do before the jolt? Which line gave? Which one still pulled? Listen without
the picture, then watch without captions. Check the small choices in the
pause before the next blow. Reject any new effect that masks the answer.

- Compare the 4,088-tick bowl replay ending `41b33963e7b013d8` with the
  [unsecured control](../../crates/sim/examples/no_lash.rs), same camera.
  The Recruit's clasp at 1845 is missing in the control. On the turn at
  2471 the mast still takes the others' weight. Listen for a heel scraping
  over wood and the off-deck landing at 2495. The test for a violent pull
  uses deck velocity at the rider's feet, which includes rotation.
- The attack breaks the roof at 3266. One rope parts at 3411. The other
  feeds over the bank, runs out at 3946, and the last skid leaves at 3968.
  Listen for the mounted drum stopping, then the shorter rasp of dirt,
  then clear air over the deck. The previous recording left a much longer
  pause between these events.
- [The Bear](../design/kits/champion.md) should read as a larger motion of
  the Champion's own hammer. Breath gathers during the real startup. The
  sweep fills its last seven ticks. At 4052 the weapon swings at the hands
  and the air moves at the projected paw. The loaded line parts at the far
  engine. Compare the sound to the axe cut at the near drum. Check
  `a_bear_break_sounds_at_the_loaded_pivot_once`. Body impacts remain separate.
  In a miss or an airborne cast the paw must never announce a successful hit.
  Test with `bear_gathers_through_startup_and_exhales_at_the_paw_once`.

Before the pasture revision, stereo renders matched both checksums. Secured and loose (`c72e5bbc1c102e9d`)
gave 1,079 and 1,081 starts respectively, −19.8 and −19.7 LUFS, both −1.4 dB
true peak with no dropped starts per tick. The extra skid is audible in mono.
The drum masks the landing. The Bear reaches past the hammer in stereo, but
its identity still needs the pose. Check in motion with environmental audio.

## Approach and first exchange

Listen for the cart settling into its pull. A loaded crosspiece grinds into
a dull wooden knock. A small fitting sometimes jumps. The runners shear
through grass. Wind bends the stalks and an insect occasionally calls from
beside the road. When the haulers stop they may still be harnessed. Keep
the last runner's full cadence and stop the rush of air. Rotate which boots
carry only when at least four people are running on the ground.

During the fight, separate the turn of the plates from a blow driven into
the ground. The Vise closes in stone. The Lever strains in the hands.
A loose shell clatters separately, even on the same tick. Thorns snap
outward in finer steps. Listen for one
fracture at the plate. The buried root once echoed the same damage as a
second blow. The prose harness names each contact and gives Clash priority
on a shared tick. A spoken description alone cannot test the mix.

In a blind comparison at matched loudness, a listener preferred the revised
approach and all three fight excerpts, especially the defence. The listener
could place the action outdoors but heard rapid fire on the approach.
Isolating individual sounds exposed clusters of feet and a pitched timber
knock. Rotating runners over longer intervals and roughening the crosspiece
made the late stride and separate fittings clearer. Still check the grass
against the live waterfall. The softer eruption should leave the next
attack audible even on a small speaker.

On the revised camera tracks (SHA-256 prefixes `66600970` and `992f9f0c`),
the column gave 145 starts and ten simultaneous voices at most, −31.2 LUFS
and −9.5 dB true peak. The bowl and loose control gave 969 and 971 starts,
both at most 19 voices, −21.8 and −21.7 LUFS, both −1.7 dB true peak.
All three replay checksums matched. No starts dropped. The Clash at 1009
cuts through in mono. The Lever and plate release both start at 1684 and
are still hard to distinguish by ear. Check those hands against the shell.

[Earlier opening sound checks](look-and-sound/opening-listening.md) include
the ground break, rope and drum comparisons and live decoding procedure.

## Live upper-bowl ambush

The unhit bait should be ambiguous. Use dry stems moving when the tip surfaces or
dips through ankle height, with space between tugs. Keep the heavy ground contact and
the attack warning out until the actual commitment. The cart-free hunt shares pasture
footsteps, the burst, disturbed ground, wind-ups, blows and broken plates with the
opening. `Tail::lures()` identifies the encounter even after the trick is over.

For a player capture, put the recorded tape in `/tmp/ambush.replay` and run
`SOUND_TRACE=1 cargo run -p sound --release --example opening_fx -- ambush /tmp/hunt.wav /tmp`.
This mode follows seat zero's simulation eye and aim each tick. It needs no camera track
and omits renderer shake and smoothing. The WAV starts with tick 1. For 15 fps capture
beginning on tick 4 trim the first 2205 sample frames (50 ms) and end with the picture.

The 765-tick Reaver approach matched its checksum. Listening and the trace found seven
light rustles beginning at tick 90, the first low warning at 318 and breakout at 378.
Gravel first sounded at 396, after the reveal. The sweep and slam warnings still read
through the churn. There were 55 cues, at most three starts per tick, six simultaneous
voices and no dropped starts. These times describe that player's choices only.

## Player replays

Save a [side or late exchange](creatures/exchange.md#seeing-the-charge-from-the-side).
Use the region ledger for hunt and story checksums. Run from the root.

```sh
SOUND_TRACE=1 ./scripts/cargo.sh run --release -p sound --example opening_fx -- replay /tmp/side.wav /tmp/side.replay
```

Listen from seat zero at the fixed review level. This mode includes the Underfall
waterfall except during solo checks. Dialogue, camera smoothing, shake and real
audio device timing are absent. Starts are capped per tick. Voice counts exclude
the two waterfall loops. The first tick after the recorded start begins at sample
zero. Keep 735 stereo sample frames per tick at 44.1 kHz. For a 20 fps capture
starting on tick 1191 of a fresh run, skip 1190 ticks and keep three per picture.

[Hear the animal](look-and-sound/hunt-listening.md) covers the generated warnings,
moving impacts, frill, footsteps and [the wet warning at the den](look-and-sound/hunt-listening.md#hearing-the-den-spitter).
