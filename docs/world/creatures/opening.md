# The opening's creatures: is the density what we intend?

2026-12-22, head 9b6c42f9. The question: blind walkers spend their ten minutes fighting between the caravan's wreck and the
lake. The Underfall is the intro (lead-brief: fall in, cross the pit, climb the fall, escape; the Novice can make that line;
`underfall-sections.md`: "the stops and fights lie between the wake end and the fall, and nothing invites wandering off").
Measured with `cargo run --release -p hunt --bin opening -- map | density | stand | walk` (a Novice, bare hands, no armour;
`walk` runs the main way holding forward and never swings or dodges). Nothing was re-baked; no sim code changed.

## What is there

- Wake 45 m (`bred_near`), rest 70 m, a chase leaves its home by at most 60 m and lasts 30 s (90 s ceiling); four awake at most.
- **33 Underfall kinds are homed. 16 of them are relicts**: the ecology run let them die out (`count` 0), the pool "has no way to
  remove a row" (`ecology.md` s.4), so they wake as full creatures. `lives` is read by nothing in the game.
- At the wreck (-37,88): 7 homes within 45 m (U02 ambusher, U01/U00/U28/U16 flock-prey, U06 scavenger, U03 ambusher), 15 within
  60 m, 32 within 120 m, of which 12 open hunters. Only U16 of the seven is a relict. Four are awake. Standing 60 s at the
  wreck (no Brackenmaw): **0 creatures begin a move, 0 damage**. The wreck is calm, as `ecology_place` (`WRECK_CLEAR`) meant.
- The ecology rule "hunters keep east of x 4" (the Brackenmaw holds the west bank) overflows: "a hunter past the east's dens takes any
  spot". Four relict hunters/guards sit 47-62 m west of the wreck (U08 -78,114; U29 -90,108; U23 -90,120; U21 -54,132) and the
  kept U32 (huge ambusher, 6.3 m, 242 per blow) at (-90,96). The route's east bank holds U14 (9 m, 290), U26, U17, U19 and relict U31,
  all 4-14 m from the main way.

## What the six walks did (slot1/slot2, 2026-12-19 13:42-14:49; `walk-report.py` plus the logs' event lines)

| walk | s within 60 m of wreck | fights started by walker / by creature | damage: bred / Brackenmaw | deaths | along the route |
| --- | --- | --- | --- | --- | --- |
| s1 13:42 | 183 (30%) | 7 / 3 | 365 / 1355 | 0 | apron at 267 s, then z 938 |
| s1 14:25 | 145 (24%) | 3 / 5 | 468 / 100 | 0 | apron at 149 s, z 848 |
| s1 14:42 | 104 (17%) | 2 / 4 | 474 / 53 | 0 | apron at 171 s, z 913 |
| s2 13:42 | 96 (15%) | 2 / 2 | 227 / 75 | 0 | apron at 221 s, z 948 |
| s2 14:25 | 111 (18%) | 2 / 4 | 864 / 511 | 0 | never past z 242 |
| s2 14:42 | 409 (68%) | 2 / 12 | 2522 / 671 | 1 (+2 put back) | never past z 192 |

Four of six made the line. **Of 48 fights, 30 were the creature's: 19 of those by relicts.** Creature-started fights come 24-52 s in, 24-60 m
from the wreck, on the west side (U08, U29, U23 in five of six walks). Bred damage: at least 2126 of 4920 (43%) is certainly relicts (U08,
U23, U21, U31, U11), up to 4394 (89%) if the ambiguous "six-legged, 6 m" (U29 relict or U32 kept) is U29. The Brackenmaw is a separate story
(1355 in one walk); this note is about bred creatures.

## Scripted: a Novice's minute and a Novice's walk

| | with the table as it is | relicts never wake (`--no-relicts`) |
| --- | --- | --- |
| stand 60 s at the wreck | untouched (with the Brackenmaw: dead at 21 s, all of it the Brackenmaw's) | untouched |
| stand 60 s at (-60,120), west of the lake shore | dead at 21 s (991 damage) | untouched |
| stand 60 s at (-90,150) | dead at 24 s (807) | untouched |
| stand 60 s at (-90,110), the west wall | dead at 12 s (985; U08, U29, U23, U32) | dead at 37 s (968; U32 alone) |
| stand 60 s at (42,100), the east bank on the main way | dead at 24 s (899; U14 711) | the same: all four are kept kinds |
| walk wake spot to the apron (86 s) | 921 of 1000 (one blow of U14, 79); 13 kinds woke, 4 began moves | the same hp; 8 woke |

A walker who keeps moving makes the line for 79 damage whatever the wake distance does (`--near 30`, `--near 60`: the same 79).
Standing still costs a Novice about 220 a 5 s on the east bank; the walkers' trouble is lingering, not passing.

## Does it match the intent?

Mostly. The wreck, the stair's foot and the line itself are an intro: nothing at the wreck comes at you, a runner meets one huge hunter
on the east bank, and the Novice survives it. What does **not** match is the west of the wreck: sixteen creatures the generator itself
says do not exist wake there as 400-1100 hp hunters and den guards, in the first 25-60 m a walker wanders (the loot is at the wreck, the
lake and the herd are beyond it), against the stated rule that hunters keep east. They are most of the creature-started fights and
at least 43% of the damage; they are why a walker dies to bred creatures where the line does not.

## Proposal (the lead decides; nothing is applied)

1. **Relicts do not wake.** In `Pool::tend`, skip a kind whose `ecology_baked::PLACED[k].lives` is false, as a const mask beside `slain`
   (not setting `slain` itself: that would make the pool "stirring" from frame 0 and move every pin). Measured with `slain` set from
   `--no-relicts`: the three west stands go from death at 12-24 s to untouched (-60,120; -90,150) or death at 37 s (-90,110, U32 alone);
   kinds woken on the run 13 to 8; creature-started fights in the walks 30 to about 11 (only kept kinds) and bred damage down 43-89%.
   Risks: `crates/play/tests/morph.rs` is timing-sensitive to what is awake by the hulk (U16 is a relict there); `tests/bred_world.rs`
   "the four nearest are awake" and any test naming a relict row (U08/U29...) need a check. The Wood has the same 21 relicts: scope to
   the Underfall first (`kinds_of`) if wanted.
2. **Leave `bred_near`, `bred_far` and the leash alone.** 45 to 30 m changes the run from 13 kinds woken to 11 and its damage not at all.
3. **U32 at (-90,96)** is the one west-wall killer left after (1): a rebake with its den east (or an ambusher that gives up sooner) is the
   next step, not now (no rebake asked).
4. The east bank (U14 4 m off the way) is the intro's danger to learn on: a runner pays 79, a stander dies in 24 s. No change proposed; if it
   is too much, the main way's detour round (42,84) in `stops::ways` is the lever, not the creature.

Tool: `crates/hunt/src/bin/opening.rs` (opt-in bin, no test). `hunts()` also marks browsers and filter feeders with Fear::Fight and no
scavenging (U05, U15, U24, U31, U32), so "open hunter" in the counts above is what attacks, not what eats meat.
