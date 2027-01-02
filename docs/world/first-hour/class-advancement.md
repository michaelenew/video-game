# The Recruit as a real class, and class advancement: the plan

The following proposal records the 2026-12-28 starting point. See
[classes and combat](../../context/classes.md) for the implemented transition and
[first job](../../context/intent/first-job.md) for the current owner direction.
A Recruit now has one stroke per weapon. Graduation grants the full three-click
core and no key abilities.

## Original proposal

The owner's words: "The recruit is its own class, otherwise this
turns to spaghetti. Code and concept need to be 1:1, and the game needs a proper system for changing one class to
another (class advancement is this, the progression is not arbitrary)." The class choice goes at the top of the
waterfall. Standard: [code-health.md](../../context/code-health.md).

## Starting point before implementation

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
- **The wire.** The class word is widened first, by the Engine seat, with room for subclasses (the owner: "Add a
  little extra room in the network for classes. It will be needed when and if we tackle subclasses"). The
  Recruit is then named on the wire like any class and joins `ALL_CLASSES`; `ROTATION` (what Tab steps through)
  and `MOVERS` leave it out by their own meaning. Until then the Recruit is off `ALL_CLASSES`, and the Oven walks
  `class::KITTED` (seven).
- **`MOVERS`** stays five: no movement section is built for a Recruit, as for the Bulwark.

## The snapshot and the pins

- `Player::class` is already stored: no new bytes. `Carry` keeps its six bytes. A seat's class number for the
  five and the Bulwark does not change, so no existing world hashes differently.
- What does change: every test and pin of a Novice game (`novice_death`, `salvage`, the Underfall tests), because
  its class number goes from Champion to Recruit. They are re-pinned once, in one commit, with the reason.
- The Oven gains a row of knobs for the Recruit's moves; `bake_tuning` is run; `tuned.rs` changes by that row.
- The saved-fields table (`state/fields.rs`) needs no new line unless a field is added to `Player`.

## What the Engine seat must agree to

The wider class word (its own commit, ahead of commit 2); `Mechanic::Bare` and its arm in the snapshot hash (queued
with the refactoring, see commit 2 below); the one-time re-pin of Novice worlds; the Oven's added rows (their flat cell numbers on the wire shifted in
commit 1). No byte is added to the snapshot.

## The order of commits, each passing the gate

0. **The wider class word** (the Engine seat's own small commit, ahead of commit 2).
1. **`Class::Recruit` and its kit, used by nothing.** BUILT 2026-12-28 on `claude/world-systems-recruit`: the
   Recruit's own 26-slot move table and Oven rows, held equal to a Novice by a same-tape test. No pin moved.
2. **The Underfall start makes a Recruit.** BUILT 2026-12-28 on `claude/world-systems-recruit` except one line
   (below). `Play` and `--novice` seat `Class::Recruit` (the `Novice` word, `World::woken`, casts any other seat
   to one); the label and every `is_novice` reading became a read of the class; a seat's `Carry` no longer says
   "I am a Novice" (its weapon code starts at bare hands, so `Carry::NONE` is empty hands). A Recruit played on
   the same tape is held equal, frame for frame, to the line before the change (`recruit_kit.rs` `BEFORE`).
   **NOT DONE: `Mechanic::Bare`.** The Recruit still holds the Champion's `Forms`, because a Novice plays with
   what `Forms` keeps (the spear's and maul's string `chain`, the `takeoff` window, `rise_used`, `lifted`): a
   mechanic of nothing would change how the first hour plays. It needs those moved to a place of the Recruit's
   own first, which is a decision, not a tidy. STATE: QUEUED with the refactoring after the playtest (the owner,
   2026-12-28): the Recruit shares the Champion's `Forms` for its grid state, and the honest fix is a grid state
   both own. Also OWED then: `species/mantis/habit.rs` `code()` still keys on the Champion's class number, so a
   Recruit's mantis memory code differs (no test sees it).
   Novice tests re-pinned. The largest step: about 260 references. **Proof it is done:** a search shows no
   `is_novice` or `novice` reading left that means "a recruit" (the count goes in the report).
3. **The advancement table.** BUILT 2026-12-28 on `claude/world-systems-recruit` (`crates/sim/src/advance.rs`,
   `tests/advance.rs`); the method is `World::advance_class` because `World::advance` is the frame step, with
   `may_advance` and `can_advance` beside it. `World::advance_class` replaces `may_step_up`/`stepped_up`; the Underfall's stop is the
   first row. The table is shaped `from class, to class, where, keeps`, so a subclass is one more row.
   **It is the only place a class change is allowed from:** Tab rotation in dev, the wire's `Become` and the fire
   all go through `World::advance`, or are stated as developer tools. Medium.
4. **Land the class choice** BUILT 2026-12-28, SUPERSEDED 2027-01-02 (the choice moved to Harrowgate's camp hunters, `Where::Camp`; nothing is chosen at the summit; the description below is history) on `claude/world-systems-camp` (the branch merged onto the table: `Where::Hunter`, the five Recruit rows there; the captain's hail waits `camp::BREATH` frames of the view or until the recruit is within `camp::PAST` m of him, whichever is first; the hunters' lines are plain descriptions; no saving between sessions). Was: (branch `claude/world-systems-choice`) on it: merge the line, gate it, carry the
   chosen class into the camp, the courses and the hunt (the camp's start, `front.rs` courses by class). Saving
   the chosen class (`records.rs` holds none today) is a separate step, left out unless asked. Medium; the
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
