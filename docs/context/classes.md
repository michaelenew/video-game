# Player classes and combat

[Owner direction, 2026-12-29](principles.md) — The Recruit has its own class and advances through explicit transitions.

**[First job and player abilities](intent/first-job.md) takes precedence over older kit and
course descriptions.** The Champion, Shadow Reaver, Elementalist, Blood mage and Dual mage
each advance to their three-click core. No player starts with, earns or loads a key ability. A sixth class, the Bulwark, is still in the code but the owner does not count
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

- [Heavy hits, punish windows and recovery](intent/recovery.md) cover hunts and duels.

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

## Recruit and class advancement

The [original plan](../world/first-hour/class-advancement.md) opens with a historical description
of a Champion carrying a flag. Claude added a distinct class in `62782aa47`, its move rows in
`878b5bb82`, the start in `3d9f6efcb`, and the advancement table and hunters in `648f1b2ba`
and `ced215ac0`. Read the current [class list](../../crates/sim/src/class.rs) and
[advancement rules](../../crates/sim/src/advance.rs) before changing progression.

- Both Story recordings start with `p1=recruit`. A fresh pit, a skipped film and the prose rig
  also start as `Class::Recruit` (number 6). The Novice word lays salvage and supports old
  starts. A weapon changes the Recruit's click. A meal changes its optional companion.
  Neither changes its class. The Recruit has its own body and move rows. Its bare attack
  borrows a swing animation. A press uses one stroke on the ground or in the air. Bare hands,
  spear and maul hit for 5, 10 and 16 before modifiers. There is no string, charge,
  takeoff row, impact bonus or momentum until the player earns the Champion class.
- **The Recruit earns the class by the first hunt** (2027-01-02, owner): one X (the Take word)
  holding the plate before one of the five Harrowgate camp hunters (`harrow::camp::HUNTERS`,
  `Where::Camp`, `World::at_camp_hunter`), which is also the notch; the wire word is still
  `Travel::step_up`. Nothing is chosen at the summit. The simulation checks a live,
  grounded Recruit with the plate at the matching hunter before rebuilding the fighter. Position,
  facing, wins, health fraction and any companion survive this change. Carried gear goes,
  the move state starts fresh and the kit records graduation. Choosing Champion resets the
  chain and unlocks the full click grid.
- The summit sends the Recruit to Harrowgate as a Recruit (`wreck::Camp::leave`; class, loot and
  morph kept, not graduated). **Cut at the summit**: the hunters' lines ("Sword, hammer and spear...", one per class),
  the captain's "You got yourself out of there. You've earned a hunter's kit." and "Pick a hunter.
  They'll fit you out before we go.", his "Good. We move before dark." (`AFTER`), the asking X/X (`Camp::choose`, `pick`,
  `prompt`) and `camp::after_choice`. The exchange ends at `camp::DONE` 1200.
  Harrowgate stands the Recruit on the road. [Camp saves](../../crates/sim/src/replay/camp.rs) keep the class and optional
  companion. The teacher runs that class's courses. Tab, the debug picker, tutorial switching
  and a second seat's request cannot grant or overwrite a Story class. Standalone training
  and pre-match selection remain available.
- Two known limits (2027-01-02): `World::at_camp_hunter` reads the world's plate state (`bred.first_hunt`), not a seat's, so it is right for one Recruit seat (Story) and a second Recruit seat could advance on seat 0's plate; make it per-seat only if the hunt ever has two Recruits (not built). A reloaded Recruit holding the plate comes back bare-handed (the wreck loot is not saved), true of every Recruit reload.
- Tools start at the camp from `sim::harrow::start::{recruit_camp_start, recruit_with_plate_start(class)}` (BUILT 2027-01-02; the plate start stands on that hunter's mark, carried by the camp scene's `.atN` field; `tests/camp_start.rs`).
- A future subclass needs a real class identity and a `from`, `to`, `at`, `keeps` row.
  Check input encoding, the eligibility condition, replay and save parsing, the new class's
  own moves and body, and what its destination carries forward. The current five camp-hunter rows
  are the only earned transitions. The generic picker list omits Recruit. The
  combat kit list includes it, including when the mantis remembers who swung a weapon.

