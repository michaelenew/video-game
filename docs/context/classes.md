# Player classes and combat

[Owner direction, 2026-12-29](principles.md) — The Recruit has its own class and advances through explicit transitions.

Five classes are played: **Champion, Shadow Reaver, Elementalist, Blood mage, Dual mage**. Each
fights with three mouse "clicks", a few keys, a class mechanic and, since 2026-12-26, one big
ability on **1** after graduation or in a standalone fight. Nearly everything is built and very little has been
played by a person. A sixth class, the Bulwark, is still in the code but the owner does not count
it (below). A seventh, the **Recruit**, is the class a first-hour player starts as (below). Per-class state, documents and code: [classes/kits.md](classes/kits.md).

## Words and rules that are easy to get wrong

- **Click**: a mouse button (left, middle, right), tapped **or held**. **Ability**: anything from a
  key (Q, E, the ability key); the Champion's Rush is an ability, and so is the pole vault it opens
  (the owner). Movement: walking, jumping, travel a click itself gives. Dictionary:
  [courses/dictionary.md](../world/first-hour/courses/dictionary.md).
- **The Bulwark is "not a real class"** (the owner, 2026-12-25): never in anything a player sees, a
  story, a menu or a class list. Its code and fights stay. `sim::class::ROTATION` and `MOVERS` hold
  the five; `ALL_CLASSES` holds six (`crates/sim/src/class.rs:22-57`).
- **No waste** (the owner): no move that is another move made bigger; [intent](../design/intent.md) §1.
- **Abilities are big, easy to fire, and strategic**; execution skill lives in the clicks
  ([0041](../design/exploration/0041_the_ability_layer.md)).
- **What the game is for**: [design/intent.md](../design/intent.md). The design map:
  [design/README.md](../design/README.md).

## Rules of combat (the specification)

- Kernel (no cooldowns, 30-frame repeat lockout, time to kill): BUILT;
  [combat-kernel.md](../design/combat-kernel.md). Input grammar: [controls.md](../design/controls.md).
  Kit format: [ability-spec.md](../design/ability-spec.md).
- Dodge, block, parry, guard breaks: [defense.md](../design/defense.md).
- Hits between fighters (knockback swells as health falls, weight, string decay, steering a launch):
  BUILT 2026-10-21, unplayed; [stun.md](../design/stun.md).
- Aiming, one model only: [aiming.md](../design/aiming.md), `crates/sim/src/aim.rs`, and the table
  in `CLAUDE.md`. `Move::aim()` declares which of the six kinds a move is.
- Ledges and walls: every ledge can be grabbed; walls slide and can be jumped off. BUILT 2026-10-16;
  [controls.md](../design/controls.md) §"Walls slide" and §"Ledges catch". Code:
  `crates/sim/src/state.rs` `catch_a_ledge`, `hang_on`, `cling_to_the_wall`, `jump_off_the_wall`
  (about lines 10050-10660). Creatures climbing ledges is a different file, `crates/sim/src/climb.rs`.
- Movement sections and courses are built for the five `MOVERS` only; [courses.md](../design/courses.md).

## Where combat lives in the code

`crates/sim/src/state.rs` is about 23,000 lines: search for the name, do not read it.

