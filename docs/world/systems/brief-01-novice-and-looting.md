# Systems brief 01 — a first cut of the Novice and of looting

> **SUPERSEDED IN PART (2026-12-23):** the player is a recruit, not a prisoner
> ([direction](../first-hour/direction.md)). The Novice and looting built from this are in the game.

Written by the Systems lead, 2026-12-16. For workers. Short on purpose: you
invent the design; the lead reads only played evidence.

## What the owner wants (their words)

- "Make a systems lead and have it first cut the novice and the looting systems."
- The opening (plan §2g): you wake the only survivor of a prisoner caravan a
  great monster destroyed. "There would be the broken and dead remnants of the
  caravan to go scavenge armor and basic weapons, and then the acquire part of
  the draw into the expanse is to help survive." "You can also find the morph
  in the wreckage."
- "The novice is what will eventually play this section. Advancing from this
  section will quickly let them advance from novice." Tiers (exploration 0039
  §1a, §2): "a shared novice, then a fast first class, then subclass
  advancement." The Novice is "everybody's common grammar: move, jump, dodge,
  wall slide, a plain weapon on the clicks". A doorway, not a chapter.
- Going up "means jumping and dashing" — never a slow climb.
- The world's through-line: animals take part in the same rules of magic the
  classes do.

## What to make

A FIRST CUT, playable: a Novice a blind tester can play on the Underfall
(`start underfall novice` or your own scenario name), and looting — things in
the caravan's wreck a fighter finds, picks up and uses (armour and basic
weapons first). Your cut must make the Novice *feel* like it is missing what a
class has, and make what you loot *matter* to a fighter with little.

Each worker builds a GENUINELY DIFFERENT first cut (not a variation of the
other's) — different answers to: what the Novice's kit is; what an item is and
does; how it is found, taken, carried, swapped, lost. Write your design in
`docs/world/systems/cut-<your letter>.md` (half a page) before building.

## Hard rules (CLAUDE.md is binding; these are the ones that bite)

- `crates/sim` is float-free, allocation-free, deterministic, no deps, no I/O.
  Everything that affects play is in the `World` snapshot, capped at 26,624 B
  and standing at ~26,400 B. **You do not get bytes.** Read `sim::keep`
  first: the precedent (owner, 2026-10-19) is that what a player carries is
  kept by their game, *outside* the World, and using it is an input both
  machines see. Find designs that fit in what exists (`keep::Loose`, the
  player record, inputs). If you truly need bytes, measure exactly how many
  (`cargo test --release -p sim --test world_bytes -- --nocapture`) and say
  so in your report — do not take them.
- Every magnitude is an Oven knob (`sim::oven`, then
  `cargo run -p sim --bin bake_tuning`). One aim model (`aim.rs`) — a basic
  weapon's line of effect is one of its six kinds. Do not edit `aim.rs`,
  `World`'s layout, `arena::Terrain` or the Oven's existing knobs' values:
  those belong to the engine lead. Adding new knobs is fine.
- **No versus behaviour may change.** The six classes' fights, the 51 versus
  pins (`./scripts/versus-check.sh`), `tests/feel.rs` hold. A Novice or an
  item must not exist in versus.
- The Bulwark is not a mover. Nothing is sized only for a full class's
  mobility.
- Natural things have natural shapes; nothing reused from the old valley or
  its eleven creatures as content.

## Getting it played

The blind rig is `rig/README.md`: testers send text commands to the `play`
crate (`crates/play`). Your cut must be reachable there: a scenario/class
name a tester can `start`, and whatever `play` must say for a tester to SEE
an item on the ground, what they carry and how to use it. If `play` cannot
show it, add the least you need to `play` and note it as a Need for the rig
lead. Make your cut coexist with the other worker's (its own scenario or class
name), so the lead can test both in one build, mixed.

You cannot start blind testers yourself. Before reporting, play your own cut
through `cargo run --release -p play` (or the `play` binary's stdin) for a
full walk: wake, find the wreck, loot, fight something, leave the area. Paste
the transcript's key lines.

## Report back (to the lead, a few lines plus a path)

- branch and commit (push to `claude/world-systems-<letter>`);
- the design in three lines, and the doc path;
- `cargo fmt --all`, `cargo clippy --workspace --all-targets`,
  `cargo test --workspace`, `./scripts/versus-check.sh` — each passed/failed
  with the failing output;
- bytes of `World` spent (before/after from `world_bytes`), and step cost by
  alternating runs in one tree if you touched the frame;
- the exact `start` line a blind tester should use, and what does not work.
