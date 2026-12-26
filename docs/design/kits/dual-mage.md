---
status: built — her magic aimed at her since 2026-11-04 (exploration 0037); the ball autos, the hop and tap-or-hold kept from 2026-10-13; unplayed
decided: 2026-09-10
revised: 2026-10-12
formerly: Statera
sources: docs/archive/combat-design/statera-skills.md, docs/archive/combat-design/class-builds.md
depends: ../dual-mage.md
---

# Dual mage — kit

**Identity.** Melee mage containing two forces, one in each arm, and a bar for each. Power is
the bar she is carrying; what her body can do is the lower of the two; how fast she is losing
it is the gap between them.

Read [../dual-mage.md](../dual-mage.md) first — this kit implements that mechanic and is
meaningless without it.

> **Her spellbook, 2026-10-12 — built, unplayed.** The owner's brief after playing the
> 0010 kit: every ability an MMO spell, recast into melee range — cast to fight, cast to move,
> cast to defend — with dark and light told apart from each other and from the middle click,
> no push and pull, and the majors spectacle that grows along each bar. The design is
> [../exploration/0015_dual_mage_spellbook.md](../exploration/0015_dual_mage_spellbook.md);
> §"Her spellbook" below is what was built. **Everything after it — the 0010 spells, and the
> punches, the Lance and the Sweep before them — describes kits it replaced.** The two bars
> are unchanged.

> **Second pass, the same day — built, unplayed.** The owner kept `Q` and `E`, found the
> litanies weird, and asked for the old wing autos back, much bigger, with a Kalista hop after
> each. [../exploration/0016_dual_mage_controls.md](../exploration/0016_dual_mage_controls.md)
> is the design and the answer to "what is missing from the controls". §"Her hands" below is
> what was built; where it differs from §"Her spellbook", it wins.

## Her ability: the Twin lance

