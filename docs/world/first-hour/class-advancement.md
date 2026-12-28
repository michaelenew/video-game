# The Recruit as a real class, and class advancement: the plan

Status: PROPOSED, 2026-12-28, nothing built. The owner's words: "The recruit is its own class, otherwise this
turns to spaghetti. Code and concept need to be 1:1, and the game needs a proper system for changing one class to
another (class advancement is this, the progression is not arbitrary)." The class choice goes at the top of the
waterfall. Standard: [code-health.md](../../context/code-health.md).

## What is there today (read from the line)

- **The Recruit is a Champion with a flag.** `Play` on the front screen sets `novice` (`crates/game/src/front.rs`,
  `Pick::Play`). The seat is `Class::Champion` with `Player::kit` a `Carry` (`crates/sim/src/salvage.rs`: six bytes a
  seat in the snapshot) whose `is_novice()` is true. The word "Recruit" is drawn where `sim.camp.is_some() &&
  kit.is_novice()` (`crates/game/src/hud.rs`, two places). That is the `if novice` reading of a Champion the owner
  rejects. About 260 references to `kit`, `is_novice` and `is_graduated` in 20 files.
- **A first class change already exists, in embryo.** `Destination::Become` is a wire word (`input.rs`,
  `Travel::step_up(class)`); `World::may_step_up` allows it only for a Novice standing at the top of the Underfall's
  climb; `World::stepped_up` refuses a class that is not in `MOVERS`, calls `recast_in_place`, and sets the kit to
  `Carry::GRADUATED`. The paused class choice (branch `claude/world-systems-choice`) calls it through
  `Camp::step_up`. The three ways a class changes are therefore: Tab and the versus pickers (`ROTATION`,
  `Phase::Picking`), this `Become`, and a character built by name in a test.

## The declaration

1. **`Class::Recruit`, added last in the enum** (`crates/sim/src/class.rs`), so every existing class keeps its
   number and nothing that indexes by them moves. Its kit is a move table of its own, declared where the others are
   (`moves.rs`, the Oven, `tuning.rs`): the stick, a jump, a dodge and one click, which today is the remap in
   `Carry::press`. Its name is "Recruit"; the label reads the class, never a flag.
2. **One table of advancements**, in `class.rs` or a module of its own: `Advance { from, to, where, keeps }`. The
   first rows are Recruit to each of the five movers, `where` the stop at the top of the Underfall climb
   (`underfall::step_up::at_the_stop`), `keeps` the body's share of health and the morph, as `stepped_up` does.
   `World::advance(seat, to)` checks the table and does `recast_in_place`; `may_step_up` and `stepped_up` become
   that. A later row (a class to a higher form) is a new line in the table, not a new function.
3. **The wreck's salvage is not an advancement.** A weapon, armour and a salve change the Recruit's click and
   health inside its class; they stay in `Carry`, now meaning "what the Recruit carries" (the `WEAPON`/`HELD` flag
   bits that say "I am a Novice" go; the carried things stay). Stated here so no reader looks for it in the table.

## Every place a class is switched on that the Recruit must answer

- **The compiler's count**, from adding the variant to `crates/sim` alone: **14 exhaustive matches in 8 files**
  (`moves.rs` x4, `tuning.rs` x3, `class.rs` x3, `oven.rs`, `search.rs`, `state.rs` at one match, `wreck.rs`) and
  **one assertion** (`input.rs`, the wire carries a class in three bits and seven is "ready", so `ALL_CLASSES` may
  hold at most six). The other crates are not counted by the compiler until `sim` builds; the nearest honest
  proxy is the sixth class's mentions: `Class::Bulwark` appears 58 times in 17 files of `sim/src`, 21 in 5 of
  `game`, 20 in 4 of `view`, 14 in 7 of `hunt`, 4 in `sound`, 1 in `net` (357 in 128 files with the tests).
- **The wire.** The Recruit is never picked with Tab nor sent as a `Become` target, so it can stay out of
  `ALL_CLASSES` (six, the wire's order) and `ROTATION`; tables that are indexed by class use a seven-long
  `Class::index`. This is the Engine seat's call (below).
- **`MOVERS`** stays five: no movement section is built for a Recruit, as for the Bulwark.

## The snapshot and the pins

- `Player::class` is already stored: no new bytes. `Carry` keeps its six bytes. A seat's class number for the
  five and the Bulwark does not change, so no existing world hashes differently.
- What does change: every test and pin of a Novice game (`novice_death`, `salvage`, the Underfall tests), because
  its class number goes from Champion to Recruit. They are re-pinned once, in one commit, with the reason.
- The Oven gains a row of knobs for the Recruit's moves; `bake_tuning` is run; `tuned.rs` changes by that row.
- The saved-fields table (`state/fields.rs`) needs no new line unless a field is added to `Player`.

## What the Engine seat must agree to

The new enum value; the wire decision above (the Recruit off the three-bit class word, seven-long tables by
`Class::index`); the one-time re-pin of Novice worlds; the Oven's added row. No byte is added to the snapshot.

## The order of commits, each passing the gate

1. **`Class::Recruit` and its kit, used by nothing.** The 14 matches answered (the Recruit's own rows), the
   assertion kept true. No pin moves. Small.
2. **The Underfall start makes a Recruit.** `Play` and `--novice` seat `Class::Recruit` instead of a Champion with
   a flag; the label and every `is_novice` reading become a read of the class, crate by crate (sim, then game,
   view, play, sound); Novice tests re-pinned. The largest step: about 260 references.
3. **The advancement table.** `World::advance` replaces `may_step_up`/`stepped_up`; the Underfall's stop is the
   first row. Medium.
4. **Land the class choice** (branch `claude/world-systems-choice`) on it: merge the line, gate it, carry the
   chosen class into the camp, the courses and the hunt (the camp's start, `front.rs` courses by class). Saving
   the chosen class (`records.rs` holds none today) is a separate step I leave out unless asked. Medium; the
   branch has never been through the gate.
5. **The Recruit's body** (below), a Look commit, independent of 1 to 4 and can go any time after 1.

## The Recruit's look (the smallest good)

The intro film already dresses the recruit "in undyed cloth and brown" (`crates/game/src/introcut.rs`). A class
of its own needs a model of its own: **a plainer spec on the same builder**, `art/recruit/build.py` using the
Champion's body recipe, a smock and trousers, no armour, undyed cloth and brown, built by `art/lib/character.py`
and `wardrobe.py` as the other classes are, loaded by `game::models`. Who: the Look seat (it did the grown skins
and the fuller bodies) with the rules in `docs/design/cast-look.md`; I do the sim and game commits.

## Cost

Commit 1 small; 2 the largest (the Engine seat should read it, and it touches `state.rs`, `hud.rs` and
`main.rs`, which the code-health page names as hot spots); 3 medium; 4 medium plus the gate it has never had; 5
independent. I have not built any of it.
