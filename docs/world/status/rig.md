# Rig lead -- status

Seat: plan §4 and Phase 0. Branch `claude/world-rig`.

## Built (on worker branches, not yet reviewed or merged)
- `rig/hand-audit`: `hunt::hand`, a tape audit -- could a hand have made this? Existing hunters fail it
  mechanically (flickering WASD, 1-frame presses, 85-180 deg aim snaps); reaction delay passes.
- `rig/governor`: `hunt::hand::Governor`, makes reflexes obey the audit (2.2 us/frame, 0 allocs).
  Governed hunters win 1/12 vs 5/12 ungoverned -> `rig/skilled-hands` working on it.
- `rig/play-b`: JSON-lines play tool; worker killed gnawers in 16 s with it; a fight runs ~0.3 s wall.
- `rig/eye`: quick eye, 4 ms (arena) / 16-20 ms (valley) at 320x180, under heavy load.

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
