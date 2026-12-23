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

## Re-stocked (2026-12-22, branch `living`)

The proposal's first line is done, and the part of it that mattered more: **the Underfall's table no longer has a kind the
ecology lets die.** 33 kinds, 33 living, 0 relicts; the Wood is untouched (still 12 of 31, 19 relicts: held, as asked).

**Why 16 died.** Read off the old run (`ecology/tables.md`, the committed one): the search chose its 33 kinds from an archive by
cell, score and variety and never asked whether the place could feed them. Five were *crowded off their food* in the first
seasons (the carcass and the spill are small, and a tiny swarm scavenger takes them: U07, U08, U09, U27, U30), seven were *eaten
out by one huge charging hunter* (U14 takes anything up to its own length, 1542 hp: U04, U11, U16, U18, U23, U29, U31) and four by
the small hunting swarm and the medium ambusher beside it (U10, U12, U21, U22). The table had 13 scavengers on a carrion supply
that is one carcass and a trickle, and 13 hunting rows to 7 kinds that eat the ground, the spill or the water. It is not the
bodies and not a home rule: a different 33 lives.

**The rule** (`search::underfall_that_lives`, run inside `choose`, so `generate` and `tests/generate.rs` do it):
choose the table as before; run the ecology on it with no replacements; every kind that dies out is replaced, in its own row,
by a kind the web *as the survivors make it* would carry -- the mutants' own trial (`ecology::Web::admits`: holds above twice its
minimum and ends no kind that would have lived without it), but over 300 seasons rather than 120 (the first try, at 120, put in kinds that
ended others later and did not converge in 12 rounds; at 300 it converged in 3). Candidates come from the archive, then from
children of the search's own breeding (`Breeding::offspring`), under every cap the dozen is chosen under (plan, haunt, swarm,
armour, mode, size, feeding, near-copy distance); a wanted cell's dead kind is replaced from that cell's candidates, a magical
one from the same school (the same Kin if none), so the magic shares and the look spread of `tests/generate.rs` hold. Run again until
nobody dies (it took 3 rounds, 21 kinds put back). A kind no replacement can be found for leaves a row short; none did.
**Peaceful kinds count**: what the web carries is 13 scavengers, 11 hunters, 4 grazers, 3 browsers, 2 filter feeders (it was 13, 13, 1, 4, 2):
two hunters fewer, three grazers more. The rule does not favour prey; the web does, because a hunter needs something to eat.
The relict mask is there too (`world::RELICTS`, a const from `PLACED`, skipped by `Pool::tend`; empty now, no Pool bytes, no pin
moved): the rule for the day a re-bake lets one die.

**Rows.** 14 rows keep their index and genome (0-6, 14, 15, 19, 20, 24, 25, 30), among them the five wanted cells and the builder
(row 24, large/browse/charge, builds, lives, by the spiral). 19 are new, among them four of the old *living* ones (13, 17, 26, 28), which
the new web does not carry; the old U32 (huge browse) is row 31. The Wood's 31 rows are byte for byte what they were.

### Before and after (a Novice, bare hands; `opening`)

| | before (relicts wake) | after |
| --- | --- | --- |
| relict kinds, Underfall | 16 | **0** |
| `walk`, main way, within 40 m of the Novice | 8 living (101 bodies) + 4 relict (71) | **14 living (107 bodies)** + 0 |
| `walk --via-wreck` | 9 living (102) + 4 relict (71) | **15 living (164)** + 0 |
| `walk` damage to the apron | 79 (one blow of U14), 921 of 1000 | 155 (two blows of U32), 845 of 1000; via the wreck 41 |
| kinds that woke on the run / began a move within 20 m | 13 / 4 | 14 / 6 |
| homes within 45 / 60 / 120 m of the wreck | 7 / 15 / 32 (4 relicts in the 60) | 4 / 12 / 28 (all living) |
| stand 60 s at the wreck (no Brackenmaw) | untouched | untouched |
| stand at (-90,110), the west wall | dead at 12 s (985: U08, U29, U23, U32) | **untouched** |
| stand at (-60,120) | dead at 21 s (991) | alive, 436 of 1000 (564: U07, a den guard, 6 blows of 18 begun) |
| stand at (-90,150) | dead at 24 s (807) | **untouched** |
| stand at (42,100), the east bank | dead at 24 s (899, U14 711) | dead at 31 s (990: U32 558, U27 336, U19 96) |

