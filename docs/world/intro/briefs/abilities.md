# What the five moves should look like

Systems' notes for whoever builds one, taken from Look's shot plan
(`docs/world/look22/briefs/look22-introcut-brief.md` on `claude/world-picture`) and the owner's words on the film: "The elementalist's and blood mage's pieces also don't read very cinematic."
Stand-ins to beat: `crates/game/src/introcast.rs` there. Each colour belongs to one hunter only. **The move is real first**: what strikes is what is drawn, and where everything is on a frame is a function of the effect's age.

| Move | Colour | The picture |
| --- | --- | --- |
| Champion, the Bear | pale blue | at the top of the swing the bear rears behind him and they strike together |
| Elementalist, the Vise | earth, pale stone | she plants a foot and drags the ground up with both hands. A ridge of broken stone tears along the ground from her to the target, each block thrusting up out of the last, quicker and quicker; there it splits and rears up either side, five or six six-sided columns of uneven height a side, leaning in, closing like fingers. Dust low, never over the picture. Her stone as the game draws it |
| Shadow Reaver, the Lever | violet black | flat along the ground with her shadow, fast; she stands up out of it on the body, blade in, whole weight on it, the crack wrenched wider; gone |
| Blood mage, the Thorns | dark wet red | threads lift off the wound against gravity to her raised hand and wind round her arm; she closes the fist and everything stops for a beat; she turns the wrist and it goes back, fast, into the wound and grows: thorns thick as a leg, forking, prising it open from inside. She sinks to a knee |
| Dual mage, the Twin lance | gold and dark | gold one side of her, dark the other, winding into one lance over her shoulder; then one long thrust through everything on the line |

**The Vise grips low** (Look's staging, 2026-12-26): columns of 9 to 12 m hid the wound from every near camera. Keep them to about the height of what is held, or leave the near side open. Sizes and timings of every stand-in: `docs/world/intro/staging.md` on `claude/world-picture`.

## How to add one (learned on the Bear)

1. `sim/src/moves.rs`: a slot at the **end** of the class's table, `COUNT` up by one, its name in `NAMES`, `shape`, `puts_out`, `binding` ("ability (word)"), an arm in `moves::ability(class)`. Check every range test the new index falls into.
2. `sim/src/tuned.rs`: the `Class.Name.Field` lines and a line per new scalar by hand, or it will not compile; then `oven.rs`, `tuning.rs`, `bake_tuning`.
3. `sim/src/effects.rs`, the new kind: the enum (**at the end**: a kind is hashed by its place, and the Bear put in the middle broke two other classes' pinned hunts), `name`, `grounded`, `once_a_pass`, `from_code`, `life`, `damage`, `water`, `own_radius`, and its volume as a function of its age. Never `Effect::banked` for a Champion's (`cut` reads it as momentum spent).
4. `sim/src/state.rs`: cast where the class's moves come out (`champion_comes_out`), its arm in `apply_effect` (`swipe_with_the_bear`), `EffectReach` for small bodies. `asked_ability` presses it, but only through `begin_champion` so far.
5. Whatever decides where it goes is in `aim.rs`.
6. Tests: `tests/abilities.rs`; `tests/feel.rs` (the class's move count, `best_case`).
7. Matches elsewhere: `eye/src/spells.rs`, `game/src/debug.rs`, `sound/src/cue.rs`, and `view/src/play.rs` `move_clip`, **whose wildcard arm silently gives a new slot the wrong clip**. `look/src/hit.rs` `KINDS`: one letter at the end of the class's string.
   Then `cargo check --workspace --tests`, and `./scripts/test-all.py -p hunt`: a pin that moves is a fault, never re-pinned.
8. Drawing: a module of its own like `game/src/bear.rs` and its shader, the plugin in `main.rs`, a new material on `warm.rs`'s list.
9. The kit document: a section saying what it is, and that balance, cost and unlocking are for later.

**What the first Bear got wrong**, so that the next does not: a smooth see-through skin looks like a plastic balloon; what is stretched to reach looks like a sausage; the big thing landed ten frames after the hand that threw it; from the player's own camera it covered the fight, and a see-through blue over orange sand turns pink (light must add, not blend).

## Learned on the Twin lance and the Vise

- After setting a reach, run `tests/fight_space.rs`: no place is sized to an
  ability (`sim/src/fightspace.rs`).
- A new clip needs a placeholder row in `view/src/baked.rs`'s `TABLE` (and a
  static of the right length) before the bake will compile. Keep only your own
  clip from what the bake writes.
- Run `./scripts/test-all.py -p anim` too: it holds that wind-up, strike and
  recovery look different from one frame to the next, and it failed the Vise's
  body after everything else had passed. A held beat, then a fast drop.
- If her body has to do something on the frame the effect does (the Vise's
  wrench), make the move last until then and give the effect a run that does
  not depend on the distance; a test holds the two together.
- An ability that is not a Champion's still needs an arm in `begin_ability`,
  and a `Shape::None` if its aim is grounded, or the hit loop puts a disc at
  the crosshair.