| What | Where |
| --- | --- |
| Move table, one module per class (the Recruit's is `recruit`, one cut), with `keys` (which button is which verb) | `crates/sim/src/moves.rs`; `champion` ~774, `reaver` ~962, `dual` ~1144, `blood` ~1337, `elementalist` ~1540; `moves::ability`, `moves::binding` |
| Fighter and world, one frame | `state.rs` `Player` ~480, `World` ~1841, `World::advance` ~3696 |
| The one description of an attack's volume (overlay, sandbox, creatures read it) | `state::hitbox`, `state.rs` ~6029 |
| A blow landing on a fighter | `state::apply_hit`, `state.rs` ~6882 |
| What a landed **effect** owes its thrower, on any body but a fighter | `World::pay_for_a_blow`, `crates/sim/src/state/strikes.rs:110` |
| What a lingering effect does each frame, a file a class | `crates/sim/src/state/lasting/` (entry: `World::apply_effect`) |
| Every snapshot field and what is done with it | `crates/sim/src/state/fields.rs` |
| Numbers | the Oven `crates/sim/src/oven.rs` (F7 in game), baked to `tuned.rs` by `cargo run -p sim --bin bake_tuning` |

## Marks, bleeds, curses: each class's ledger on a body

- **Reaver marks (the tally)**: shadow blades mark, only finishers cash; a full five goes off by
  itself; 14 damage a mark, the fifth 42 with a "!", a few frames apart (2026-12-26).
  `state.rs` `cash_the_tally` ~16027; [kit](../design/kits/shadow-reaver.md).
- **Blood mage**: grey health on herself, stains, bleeds, and ground she owns. `crates/sim/src/state/bleeds.rs`,
  `crates/sim/src/ground.rs`; [kit](../design/kits/blood-mage.md).
- **Dual mage**: two bars (dark and light) plus a curse stacked on bodies. `crates/sim/src/dual.rs`.
- **Class advancement**: BUILT 2026-12-28. `sim::advance::ADVANCES` is the one table a class changes by
  (`from`, `to`, `at`, `keeps`; first rows: Recruit to each mover, before that class's hunter at the relief party's camp, `Where::Hunter`); `World::advance_class`
  does it and the wire's `Become` goes through it. Tab, the pickers, `seat_join`, a hall's dummy and a Recruit's
  waking are stated starts or developer tools; `tests/advance.rs` holds the list. A subclass is one more row.
- **Recruit** (`Class::Recruit`, last in the enum, number 6): BUILT 2026-12-28; the Underfall's start
  (`Play`, `--novice`, the `Novice` word) seats one, and every label and rule reads the class, never a
  flag. Its kit is what a Novice had: the stick, a jump, a dodge and the Champion's whole grid under its own Oven
  rows (`moves::recruit`, same slot numbers; `Class::uses_the_grid` is the one test of "throws the
  grid"), reached by the left click with the sword forced by `Carry` (what it carries: weapon, armour,
  salves). A test holds it frame for frame to the line before it was a class. On `class::KITTED` (the Oven's tables) and on neither
  `ALL_CLASSES` (the wire's three bits), `ROTATION` nor `MOVERS`. Its mechanic is still the
  Champion's `Forms` (NOT DONE: `Mechanic::Bare`, see the plan). The plan and the next four commits:
  [class-advancement](../world/first-hour/class-advancement.md).
- **Champion**: momentum, a meter on himself, spent by any finisher; the true link on the beat.
- **Damage numbers and "!"**: BUILT 2026-12-27. One stream on the body struck, one running total per
  player at the top; no other place for numbers without the owner's word. A "!" needs a cause the
  player feels. `crates/view/src/hits.rs`; chosen and merely proposed cases:
  [special-hits.md](../world/numbers/special-hits.md).

## Tools that measure combat

| Command | What it tells you |
| --- | --- |
| `cargo run -p sim --bin frametable` | every move's frames, damage, on-block and on-hit advantage, lockout, and the `aimed` column |
| `cargo run -p sim --bin essence` | the Blood mage's stains, grey bar and scythe reach over scripts |
| `cargo run -p sim --bin elemental` | the Elementalist's v2 numbers |
| `cargo run -p sim --bin tally` | the Reaver's mark scripts |
| `cargo run -p sim --bin critcheck` | where each move meets a knee-high body, against a fighter |
| `cargo run -p sim --bin beastcheck` | what can be stood on on a creature, against each jump |
| `cargo run -p hunt --bin fight -- --class champion --species ridgeback` | a scripted hunter fights a creature and reports; plans in `crates/hunt/src/plans/`, class hands in `crates/hunt/src/class.rs` |
| `cargo run -p hunt --bin duel` | the sparring bot plays itself (`--level hard --against easy`) |
| `cargo run -p hunt --bin targets` | every challenge course run by a scripted player, good and hunter's times |
| `cargo run -p hunt --bin replay` | judges a fight a person played and saved with `Y`; [replays.md](../design/replays.md) |
| `./crates/web/build-sandbox.sh` | a self-contained page with hitboxes and frame stepping |
| `crates/tell/src/verbs.rs` `sheet(class)`, `Sheet::to_text` (`tell verbs <class>` prints it; the gated ones -- the Dual mage's Abyss and Judgement, the Blood mage's Heart -- are measured with their gate met first (`Prep::BarsFull`, `Prep::HeartFull`) and say what they need; see [narration-vs-section-b](../world/ops/narration-vs-section-b.md)) | **The verb sheet**: about a dozen lines a class (one move, or a chain the owner names), each measured by running the real simulation on open flat ground: flat metres, height, seconds to settle and to act again, the state it leaves her in, what it spends, which verbs can follow. Generated, never typed. ON BRANCH (the rig lead's `claude/world-rig` line), 2026-12-28; `crates/tell/tests/sheet.rs` |
| `crates/tell/src/stretch.rs` `stretches`, `Stretch::compare`, `surroundings` | Cuts a run into stretches (beat to beat), states each need in numbers, and writes one sentence setting what she did against the quickest verb on the sheet; `surroundings` says what is under and around her (pit, floor, ledge, wall, roof, kill plane). ON BRANCH, 2026-12-28 |

`CLASS-1` to `CLASS-5` in [review.md](../design/review.md) are open findings of classes against
creatures (measured 2026-10-01, before most kit rewrites, so re-measure before acting).

## Feel

- `crates/sim/tests/feel.rs` pins relationships that must survive tuning (every attack punishable,
  risk scales with reward). A failure means a bug, or a changed decision that also goes in the log.
- [feel-log.md](../design/feel-log.md): what was tried, kept and reverted, oldest first, about 12,000
  lines. Grep it for the move before retuning anything.

## Sparring, versus, practice

- **Sparring bot**: BUILT 2026-09-26, measured kits 2026-10-20, unplayed. Keys 5/6/7, the Esc menu, or
  `--bot <level>`. `crates/hunt/src/duel.rs`; [sparring.md](../design/sparring.md).
- **Versus**: floating duel stages, King of the Hill maps, one five-point map, a 15 s class pick. BUILT
  2026-10-21, unplayed. `crates/sim/src/versus.rs`, `crates/sim/src/arena/stages.rs`,
  `crates/sim/src/arena/hills/`; [versus.md](../design/versus.md).
- **Fight space sizing** (in reaches and jumps, not metres): PROPOSED, the stages rebuilt to it;
  [fight-spaces.md](../design/fight-spaces.md); `cargo run --release -p sim --bin fightspace`.
- **Tutorial halls**, one a class: BUILT 2026-10-23, unplayed. `--tutorial reaver`;
  `crates/sim/src/tutorial/`; [tutorials.md](../design/tutorials.md).

## Challenge courses (the current way a class is taught)

The owner, 2026-12-26: you get all your clicks at once, then timed courses of targets; best times and
medals. Direction: [direction.md](../world/first-hour/direction.md); plan:
[plan.md](../world/first-hour/plan.md).

- **BUILT 2026-12-27**: four basic courses for each of the five classes, the Champion's "trial" and
  "crossing", the Reaver's "gauntlet", on-screen hints, medals. None played by hand. `--course sword`;
  `crates/sim/src/targetcourses.rs` (tables), `crates/sim/src/targets.rs` (rules),
  `crates/game/src/targets.rs`; films in `docs/world/first-hour/courses/`.
- **Script first**: write the fast run, then put targets where its blows land; never search orders.
  Words and exemplar: the dictionary above. [first-hour/courses.md](first-hour/courses.md).
- **ON BRANCH `claude/world-systems-fifths`** (2026-12-27): a fifth course for the Reaver, Dual mage,
  Blood mage and Elementalist.
- **PAUSED, ON BRANCH `claude/world-systems-choice`**: choosing your class by walking up to a hunter at
  the camp.

## Open and owed

- **First pass**: the HUD names the ability over the clicks. Tap 1 for the same Travel::ABILITY used in rehearsal. Its price is commitment (wind-up and recovery), with no new meter or cooldown. The Recruit and challenge courses have no prompt. Dev 0 remains, idle dummy moved to 8. Human balance and long-term unlocks remain open.
- Nobody has played most kits since their last rewrite; treat every number as a first guess.
- ON BRANCH `claude/dual-mage-celestial-visuals-97cmjk` (2026-11-02): a second look for the Dual
  mage's two beings as giant arms. State not verified; the kit has been rewritten since.
