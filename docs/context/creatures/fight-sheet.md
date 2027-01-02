# The fight sheet: one row per fight (owner, 2027-01-02)

Back to [the first hunt](first-hunt.md) and [its tuning log](first-hunt-tuning.md). Copy this page's definition for another fight; the numbers come from `target/release/examples/sheet` (`crates/hunt/examples/sheet.rs`), which reads the game's own tables, and from `bredfight` (`--novice`).

> "Reasonable numbers to try to quantify fights would be number of dodges, dodge frame windows, and number of hits, and safe hit windows, and number of hits you can take from them. Those can reasonably be approximate and compared to other games, like Dark Souls. Most adversaries in Dark Souls only require a few dodges and hits, but the windows are fairly tight ... fairly short early on, but punishing on each mistake ... bigger ones requiring more hits at similar dodge windows and punish numbers to wear down."

## The definition (frames at 60 per second)

1. **Dodges needed**: warned moves a player must avoid to win.
2. **Dodge window**, per warned move: (a) frames of warning left after a 15-frame human reaction (`startup - 15`); (b) the window for a dodge to whiff it on its invulnerable frames alone: a dodge lasts 26 frames of which the first 12 are invulnerable, so a move of `active` frames is covered by a dodge begun in `12 - active + 1` frames (none when `active > 12`: then the way out is position, off the marked ground).
3. **Hits needed** to kill, for the attacker's own blow: thrusts in its recovery (worth x the opening bonus) and outside it (x the mitigation).
4. **Safe hit window** after each heavy move: its recovery in frames, and how many of the attacker's thrusts fit (one thrust = startup + active + recovery).
5. **Hits you can take**: each move's damage against 1000 health.
6. **Length** if the windows are used: stated with the share of thrusts that land.

## Row: the first hunt's animal against the armed Recruit (spear), at the values committed after the coordinator's 2027-01-02 shortening