**Advancement moment** (simulation, drawn flash and sound BUILT 2027-01-02: `crates/game/src/ascend.rs` is an open column of light, rays, a burst ring at frame ~24 and rising motes in the class colour, read from `becoming`, gone by frame 90, redone after the first capsule read as a shield bubble; the chime is `sound::patch::Ascend`, a thump and a rising bell run of about 1.2 s, one cue on `World::became` in `sound::cue`, on the sheet; pictures and a film sheet in `docs/world/first-hour/advancement/`; owner: "a simple single animation ... some kind of flash thing a bit like MS level up"): `World::advance_class` sets `Player::becoming` (knobs `BecomingLength` 90 frames untouchable, `BecomingLock` 60 no hands). Read `World::becoming(seat) -> Option<(elapsed, length)>` (class: `players[seat].class`) and the one-frame cue `World::became(seat) -> Option<Class>`. Nothing else sets it (Tab, pickers, `seat_join`, dummy). **The five at the camp are veterans** (BUILT 2027-01-02, `game::camp`): dulled class colour, a cape and scarf in camp earth, each at its own craft and spread, 6 m or more apart (`harrow::camp::HUNTERS`: Champion's sword drill at a post NE, Reaver and her shadow by the SW tent, Elementalist's stones toward the fire (the middle one), Blood mage over her pool, Dual mage reading, face to the road); the new body keeps the bright standard look and takes its ready stance during the flash (`camp::first_stance`, no new clip). [Wide](../world/first-hour/advancement/camp_wide_from_the_road.jpg), [before](../world/first-hour/advancement/champion_1_before.png), [after](../world/first-hour/advancement/champion_4_after.png).
Run `./scripts/cargo.sh test --release -p sim --test advance --test first_job --test recruit_kit --test underfall_camp --test teacher_course --test recast --test mantis`.
[Advancement tests](../../crates/sim/tests/advance.rs) include rejected switches, a simultaneous
second seat, Champion chain reset, and a reload and replay without an ability for each class.
[The summit tests](../../crates/sim/tests/underfall_camp.rs) cover no choice at the summit and the leaving X. In a client, try Tab before and after the choice and compare the available buttons
after a lesson and after reopening a named hunter.

## Marks, bleeds, curses: each class's ledger on a body

- **Reaver marks (the tally)**: shadow blades mark, only finishers cash; a full five goes off by
  itself; 14 damage a mark, the fifth 42 with a "!", a few frames apart (2026-12-26).
  `state.rs` `cash_the_tally` ~16027; [kit](../design/kits/shadow-reaver.md).
- **Blood mage**: grey health on herself, stains, bleeds, and ground she owns. `crates/sim/src/state/bleeds.rs`,
  `crates/sim/src/ground.rs`; [kit](../design/kits/blood-mage.md).
- **Dual mage**: two bars (dark and light) plus a curse stacked on bodies. `crates/sim/src/dual.rs`.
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
- Choosing a class by walking up to a hunter: now at the Harrowgate camp with the plate (2027-01-02), not the summit.

## Open and owed

- **Ability layer withheld at the owner's direction.** Native and prose hands pass through
  `Input::player_controls`. Graduates also reject ability commands in simulation. No HUD tile,
  practice instruction or suggested action may promise those keys. The unfiltered simulation
  vocabulary remains available to recorded hunters and explicit design rehearsals.
- **Reaver marks** belong to the opponent. Check a real shuriken, rising whirl and finisher
  against the first hunt. The pack and generated animal paths share `shadow::Tally`, the
  decay rules of other bodies and a single mark per throw. The spent marks tick after the hit
  even if the animal closes its guard. Look for pips above each struck body and the same count
  in a visible prose observation. [Ordinary first-job exchanges](../../crates/sim/tests/first_job.rs)
  exercise real buttons against the Harrowgate animal. Run with `--nocapture` to see damage
  over 600 frames. Turn and follow the held animal through recovery and overshoots.
  Compare ordinary loops with spear and maul separately. Aim for about twice the armed
  Recruit’s sustained rate. Check live hunts separately for gaps between openings.
  Creatures, including pack members and generated animals, use the class's creature
  damage multiplier once per hit. Breakable burrower plates use structural damage,
  yard targets count accepted moves, and fighter dummies measure versus damage.
- **Valley hunts.** The [valley damage calibration](../design/feel-log.md#2026-12-31--valley-monster-damage) keeps the five movers’ `ValleyWorth` settings separate from `CreatureWorth`. It applies to the valley’s large monsters and all damage over time on them. Packs, the Underfall, generated animals and the first job still use `CreatureWorth`.
- **Blood mage on the first hunt, 2026-12-30.** The [Oven](../../crates/sim/src/tuned.rs) sets `CreatureWorthBloodMage` to 22%. The [Harrowgate exchange](../../crates/sim/tests/first_job.rs) measures the first four Rend strings separately so the bonus on her own ground cannot conceal weak early hits.
  From 3 m on each cardinal side she dealt 64 in the first 240 frames, then reached 204 in 600. The armed Recruit dealt 32 and 88 with the hammer, 40 and 95 with the spear. At 24% she reached 247 because her stains covered the new slope sooner. Keep the 1.5× ground bonus and versus damage separate.
- Nobody has played most kits since their last rewrite; treat every number as a first guess.
- ON BRANCH `claude/dual-mage-celestial-visuals-97cmjk` (2026-11-02): a second look for the Dual
  mage's two beings as giant arms. State not verified; the kit has been rewritten since.
- The camp fire's rest (2027-01-02): a Recruit or any class in the camp rests at the fire for full health and the first hunt's animal whole again; rule and knobs in [first hour](first-hour.md) (`sim/src/fire.rs`).
