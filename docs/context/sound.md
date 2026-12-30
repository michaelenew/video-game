# Sound lead • opening and live play

[Look and sound](look-and-sound.md) · [Sound design](../design/sound.md) · [Opening](first-hour/intro-scene.md)

The sound lead owns gameplay sounds across the game. Current focus is the opening cutscene and the gameplay elements that support it. Defer unrelated work.

The owner found the opening's effects poor, a recurring problem. **The sound lead owns
finding or making the right effects, the mix and listening checks**, beginning with the
opening. Keep each decision, source and remaining problem here. Every contributor changing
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

## First diagnosis

In the 3069 + 3687 tick recording, all 1640 travel cues were stone steps. Several people
hit the same phase, making a marching drum. 404 more step cues in the bowl included
regular clods. A clear 1760 Hz notification dominated the Champion's defence. The cart's
line sounded a fixed note on pulls. No distinct roof break, then over eleven seconds
between reload and the next cue on the descent. The review mix independently normalised
each shot, raising the quiet travel to hit levels.

## Shared effects and sources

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
  ticks, using `quarry::ground_contact` like the visible furrow. The roof breaks once on
  the intact-to-body transition. A short series of cracks travels across the first 0.7 s
  and fragments fall for several seconds. Underground movement follows the heaving line.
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
SOUND_SOLO=2997 cargo run -p sound --release --example opening_fx -- bowl /tmp/break.wav
```

Optional third argument is a folder of matching replay and track pairs. Trace lists actual
ticks, distance, gain and pan. Solo keeps only events **starting** on that tick, including
their tails up to the end of the take. Find a fresh tick after a re-record. The fixed
stereo review gain preserves the difference between takes. Join at unity. Remove any old
travel volume adjustment. Peak before the soft limiter can exceed 1. Measure the encoded
result too. The offline camera pan approximates the spatial sink and omits the continuous
waterfall and dialogue. Live frame batching can change the twelve-start budget.

## Listening log • 895 + 4088 ticks

Compared the old film and revoiced old inputs in pairs. Auditioned the new recordings
and the isolated break. Replaced the horn-like wind-up, shortened the metallic ring,
softened the sustained movement and thinned massed footfalls after the first pass.
The pulls now register separately from the cut, and the descent carries through.
The tumbling stone and the eruption still share a low, explosive colour. Check their
separation and the cart's repeated hardware sounds on speakers during the next playtest.
Human and full in-game mix review remain open.

| Take | Starts | Max starts/tick | Peak overlapping voices | Dropped per tick | LUFS integrated | dB true peak |
|---|---:|---:|---:|---:|---:|---:|
| Column | 162 | 2 | 11 | 0 | −27.0 | −9.5 |
| Bowl | 951 | 4 | 16 | 0 | −19.0 | −1.5 |

Both simulation checksums matched. Bowl trace had one eruption at 121, one Clash at 740,
two launches and eight riders securing themselves. The roof gives at 2997, the line parts
at 3142. These numbers are observations for this take, never triggers.

For the playback boundary, run `cargo test -p game sound::tests` and
`cargo test -p tell --lib narrate::`. In the first pass the equivalent targeted
tests ran via direct Rust builds against the available dependencies. A temporary headless
Bevy check also replayed the bowl, positioned the listener from its track and ran
`Soundscape::observe`, `play` and `roar` at 121, 740, 1555, 1767, 2997 and 3142.
Rodio decoded non-silent samples from 2, 4, 1, 1, 1 and 1 spatial one-shots respectively,
plus both bed sources each time. This checks emission and decoding. Device playback,
balance with the bed and the owner's listening judgement still need a live playtest.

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
