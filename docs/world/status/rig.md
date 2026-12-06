# Rig lead -- status

Seat: plan §4 and Phase 0. Branch `claude/world-rig`.

## Built
- Nothing merged yet.

## In flight (2026-12-06)
- Measurements: picture cost, GPU, clean/incremental builds, test suite -> `rig-measurements.md`.
- `crates/play`, two rival prototypes: A terse lines, B JSON lines. A third worker plays both; decision 0001.
- Reflex rule as a tape audit (`hunt::hand`): a tape a hand could not have made fails.
- Quick eye: `crates/eye`, a CPU picture from the fighter's camera.
- Blind testers: how to give a tester the play tool and nothing else, and prove it after.

## Next
- One launch that plays a tape and writes many frames (needs the build/picture numbers first).
- The exam (tutorial hall), the kill ladder, the report form, Q1's two questions at pauses.
- Phase 0 exit test with real testers.

## Blocked
- Nothing.

## Machine
4 cores, 15 GB, no GPU seen in `/dev/dri`. The session-start hook's ALSA install did real work here
(`libasound2-dev` was not present), so it is needed on this image.
