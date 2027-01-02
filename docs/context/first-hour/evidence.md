# First-hour evidence without human testers (started 2027-01-02)

Scope: the route from the wake at the wreck to the first notch, on the line `claude/world-engagement-plan-x5amk6` as of
the evidence branch `claude/first-hour-evidence`. Asked by the owner ([the focused week](../intent/focus-week.md)): is the
first hour challenging, clear and compelling? **None of this establishes enjoyment.** A simulated taste is a probe, never evidence about
people; completion is not enjoyment; prose cannot judge a picture; the testers' picture is `crates/eye`, not the game's renderer.

## What the rig can carry today

- One game, `start underfall novice`, carries a tester the whole way: the wreck and its loot, the climb (`go`, `climb`), the summit hunters (`take`
  asks, `take` again becomes the class), Harrowgate, the teacher and lessons, the west-road hunt, the plate, the notch
  (`crates/play/src/lib.rs`, `loot_c.rs`, `observe.rs`). The scripted pilot `tell journey <class>` does the same route in about 20 s
  of compute and matched its replay (frame 17225 on this build).
- Not carried (no sense to carry it with): pictures as the game draws them, sound, the opening cutscene, human pacing.
- **Trap (2027-01-02):** in this container the pinned toolchain entry (`rust-toolchain.toml`, 1.100.1) was empty, so every `cargo` call failed
  with "cargo binary ... not applicable". The installed `stable` is the same 1.100.1: build with
  `RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu ./scripts/cargo.sh build --release -p play -p tell` (49 s, no Bevy).

## Results

Filled in as each piece lands; see below (baseline walks, measures, the text count, the ten worst moments).