**Built, unplayed.** One press (the ability word: a dev's `0`, `X` in `SHOT_PRESS`), one big
effect. Gold gathers over her right shoulder and dark over her left, the two wind round each
other into one long lance, and one thrust goes through **everything on the line** up to the
first thing solid -- the floor, a wall, a planted shield -- striking each body once, hard, with
a long freeze. Fighters, creatures, small animals and bred creatures alike. It works in the air.

- **Aimed as her lance is**: `aim::Kind::Behind`, carried to its whole reach and cut at the
  first wall by `aim::twin_lance_path`. 30 m of reach, 0.6 m half-thickness.
- **Frames**: 30 of startup (locked where it was aimed on the press), the tip out to the end in
  `Twin lance, thrusts out to its end in` (3), the blow on the frame it gets there, 26 of
  recovery. A hit leaves her well ahead; a block can be punished.
- **150**, 44 frames of hitstun, 18 of freeze, shoved 7 m/s along the line.
- **It reads and moves neither bar**, costs nothing and is locked behind nothing: balance, cost
  and unlocking are for later.
- **The picture** (`game::twinlance`): two thin ribbons drawing themselves out over her
  shoulders and spiralling together; then a hard-edged spear, gold-white at the core with the
  dark wound round it; then it unravels backwards into the two strands and is gone in about
  half a second.

## The third play, 2026-11-08

From the owner after twenty minutes against the Ridgeback (a replay). Where this differs from the
sections below, this wins.

- **`Q` and `E`: she is gone on the press.** Each still needs its bar full and spends it, and is
  still aimed at her own feet; she dashes out the moment it is pressed -- the way she holds, or
  back from the way she faces -- at `Q and E, she dashes out on the press at` (18 m/s), rising at
  `Q and E, and rises at` (6), on the floor or in the air. The strike comes down on the spot she
  left as its startup ends (the Abyss 12 frames, Judgement 14), 4-5 m behind her. Judgement 200,
  the Abyss 8 a tick: 180 and 206 on a dummy, 459 as a pair, against 19 an auto.
- **The hop after an auto is a push.** `auto, hop speed` (12 m/s) the way she holds, kept if she
  was going faster that way, up to the hop's lift -- and the air keeps it, as it keeps a jump.
  Holding a direction, the recovery after the strike is `auto, recovery after a hop`.
- **The annihilation is a way out.** The same small blast at every bar, costing nothing (the grand
  one is gone); it throws her back from the way she faces, or the way she holds, mostly along
  (18 m/s) and a little up (9), and off anything she is riding. The clicks keep her in; this
  takes her out.
- **The storm leaps at 24 m/s** and is drawn as a flip over the last part of the leap.
- **She slips past bodies** through any move of her own and while untouchable (`dual::slips_past`):
  a creature does not stop her and fighters are not set apart from her. On her feet she slides
  along a creature's flank instead of stopping dead.
- **`E` counts while held**, as `Q` and the clicks do, so a press in a recovery comes out when she
  is free. `Q` on a creature's back is the same key as on the floor.

## The second play, 2026-11-06

From the owner after playing the 2026-11-04 kit. Where this differs from the section below, this
wins.

- **The storm leaps in and carries through.** On the floor she leaps to the crosshair's spot in an
  arc that lands there (7 m at most); in the air she goes `storm, in the air she goes this far`
  (7 m) straight toward the crosshair's point (`aim::skillshot_path`), up as well as along. Both
  at `storm, she dashes in and out at` (14 m/s, the lance's lunge, from 45), untouchable on the
  way. The lightning comes down where she arrives, and she carries on through: a jump the way
  she held, or the way she came, at `storm, carries through at` (14) and rising no faster than
  `storm, carries through rising at most` (8). She no longer dashes back.
- **The chain ride is a skillshot** (`aim::Kind::Skillshot`): toward the crosshair's point, up or
  sideways in the air, not down to the floor. `moves::flurry_line` is the path itself.
- **The chain stays out.** Its flight is 10 active frames (from 4), and on whoever it bound it
  stays out for `chain, stays out for` (60 frames, `Meter::chained`, `chain_out`): **a second
  tap of middle click is the yank** (`moves::dual::YANK`, Phase's row), which drags them to
  `chain, the yank drags them this far in front of her` (1.2 m) at `chain, a second tap yanks
  them at` (24 m/s). Drawn as rings turned a quarter each, dark and light, with a turning seal
  at its head; while it is out, from her hand to them.
- **The strikes start behind her and she hops as they pass.** The ball starts `orb, starts behind
  her` 2 m back (from 0.45), and the hop is on active frame `auto, she hops as it passes her`
  (1), inside the strike, not after it. Her clip is a goad and a sway (`anim::clips::dual::goad`),
  not a punch.
- **The bars are energy, not power.** Nothing reads a bar (`dual::depth_at` is one). A landed hit
  fills 20 (`meter, an auto moves`): five strikes fill a bar. **The storm and the lance cost a
  third of their own bar** (`a big hold spends of its bar`, 33) -- held without it, the click is
  the strike; **a major needs its bar full** (`a major needs its bar at`, 100) and spends it.
  Both full is still the grand annihilation. **The burn is back** past a third apart
  (`band`, 33): health only, never past one; no drift, no calm. Ascension stays dormant.
- **`Q` and `E` come down on her and she dashes out.** Their reach is nought, which the floor aim
  now reads as her own feet (`aim::grounded_path`), and on their first active frame she lunges
  clear as the lance does -- so she has to go in close, and the Abyss-then-Judgement explosion
  takes going in twice. Toned down and longer: the Abyss 5 a tick and 30 to collapse, lasting
  150 frames (from 90); Judgement 100 (from 132), its field 180 (from 100).

## Her hands, 2026-11-04 — her magic is aimed at her

**Built 2026-11-04, unplayed.** The design and the reasoning are
[../exploration/0037_dual_mage_the_razor_edge.md](../exploration/0037_dual_mage_the_razor_edge.md).
The two beings are trying to kill her. Everything they throw comes **from behind her, through
where she stands, at what she is looking at** (`aim::Kind::Behind`, `aim::behind`: `behind, the
beings strike from this far back` 2.5 m behind her middle, `behind, and this high` 0.8 m
over it, and `behind, and this far to the side` 0.7 m over the shoulder of the being whose force
it is -- light her right, dark her left, both dead behind -- so the line narrowly misses her), and the press is her intent to dodge: the
move carries the escape, and the keys choose where it goes. **Movement is hers at every bar;
power is behind the bars.**

| Input | Tapped | Held (`channel`, 10 frames) | Her escape |
| --- | --- | --- | --- |
| Left click | **Dark strike** (the ball, `Shape::Orb`), and the hop | **The storm** (rebuilt the same day, from play): she dashes to the crosshair's spot, 10 m at most (`aim::Kind::Grounded`, `aim::flurry_dash_to`), at `storm, she dashes in and out at` (45 m/s), untouchable on the way in; the lightning aimed at her comes down there as she arrives -- on the body nearest it and on to the next (`aim::chain_next`), 48 -- and she dashes out | The hop the way she holds; the storm's dash out, `storm, out the way she holds this far` (6 m) the way she holds, or back where she came from |
| Right click | **Light strike**, and the hop | **The lance**: a beam from behind her through where she stood to the crosshair, 16 m, 40 | The hop; the lance, a lunge clear at `lance, she lunges clear at` (14 m/s) the way she holds, or back from what she aimed at, rising at `lance, and rises at` (9) |
| Middle click | **The chain**: both forces linked, from behind her down the crosshair's line, 12 m, 18, and it **binds** the first body (the Grasp's root) | **The chain ride** (the Flurry dash, kept): she catches its tail and runs the line, untouchable; a jump at the end keeps the run | A spot dodge; the ride is the escape |
| Left + right together | **Annihilation**: both beings lunge at her, she springs clear, and they meet where she stood -- a burst of 3.5 m at her feet, 45, worth her lower bar, that never touches her | -- | **The spring**: up at `annihilation, the spring rises` (20 m/s) and the way she holds at `the spring carries her` (10); each in one airtime worth `each spring after is worth` (0.6) of the last, **a hit she lands gives one back**, landing gives them all back (`dual::spring`, `dual::landed_a_hit`) |
| `Q` / `E` | **Abyss** / **Judgement**, unchanged -- each spends the whole of its bar | -- | -- |

**The bars build to her finishers** (the same day, after the first play; see
[../dual-mage.md](../dual-mage.md) at the top): a landed hit fills a bar, the lance spends 20 of
her light and the storm 20 of her dark, `Q`/`E` spend theirs, both full makes the next annihilation the grand one (twice as
wide, three and a half times the worth, both bars spent), nothing burns her, and only the majors
read a bar. **A landed strike primes the next hold** for 40 frames: thrown then, the storm or the
lance keeps a quarter of its wind-up -- the strike is the way into the big spells. The strikes
are 19 now.

**The chord** (`state::dual_move`): both clicks on one frame, or the other click while the first
is still deciding its hold (`step_channel`), is the annihilation. **Both forces are goaded
alike** by it, the chain and the ride, by an auto's push, so they never widen the gap.

**Four directions, one owner each**: round (the hop), up (the spring), along (the lance's lunge,
the chain ride), down (the ride aimed at the floor below), and the strike's own hang holds her
in the air as before. Each draws on a budget of its own, so the order is free.

**Gone**: the blink, the second jump, the slow fall and the float (the tiers grant nothing now
-- see [../dual-mage.md](../dual-mage.md) §"The tiers"); Phase, Binary, the Shadowstep; the
takeoffs (the Veil, the Equinox and Sanctuary are in the table with no button); the Devour and
the Smite on `F` and `R`; the curse and the purge on her clicks (the Grasp, the Veil and the
Devour, with no button, keep their stacks, and the Abyss its own); the cloud and the disk over
her head as the sources of her holds -- the storm's cloud is over the point that follows her,
and the sun-disk gathers behind her. Ascension is a wave she stays ahead of:
[../dual-mage.md](../dual-mage.md) §"Ascension".

**Numbers that moved**: the autos 14 → 17 (the curse's ticks were a third of what they dealt;
B1 and B2). Rows retuned in place, not renumbered (`moves::dual`): Binary's row is the chain,
the Shadowstep's the annihilation, Chain lightning's the storm, the Disk ray's the lance.

`tests/dual_spells.rs` holds the lance from behind, the lunge, the chord both ways, the
spring's falloff and its refund, movement at every bar, the chain's bind and the storm;
`tests/dual_mage.rs` the wave, the unbidden strike and its miss, and B8 on the holds.

## Her hands — built 2026-10-12 and 2026-10-13 (second pass, three rounds) — replaced 2026-11-04

> Kept as the record of what it replaced: the autos, the hop, tap-or-hold and the Flurry dash
> below are still hers; the Disk ray, Chain lightning, Phase, Binary, the takeoffs and `F`/`R`
> are not.

| Input | Tapped | Held (a sixth of a second) |
| --- | --- | --- |
| Left click | **Dark ball**, and a hop the way she holds. Lays a curse stack | **Chain lightning** |
| Right click | **Light ball**, and a hop. Purges | **the Disk ray** |
| Middle click | **Binary** on the floor, **Phase** in the air | **the Flurry dash** |
| `space` + click | **Veil** / **Equinox** / **Sanctuary**, as in §"Her spellbook" | — |
| `F` key | **Devour** | — |
| `R` key | **Smite** | — |
| `Q` / `E` | **Abyss** / **Judgement** — each spends the whole of its bar | — |

The Grasping shade, the Halo, the Shadowstep and the Descent are in the table with no button.
**Everything on the mouse fills, `F` and `R` vent, majors spend**: see
[../dual-mage.md](../dual-mage.md) §"Two bars".

**A click is a tap or a hold, never both** (2026-10-13, from the owner). The press opens a hold
that is neither move yet (`moves::Charge::TapOrHold`): nothing is drawn, her body is free
(`view::play::undecided`), and no bar moves. Let go before it is full -- `channel`, 10 frames,
for all three -- and the tap comes out on that frame; hold it full and the spell does, and the
tap never began. **A full hold is a commitment, not a charge**: the spell plays through whether
the button stays down or not, and what it is worth is her bar, never how long it was held --
the MMO cast, as the owner put it -- and quick, a platform fighter's committed move: from the
press, the first blow of the flurry lands in 15 frames (it was 23 until the owner asked for
the holds quicker). The bolt lands in 26 and the blast in 30: the owner's next round
(2026-10-13) kept where they *start* -- the cloud and the disk appear at the same moment --
and doubled their wind-ups and tripled their active windows, because these are the big
spells and the hit is something to watch.

**The autos are a ball** (`Shape::Orb`, `moves::orb_at`), since the owner's third round, when
the wing -- a section of a ring swept round her, however its numbers were set -- was taken out
whole. The ball starts `orb, starts out from the shoulder` (0.25 m) outside the punching
shoulder and `orb, starts behind her` (0.45 m) behind her, flies mostly forward -- bowing out
`orb, bows out on its way` (0.25 m) further about a third of the way along, then coming back in
-- and finishes dead in front of her chest at the reach, 6 m: the **sweet spot**, the last active
frame, a bubble of `orb, sweet spot radius` (1 m) worth ×`orb, sweet spot damage` (1.5).
The offsets and the 0.6 m ball are what let it meet a knee-high gnat straight ahead at one to
three metres (`tests/critters.rs`): at 0.35 m out, a 0.35 m bow and a 0.4 m ball it passed
beside one, where a fighter, wider, was caught. Standing, the whole flight drops by the swing's
stoop for a short body under the crosshair (`moves::orb_line`). Each
frame before that its volume is the stretch of the flight it covered, 0.6 m thick, and the
flight before the sweet spot stops two steps short of the end, so full reach is met by the sweet
spot and nothing else. Forward is the swing's line: level through the dead zone standing,
rising with a look up, the look exactly in the air. It leaves a trail along the flight, drawn
from the same function. 5/6/10 frames, 14 damage; a fighter is hit from a metre to seven
metres dead ahead.

**The hop** (`state::hop_after_the_auto`, `aim::hop_to`). On the ball's last frame, with a
direction held, she is carried `auto, hop` (3 m) that way at `auto, hop speed` (22 m/s), and
the carry plus `auto, recovery after a hop` (4 frames) *is* the recovery. It stops a body short
of a wall, of land too steep to stand on, or of ground above her feet, and rises
`auto, hop lifts` (0.3 m) plus up to `auto, hop lifts at full` (1.2 m) by her lower bar
(`dual::hop_lift`), less under a ceiling. **In the air the first hop is a jump**: it rises
`auto, the air hop rises` (2 m) more, once an airtime (`Mechanic::Meter::hopped`, back on
landing) and every time while ascending. Holding nothing, there is no hop and the auto keeps
its whole recovery.

### The long holds — built 2026-10-12

Each fills `meter, a long hold fills` (10) of its bar -- both bars, for the Flurry dash -- since
the owner's third round (they vented 20 the day before). What is coming is drawn over her through
the spell's own wind-up, never before it is decided: the storm cloud gathering, the disk
opening, the two forces wound round her hands.

- **Chain lightning** (dark). A storm cloud over her head (`aim::overhead`,
  `overhead height` 6 m -- 4.5 until the owner found it sitting near the crosshair, hiding
  the bolts -- and some 6 m across, dark wispy smoke rather than a ring of beads; 8 m for a
  day, until the owner asked for it a little smaller) through
  16 frames; then black lightning onto the body nearest the
  crosshair's line -- the line from the cloud to the crosshair's point, since a body is not on the crosshair's ray and the point is the floor behind it (2026-10-14: measured from the point alone, it never reached the Ridgeback) -- within `chain lightning, finds a body this near the crosshair` (4 m) --
  and from it to the nearest body it has not struck within `leaps to a body this near` (6 m),
  `bodies it strikes` (4) at most, with nothing solid between (`aim::chain_next`). Each link is
  a burst where it lands, `strike radius` 0.9 m, 22 damage at power one, and a curse stack.
  Fighters are struck in versus only; in a hunt they are her party. With nobody there it
  strikes the crosshair's point. The bolts are black with a white edge, re-struck every
  other frame, and stand for the 6 active frames past the strike. 16/6/16.
- **The Disk ray** (light). A sun-disk opens over her head through 20 frames -- a flat
  plate of light 2.7 m across, two rings round it and beads turning round the rim (twice
  the breadth it was on 2026-10-13, then a fifth smaller the day after) -- standing upright and facing the way she faces; then a
  blast from it to the point the crosshair is on -- a new line of effect,
  `aim::Kind::Overhead`, the skillshot's target from the disk rather than her hand -- for 18
  frames, 0.6 m wide, 40 damage once and 34 frames of hitstun (26 before the longer beam left her minus on hit), purging what it passes through. Reach 16 m. 20/18/16.
- **The Flurry dash** (twilight; rebuilt 2026-10-13). Her autos cascading forward one into
  the next (`Shape::Cascade`): five blows, one every 3 frames, each a 1.4 m-wide stretch of
  the line from where she stood to the spot the crosshair put it on (`aim::Kind::Grounded`,
  10.5 m), so a body is hit by the blows that pass over it (`moves::flurry_blow`,
  `moves::flurry_line`). The last strikes a disk as tall across as she is, which stands for
  `flurry dash, the disk stands` (8 frames); then she runs to it (`state::dash_down_the_flurry`,
  `aim::flurry_dash_to`: straight there, up or down, stopped short of anything solid) at
  `flurry dash, speed` (50 m/s, from 30), untouchable for the length of it and through whoever
  is on the line, and breaks it -- a burst the size of the disk, which hurts what is in it.
  **A jump in the run's last `flurry dash, a jump this near the end` (6) frames keeps the run**
  (`bank_the_flurry_jump`, the Reaver's dash jump): thrown on arrival with `the jump keeps`
  (0.8) of its speed, for crossing the valley. Drawn, each blow leaves a streak along its bow
  that stands through the dash, the oldest faintest, and she runs through them as they fade
  (2026-10-20: they were balls that scattered off her; the streaks are `game::swing`'s trails,
  which fade rather than scatter). 5/23/8.

**Phase and the Equinox rise and carry** (from the owner: the middle click's jump attacks are
her mobility, and the balanced ones). Phase leaves her moving `phase, keeps this speed` (9 m/s)
along the blink, rising at `phase, rises` (6 m/s) at the least; the Equinox now blinks along the
crosshair as she leaves the floor (its reach is Phase's, 6 m) and carries the same way, on top
of its jump as high as her lower bar is full.

## Her spellbook — built 2026-10-12

**The click is what a spell is cast on, and the row is the verb.**

| | Left: dark — on them | Middle: twilight — on herself | Right: light — on the ground |
| --- | --- | --- | --- |
| **On foot — fight** | Litany of night: **Umbral lash › Grasping shade › Devour** | **Binary** | Litany of dawn: **Radiant palm › Halo › Smite** |
| **In the air — move** | **Shadowstep** | **Phase** | **Descent** |
| **Leaving the floor — defend** (space + click) | **Veil** | **Equinox** | **Sanctuary** |

`Q` is the **Abyss** and `E` is **Judgement**, on the floor and in the air. The buttons are
named once in `sim::moves::dual::keys`; the dispatch is `state::dual_move`, on the shared
takeoff window (`Player::rise`). In the air space is still her second jump and her wing beat,
so her takeoffs are from the floor only.

**The litanies** (`moves::dual::NIGHT`, `DAWN`; `dual::litany_link`). The bare left and right
clicks are strings of three spells: a press inside `litany, window` (24 frames) of the last
link ending throws the next link, and otherwise the first. It advances on the press, landed or
not, so the third link is a commitment you can whiff.

**The curse** (`Player::curse`/`curse_clock`, `Monster::curse`/`curse_clock`; `dual::lay_curse`).
Every dark spell that lands lays stacks of her curse — the lash, the Grasp, the Shadowstep's
arrival and the Veil's puff one, the Devour two, the Abyss one every half second — up to
`curse, most stacks` (5). One clock: a stack resets it to `curse, one fades every` (1.5 s), and
when it runs out one stack goes. Every half second each stack ticks for `curse, tick per stack`
(2) times her Dark power, a tenth of it drained to her. Drawn as dark motes circling the body,
one per stack.

**The purge** (`dual::purge_damage`). A light spell that lands on a curse sets every stack off
at once: `purge, damage per stack` (9) × *n*(1 + `purge, extra per stack` (0.3) × *n*), times
the light spell's power — 11, 28, 51, 79 and 112 at power one, 157 for five from a full Light
bar. Three stacks or more (`purge, staggers from`) stagger a fighter for `purge, staggers for`.
A creature takes the damage and no stagger.

**Sigils** (`EffectKind::Sigil`; `World::write_sigil`). The Smite, the Descent, Sanctuary and
Judgement's field write consecrated ground for `sigil, lasts` (4 s), `sigils, at once` (two)
of hers at a time. Standing in her own she is **warded**: every wound is cut by `sigil, wards
her by` (33%; `dual::through_the_ward`, in `Player::wound`). Anybody else standing in one burns
for `sigil, burns` on the tick.

The moves, each in a line:

- **Umbral lash**: a flat swing of shadow off the left hand, 3.5 m. One stack.
- **Grasping shade**: hands out of the floor at the crosshair's point, 5 m; a **root**
  (`root, lasts` 30 frames at `root, speed while rooted` 0.1) and one stack.
- **Devour**: a maw where she points, 5 m, snapping shut on the active frames. Two stacks, 15%
  drained.
- **Radiant palm**: a burst of light at arm's length. Purges.
- **Halo**: a ring all round her, 3.4 m. Purges.
- **Smite**: a column from the sky where she points, 6 m, telegraphed by a ring on the floor
  over its 16-frame startup; lifts (launch 12), purges, writes a sigil.
- **Binary** (`EffectKind::Stars`): twin stars round her at `binary, orbit radius` for
  `binary, orbits for` (4 s); each strikes a body once every `binary, strikes a body every`
  for `binary, damage a strike` — the dark curses, the light purges. One pair; a second
  renews it.
- **Shadowstep** (`aim::shadowstep_to`): behind the first body on the line, 8 m, or 14 m
  (`shadowstep, reaches a cursed body`) for a cursed one, arriving in a burst that curses; a
  body refunds the airdodge and catches her fall. With nobody, `shadowstep, without a body`
  (5 m), once a trip.
- **Phase**: as built, a 6 m blink with a flash where she left; spends the airdodge.
- **Descent**: the Plunge's dive (`aim::plunge_dir`, its cone) at `descent, dives at`; the
  landing is a ring of light round her that purges, and a sigil under her.
- **Veil**: a jump (`self_lift` 13) untouchable for `veil, untouchable for` (18 frames,
  `Player::untouchable`), cursing whoever was beside her.
- **Equinox**: both bars by an auto's push, then `equinox, levels by` (12, never more than
  half the gap) from the higher to the lower, and the level jump as before.
- **Sanctuary**: a sigil at her feet (`sanctuary, sigil radius`), a pulse through it that
  purges, and a hop.
- **Abyss** (`EffectKind::Abyss`): a black sun at the crosshair's floor for `abyss, lasts`
  (1.5 s): pins, ticks (10% drained), curses every `abyss, curses every`, and collapses in
  `abyss, collapse damage`. 24 frames of startup, telegraphed.
- **Judgement**: the middle column is the move's own blow; `dual::judgement_columns` more
  come down round it (one from empty Light, five from full, `judgement, columns stand apart`
  2.5 m, grown on the majors' curve so they stay five pillars), every one purging; its field
  is the great sigil. 32 frames of startup, telegraphed.
  Between fighters, since 2026-10-21, its strike shoves somebody out of its own field a little
  sooner (knockback starts at 1.5x the table, [stun.md](../stun.md)): from an empty bar it
  takes 76 of 1000 where it took 80, and its floor in `tests/dual_mage.rs` is 7% rather than 8%.

**The majors grow along a steeper curve** (`dual::major_size`: `majors, size at empty` 0.4 to
`majors, size at full` 1.6, against the depth curve's 0.6 to 1.4), and Judgement's columns
count up with Light. Range and frames never scale.

**Apotheosis.** The frame she ascends (`World::apotheosis`), a nova of both forces
(`EffectKind::Burst`, slot `effects::APOTHEOSIS`) bursts round her: `apotheosis, damage` to
everybody in `apotheosis, reaches` (5 m), and every curse in it purged at the top of the curve.

**Drawn**: the curse's motes (`game::curse_spot`), the stars with tails, the black sun hanging
over its ground with motes spiralling in, sigils as turning rings of light, Judgement's columns,
Apotheosis bursting out, and her own spells off her body with their telegraphs
(`game::spell_piece`). **Not done yet:** her fifteen moves play her six old clips (DUAL-12).

`tests/dual_spells.rs` holds one test per move, the litanies, the curse, the purge, the sigils,
the stars, the majors' growth and Apotheosis; `tests/dual_mage.rs` the benchmarks, B9 new.

## Every move a spell — built 2026-10-09, replaced 2026-10-12

| | Left: dark (the hex) | Middle: twilight | Right: light (the strike) |
| --- | --- | --- | --- |
| **On foot** | Shade bolt | Binary | Sunray |
| **In the air** | Reel | Phase | Flare |
| **Leaving the floor** (space + click) | Nightfall | Equinox | Dawn |

`Q` is the **Abyss** (dark major) and `E` is **Judgement** (light major), on the floor and in
the air. The buttons are named once in `sim::moves::dual::keys`; the dispatch is
`state::dual_move`, on the shared takeoff window (`Player::rise`). In the air space is still her
second jump and her wing beat, so her takeoffs are from the floor only.

**Three genres.** Dark travels and lingers — bolts in flight, wells that stay, drains; light
happens now — rays, bursts, columns; twilight is both at once, powered by her **lower** bar and
goading **both**. That is also how an opponent reads her: dark you dodge, light you block.

**The hex** (`dual::hexed`, `Player::hex`/`hex_left`, `Monster::hex`/`hex_left`). Every dark
spell that lands hexes the body Umbra, every light one Radiance — one hex at a time, fading after
`Hex, lasts` (3 s). The same force refreshes it; the other force **sets it off**:

- **Shatter** — light on Umbra: `Shatter, damage` (40, by power) and a `Shatter, staggers for`
  (14 frames) stagger on a fighter.
- **Wither** — dark on Radiance: `Wither, damage` (30, by power), all of it drained back to her,
  and a slow to `Wither, slows to` (0.7).
- **Binary on a clean body sets off both at half**, and leaves no hex.

A creature is hexed and reacts like a fighter, without the stagger (its flinch is its own). The
hex is drawn as an orb over the body's head in the force's colour, shrinking as it fades.

The moves, each in a line:

- **Shade bolt** (`EffectKind::ShadeBolt`): a dark dart from her left hand along the crosshair,
  in flight for `Shade bolt, flies for` across its 9 m reach, spent on the first body.
- **Sunray** (`EffectKind::Sunray`): instant, from her right hand to the first body, wall or
  floor on the crosshair's line, 7 m; the line is drawn for `Ray and flare, seen for`.
- **Binary** (`EffectKind::Binary`): two orbs wound round each other in flight, 12 m.
- **Reel**: the Shade bolt, and on a body it hauls her to them at `Reel, pulls her at`.
- **Flare** (`EffectKind::Flare`): a burst where her aim first meets a body, a wall or the
  floor within 3.5 m — and if it met one, she is kicked back along the line at
  `Flare, kicks her` (aimed down, a lift). The kick ends the aerial hang.
- **Phase**: a blink along the crosshair for 6 m, stopped a body short of a wall
  (`aim::phase_to`), with a Flare-sized flash where she left. It spends the airdodge, so once a
  trip.
- **Nightfall**: a jump (`self_lift`) and a small Abyss where she left the floor.
- **Dawn**: an upright sweep of light rising with her (`self_lift`), launching whoever it
  catches.
- **Equinox**: a jump whose lift adds `Equinox, lift at both full` times her lower bar.
- **Abyss** (`EffectKind::Abyss`): a well where the crosshair meets the floor, for
  `Abyss, lasts` (1 s): it drags bodies toward its middle at `Abyss, drags at`, ticks,
  drains back to her (the row's leech) and hexes Umbra.
- **Judgement**: as built — and its strike now hexes Radiance and shatters Umbra.

**What went:** the pull and the shove, the steps on the autos and the wing-shaped blades, the
two-form Lance and the tether, and the Sweep. Their machinery (`Shape::Wing`,
`EffectKind::LanceBurst`, `EffectKind::Tether`) is still in the simulation, unused by any move.
**Not done yet:** her new moves play the six clips she had (the left-handed casts for dark, the
right-handed for light, the Lance and Sweep clips for the rest); clips of their own are the next
step. `tests/dual_spells.rs` holds one test per move and per reaction.

## Mechanic — two bars, and the hill between them — rebuilt 2026-09-23

**The six moves below did not change.** What changed is what they steer.

- **Left click goads Dark and right click goads Light — and only the autos have a side.** Every
  other input feeds whichever force she is already carrying. Middle click and the keys have no
  side, which is why Lance lives on middle click.
- **Three tiers of push:** an auto goads a bar 5, a cast 9, and the finisher 20. The last is
  what makes casting Judgement from high a question about what the other bar does next.
- **The hill.** Inside a band of 16 nothing moves on its own. Outside it the higher bar rises,
  the lower falls and she burns, faster the wider the gap. Nothing else moves them on their own
  (the calm, which let both fall toward empty, was taken out on 2026-10-14).
- **Power is the bar she is carrying**, continuously: a cast reads the carried bar, an auto its
  own. Empty is thin and full is the most she can hold.
- **The tiers read the lower bar.** At half the dodge is a blink; at three quarters she has a
  second jump and a slower fall; both full is wings. So the climb is alternating hands — dark
  auto, dark Lance, light auto, light Sweep — which uses this kit in both forms.
- **Coming back:** the far-side auto, and it is urgent now, because the low bar is falling
  while she waits. An auto alone only holds a runaway; the far-side *cast* wins it.

**Ascension has no input.** It triggers when both bars are goaded to the top together, and the
drift never delivers it. See [../dual-mage.md](../dual-mage.md).

### How the tiers read

| The lower bar | Reads as | On her back |
| --- | --- | --- |
| Below half | The dodge is a dodge; space in the air does nothing | Nothing on that side |
| Half | The dodge blinks: she is where it would have ended, on its first frame, and stands through the tail | The great wing of that side is there |
| Three quarters | Space in the air jumps once more, and she falls slower | The lower wing, under the great one |
| Both full | Every press of space is a wing beat; no dodge | All six: the small one floating between the great wing and the lower one fills each side |

The wings are the two bars, three a side, dark on the left and light on the right, and each
one is there or is not — a bar is read as a count, not a length, and **a wing is a tier**: a
side's wings arrive at the same three marks the HUD ticks on that side of the track, so the
thing on her back and the thing her body can do change on the same frame. (The tiers read the
lower bar, so what she *holds* is the side with fewer wings.) The great wing rises from the
shoulder blade, the middle-sized one hangs below it, and the smallest floats between them; they
arrive biggest first. Lopsided wings are a
mage about to burn; three and three is a mage about to fly. `cargo run -p sim --bin frametable`
prints the tiers under the class, and `cargo run -p sim --bin goad` runs the climb.

Full input map in [../controls.md](../controls.md).

## What is bound today — rebuilt 2026-09-16

Six moves on five inputs, and the two on the bare clicks are still the class.

| Input | Move | What it is |
| --- | --- | --- |
| `L` | **Dark auto** | A punch with the **left** arm that **pulls**. Steers dark by 5, and she is now dark |
| `R` | **Light auto** | The same punch with the **right** arm, and it **pushes**. Steers light by 5 |
| `M` | **Lance** | The committed line skillshot, in **two forms**: light bursts at the far end, dark tethers what it hits. Steers 12, along whichever way she is already going |
| `Q` | **Judgement** | The finisher. No depth gate; it earns its status through power, and it throws the bar by 26 |
| `E` | **Sweep** | Both arms round past both shoulders. Light throws them off their feet, dark slows and heals. Steers 12 |

**Shift is only a dodge now**, on every class — see [../controls.md](../controls.md). That
took Lance's old home away, and middle click is a better one than shift ever was: it has no
side, so by the class's own rule it pushes her further along whichever way she is already
going, while the light-or-dark form of the cast comes from the force she is carrying. The two
rules stopped fighting.

## Depth is the whole class, and it is in the numbers now — 2026-09-16, re-pointed 2026-09-23

**Power scales continuously with the bar of the force a move is made of, and it scales
everything.** One curve, `state::depth`: a straight line from `tuning::depth_floor` at empty to
`tuning::depth_ceiling` at full, with every point on it reachable. No thresholds, no snapping
between versions. A cast reads the bar she is carrying; an auto reads its own, so the far-side
auto is thrown from strength when the far side is the high one.

With a bar empty everything she throws is thin and slightly disappointing. Full, it is the
most she can hold.

**What it moves, and what it deliberately does not.**

| | On the curve | Never |
| --- | --- | --- |
| Damage | ✓ | |
| Knockback and pull | ✓ | |
| Launch, leech, what a field drains | ✓ | |
| How **big** what arrives is — `radius`, a field's radius | ✓ | |
| How **far** it is thrown — `reach`, a skillshot's range | | ✓ |
| Startup, active, recovery, hitstun, blockstun | | ✓ |

The two exclusions are one argument made twice: **spacing and timing are what two players
read each other with**, and a class whose range or frame data changed continuously with a bar
only one of them can see would be unlearnable from either side. So the bar changes how much it
hurts and how big the thing that arrives is; where you can put it and how fast it comes out are
fixed. A deep Judgement is a far bigger Judgement thrown exactly as far as a feeble one.

**A cast is worth where you were standing when you pressed the button**, not where its own push
has since taken you (`state::Player::thrown_at`). Throwing anything moves a bar on the press
and the finisher moves it a long way, so a cast read live would be worth its own push — and the
one move in the kit that is supposed to be embarrassing from empty would be the least
embarrassing thing there. It would also mean the number on the HUD never matched what the
player got.

**The two autos are exempt from the size half of it**, and only that half. Their reach is
pinned to the punch that throws them — `view/tests/kinematics.rs` checks that the blade's near
edge starts where the fist stops — and they are the one move in the kit thrown every second, so
a volume drifting away from the animation would make the steering wheel unreadable. What depth
does to an auto is what it *does*.

`cargo run -p sim --bin frametable` prints the live numbers, and the HUD draws the two bars
under her health in one track: Dark filling leftwards from the middle and Light rightwards, the
two tiers ticked on each side, and its border in the colour of the force she is carrying. The
wings on her back are the same two numbers, readable from across the arena.

### Why `E` carries an ability

The same reason the Blood mage's does, arrived at from the other direction. `E` is the class
mechanic key, and this class's mechanic is a **meter steered by which button attacks** — there
is no state for a key to toggle. So the key is free, and an ability with a startup and a
recovery is a better use of it than nothing. See [../controls.md](../controls.md#where-e-is-an-ability).

## Auto attack

Two autos: **left is dark, right is light**, and they **change your mode** — on the press
since 2026-09-13, not on contact, because the contact rule left the whole mechanic immovable
with nothing in reach. See
[../dual-mage.md](../dual-mage.md#autos-are-the-steering-wheel), which also says what should
come back and in what shape.

They carry a slight range boost, powered by the beings inside. The autos are the steering
wheel, and throwing the far-side one is the way back toward centre.

### One pulls and one pushes — 2026-09-16

**The dark auto drags whoever it catches a short way toward her and returns a trickle of
health. The light auto shoves.** Same frames, same shape, mirrored arms — and opposite answers
to the question of where the two of you end up standing.

That is what makes which arm you punch with a **spacing decision as well as a meter decision**,
which is the whole point of the mechanic living on the buttons you press constantly. A fragile
melee mage stays attached to somebody with the dark hand and buys herself room with the light
one, and every time she does either she has also committed to a side.

A pull is a **negative knockback** (`moves::Move::knockback` is signed now) and it is measured
along the line between the two bodies rather than down her facing — the point of dragging
somebody is that they arrive at *you*, and the wing wraps around her, so a body caught out at
the side would otherwise be sent backwards past her instead of in.

**The tip is where the real force is, on both arms.** `tuning::wing_tip_shove` multiplies the
shove the same way `wing_tipper` already multiplies the damage, so landing the tip pulls them
that much further in or sends them that much further out. The tip was already the one piece of
execution in a move thrown constantly; now what it buys is spacing rather than only damage.

### They come out of the arms, and that is load-bearing

**The dark auto is thrown with the left arm and the light auto with the right**, and the hit
volume leaves from that shoulder rather than from the middle of the chest. It is not
decoration: which of the two just landed is the entire information the player has about which
way the meter moved, and an attack that came out of the sternum both times would make the
mechanic unreadable. One move field says which arm (`moves::hand`), the volume starts there
(`aim::hand_origin`), the animation is one punch mirrored (`Pose::other_arm`), and
`view/tests/kinematics.rs` fails if the simulation and the renderer ever pick different arms.

### The shape: a punch, and a blade that comes round from behind

Each auto **reads as a punch** — a short step into a straight arm, five frames of startup, the
other hand thrown back behind. What it *does* is a **thin curved blade**, swept through the
air on a ring that she is not standing in the middle of:

```text
                  .-  -  -.
              . '           ' .        the band is only the outer quarter of
   starts   ;                    :     the ring: the near edge passes just
   behind    \                  /      outside where her fist finishes, and
   her        ' .    (x)    . '        the far edge is the move's reach
                  ' - , - '
      o                        ^
      |                        '-- finishes in front of that fist,
   the mage,                       a little off her centre line
   punching
   left-handed              (x) the ring's middle: pushed toward the
                                other arm, and forward
```

- the **band** runs from `tuning::wing_inner` of the reach out to the reach — three quarters
  of the way out and no further in. It is a blade travelling, not a slice of pie: the version
  that reached from her own elbow to full range was a filled disc with a pinhole in it, and
  caught anyone standing anywhere in the quadrant;
- the **ring's middle is not her**. It sits `tuning::wing_offside` toward the *other* arm and
  `tuning::wing_ahead` in front of her. A ring centred on a fighter is the same distance from
  them at every bearing, so a piece of one reads as a halo however short you make it. Pushed
  off her, the blade comes in close beside the punching fist and swings wide in front — a
  swipe passing by rather than a circle drawn around her;
- it **finishes in front of its own hand**, `tuning::wing_finish` off her centre line toward
  the punching side, rather than dead ahead. Which of the two just landed is the whole of how
  the meter is steered, and two autos that both ended on the sternum put the answer in the
  same place twice;
- it **opens** rather than travels: the section starts closed behind her, on the punching
  arm's side, and its leading edge comes round toward the front while its trailing edge stays
  where the punch threw it. So the blade is one that *grows* along the ring rather than one
  that slides along it — that is the wing, the beings inside her extending the movement past
  where an arm could take it.

The arc is a **shallow** one, and deliberately: a long arc on a short radius is a circle round
her feet whatever else is true of it. Wide radius, narrow angle, middle pushed off her — those
three together are what make it read as a cut through the air in front of her.

### The tip

**The last frame is the tip alone, and it hits `tuning::wing_tipper` times as hard.**

The tip is a **ball at the end of the blade** — `tuning::wing_tip_radius` across, out for one
frame, at the foremost point of the ring. The wing opens to most of its arc and stops
`tuning::wing_tip` of the span short; the tip arrives at the end of that gap on the final
active frame. So the only thing that ever reaches the point out in front of her at full
extension is the tip, and everything the wing already opened over has already been swept.

A ball rather than the last slice of the section, which is what it used to be. A slice of a
ring is metres of arc: the "tip" was the widest thing the move ever put in the world, caught
the whole front of her at once, and was the easiest part of the attack to land rather than the
hardest.

That makes it a **spacing decision** rather than a damage bonus attached to a frame number:
the body of the wing is what catches somebody who is already on top of you, and the tip is
what catches somebody who thought they were out of range. It is the one piece of execution in
a move that is otherwise thrown constantly, and the debug overlay draws it in its own colour
so it can be learned.

It is its own hit shape (`moves::Shape::Wing`) rather than a swing with unusual numbers, for
three reasons that are one reason. It is hung off a **ring** rather than off a shoulder, so it
curves rather than reaches. It has a **hole**, where a swing has a haft. And it **starts
behind her** rather than crossing her front, which is what makes it read as something thrown
off the arm rather than as the arm itself.

The volume is the section itself — `math::Sector`, the one thing in the game that is not a
capsule — and the hit test, the debug overlay and the arena's own drawing all read it. A
straight line through a curve either misses the inside of it or claims the outside.

Both autos share one `arc` and one reach and are mirrored by `Hand::outward`, so there is one
set of numbers rather than two that can drift — but they are two rows in the Oven, and
`crates/sim/tests/dual_mage.rs` is what fails if a tuning session moves one and not the other.
The two statements made against her body rather than in metres — the band starting where the
fist stops, and the tip landing two to three times as far out as the fist gets — are checked
against the baked animation in `view/tests/kinematics.rs`, because the simulation has no idea
where a fist is.

**The plane is the floor's while she is standing**, which is the one place this move ignores
the camera's pitch; off the ground there is no shared floor to be parallel to and the ring
tilts with the aim, the same split `moves::swing_base` already makes for a sweep thrown in the
air.

**Tempest** (passive, not built): abilities mark enemies on hit. Autoing a marked enemy
consumes the mark for bonus damage and a short burst of movement speed. This is what makes
closing to centre attractive rather than a chore.

## Movement — built 2026-09-17

**She is a melee mage who has to get in to steer her own meter, and she had nothing to get in
with.** Three pieces, and they are all one class rule read in a different place.

**A dash on every auto, and it goes the way the force goes.** 1.3 m forward on the dark auto
and 1.3 m *backward* on the light one. The two autos already disagree about everything — one
drags whoever it catches toward her and one shoves them away — so the step that carries her
body is that same disagreement carried down to her feet. Dark closes the gap from both ends;
light opens it from both ends.

A step forward on *both* was the first version, and it made the light auto's push worth
nothing: she walked into the space she had just made and the net distance between the two
bodies went the wrong way. Two mirrored halves of one motion is also simply what the class is.

**The longest aerial hang in the game.** Her autos hold her up for eighteen frames where
everybody else's poke manages six — the air is the place this class is meant to want to be,
and she already has the floatiest gravity on the roster. It needed a new universal rule first:
a hang costs nothing but the move that carries it and the repeat lockout only stops *one* move
being thrown twice, so two interchangeable pokes alternated forever is a hover. Each hang in
one airtime is now worth less than the last. See [../controls.md](../controls.md#aerials-hang).

**At the three-quarter tier or ascended, her feet leave the floor.** She moves faster
(`Floating, walk speed (x)`), and she is drawn floating: feet pointed, knees soft, hips carried
high and back, no stride at all. The float was built on 2026-09-17 against the old signed bar,
where it triggered at *depth*; the two bars have no such position, so on 2026-09-23 it moved to
the same tier the second jump and the slow fall live on — the lower bar at three quarters,
`Tier, second jump and slow fall from`. Deliberately one threshold: that tier is already "her
feet stop obeying the floor", and the float, the second jump and the slow fall are three faces
of one decision rather than three rules that happen to fire near each other. The burn is what
riding both bars up costs; this is one of the things it buys. The wings are the bars
themselves now, counted rather than coloured — see the table at the top.

It is also the one thing depth moves that is not a *force*. Everything else on the curve is
how hard she hits and how big it is; this is how fast she gets there, and it is a step rather
than a curve because it answers a yes-or-no question — are her feet on the floor — rather than
a how-much one.

## Core abilities

The intended shape: four abilities, each with a light and a dark form. **Nothing here is
built as two forms** — Lance and Sweep are one move apiece, and the form split is unbuilt
across the whole class. Their inputs today are `shift` + `L` for Lance and `E` for Sweep;
Step and Divide have no input yet.

### Step
**Startup** fast · **Recovery** short · **Range** short

| Form | Behaviour |
| --- | --- |
| **Light** | Forward blink. Damages on arrival; blinds at depth |
| **Dark** | Drain-dash. Steals health from everything passed through |

### Lance — **built, on `M`, and the first two-form ability in the game**
**Startup** fast (light) / slow (dark) · **Recovery** short · **Range** medium

One input, two moves, and the arm she last punched with decides which. They are two rows in
the move table rather than one row with a flag, because **the thing that has to differ is the
wind-up**: a person standing opposite gets that and nothing else to choose between getting out
from under a burst and closing to break a tether, and the two answers are opposites.

So the two clips are authored against each other at every point. The light one rises off the
right shoulder, goes early and dives down its own line. The dark one sinks onto the rear leg,
drags the left hand down past the hip, and comes through low with the palm open — and its
contact pose leans *away* from the arm, because something on the end of it is about to start
pulling. Same input, opposite silhouettes.

| Form | Behaviour |
| --- | --- |
| **Light** | The line pokes on the way out and **detonates where it ran out**, so it is a thing you aim *past* somebody. The burst is most of the damage; landing it means picking a point behind them rather than on them |
| **Dark** | No volume of its own. It throws a line that **catches the first thing it crosses** and drains it every tick until the leash parts — and the leash is the only number on the class that depth does not touch, because staying next to what she caught is the cost rather than the reward |

**The leash is fixed at `tuning::tether_leash` whatever the bar says.** Depth buys a harder
drain and a longer hold, which is power; how far she may stray is a *rule*, and it is the whole
ability — a leash that grew with the bar would hand the deep version the one thing it is meant
to pay for, and at the edge it would reach most of the arena.

**Guard denies the hold.** The line still lands as an ordinary blow and then goes slack, which
is the counterplay a two-second drain has to have.

### Sweep — **built, on `E`, and it has weight now**
**Startup** medium · **Recovery** medium · **Range** short, and **round past both shoulders**

Both arms thrown across the whole front at once, driven from the hips, left to right. It is
the answer to somebody already inside the punches: they are long and thin and lose to anyone
who has closed, and this is the thing that moves that person.

**It is the one move of hers that reaches a little behind the shoulders**, and that is a
geometric claim rather than a mood. Somebody inside the punches is standing beside her or past
her shoulder, and a cut that only covered her front would miss exactly the person it exists
for. The arc runs most of a half turn; the clip winds the hands behind the left shoulder and
carries them through behind the right, because the volume does, and an animation that had
already thrown the arms across by the time the hitbox appeared would be drawing the move a
shoulder's width in front of where it hits.

Still **one move rather than two**, and now for a reason rather than for want of building it:
the shape is the same either way. Only what happens to whoever it caught changes, which is a
thing to branch on at the moment of contact rather than a second animation. Being on a key
rather than on a click it has no side, so it pushes you further along the path you are already
on.

| Form | Behaviour |
| --- | --- |
| **Light** | **Built.** Throws them back and off their feet — the move's own knockback plus a launch |
| **Dark** | **Built.** Slows them and heals her `tuning::sweep_heal` **per target caught**, which is what makes the answer to being swarmed the same move as the answer to being cornered |

The Tempest stagger the light form once carried waits on Tempest, which is unbuilt.

### Divide
**Startup** medium · **Recovery** short · **Range** medium

A dome that rotates into existence and blocks enemy projectiles for two to three seconds.
Hitting it with any other ability dashes you to the impact point, keeping momentum.

| Form | Behaviour |
| --- | --- |
| **Light** | Damages on the way up; larger with depth |
| **Dark** | Drains everything caught inside it |

## Finishers

One form each. They are meant to be the reason to leave centre.

**Judgement is on `Q`, and the depth gate is gone** — removed 2026-09-13. `Q` is the class
special on every class and the finisher is what this class's special *is*, so gating it on
depth meant the key did **nothing at all** for the opening of every match: a player pressing
it had no way to tell an ability from an empty binding. A special you cannot press is not a
special.

What was lost with the gate was the finisher's status as a payoff, and **that came back as
power on 2026-09-16** — see "Depth is the whole class" above. A Judgement thrown from the
centre is a weak one rather than a refused one, and one thrown from the edge is the largest
thing in the game and very nearly throws her over it.

Eclipse is unbuilt. `M` now carries Lance rather than a finisher, so the reservation below is
about `LR` alone.

### Judgement — Light, and **built on `Q`**
**Startup** slow, delayed · **Recovery** committed · **Range** medium · **Mechanic** pushes
hard toward Light — 26, its own tier, more than twice a cast

A delayed area strike where the crosshair is: instantaneous damage at the centre, and then a
wide low-damage **field** that burns anybody standing in it and makes *her* fast while she is
in it. So a Judgement thrown at somebody's feet is also a Judgement thrown at her own next few
seconds.

**Its status is power now, not availability.** At the centre it is a small radius, a small
number and a field that is over before anybody walks through it — an embarrassing version of
itself. At the edge it is the biggest thing in the game, and the 26 it throws the bar means
that a deep one lands her either well into the burn or over the edge into ascension. That is
the question the finisher is supposed to ask.

The kit's "bonus damage and lifesteal inside the field" is not built; the speed is. One
Tempest mark regardless of how many it hits waits on Tempest.

### Eclipse — Dark
**Startup** medium · **Recovery** committed · **Range** long, channelled · **Mechanic**
pushes hard toward Dark

A beam that fires for a fixed duration, damaging everything in front of you and applying a
stacking slow. Heals a fraction of the damage dealt.

## Playing it

Climb with both hands — dark auto, dark Lance, light auto, light Sweep — and the bars rise
together inside the band. At half the dodge is a blink; at three quarters you have a second
jump. Spend the height you have goaded on a finisher from the bar you are carrying, and the
other bar starts to collapse: catch it with the far-side hand before the tier goes, or let it
go and take the burn for the burst. Both full is wings, six seconds of them, and then empty.

**And which arm you punch with is now a spacing question at the same time.** The dark hand
drags them in, which is how a body this fragile stays attached to somebody long enough to
matter; the light hand shoves, which is how it gets out. So the two buttons that steer the bar
are also the two that decide the range you are fighting at, and you cannot ask for one without
answering the other. That is the mechanic doing its job: it is not a bar you manage on the
side, it is the thing your hands are already doing.

Being one-sided is easy, powerful and a runaway. Being two-sided is hard, mobile and the only
road to the wings. Alternating is how she climbs; what is weak is not goading at all.

In the hand it comes out as **which arm you are punching with**, which is the point: the
mechanic is not a bar you manage on the side, it is the left and right buttons you are already
pressing, and you can read your own commitment off your own animation.

## Open questions

- **Is 1.3 m the right step, and is the light auto's backward one right at all?** It is a lot
  of ground on a punch thrown every second, and the backward version may simply feel like
  being pushed around by your own attack rather than like giving ground on purpose. Both are
  move-table knobs (`Steps forward (m)`, signed), so the answer stays a play question — and
  zero on one of them is a legitimate answer.
- **Is the float's speed bonus the right shape?** 1.35× at a step, from the three-quarter tier.
  A curve would tie it to the depth curve like everything else on the class, and the argument
  against is that it answers a yes-or-no question rather than a how-much one: her feet are
  either on the floor or they are not. Whether three quarters is the right tier for it, rather
  than half with the blink, is a play question.
- **Is `M` reliable enough to carry Lance?** It is the slowest input on most mice and this is
  now the committed cast rather than a finisher, which makes the question sharper rather than
  softer: it is a button she presses in every exchange. `U` stands in for it, and the answer
  may be that the keyboard stand-in has to be the real binding. See
  [../controls.md](../controls.md).
- **Is "the form is the arm you last punched with" findable?** It is the whole of the two-form
  idea and there is nothing on the HUD that teaches it beyond the bar's colour. The two Lance
  clips are authored to be opposites so the *opponent* can read it; whether the player can read
  their own is a different question and is not answered by the same thing.
- **Does the depth curve read as continuous in the hand, or only on paper?** `depth_floor` is
  0.5 and `depth_ceiling` is 2.0, so a full bar is four times an empty one. That is a big
  spread and it is deliberately a guess: the risk in one direction is that a low bar feels
  broken rather than weak, and in the other that nothing below the last quarter is worth
  casting from.
- **Is a Judgement from a full bar too much of a health bar?** It is the biggest number in the
  game by design, and now it is thrown from a position where the *other* bar is about to
  collapse rather than from one that is burning her. Whether that is a fair price is a play
  question.
- **The blink shares the dodge's window.** The plan listed a knob for the blink's own
  invulnerable frames; it has none, because `Action::invulnerable` reads one number for every
  dodge in the game and a second one would be a second dodge. If a blink wants a shorter or a
  longer window than the roll, that is the day it gets one.
- **Should the wing tilt at all?** Standing, its plane is the floor's and the camera's pitch
  does not touch it — which is the shape as specified, and which means an auto thrown at
  somebody on a ledge above or below misses them by geometry rather than by aim. Airborne it
  tilts with the look. Nobody has played either.
- Should the finishers be visibly greyed out from the wrong side, or hidden entirely?
  Greyed is friendlier and teaches the mechanic; hidden is cleaner to read.
- Does Divide's dash-to-impact work with either form of the ability that hits it, or only
  matching forms? Matching-only would be a strong combo constraint worth testing.
- Naming the two forces.
- **Should the tether pull?** It does not: the dark *auto* is what pulls, and giving the drain
  a pull as well would make one of the two redundant. But a leash that never tugs may read as a
  rope rather than a tether.
- **Should a tether hold the creature?** It catches a Ridgeback with its first pass and then
  parts, because nothing holds a ten-metre animal on a leash. In a hunt that makes the dark
  form strictly the worse of the two, which may or may not be the right answer.

## In deep water

Over your head in water (`water::afloat`; the owner, 2026-12-22: "turn it on
with swimming at 55% and wading at 75%") she swims at 0.55 of a walk, fights as
a body with nothing under its feet, and dodges a short burst along the surface
(0.6 of the dodge's length). No guard, no jump, and no move that drives her up
or waits for a floor. Waist deep she walks at 0.75. The rules and the numbers:
[fighting in water](../../world/water-bodies/fighting-in-water.md).

- **Works:** both autos, Chain, Storm, Lance, Flurry dash, and the majors with
  their bars.
- **Refused:** the hop after an auto. A major's dash out of its cast goes at the
  swim's pace.
- **Left click:** the Dark auto, held the Storm, as on land.
