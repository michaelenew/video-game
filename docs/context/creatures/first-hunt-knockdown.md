# The first hunt with knockdown: what the hunter measures

Scope: the first hunt's animal (bred kind 65, Harrowgate) against the scripted hunter,
`claude/combat-recovery`, 2027-01-02. Back to [first hunt](first-hunt.md). Brief:
[recovery](../intent/recovery.md). Reproduce: `./scripts/cargo.sh run --release -p hunt --bin bredfight -- --kind 65 --by beginner --class champion --repeats 10`;
"off" adds `--set ImpactThreshold=9999.0` (nobody is ever floored; the launch bounds still apply,
so it approximates the old line, not bit for bit). 10 fights per cell: small differences are noise.

**Trap.** `quarryfight` fights the *opening's tail*, not this animal: its tables are identical with knockdown on or off and say nothing about the first hunt.

| Class | Level | Won/10 on, off | Floored per fight | Seconds down per fight | Openings used of offered, on / off |
|---|---|---|---|---|---|
| Champion | beginner | 0, 0 | 3.1 | 3.9 | 13/69, 18/71 |
| Champion | normal | 4, 3 | 2.9 | 3.5 | 91/177, 113/178 |
| Champion | expert | 9, 9 | 1.6 | 1.9 | 118/186, 132/173 |
| Shadow Reaver | beginner | 0, 0 | 2.5 | 3.2 | 9/60, 20/76 |
| Shadow Reaver | normal | 7, 9 | 1.0 | 1.3 | 68/105, 77/117 |
| Shadow Reaver | expert | 10, 10 | 0.9 | 1.1 | 78/180, 84/169 |
| Elementalist | beginner | 0, 0 | 3.2 | 4.6 | 3/54, 5/65 |
| Elementalist | normal | 9, 9 | 1.0 | 1.4 | 39/55, 37/47 |
| Elementalist | expert | 10, 10 | 0.1 | 0.15 | 32/39, 32/39 |
| Blood mage | beginner | 0, 0 | 3.3 | 4.2 | 10/70, 12/53 |
| Blood mage | normal | 5, 6 | 2.6 | 3.2 | 83/121, 91/115 |
| Blood mage | expert | 10, 10 | 0.3 | 0.4 | 91/110, 91/110 |
| Dual mage | beginner | 2, 0 | 2.5 | 3.7 | 19/78, 25/79 |
| Dual mage | normal | 10, 10 | 0.5 | 0.8 | 43/54, 45/55 |
| Dual mage | expert | 10, 10 | 0 | 0 | 41/42, 41/42 |

