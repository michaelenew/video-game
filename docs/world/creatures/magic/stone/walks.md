# Stone, round 2: the blind walks (2026-12-19)

The one question asked of each walk: **did the walker read the stone warning and find the
answer?** Asked of the plain `start underfall novice`, nothing staged, on head 03e5fcae
(the look spread and the stone attacks merged; `play` telling a bred move's windup and a stone
attack's floor, `crates/play/tests/stone_words.rs`).

## A first pair, stopped

The first two walks were stopped within minutes: `play` described a bred creature in any move
as only "in a move", with no windup count and nothing of the floor, so no text walker could
have read a stone warning however well the game drew it. Fixed (`observe.rs`, `bred_move`): a
bred move is now told as every creature's is (`WINDUP stamp 41/46f`), and a stone attack's
floor in words -- "the floor shivers in a ring 5 m across, its middle 2 m from you, you are on
it"; "a line churns along the floor from it, 4 m long, you are on the line"; "it holds a slab at
its chest; a mark on the floor 2 m from you". Then the walks were run again on that build.

## The pair

| Walk | Model | Length | Stone kinds met | Stone attacks seen |
|---|---|---|---|---|
| slot1-20261219T134218 | Sonnet | 36231 f | b26 (killed), b28 (fighting at the end) | **none** |
| slot2-20261219T134218 | Haiku | 37273 f | b23, b28 (both killed) | **none** |

Every bred move the walkers saw: Sonnet -- b14 inflate and spew, b17 rush and shoulder, b19
rush; Haiku -- b8 spit, b29 rush, rearslam, tailtrip. The stone kinds they met stood, walked or
bit, and died to a spear or a maul up close; b28 (the Underfall's one crack kind) stood still
until it was attacked and never cast.

**Answer: not answerable from these walks.** Neither walker was shown a stone warning, so
neither could read one. Both would go on; both name the Brackenmaw's windups as the best part
and the camera pitching down in melee as the worst (the Rig lead's, as in walks 7 and 8).

## Why: stone is rare in the brain, not missing from the world

`cargo run --release -p hunt --bin bredfight -- --kind 20,...,28 --novice` (the scripted hunter
in a Novice's seat, one fight each): five of the nine Underfall stone kinds began their stone
move unprompted (row 22 six times, the swarm row 27 fifteen, rows 21, 23, 24, 26 once or twice),
four never; every one was answered (in the way, reactable, did not land). Up close a stone
creature picks its bite, rush or curl; the conjure is one move of six or eight on the brain's
appetite, and a walker who closes to melee at once never sees it.

## What this asks of the next round (proposed, not done)

- Give the stone move the appetite its school implies: a stone creature should *open* with its
  stone attack at range, and come back to it when the fighter backs off -- the design's "fights
  from behind a raised stone" (section 2.1, behaviours). A brain weight, measured with
  `bredfight` (stone casts per fight, landed, answered).
- Then the same two walks again, the same one question.

## Round 3: the stone first, then the walks again (2026-12-19)

**The appetite** (`breed/brain.rs`, two knobs `stone.open_from` 0.4 and `stone.open_chance` 0.5, raised to 0.8 on 12-23 when the re-stocked table brought two stone kinds with a 6.5 m stone that rushed first):
a stone creature with its target past 0.4 of its stone's reach, and inside the reach and the
mark, reaches for the stone first at one in two (never twice running); and it **does not rush
from out past its stone** (design 2.1, "walks heavy"). The second half was the one that
mattered: most stone kinds' stones reach 4 m and their rush 12 m, so a creature rushed over the
ground its stone is thrown across, straight to its bite. The first half alone moved nothing.

`bredfight --novice`, rows 20-28, three seeds (`bredfight` now prints the opener):

| | opened with the stone | opened with a rush | opened with a bite / spit | never attacked | stone casts | landed |
|---|---|---|---|---|---|---|
| before | 3 of 27 (3 of 18 that attacked) | 12 | 3 | 9 | 87 | 0 |
| after | 9 of 27 (9 of 18) | 3 | 6 | 9 | 102 | 0 |

The nine that never attack are rows 20, 25 and 28: prey that flees or bolts with its herd,
whatever its school. `crates/hunt/tests/stone_opens.rs` holds a third (one seed: 3 of 6).

**The walks, first pass** (slot1/slot2-20261219T142532): both now met stone casts -- Haiku a
stamp from b23 ("STRIKING stamp -- the floor shivers in a ring 5 m across, its middle 1 m from
you, you are on it"), Sonnet two hurls from b21 -- **but only as the blow**: each windup began
inside a long `do attack`, and nothing woke the command, so the walker read the floor after it
was too late. The stamp's blow came as "from nowhere you can place". Fixed in `play`: a bred
creature's damaging windup wakes a command as every creature's does (`Kind::Windup`, by id and
attack and floor), the stamp's blow is named, and a hurl in flight is told as flying
(`tests/stone_words.rs`, `a_stone_windup_wakes_a_watch`). Walked again.

**The walks, second pass** (slot1/slot2-20261219T144201, the windup waking a command):

| Walk | Stone warnings shown | On it? | What the walker did | Hit? |
|---|---|---|---|---|
| Sonnet | b23 stamp, woke it 45 f ahead | no (middle 10 m off) | went on fighting b8 | no |
| Haiku | b23 stamp, 45 f ahead | **yes** ("you are on it") | already inside `raw w+d 90` (a raw command is not woken): carried off the ring | no |
| Haiku | b21 hurl, 45 f ahead | mark 1 m off | `do attack b21` -- walked into the lane | **yes, -21** |
| Haiku | b21 stamp, 45 f ahead | **yes** (middle 0 m) | already inside `raw w 200`: carried off | no |

**Answer: the warning now reaches the walker; neither walker showed that it read it.** Neither
transcript says a word about a ring, a line, a slab or a mark; the two stamps were escaped by
moves already under way, and the one hurl a walker answered by choice it walked into. The
warning in words is there 45 frames ahead; that a first-time player *acts* on it is not shown.
What the transcripts do show is that the walkers read every `WINDUP` as the Brackenmaw's (a
dodge), and a stone windup's answer is not a dodge but *where you stand* -- which the words say
("you are on it") and nothing yet teaches. That is the next question, not this round's.
