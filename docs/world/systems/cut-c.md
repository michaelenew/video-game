# Systems cut C: A's frame, B's mend, and the numbers the walks asked for

Worker C, 2026-12-16. Brief: `brief-01-novice-and-looting.md`; the call it
builds: `decisions/0108_novice_and_looting_first_call.md`; the evidence:
`walks-01.md`. Start it: `start underfall novice-c`. A and B are untouched.

## The idea, in three lines

1. **Loot is equipment that changes your clicks** (A's frame): a spear or a
   maul *is* the left click; jerkin or mail turn a share of every hit. Taking
   into a full slot sets the old piece down where you stand, and says so --
   in `obs` before you take it (`(take: sets down your boiled jerkin)`), and
   in the reply after (`SET DOWN the boiled jerkin where you stand`).
2. **Healing is loot, and nothing lapses** (B's one good idea, without its
   clock): pots of drover's salve are carried (two at most), `use` mends 350,
   and they lie where a hurt Novice is -- one among the wreck, three down the
   ledges and the plain, the last 30 m from where the Brackenmaw fights.
3. **The bare Novice is slow, not weak, and a weapon lasts a fight.** Bare
   hands are the Champion's own Sword at its own damage, but the hands will
   send one swing a second; a weapon wears by blows *that land* (45 for the
   spear, 26 for the maul), not by swings, so a miss costs nothing.

## Findable without luck

Every blind walker found the wreck only by turning round. Now, in the world's
own terms and not a menu: the wake says *"A wheel creaks on a broken wagon
28 m behind you; what it threw lies about it -- armour, a spear, a maul, pots
of salve -- and more has rolled down the slope ahead."* and every `obs` for as
long as anything of the wreck is out of sight and the wagon is within 120 m
carries `wreck the caravan's wagon, a wheel creaking, d28 L130 @-4.0,2.0
(behind you: turn round): 5 things lie about it out of sight`. Anything of it
within 12 m is listed whichever way you face, with `(take)` when you are close
enough and what taking it would set down. 120 m is `Salvage: the wagon's creak carries
(m)`; it reaches from the spawn to the plain's edge.

## The wreck (`crates/play/src/loot_c.rs`, each place walked to with `goto`)

| Piece | Where (x,z; floor) | What it does |
| --- | --- | --- |
| boiled jerkin | -14,8 (the Lip, y45) | turns 25 % of every hit, 350 damage, then splits; no dodge cost |
| pot of salve | -16,12 (the Lip) | `use`: +350 hp, once |
| guard's spear | -2,-6 (the Lip) | lmb is the Spear: reach 3.4 m, 10/3/14, 45 landed blows, then the shaft splinters (says "cracked" at 5 left) |
| wheelwright's maul | 14,-14 (the Lip) | lmb is the Hammer: 20/4/26, three-hit string, 26 landed blows |
| mail coat | 30,-26 (the Lip) | turns 50 %, 600 damage, then gives; the next dodge is not ready for 90 frames |
| pot of salve | -6,57 (the ledge, y18) | as above |
| pot of salve | -4,84 (the plain) | as above |
| pot of salve | -30,104 (the plain, 30 m from the fight) | as above |

Carrying: one weapon, one armour, two pots. A pot is refused when the hands
are full (`use` one first); `use` is refused when you are missing less than
half of what a pot mends (the first walk spent a pot to mend 70).

## The numbers, and why (all are Oven knobs, family "Salvage", baked)

| Knob | Value | Why |
| --- | --- | --- |
| Bare hands, frames between swings | 60 | Walk 3 (A): "bare hands ... did nothing visible"; A's 40 % damage was 25 a swing, 0.4 % of 7000. Here a landed bare swing is the Sword's full 64 (about 127 on the Brackenmaw's soft places: 1.8 % of the bar, visible every time) but only one a second, so a bare Novice cannot stand in the openings and win. Walk 1 (B) won on the full-speed sword losing 340 hp; at one swing in an opening, not two or three, that is about twice the exposure -- more than a bare Novice has with no pot. |
| Spear, landed blows | 45 | A landed Spear blow is about 115 on the Brackenmaw; 45 is about 5000 of its 7000: a weapon is most of a fight, not 14 swings (walk 3: "after 5 swings"). |
| Maul, landed blows | 26 | Its blows are heavier (the string ends in a 140); about 4700 of 7000. |
| Jerkin | 25 %, 350 | 1400 of raw hits (about 10 Brackenmaw hits): the free armour, small effect. |
| Mail | 50 %, 600, dodge lock 90 f | 1200 raw (about 9 hits), a real effect at a real price: the dodge is the Novice's only defence (walk 2: "armour turned 75" at work, walk 3: dodge timing was the fun). 90 frames is A's, which both walkers read fine. |
| Salve | +350, carry 2 | 2.5 Brackenmaw hits a pot (walk 3 ended at 119/1000 "never healed"; walk 4 at 15 with the pot "far behind"). Two carried and four lying means a Novice can be mended twice mid-fight and re-stock on the way. |
| Reach 3 m, heard 120 m | | A's 3 m (the Lip is not an egg). |

**The measured evidence is the scripted hunter (`do auto`) through `play`,
sword-only because the Novice has no other button**, one run each, the same
spawn, from the plain (it is a mediocre fighter next to the Sonnet walker,
so read it for ordering, not for odds):

| Novice | Brackenmaw left | Novice |
| --- | --- | --- |
| bare, one swing a second | 3947 of 7000 (44 % dealt: 24 of 26 swings landed) | 92 of 1000 left at 252 s, having taken 908 (the 54-frame run died at 4.5 min with it at 3600) |
| bare, no rest (B's sword) | 3965 | died at 3.2 min |
| spear alone | 5543 | died |
| maul + jerkin | 5781 | died |
| mail alone | 2626 | died |
| spear + mail (+ 2 pots held, unused) | **dead at 3.9 min** | alive at 580; the spear gave out near the end (the last blow was bare-handed), the mail down to 180 of 600 |

So: bare is never helpless (it takes the creature to about half) and never
wins; a piece helps; the set -- the thing the wreck is *for* -- wins with a
pot or two to spare. Mail is the strongest single piece, which is the opposite
of A's walkers' read of the maul: if blind walks say the maul still does not
matter, raise `Salvage: maul blows` first, then give the string a longer reach
in the move table (not here).

## Movement is the Champion's, measured once (`play`, flat Lip, look 0)

The Novice is the Champion body with every button but the stick, jump, crouch,
dodge and the click taken off; nothing here changes how it moves except the
mail's dodge lock.

- walk **7.0 m/s**;
- held jump **4.0 m high**, about 54 frames in the air, **6.4 m long** running;
- dodge **3.7 m** over 27 frames (6 of them held walking, 21 dodging);

so the floor (walk, a 3.9 m held jump, one dash) is met.

## What is built, and where

- `sim::salvage` (new; float-free, no allocation, no I/O): `Carry` -- `press`
  (the Novice's buttons, the weapon's remap, the bare-hand rest, the mail
  lock), `landed_blow`, `soak`, `take`, `would_set_down`, `drink`.
- Twelve Oven knobs appended (`Salvage`), accessors in `tuning.rs`, baked.
- `Travel::MEND` / `Destination::Mend` (below) and `World::mended`.
- `play`: `start underfall novice-c`, `gear`, `take`, `use` (also `mend`),
  `kit`, `loot` and `wreck` lines in `obs`, `knob <id> <raw>` (try an Oven
  number before baking). `crates/play/src/loot_c.rs`.
- A's two faults: `obs` printed the class (`champion`) for a Novice -- it
  now says `novice` for every cut -- and `score` credited the maul's swings
  as "Hammer thrown" (it is the Champion's Hammer on the middle click) -- the
  table is relabelled for A and C (`bare-handed swing`, `guard's spear`,
  `wheelwright's maul`; `p1=novice`) and says what it is a table of.
- `tests/salvage.rs`: the kit, and the one word that reaches the world.

## The engineering question: how armour and the mend enter the simulation

Today A's armour, A's bare-hand damage and B's mend are applied by `play`
around `advance`: a tape does not reproduce, and the real game and netcode
would not see them. What C does:

**Built: the mend, as an input word. No World bytes, no layout change.**
`Travel::MEND` is the byte below the ready byte (0x1E), which no creature's
credit reaches (17 species, credits are bytes 8-24; a const assert holds the
gap, and `Travel::credit` now stops at it). `Destination::Mend` is read at the
top of `World::step` for every seat: the sender mends by `Salvage: a salve
heals`, capped at full, if standing. The pot is the sender's game's to spend
(the owner, 2026-10-19; as `Feed`). It is an arm in `travelled`'s match, one
in `step`, one function in `keep.rs`, one constant and one branch in
`input.rs` -- about 35 lines, nothing in `aim.rs`, `Terrain` or `World`'s
fields. The tape records it: a walk that fought, took a pot and mended is
"reproduced bit for bit" (checked). Versus never sends the word: the 51 pins
are unmoved.

**Built as pure input, too: the weapon and the bare-hand rest.** Both are
masks on the buttons the body is given (`Carry::press`), and the tape is what
the body was given, so they replay with no word at all. That is why bare hands
are slow rather than 40 % damage: A's 60 % taken back off the creature after
the frame was a second thing a tape could not replay.

**Not built: armour's soak.** A hit is turned where it lands, and the one place
enemy damage lands is `Player::wound` -- which already has a precedent for a
cut on the way in (`dual::through_the_ward`). Measured
(`cargo test --release -p sim --test world_bytes -- --nocapture`):

| | sum of fields | `World` |
| --- | --- | --- |
| today (and with C's mend) | 26,394 | **26,400** (cap 26,624) |
| plus one `soak: u8` in `Player`, read in `wound` (tried, then removed) | 26,394 | **26,400** |

A `u8` fits in the padding `Player` already has (720 B x 8 seats), so the
price is **0 bytes at this layout** -- but it is a field in `World`'s snapshot,
which this brief forbids, and padding is luck, not a budget: say 8 as the
worst case. The route would be two more words from the credit gap
(bytes 25-29 are free), `Don(kind)` sets the seat's `soak` and `Doff` clears
it; the game, which sees the health delta after a hit, works out what the
armour turned (`delta x s / (100 - s)`) and sends `Doff` when its worth is
spent. Both machines agree on the frame; neither has to agree what is worn,
only what share is turned. Things to decide before building it: a seat can
claim armour it does not have (the same trust as `Feed`); `wound` is the one
place, but `pack::hurt` and the creature's own damage paths have to be checked
to go through it; and the Bulwark's guard and the Dual mage's ward must stack
in an order someone chooses. The alternative that needs no bytes -- refunding
by a `Mend`-like word the frame after a hit, which `play` does today -- is
wrong exactly when it matters: it cannot undo a blow that killed. It is what
`play` still does, and it is why a tape of a Novice whose armour turned a hit
says DOES NOT REPRODUCE.

## What does not work

- **Armour** is still applied by `play` around the frame (above): a hurt
  mailed Novice's tape does not replay, and a blow that kills through the mail
  kills.
- Weapon wear and the wreck's table are `play`'s: the game would need the
  wear counted from the frame's hits (a `World::picked`-style event) and the
  wreck drawn; the picture lead has none of this yet.
- The numbers above are one hunter's runs, not blind walks: no human has
  played C. Round 2 is where they are tested. The knobs to try first, in
  order: maul blows, mail worth, bare-hand rest.
- `score`'s **landed** column undercounts spear blows by one frame: the
  replay table counts a blow only when the swing was already *active* the frame
  before, and a spear blow lands on the frame it becomes active (the hunt
  crate's, not changed here; C counts its own wear correctly).
- A `goto` still routes through the Brackenmaw (the rig's); the plain is a
  basin a plain jump does not leave (the Underfall's, and the Novice floor).

## Worker D (2026-12-16): armour is in the simulation now, as a word

**`Travel::worn(share, mend)` / `Destination::Worn`** (the byte below
`MEND`, 29; the share 1-100 in the high byte, `0x80` over it for a mend sent
in the same word). A Novice's game says it every frame the armour is on; the
world (`World::step_worn`, called from `advance_with`) turns that share of
every wound the seat takes that frame, so **a blow that would have killed is
cut before it lands**, which the old refund could not do. Nothing is kept:
no field, **0 `World` bytes (26,400 before and after), no layout change**.
How, with no field to carry it: the frame is run once on a copy with the
wearer given a frame's health to spare, the share of what that copy took is
added to the wearer, and the frame is run for real. Cost only on frames where
a seat says `Worn`; every other frame pays a loop over the words. `play` no
longer touches health: it sends the word, and wears the armour from what got
through (`Carry::wear`). `tests/salvage.rs`: the word, the share, the
lethal blow, and a tape of a walk where armour turned hits replaying bit for
bit. What the sim cannot do is refuse armour the sender does not hold (same
trust as `Feed`/`Mend`); see `bytes-plan-novice-kit.md`.