- Knockdown is in the hunt: on, the hunter is floored in 106 of 150 fights (255 times). Every beginner fight: 2.5 to 3.3 times, 3 to 4.6 s down.
- Win rate does not move beyond noise. Flooring is *not* what wins or loses it.
- **It costs the hunter openings** where it is frequent (Champion normal 91 of 177 used against 113 of 178; Reaver beginner 9 of 60 against 20 of 76): a hunter on the ground when the animal's recovery opens cannot take it. Guarded share barely moves (0.58 to 0.69).
- Not only the charge floors: of 106 floored fights 80 had a charge blow and 26 did not (Stomp, RearSlam and the tail hit for 150 to 230). The harness does not name the flooring blow.
- Film and stills of the fall, the roll and the window ring: [knockdown film](../../world/first-hour/first-hunt/knockdown/README.md).
- The animal is never floored here. Its opening stays the recovery of its own move. A small animal thrown by a heavy blow is built separately: [small animals are thrown](knockdown-by-kind.md#small-animals-are-thrown) (the first hunt's own kinds are left out for now).
- Longest stretch with neither warning nor opening, on against off, worst of 10: Champion beginner 16.9 s against 5.4 s, expert 5.1 against 2.5; Blood mage expert 4.0 against 1.6; elsewhere not systematically longer.

## Which move floors which class, and the recovery it leaves

| Move (startup/active/recovery) | Class (hp) | Blow dmg (hp left if at half) | Floored, strength | Frames to free, no input | Earliest action, best answer | Margin: recovery - (earliest + 30), no input / best | Opening left after earliest+30 (counted from contact) |
|---|---|---|---|---|---|---|---|
| Bite 23/7/34 | all five | 94 (no kill at half hp) | no, 25f flinch | 25 | 25 | -21 / -21 | 0 |
| Charge 66/51/99 | Champion (1000) | 350 (leaves 150) | yes, 11 | 76-81 | 34-47 | -12--7 / 22-35 | 42-87 |
| Charge 66/51/99 | ShadowReaver (750) | 350 (leaves 25) | yes, 12 | 82-86 | 36-49 | -17--13 / 20-33 | 52-85 |
| Charge 66/51/99 | Elementalist (1000) | 350 (leaves 150) | yes, 13 | 85-90 | 37-52 | -21--16 / 17-32 | 51-84 |
| Charge 66/51/99 | BloodMage (1000) | 350 (leaves 150) | yes, 11 | 76-81 | 34-47 | -12--7 / 22-35 | 41-87 |
| Charge 66/51/99 | DualMage (1000) | 350 (leaves 150) | yes, 14 | 88-93 | 39-55 | -24--19 / 14-30 | 49-82 |
| TailSweep 39/13/58 | all five | 136 (no kill at half hp) | no, 25f flinch | 25 | 25 | 3 / 3 | 5-17 |
| Stomp 42/6/54 | Champion (1000) | 158 (leaves 342) | yes, 4 | 65-69 | 22 | -45--41 / 2 | 4-9 |
| Stomp 42/6/54 | ShadowReaver (750) | 158 (leaves 217) | yes, 5 | 68-72 | 23 | -48--44 / 1 | 3-8 |
| Stomp 42/6/54 | Elementalist (1000) | 158 (leaves 342) | yes, 6 | 74-77 | 25 | -53--50 / -1 | 1-6 |
| Stomp 42/6/54 | BloodMage (1000) | 158 (leaves 342) | yes, 4 | 66-69 | 22 | -45--42 / 2 | 4-9 |
| Stomp 42/6/54 | DualMage (1000) | 158 (leaves 342) | yes, 8 | 78-81 | 29 | -57--54 / -5 | 0-2 |
| BackKick 23/7/34 | all five | 147 (no kill at half hp) | no, 25f flinch | 25 | 25 | -21 / -21 | 0 |
| RearSlam 69/9/88 | Champion (1000) | 231 (leaves 269) | yes, 10 | 76-80 | 32-44 | -22--18 / 14-26 | 16-36 |
| RearSlam 69/9/88 | ShadowReaver (750) | 231 (leaves 144) | yes, 11 | 79-83 | 34-47 | -25--21 / 11-24 | 13-34 |
| RearSlam 69/9/88 | Elementalist (1000) | 231 (leaves 269) | yes, 12 | 85-89 | 36 | -31--27 / 22 | 24-32 |
| RearSlam 69/9/88 | BloodMage (1000) | 231 (leaves 269) | yes, 10 | 76-81 | 32-44 | -23--18 / 14-26 | 16-36 |
| RearSlam 69/9/88 | DualMage (1000) | 231 (leaves 269) | yes, 13 | 88-92 | 37 | -34--30 / 21 | 23-31 |
| SpikeSpray 44/14/66 | all five | 63 (no kill at half hp) | no, 25f flinch | 25 | 25 | 11 / 11 | 13-23 |

How measured: `cargo run --release -p hunt --example first_hunt_falls` (one move forced on the animal, the
standing fighter put on a ring of places round it, the first frame the blow lands read, then the world cloned and
played out with no input and with each answer). Frames are counted from contact. The ranges are over placements
(contact comes at different frames of a Charge's run); the best answer was air-jump then floor-jump every time.
"Free" is `actionable()` with no knockdown. Margin uses the move's own `recovery` only, as asked; the last column
instead counts the opening from the end of the blow's active frames (a Charge is still active for 20-50 frames after it
floors you). Flooring does not depend on health (`Fall::from_hit` reads it only for a dead fighter), so half health
changes only whether the blow kills: none does, but the Charge leaves a Reaver 25 of 750. Shake does no damage and is not measured.

## Who throws whom: size against a fighter

Measured 2027-01-02, all tables in [knockdown by kind](knockdown-by-kind.md) (`first_hunt_falls` for 65, `knockdown_by_kind` for the rest; the second repeats the private `shove_of` and agrees with the first on all 15 cells of 65).

- **Today a move floors all five classes or none.** Only Charge, Rush, Plough, Stomp, RearSlam, BellyFlop can; the rest deal 1.5 m/s against the 10.4 to 14.0 needed. Nothing compares the animal's size with the fighter's (1.80 m), except through the shove, and Rush's speed (reach x 60 / active, 6 to 80 m/s) swamps it: a 0.4 m mite's Rush floors.
- **Of the 33 Underfall kinds, 25 have a move that floors; 16 of those are shorter than the fighter by height and 12 by length and height both** (0, 1, 2, 5, 8, 9, 10, 11, 12, 16, 19, 22: all by Rush). No critter floors (below).

| Route kind | Length / height, m (x fighter) | Floors today | Under height reading | Under length reading |
|---|---|---|---|---|
| 4 deep-pool ambusher | 3.87 / 2.71 (2.15 / 1.51) | yes: Stomp, RearSlam, Rush | yes | yes |
| 7 ford guard | 4.51 / 3.12 (2.50 / 1.73) | yes: BellyFlop, Rush | yes | yes |
| 17 ranged hunter | 1.21 / 0.78 (0.67 / 0.44) | no (no Rush; Pounce 1.5) | no | no |
| 22 armoured roller | 1.42 / 0.60 (0.79 / 0.33) | yes: Rush 63 m/s | **loses it** | **loses it** |
| 23 grazer | 3.26 / 2.17 (1.81 / 1.20) | yes: Rush | yes (1.20, at the edge) | yes |
| 5 lake swarm | 0.63 / 0.27 (0.35 / 0.15) | yes: Rush | loses | loses |
| 15 lake filter feeder | 1.86 / 2.07 (1.03 / 1.15) | yes: Rush | yes, near | yes, near |
| 65 first quarry | 5.00 / 3.85 (2.78 / 2.14) | yes: Charge, Stomp, RearSlam | yes | yes |
| 66 to 68 small grazers | 2.10 / 1.38 (1.17 / 0.76) | no attacks | n/a | n/a |

**Built 2027-01-02 (the coordinator's ruling: height).** `Hit::floors` (`state.rs`), set in `trade_with_the_bred` (`state/bred.rs`) from `world::size_of(kind).1 >= t::body_height()`, read by `Fall::from_hit`
(false returns None). Everything else of the blow is as it was: wound, flinch (`bred_stun`), freeze and the shove's ordinary knock; every other `Hit` (fighters, critters, monsters) has `floors: true`. No Oven number.
Tests: `crates/sim/tests/size_rule.rs`; `knockdown_by_kind` prints "size rule" per move. Under it 4, 7, 23, 65 floor and 0, 1, 2, 5, 11, 22 (and every kind under 1.80 m) do not.

**Proposed rule (a measured fact set, not a decision):** a bred animal shorter than a fighter wounds and flinches but cannot floor; one as tall or taller can. **Use height.**
The two readings agree on every route kind (4, 7, 23, 65 floor; 5, 22 do not; 17 never did) and on 30 of the 35 kinds measured (0 to 32, 65, 66). They disagree on 3 (1.97 m long, 0.51 m tall ceiling
ambusher), 18 (2.53 / 0.46), 20 (2.59 / 1.01 m, the lake island sail), 30 (the teacher, 2.10 / 1.38) and 66 (the grazers, same body): all long and low, which length calls bigger
than a fighter and height calls smaller. Height is what a fighter's body meets (a 0.5 m lizard is below a knee, however long) and what the game calls "how tall it stands at rest" (`size_of`).
Length is what `shove_of` already uses for weight (`length / body_height`), so a length rule is the one that stays consistent with it.
Within 20% of a fighter: 15 (1.03 / 1.15), 3 (1.09 length), 30 and 66 (1.17 length); 23's height (1.206) is just outside. 15 is the one route-area kind that sits on the line: it floors under both readings
at 1.03 by length, so a threshold of 1.0 keeps it by 3%. Kind 20 (2.59 / 1.01) is also on the line by height.
Mass slider (0.33 to 0.75) does not separate: 22 (0.62) and 4 (0.60) are equal.
- **Critters cannot floor, today or under any size rule.** Their blows go through `apply_hit`, so `Fall::from_hit` does read them, with the species table's knockback, launch and hitstun. The best is the Bull's Hook (launch 9 x stun 20 = 180, against 187 to 252 needed), then the Cow's kick (162): the Cow is 3.5 / 2.2 m and the Bull 4.5 / 3.2 m (1.22 and 1.78 of a fighter's height), so size would not stop them; the table does. Gnawer 1.2 / 0.6, the big one 2.0 / 1.1.