`bredfight --novice` on the new hunters near the start (rows 2, 3, 9, 11, 13, 14, 17, 19, 23, 32), two seeds each: all won, the
Novice taking 0 to 52 damage (U14 52, U3 43, U17 20, U11 12); row 27, the tiny stone spitter at (36,90), is **unresolved after 120 s**
(it rolls into a ball; it took 256 off the Novice and lost 64).

**Does it match the sentence "at least as many living kinds and bodies within sight as the before's living plus relict"?**
Kinds: yes, 14 against 12 on the main way and 15 against 13 via the wreck. Bodies: via the wreck 164 against 173 (a swarm
short: 5 per cent); **the main way 107 against 172, short by 65, and the whole of it is one swarm**: the old relict at row 27 was
a swarm of tiny browsers (71 bodies at (78,84), 12 m from the way); the new table has four swarms too (the pool's cap: rows 0, 5,
8, 19) but the one that replaced it, row 8 (small scavengers, 57), dens at (-66,150), 83 m off the way, where the ecology's den rule
put it. The lever is the swarm's den (`ecology_place`), not the table, and it is not pulled here; the other
three swarms are where they were (U19, 94 bodies and a hunter, sits at the way).

### What got worse, said plainly

- **The east bank is more dangerous than it was**, not less: the living hunters have the east dens the relicts did not take.
  Row 32, huge/hunt/ranged (6 m, 248 a blow, 24 m reach), dens at (54,99), **1 m from the main way**; row 19, the hunting swarm
  (94), 2 m; rows 14 (huge, 8 m), 27 (the spitter, 11 m), 11, 9, 23, 17, 13 within 20 m. A runner who never swings paid 155 (was 79);
  a stander at (42,100) dies in 31 s (was 24). The old relict kinds were the west's problem; these are the east's. The intro's
  "learn on the east bank" rule stands, but its teacher is now two huge hunters and a swarm, not one. A fix is a den rule
  (no huge hunter within N m of a way) in `ecology_place`, or the way's detour at (42,84); neither is done here.
- The wreck has fewer homes round it (4 within 45 m, was 7): the hulk keeps who slept there (rows 0-3, kept) and nobody else
  dens within 50 m; the others of the old seven were rows 6, 16 and 28, and their replacements have other homes.
- The builder is unchanged (row 24, at (-98,349)); nothing else about it moved.

### Checks

`generate` and `ecology` write exactly what is committed: `tests/generate.rs::the_committed_table_is_what_the_search_writes` and
`tests/ecology.rs::the_committed_table_is_what_the_bin_writes` (both `#[ignore]`) pass. New: `the_underfall_has_no_relicts`.
Pins that moved by trait: `tests/stone.rs` (`wearing` takes a stone kind with legs, two metres long, that wears a hurl; the
world crack test takes the first spade-wearer whose line runs on its own floor, the first now dens by a ledge) and
`play/tests/stone_words.rs` (the first kind with the attack that `obs` lists). No assertion changed.
The Underfall's magic sheet (`magic/sheet_underfall.png`) is redrawn: 13 magical kinds of 33 as before (stone 9, light 2, dark 1, fire 1);
six stone bodies, the light hunter and the dark one are new; the stone now wears the spades three times (a crack, which the
Underfall had none of) as well as hurls and stamps, and the Wood's sheet is unchanged.

## Laid again on the real water (2026-12-23)

Engine's "the water reaches its banks" put three homes under the lake, (-48,144), (-42,132) and
(12,102), so `ecology` was run again on that ground. The 33 kinds are the same and all live; most
moved. `tests/bred_world.rs` excepts no home now. A Novice, bare hands, no Brackenmaw:

| | first (16 relicts) | re-stocked | on the real water |
|---|---|---|---|
| main way, within 40 m: living kinds (bodies) + relicts | 8 (101) + 4 (71) | 14 (107) | 13 (106) |
| via the wreck | 9 (102) + 4 (71) | 15 (164) | 14 (163) |
| walk to the apron, damage | 79 | 155 | **0** |
| the same, via the wreck | 79 | 62 | **0** |
| stand 60 s at the wreck | untouched | untouched | untouched |
| stand 60 s at (-90,110) | dead at 12 s | untouched | alive, 60 hp |
| stand 60 s at (-60,120) | dead at 21 s | alive, 436 hp | alive, 802 hp |
| stand 60 s at (-90,150) | dead at 24 s | untouched | alive, 210 hp |
| stand at (42,100), east bank | dead at 24 s | dead at 31 s | **dead at 14 s** |

Somebody who keeps moving is not touched; somebody who stops on the east bank dies sooner than ever.
That bank, and the main way's missing swarm (106 bodies against 172), are still open: both are den
rules in `ecology_place`, not taken here.
