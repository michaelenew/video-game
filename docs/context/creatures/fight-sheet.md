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

## Row: the first hunt's animal against the armed Recruit (spear), committed values at a3297e6 and after

The animal: 285 health (0.3 of the teacher's); a blow outside its recovery takes 85%, inside 150%. The Recruit's spear: 10 worth a thrust, 10 + 3 + 14 = 27 frames a thrust, 3.4 m reach.

| Move | Warning, after reaction | Invulnerable-dodge window | Its recovery (safe window) | Thrusts that fit | Damage, of 1000 | Floors |
| --- | ---: | ---: | ---: | ---: | ---: | :---: |
| Charge | 66 - 15 = 51 f | none (active 51): leave the lane | 297 f | 11 | 350 (3 hits) | yes |
| Rear slam | 69 - 15 = 54 f | 4 f | 264 f | 9 | 231 (4) | yes |
| Tail sweep | 39 - 15 = 24 f | none (active 13): leave the wedge | 174 f | 6 | 136 (7) | no |
| Stomp | 42 - 15 = 27 f | 7 f | 162 f | 6 | 158 (6) | yes |
| Bite | 23 - 15 = 8 f | 6 f | 34 f | 1 | 94 (10) | no |
| Back kick | 23 - 15 = 8 f | 6 f | 34 f | 1 | 147 (6) | no |

1. **Dodges needed**: a winning fight takes at least 3 warned heavy moves dodged (3 recoveries of 6+ thrusts); the scripted winning fights met about 14 moves aimed at the fighter in 99 s.
3. **Hits needed**: 285 / 15 = **19 thrusts** in its recoveries, or 285 / 8.5 = **34** outside them (a thrust in a recovery is worth 1.8 of one outside).
4. The four heavy moves leave 6 to 11 thrusts each; the quick Bite and Back kick leave one.
5. The Recruit takes 3 Charges, 4 Rear slams, 6 Stomps or 7 tail sweeps (a floored fighter loses the fall's frames as well).
6. **Length if the windows are used**, taking a cycle of 5.2 s (warning, move, recovery, the step back) and 6 thrusts a window (after walking in): every thrust lands: about **17 s** (3.2 cycles); half: about **33 s**; a quarter: about **65 s**. The scripted Recruits land about half a thrust a recovery and win in **95-99 s**; a person who lands half of them wins in about 33 s, which is short of the 90 to 150 s asked for. At health 0.6 of the teacher's the expert script wins 6 of 6 in 208 s and the normal one 2 of 6; at 1.0, 363 s and 0 of 6. Do not resize on the scripts: the thrusts landed per recovery of a person decide it (asked of the Evidence lead's testers).