The animal: 433 health (0.46 of the teacher's); a blow outside its recovery takes 85%, inside it 150%. Recoveries are 1.2 times the moves' own (`FirstRecoveryScale`), so the window after each heavy move fits 2 to 4 thrusts and the Charge, the biggest commitment, the most. The Recruit's spear: 10 worth a thrust, 10 + 3 + 14 = 27 frames a thrust, 3.4 m reach.

| Move | Warning, after reaction | Invulnerable-dodge window | Its recovery (safe window) | Thrusts that fit | Damage, of 1000 | Floors |
| --- | ---: | ---: | ---: | ---: | ---: | :---: |
| Charge | 66 - 15 = 51 f | none (active 51): leave the lane | 118 f | 4 | 350 (3 hits) | yes |
| Rear slam | 69 - 15 = 54 f | 4 f | 105 f | 3 | 231 (4) | yes |
| Tail sweep | 39 - 15 = 24 f | none (active 13): leave the wedge | 69 f | 2 | 136 (7) | no |
| Stomp | 42 - 15 = 27 f | 7 f | 64 f | 2 | 158 (6) | yes |
| Spike spray | 44 - 15 = 29 f | none (active 14) | 79 f | 2 | 63 (16) | no |
| Bite | 23 - 15 = 8 f | 6 f | 34 f | 1 | 94 (10) | no |
| Back kick | 23 - 15 = 8 f | 6 f | 34 f | 1 | 147 (6) | no |

1. **Dodges needed**: 433 / 15 = 29 thrusts in windows, at 2 to 4 a window: **10 to 15 warned moves avoided** and 10 to 15 windows used. (A Charge's 4 is a longer wait than the others: the biggest commitment keeps the biggest reward.)
3. **Hits needed**: **29 thrusts** in its recoveries (433 / 15), or **51** outside them (433 / 8.5).
4. The windows are 64 to 118 frames (about 1 to 2 s), 2 to 4 thrusts; the quick Bite and Back kick leave one.
5. The Recruit takes 3 Charges, 4 Rear slams, 6 Stomps or 7 tail sweeps before it falls (and a fall costs its own frames).
6. **Length if the windows are used**, a cycle of about 3.6 s (warning, move, recovery, the step back), 2.5 thrusts a window: every thrust lands: about **42 s** (12 windows); half of them: about **84 s**; a quarter: about **166 s**. **The scripted Recruits (measured, 8 seeds):** the normal pilot 0 of 8 (dies at 132 s), the expert 8 of 8 in 217 s, the plan 8 of 8 in 230 s (and takes no damage); they land under one thrust a window. The five classes kill it in 7-39 s: the reward. What fixes the length for a person is how many of the 29 thrusts they land: the Evidence lead's testers are asked for thrusts landed per recovery.

## Set beside Dark Souls and Monster Hunter

From `docs/design/references/fight-numbers.md`: **(O) was read on the page, (C) is computed from such figures, (S) comes from a search summary, (E) is an estimate.** Read them as a range, not a measurement.

| Fight | 1. Dodges needed | 2. Dodge window (player) | 3. Hits to kill | 4. Safe hit window | 5. Hits to die | 6. Length, count |
| --- | --- | --- | --- | --- | --- | --- |
| **Ours: first hunt, armed Recruit** | 10-15 | 12 f (0.2 s) invulnerable on a 26 f dodge; 4-7 f to whiff a quick move | 29 (in windows) | 1-2 s, 2-4 hits | 3-7 | 85-165 s, 1 |
| DS1 Hollow Soldier, longsword | 1-2 (E) | 11 f at 30 = 0.37 s (O) | 3 (C; 85 HP is O) | 0.7-1.5 s, 1-2 hits (E) | 5-8 (E) | 3-10 s, 1-3 at once (E) |
| DS1 Taurus Demon, longsword, no plunges | 8-15 (E) | 0.37 s (O) | 32-39 one-handed, 22-26 two-handed (C; 1,215 HP is O) | 1-2 s, 1-3 hits (E) | 2-3 (E) | 2-5 min, 1 (E) |
| DS3 Iudex Gundyr, longsword | 15-30 (E) | 0.43 s (S) | 9-14 (E; 1,037 HP is O) | 1-2 s, 1-3 hits (E) | 3-4 (E) | 1.5-5 min, 1 (E) |
| MHW Great Jagras, solo | 20-60 (E) | 0.23 s (S) | 100-160 (E) | 1-2 s, 2-4 hits (E) | 4-6 a cart, 3 carts (E) | 14-20 min new, 1 |

Read against it: our hits to die are in the Gundyr/Taurus range, our hits to kill (29) sit between Gundyr's estimate and the Taurus Demon's, and the windows (1-2 s) now match; our own dodge window (0.2 s of invulnerable frames on a 0.43 s dodge) is tighter than the Souls roll's 0.37-0.43 s, and for the Charge and the Tail sweep the way out is position, not frames.


## Correction and the armed rows (2027-01-02, later)

The Recruit rows above (scripts) were fought **bare-handed**: `bredfight --novice` never gave the Recruit the spear (a poke of 5 and 1.9 m reach against the spear's 10 and 3.4 m). Now armed (the wreck's spear; `HUNT_BARE=1` for the old behaviour), against the committed values (433 HP, windows 64-118 frames), 8 seeds: the scripts win **expert 8/8 in 62 s, normal 5/8 in 75 s, the plan pilot 8/8 in 64 s taking no damage**; easy and beginner 0/8 (dies at 51-53 s). **The window pilot** (`--window`: thrust only while the animal is in its recovery; between, keep 3 m off and wait): **8/8 in 76 s taking no damage, longest stretch with nothing to answer 3.2 s**; with a 2 m room 126 s; by the normal and expert lapses it often stalls (waits for an opening it did not see), 1 and 5 of 8. A flawless window player is therefore a lower bound of about 76 s at 433 HP; a person with mistakes is slower. **The spear splinters after 45 landed blows** (`SalvageSpearBlows`): the hunt needs 29 in windows and up to 51 outside them, so a player who wastes thrusts loses the spear mid-fight (the maul lasts 26 blows of 16; bare hands do 5): a real constraint the sheet row should carry.

## Row: kind 29 on the Underfall's lookout shelf (2027-01-02, later; the animal is kind 29, asleep on the shelf; kind 23 keeps the far shore)

The animal: 109 health (4.51 m long, 2.76 m tall, a stone creature); the Recruit's spear thrust is worth 10, so **11 hits** (no opening bonus or mitigation: only the first hunt's animal has them). Frames at 60 per second, reaction 15, dodge 26 of which 12 invulnerable (`world::moves_of(29)`). Fought in the real World (`tests/underfall_ledge.rs`); the Rush is move 8 of its kit.

| Move | Warning, after reaction | Its recovery (safe window) | Thrusts that fit | Damage, of 1000 | Floors |
| --- | ---: | ---: | ---: | ---: | :---: |
| Conjure (stone, 6.8 m) | 38 - 15 = 23 f | 57 f | 2 | 94 (11 hits) | no |
| Gore (1.1 m) | 28 - 15 = 13 f | 42 f | 1 | 113 (9) | no |
| Tail trip (1.8 m) | 20 - 15 = 5 f | 30 f | 1 | 47 | no |
| Back kick (1.6 m) | 23 - 15 = 8 f | 34 f | 1 | 132 (8) | no |
| Rear slam (2.3 m) | 57 - 15 = 42 f | 85 f | 2 | 208 (5) | yes |
| Inflate (2.3 m) | 38 - 15 = 23 f | 57 f | 2 | 37 | no |
| **Rush (13.5 m)** | **41 - 15 = 26 f** | 61 f | 2 | 104 (10) | yes, and it runs the lane to the lip |

1. **Dodges needed**: 1 to 2 (the Rush, and the Rear slam up close). **2. Window** for the Rush: 26 frames of warning after a human reaction (0.43 s); its 13 active frames are covered by a dodge begun in the 12 invulnerable frames only if begun at the last 0 to 12 frames of the windup: a timed dodge, and **the lane is drawn on the floor** (violet, then red) ending at the lip. 3. **Hits to kill** 11 (10 in its recoveries, 2 thrusts a window, so 5 to 6 windows). 4. **Safe windows**: 57 to 85 frames, 1 to 2 thrusts. 5. **Hits you can take**: **10 Rushes** (104 of 1000), 5 Rear slams, 11 Conjures, 9 Gores: the scripted Recruit who stood in the lane lost 290 (Rush and stone) before the animal went over; the asked 5 to 8 is met by the Rear slam and the Gore, not the Rush; no per-kind damage knob exists (`UnderfallHealthShare` scales health of all 33), so nothing was tuned. The danger is the lip and the water, not the count.
6. **Length**: one Rush at a fighter in the lane ends it (it goes over the west lip, swept, beaten about 80 frames after it leaves the floor; about 6 s from the Rush's start), dodged or not; a fighter who does not stand in the lane fights 11 hits in 5 to 6 windows: about 25 to 40 s. Scripted runs: a Recruit walked on, the animal woke, rushed and went over in all of them. Its home is (3, 558) (at x 4 the body is pushed off the lane and never rushes). **A fighter south of the rim is not charged off it**: a 0.35 m kerb of rock along the south rim (`shelf::ROCKS`) stops the lunge (a lower one, 0.30, does not; the seam's light needs it under 0.4), so the lip is the one way off (`a_fighter_south_of_the_rim_is_never_charged_off_it`). **The lip rule** (a lunge that connects stops at the lip) would make the dodge the only way over; not on the line yet.

## Row: kind 23 on the Underfall's lookout shelf (2027-01-02, first attempt; the animal is no longer this one: the far shore's, for reference)

The animal: 86 health; the Recruit's spear thrust is worth 10, so **9 hits** (no opening bonus or mitigation: only the first hunt's animal has them). Frames at 60 per second, reaction 15, dodge 26 of which 12 invulnerable (`hunt --example sheet`, `world::moves_of(23)`).

