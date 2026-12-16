# Systems brief 02 — the morph's evolution, first cut

Written by the Systems lead, 2026-12-16. For workers. You invent; the lead
reads only played evidence.

## What the owner wants (their words)

- "[The Systems lead] also owns the evolution component of the morph. I
  think the morph should only be able to 'eat' every so often to prevent
  people spam feeding it a bunch of easy monster parts, and it needs a
  discoverable way in the underfall for the player to know to feed it."
- "You can also find the morph in the wreckage." (plan §2g — the caravan)
- The world's through-line: "the animals need to follow the same rules as
  the players ... animals participate in the same rules all the classes
  do" (elemental, blood, shadow, transformation, dark and light magic).

## What exists

The morph is built (v1, 2026-10-18): `docs/design/world.md` "Eggs, trophies
you carry, and the morph"; the rules in `docs/design/exploration/0022_crossbreeding.md`
§12; `crates/sim/src/keep.rs` (feeding is an input, `Destination::Feed`; the
bag and the morph live in the player's game, not in `World`);
`crates/game/src/{heel,bag,bred,keep}.rs`. Read these before designing.

## What to make

Playable in `play` (its own scenario name, e.g. `start underfall morph-<letter>`):
1. **Found in the wreckage**, not at heel from the first frame.
2. **It eats only every so often.** Your rule for when it will eat and what
   it does when it will not — make spam-feeding easy parts pointless.
3. **A discoverable way, in the Underfall, to learn it is fed** — without a
   tutorial line telling you. Something a newcomer sees or does that shows
   it. (The place belongs to the Underfall lead: build the least stand-in
   you need in your scenario and write in your doc what the place would
   have to hold.)
4. **What feeding gives the fighter**, if anything beyond its look — your
   call, argued from 0022 and the owner's words.

Write `docs/world/systems/morph-<letter>.md` (half a page) before building.

## Hard rules

As brief 01 (`docs/world/systems/brief-01-novice-and-looting.md`, "Hard
rules"): no `World` bytes (the morph already lives outside it — keep it
there), float-free deterministic sim, every magnitude an Oven knob, no
versus change (51 pins), don't edit aim.rs / World's layout / Terrain /
existing Oven values. The Novice and cuts A/B/C are someone else's work in
`crates/play/src/loot_*.rs` — don't change them; play with any Novice cut.

## Report back

Branch and commit (push to `claude/world-systems-morph`); the design in
three lines; the `start` line; your own full walk's key lines (find it,
discover feeding, be refused, feed again later); `cargo fmt --all`,
`cargo clippy --workspace --all-targets`, `cargo test --workspace`,
`./scripts/versus-check.sh` pass/fail; World bytes before/after; what does
not work.
