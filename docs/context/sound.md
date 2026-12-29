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