| Move | Warning, after reaction | Its recovery (safe window) | Thrusts that fit | Damage, of 1000 | Floors |
| --- | ---: | ---: | ---: | ---: | :---: |
| Conjure (stone, 6.5 m) | 46 - 15 = 31 f | 69 f | 2 | 66 (15 hits) | no |
| Tail trip | 20 - 15 = 5 f | 30 f | 1 | 33 | no |
| Shoulder | 16 - 15 = 1 f | 24 f | 0 | 39 | no |
| Spike spray (6.5 m) | 32 - 15 = 17 f | 48 f | 1 | 39 | no |
| **Rush (12 m drive)** | **30 - 15 = 15 f** | 45 f | 1 | 73 (13 hits) | yes, and it shoves 130 m/s along the lane |

1. **Dodges needed**: 1 to 2 (the Conjure, then the Rush). Scripted Champion fights on the far shore (`bredfight --kind 23`, 4 seeds, plan pilot): 8 s, 49 to 122 damage taken; `--by normal`: 2 of 4 won in 9 s, 2 not in 120 s.
2. **Window** for the Rush: 15 frames of warning after a human reaction, 0.25 s, tight: against 12 invulnerable dodge frames it is a timed dodge, and the **lane is drawn on the floor** (violet, then red) so the position can be planned, ending at the lip.
3. **Hits to kill** 9. 4. **Safe windows**: 45 to 69 frames, 1 to 2 thrusts. 5. **Hits you can take**: 13 Rushes or 15 Conjures of 1000: **more than the 5 to 8 asked for**; no per-kind damage knob exists (`UnderfallHealthShare` scales health of all 33), so it was not tuned. Being floored at the lip is the danger (the shove runs west).
6. **Length**: one Rush dodged ends it (67 frames from the Rush's start, any time it rushes); otherwise 9 hits in 1 to 2 windows each, about 15 to 25 s if every window is used. Not walked with a Recruit on the shelf.


## Rows: the crossing's five fights, after the threat change (2027-01-02)

The owner: "a few dodges and hits, the windows fairly tight ... short early on,
but punishing on each mistake." Armed Recruit (spear: 10 a thrust, 27 frames a
thrust); reaction 15 f; dodge 26 f of which 12 invulnerable. Measured in
[the exchange](../places/underfall-threat.md)
(the hunters now chase a walker at 2.5 times their pace, so the way out is a
dodge or a win, not distance). Per move: warning after reaction, the
invulnerable-dodge window (none when active > 12: leave the marked ground),
recovery and thrusts that fit, damage of 1000. Floors: 4, 7, 23 by their shove;
17 and 22 cannot (under 1.8 m).

