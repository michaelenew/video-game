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
- The animal is never floored here. Its opening stays the recovery of its own move. A toppled small animal is a separate, later step ([streams](../streams.md)).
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
