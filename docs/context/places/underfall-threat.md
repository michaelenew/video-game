# The crossing forces a fight or a skill (2027-01-02)

Back to [the crossing comparison](underfall-exchange.md).

**BUILT, pictures of the floor marks not yet taken** (owner, 2027-01-02: "I am
not actually sure the first fight forces you to fight, but I think it should, or
at least require some skill to evade ... fights fairly short early on, but
punishing on each mistake"). Damage is never denied; danger is what comes back.
Tables below ran on base `3c28a32b8` plus this change (uncommitted when run),
armed Recruit with the wreck's spear, 8 seeds for `bredfight`, one walk for
`pass`. Every magnitude is an Oven knob (group "Bred creatures"):

| Knob | Now | What |
| --- | ---: | --- |
| `RoutePace` | 2.5 | the ford hunter (4), den guard (7), swimmer (22) and far shore (23) run 2.5 times their pace while a chase is on |
| `RouteLeash` | 90 m | their chase, and the guard's den leash, goes this far from the post (was 60 m / the body's den lengths) |
| `RouteMemory` | 600 f | they keep a quarry they cannot sense this long (was 150) |
| `RouteSlack` | 2 m | they wait to rush a walker until the lunge's end is this far inside its reach: a rush that would fall short is a chase |
| `RouteLead` | 100 % | the spitter (17) aims its shot at where a walker will be when the bolt reaches them |

Code: `breed/homes.rs` (`ROUTE`, `tells_on_the_floor`), `breed/brain.rs`
(`presses`, `leads`, `slack`, `led`), `breed/actor.rs` (`pace`, `hurrying`, set
from the record in `world::load`, so a rollback cannot see it), `breed/stone.rs`
(the lane and the disc), `world::told_on_the_floor`, and game side
`spoor.rs` / `beast.rs`. **Floor marks**: the Rush lane of all four, the ford
hunter's Stomp and Rear slam and the guard's Belly flop disc, violet through the
windup and red while out, the same language as the first hunt's animal
(`stone_cue` reads `blow_area` for the disc). Only type-checked on the game side.
The spit deals 20 (its kit); no damage knob was added, so "40 to 60 a hit"
is two or three hits, not one. Knockdown needed nothing: 4, 7 and 23 already
floor by their shove (`PASS_MOVES=1 underfall_exchange 0 pass` prints each
`FLOORED`: every Rush and the Stomp floored the walking Recruit); 17 and 22 are
under 1.8 m and wound without flooring.

**Walk past** (`underfall_exchange 0 pass`: all 62 waypoints, no attack, no
dodge), HP lost of 1000: before **347** (ford 225, den guard and spitter 208;
the fights lead's run on another line read 482); after **899**, alive
(ford 270 in three Rushes, den 314, swimmer and far shore the rest). Pace 2.0
gives 367, 2.25 661, 2.75 dead at waypoint 55, 3.0 827: the band is narrow, so
re-run `pass` after any change to the route's hunters or the walker's speed.

`bredfight --kind 4,7,17,22,23 --novice --repeats 8`, wins / mean win time /
mean HP lost. Plan = the perfect dodger (the "step" row), `--walks` never
dodges but walks aside:

| Kind | plan before | plan after | beginner before | beginner after | normal before | normal after | expert after |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 4 ford | 8/8 11 s 0 | 8/8 9 s 0 | 3/8 38 s | 3/8 41 s | 8/8 11 s 112 | 8/8 12 s 77 | 8/8 9 s 0 |
| 7 den | 8/8 10 s 0 | 8/8 8 s 0 | 8/8 47 s | 8/8 59 s | 8/8 12 s 43 | 8/8 12 s 59 | 8/8 9 s 0 |
| 17 spitter | 8/8 7 s 54 | 8/8 7 s 54 | 8/8 28 s | 8/8 36 s | 8/8 7 s 54 | 8/8 7 s 54 | 8/8 5 s 22 |
| 22 swimmer | 8/8 9 s 33 | 8/8 8 s 33 | 8/8 23 s | 8/8 22 s | 8/8 9 s 43 | 8/8 8 s 33 | 8/8 8 s 33 |
| 23 far shore | 8/8 10 s 115 | 8/8 18 s 121 | 6/8 37 s | 5/8 58 s | 8/8 12 s 135 | 8/8 19 s 110 | 8/8 16 s 76 |

Every "step" cost is under 150 (the dodge is a real way through). Scripted
policies (`SLAIN=` the earlier kinds dead so each fight is alone), lost HP:
ford rush 392, step 0, once 244, roll 0; spitter 91 / 77 / 60 / 0; den 394 /
600 / 188 / 188 (its `step` is the script circling into the flop: the same
script lost 964 with the knobs off, so it is the script, and the plan pilot's
0 is the fair reading); swimmer 33 / 0 / 0 / 0; far shore 48 in all four. All
win. Far shore and the den run a little long (18 to 19 s, 59 s beginner).

**Not done**: backing away 17.5 m (`4 back`) is still not hit in 4 to 10 s (the
hunter's rush falls short of a walker going backwards); the whole-crossing
walk is the measure of "harder to escape". `SLAIN=4,17 underfall_exchange 7
clear`-style starts, `PASS_TRACE`, `PASS_MOVES` and `PASS_WAIT` are in the
example for the next look. `tests/underfall_threat.rs` holds the floor tells
and a walker chased by the guard.