| Kind | Move (start/active/recovery) | Warning | Dodge window | Safe window, thrusts | Damage (hits you take) | Floors |
| --- | --- | ---: | ---: | ---: | ---: | :---: |
| 4 ford | Rush 37/12/55 | 22 f | 1 f, lane marked | 55 f, 2 | 90 (11) | yes |
| | Stomp 33/11/49 | 18 f | 2 f, disc marked | 49 f, 1 | 122 (8) | yes |
| | Rear slam 53/17/79 | 38 f | none, disc marked | 79 f, 2 | 180 (5) | yes |
| | Bite 21/7/31 | 6 f | 6 f | 31 f, 1 | 73 (13) | no |
| 7 den | Rush 33/11/49 | 18 f | 2 f, lane marked | 49 f, 1 | 94 (10) | yes |
| | Belly flop 52/17/78 | 37 f | none, disc marked | 78 f, 2 | 206 (4) | yes |
| | Bite 19/6/28, Leg stab 21/7/31 | 4 to 6 f | 6 to 7 f | 28 to 31 f, 1 | 77 / 85 | no |
| 17 spitter | Spit 16/5/24 (now led) | 1 f | 8 f | 24 f, 0 | 20 (50) | no |
| | Tail trip 20/6/30 | 5 f | 7 f | 30 f, 1 | 17 | no |
| 22 swimmer | Conjure 46/15/69 | 31 f | none | 69 f, 2 | 44 (22) | no |
| | Rush 29/9/43 | 14 f | 4 f | 43 f, 1 | 49 (20) | no |
| 23 far shore | Conjure 46/15/69 | 31 f | none | 69 f, 2 | 66 (15) | no |
| | Rush 30/9?/45 | 15 f | 4 f, lane marked | 45 f, 1 | 73 (13) | yes |

Dodges needed (plan pilot, 8 seeds): ford 2 to 3 (Rush, Stomp, Rear slam), den 2
(Rush, flop), spitter 2 to 3 spits, swimmer 2, far shore 2. **Hits to kill**:
ford 10, den 11, spitter 5, swimmer 6, far shore 9. **Length** (win time): plan
pilot 8 to 9 s at the ford and den, 7 to 8 s spitter and swimmer, 18 s far
shore; normal 7 to 19 s; beginner 22 to 59 s, and the ford beginner wins 3 of 8.
Walking on without a dodge costs 899 of 1000 over the crossing.
