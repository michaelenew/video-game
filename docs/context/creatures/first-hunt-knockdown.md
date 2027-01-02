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
- The animal is never floored here. Its opening stays the recovery of its own move. A toppled small animal is a separate, later step ([streams](../streams.md)).
- Longest stretch with neither warning nor opening, on against off, worst of 10: Champion beginner 16.9 s against 5.4 s, expert 5.1 against 2.5; Blood mage expert 4.0 against 1.6; elsewhere not systematically longer.
