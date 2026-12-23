# Fighting in water

**On since 2026-12-22**: the owner, "Yes, turn it on with swimming at 55% and
wading at 75%" (`water_fight` on, `water_swim_speed` 0.55, `water_waist_slow`
0.75). Before it a swimmer moved at 0.3 of a walk and did nothing else; before
that the owner had asked: "A bit of slowness but don't make it painful."

## The rules

A swimmer takes the ordinary step as a body that is not grounded: she throws
what the class throws in the air, at the slower of the swim's pace and the
move's own, held on `water::swim_line` (the one place her depth is decided, for
when classes dive). Space is not read, there is no guard, and she climbs out at
a bank as before. A dodge is a burst of `water_dodge` (0.6) of its length, the
same frames and invulnerability, whatever the class dodges with on land (no
blink, no dash to the shadow).

A move is refused if it **drives her up** (`Move::self_lift`) or **waits for a
floor** to land on (`state::water_refuses`). One already waiting for a floor as
she falls in is called off.

| Class | Has in deep water | Has not |
| --- | --- | --- |
| Champion | Air sword, hammer, spear; held, the Crescent and Repel; Rush, Rush slash and sweep | takeoffs, pole vault, Shockwave and Meteor (a held hammer stays the hammer) |
| Shadow Reaver | **left click: Reave**; Fan, Whirl, Guillotine, Executioner | Plunge, Gallows, Tumble, Rising whirl |
| Elementalist | **left click: the Air bolt**; Bolt, Gale, Cataclysm, Fire carpet, Downdraft, Quake | Landfall, Raise, Fissure, Updraft, fountain, earth jump, Tremor |
| Blood mage | Rend, Red claw, Black spike, Sweep, Cast, Coagulate (Heart not seen: it wants what it wants on land) | Rising rend and reap, her swim under the ground |
| Dual mage | Both autos, Chain, Storm, Lance, Flurry dash; the majors with their bars | the hop after an auto; the majors' dash out is slowed to a swim |
| Bulwark (not a mover) | Rebound, Grapple | Slam, Ram, Unload, guard, Shield step |

Two changes that come with it: a swimmer now **meets a creature's body** (today
she passes through while free), and a haul (the zip, the Flurry dash) can take
her out of the water but not under the line.

**Left click where the class's own wants a floor** is chosen where the kits
choose every move by where the feet are (`clicked_move`): the Reaver's is
Reave, its step along the surface at the swim's pace (`steps_afloat`), and the
Elementalist's is the Air bolt. Held, each comes again as its lockout allows. A
stone the Elementalist was holding churning as she went over her head erupts
where it is; a Fissure already charging is still thrown on release.

## Fights at what is built

`cargo run --release -p hunt --bin waterfight -- --shipped --seeds 10`: no
knob touched; the five movers and the Novice; creatures put on dry ground and
in water over a head (map (0, 420)). `bred` is kinds 4, 5 and 20, which swim
(30 fights a class); the Brackenmaw is the valley's own (10 a class).

"Kill" is the time to take all its health at the rate the fights went, so an
unfinished fight has one too. "Health lost" is the fighter's, a fight.

### The bred three

| Fighter | Won dry | Won deep | Kill dry | Kill deep | Out of reach dry / deep |
| --- | --- | --- | --- | --- | --- |
| Champion | 30 | 30 | 6 s | 7 s | 19% / 23% |
| Shadow Reaver | 30 | 30 | 8 s | 5 s | 2% / 4% |
| Elementalist | 30 | 30 | 3 s | 12 s | 1% / 0% |
| Blood mage | 30 | 30 | 6 s | 11 s | 16% / 26% |
| Dual mage | 20 | 20 | 86 s | 73 s | 21% / 23% |
| Novice | 30 | 30 | 13 s | 14 s | 27% / 21% |
| all, of 180 | 170 | 170 | 16 s | 17 s | 19% / 19% |

Free to act 98 to 100 percent everywhere. They took almost nothing off anybody,
dry or deep, so they say nothing about safety.

### The Brackenmaw

The bot goes through the same round of presses on every ground. (The first
table pressed one button on dry ground -- the Reaver's shuriken, the Blood
mage's Rend -- and the whole round in the water, which made the Reaver look
eight times as fast there.)

| Fighter | Won / lost dry | Won / lost deep | Kill dry | Kill deep | Health lost dry / deep |
| --- | --- | --- | --- | --- | --- |
| Champion | 10 / 0 | 4 / 6 | 35 s | 63 s | 35% / 84% |
| Shadow Reaver | 10 / 0 | 10 / 0 | 14 s | 9 s | 0% / 6% |
| Elementalist | 0 / 10 | 0 / 10 | 345 s | 138 s | 100% / 100% |
| Blood mage | 10 / 0 | 10 / 0 | 12 s | 33 s | 0% / 6% |
| Dual mage | 0 / 10 | 0 / 10 | 101 s | 271 s | 100% / 100% |
| Novice | 1 / 9 | 4 / 6 | 99 s | 137 s | 100% / 87% |
| all, of 60 | 31 / 29 | 28 / 32 | 40 s | 60 s | 56% / 64% |

Why the classes differ, from single fights read frame by frame (`--trace`):

- **Reaver, quicker in the water: her kit.** The same five presses are Reave,
  Shuriken, Reave, Send shadow, Executioner on land and Reave, Fan, Reave,
  Whirl, Executioner there. Sending the shadow strikes nothing; Whirl strikes
  and marks.
- **Champion, slower: his kit.** The string (Sword, Backcut, Upcut and the
  rest) is the floor's. In the water he has the three aerials.
- **Blood mage, slower: her kit.** Her blood falls to the bed. Nothing in the
  water drinks a pool, so the Rend and the Black spike do not grow.

**No loophole was found.** A swimmer's free frames reset the counts that wait
for a landing (`air_dodged`, `air_stalls`, `carpets`, `leap_used`, the Dual
mage's hop and springs), and none buys anything there: there is no hang, the
dodge is the ground's frames at 0.6 of its length, and jumps and the hop are
refused. Lockouts are the same. Over ten seconds no button begins more moves in
deep water than it does on land (`tests/water_fight.rs`), but for the Air bolt,
which is held to the Bolt's count. One thing water does spare: an air move can
be thrown again without a landing between, so single air moves come more often
than jumping gets them (Air sword 20 against 15, Fan 19 against 13, Fire carpet
19 against 12), though never more often than the button's ground move and air
move allow.

### The Brackenmaw swims after a fighter

It used to stop at water over `water_roam_deep` (1.6 m), so a fighter with
reach could kill it from past that line for nothing. Now it **swims**
(`FightDecl::swims`, `valley::roam::Swim`; only it has the hook):

- In water over its draught (0.7 of its height at the shoulders, 1.2 m) its
  feet are held that far under the surface, never below the bed, rising and
  sinking at `water_buoy`. Its back and plates stay out. Nothing is stored.
- It goes into water over 1.6 m only while it is after a fighter. On its loop,
  stalking the herd and going home it keeps the old rule, and one that finds
  itself in the deep gets out (8 s from the pool, `tests/maw_swims.rs`).
- Afloat it moves at 0.75 of its pace. A move that travels (the Pounce) is not
  slowed.
- **Every move is still thrown there**: the seven standing strikes are the
  body's own parts, and the Pounce is aimed and slides along the surface. None
  needs a floor, so none is withheld. Telegraph lengths are unchanged.

`cargo run --release -p hunt --bin waterfight -- --maw-depths --seeds 10`
(six fighters, ten fights each, the creature put at that depth):

| Ground | Won / 60 before | after | Lost before | after |
| --- | --- | --- | --- | --- |
| dry | 31 | 31 (row for row the same) | 29 | 29 |
| edge (1.6 to 2.2 m) | 34 | 30 | 26 | 30 |
| 2 m | 40 | 38 | 20 | 22 |
| 4 m | 44 | 35 | 6 | 25 |
| 8 m | 24 | 39 | 0 | 21 |

**Holding still and striking it, thirty seconds** (3 and 6 m, each depth).
Before, ten stands took health off it and lost none while it lived. After,
none does. What is left is a fighter who kills it untouched, which the Blood
mage also does on dry ground (and the Reaver nearly: she loses 200 to 280
there, nothing in one 4 m stand, where it was dead in 9 s).

**How much of this is met in play: little.** Its chase ends 120 m from its den
(`Leash`), and no water over 1.2 m lies within that: the nearest is 304 m
away. The leash is not enforced while its chase cool-down runs, so a fighter
who strikes it then and draws back can bring it to the pool; the figures above
come from putting it there. Whether the leash should hold is its owner's to
say: it was not changed.

The Lakestilts live by the water and do not swim; they are prey that bolts,
and were not changed. They have blows of their own, so a fighter past 1.6 m
could strike one that cannot follow: not measured.

## For the owner: the Elementalist and the Brackenmaw (a note on classes, not on water)

The bot's Elementalist loses to the Brackenmaw 0 to 10 on dry ground and 0 to
10 in deep water; the Dual mage the same. A blind tester lost to it as an
Elementalist too, dealing 500 of its 7000 for 770 of her own 1000, while a
Champion beat it unhurt. The bot plays some classes poorly on any ground, so
this may be the player and not the class. Nothing was tuned.

## What was tried before it was turned on

Five seeds, the knobs set by the harness (`waterfight` with no `--shipped`),
left click still empty for the Reaver and the Elementalist; swim 0.3 took a
bred kill over a head 32 s against 17 s dry and left the creature out of reach
half the time; 0.55 took 18 s; 0.7 took 18 s again. Off, 5 and 20 of the bred
kinds could not be touched and the Brackenmaw fight was a stalemate.

## What a number cannot tell

- Whether 3.9 m/s feels like water or like slow ground.
- Whether the fight reads: where the surface hides the creature's tells, and
  what the drawing shows ([what the pose needs](swim-attack-pose.md)).
- How a person plays it. The bot does not use the slower water, does not flee
  to a bank, presses a fixed round in the water, and is poor on any ground with
  some classes. Dry and deep are not the same buttons for every class.
- Fighter against fighter: nothing here measured it.

## Shots at range

**Changed the same day, on what follows**: a fighter's shot in water now keeps
its reach (`water_shot_reach` 1) and is only slower and softer. A fire bolt sent
level a metre under goes 23.7 m in 51 frames; it went 17.6 in 38, and in air
goes 23.4 in 38. The same 800 fights at 0.75, before and after:

| | Reach given up | Reach kept |
| --- | --- | --- |
| Good throws that end short | 51% | **0.1%** |
| Throws that hurt | 36% | 77% |
| Won within two minutes | 264 | **471** |
| Lost | 1 | 1 |

| Won of 80 | Given up | Kept |
| --- | --- | --- |
| Air bolt | 13 | 60 |
| Gale | 29 | 60 |
| Crescent | 32 | 61 |
| Heaven-piercer | 43 | 56 |
| Fan | 0 | 37 |
| Chain | 27 | 55 |
| Lance | 20 | 40 |
| Whirl | 60 | 62 |
| Cast | 0 | 0 |
| Flurry dash | 40 | 40 |

The bred swimmers are what it helps against (kind 5: 71 of 200 to 167); the
Brackenmaw, whose back stands out of the water, is as it was (12 and 10 of
200). `--range fights --pace 0.75 --reach 0` is the old way.
`World::spent_in_water` says where a fighter's shot ran out under the surface,
for a mark to be drawn there; nothing draws it yet, nor `World::splashes`.

Everything below was measured **before** that change. The testers had thrown from under 2 m, so none had seen a
shot fall short. Nothing was tuned and `crates/sim` is as it was.

```
cargo run --release -p hunt --bin waterfight -- --range reach
cargo run --release -p hunt --bin waterfight -- --range fights --pace dry --seeds 20
cargo run --release -p hunt --bin waterfight -- --range fights --pace 1    --seeds 20   # water, full speed
cargo run --release -p hunt --bin waterfight -- --range fights --pace 0.85 --seeds 20
cargo run --release -p hunt --bin waterfight -- --range fights --pace 0.75 --seeds 20
```

(`--only Fan` runs one move. The knob is set by the harness alone.)

**In short.** Water shortens a shot only for the part of its line under the
surface, and a swimmer's hand is 5 cm under it. A shot aimed **up** at
something standing out of the water flies in air and loses next to nothing. A
shot aimed **level or down** loses the whole quarter: 2 to 8 m. From far off,
against a body mostly under water, that is the usual case, and nothing on the
screen or in the sound says that the water did it.

### 1. Reach and damage

Thrower at (0, 420), 2.9 m deep; the target bred kind 4, held still, either
swimming as it does (its biggest part 0.56 m out of the water) or sunk 2 m.
"Furthest hit" is the thrower-to-target distance, so it includes some 2 m of
animal; compare along a row, not with the move's table reach. "Air" is pace 1
with no fade. Damage is one throw's, at 5 / 10 / 15 m / the furthest hit; 0 is
no hit there. Where a move has several parts (the Gale, the Fan) more or fewer
of them can meet at one pace than another.

**Target swimming** (the line is mostly in air):

| Class | Move | Its reach | Furthest hit, air / 0.85 / 0.75 | Damage, air | Damage, 0.75 |
| --- | --- | --- | --- | --- | --- |
| Champion | Crescent | 10 | 12.25 / 12 / 12 | 780/780/0/90 | 780/692/0/54 |
| Champion | Heaven-piercer | 25 | 26.5 / 26.25 / 26 | 240/240/240/240 | 190/144/144/144 |
| Reaver | Fan | 9 | 10 / 10 / 9.75 | 110/22/0/22 | 102/0/0/13 |
| Reaver | Whirl | 9 | 12.5 / 12.5 / 12.25 | 108/108/0/108 | 84/60/0/60 |
| Elementalist | Air bolt | 22 | 24 / 23.75 / 23.5 | 55/55/55/55 | 47/37/48/51 |
| Elementalist | Gale | 32 | 36 / 35.5 / 35.25 | 50/73/96/120 | 48/61/69/110 |
| Elementalist | Fire carpet | 6 | 10.25 / 10.25 / 10.25 | 88/56/0/16 | 44/28/0/8 |
| Blood mage | Cast | 16 | 18 / 18 / 18 | 28/28/28/28 | 22/16/16/16 |
| Dual mage | Chain | 12 | 14.25 / 14.25 / 14.25 | 198/198/0/198 | 198/198/0/198 |
| Dual mage | Lance | 16 | 18.25 / 18.25 / 18.25 | 760/760/760/760 | 760/760/760/760 |
| Dual mage | Flurry dash | 10.5 | 13.5 / 13.5 / 13.5 | 108/63/0/27 | 99/63/0/27 |

**Target 2 m under** (the line is mostly in water):

| Class | Move | Furthest hit, air / 0.85 / 0.75 | Damage, 0.85 | Damage, 0.75 |
| --- | --- | --- | --- | --- |
| Champion | Crescent | 12 / 10.75 / 9.75 | 780/468/0/54 | 780/0/0/54 |
| Champion | Heaven-piercer | 26.5 / 22.75 / 20.5 | 184/144/144/144 | 184/144/144/144 |
| Reaver | Fan | 10 / 8.75 / 8 | 112/0/0/13 | 128/0/0/14 |
| Reaver | Whirl | 12.5 / 11.25 / 10.25 | 78/60/0/60 | 78/60/0/60 |
| Elementalist | Air bolt | 23.5 / 20.25 / 18 | 48/36/33/33 | 48/37/33/33 |
| Elementalist | Gale | 35.5 / 30.75 / 27.5 | 45/56/64/72 | 47/60/69/72 |
| Elementalist | Fire carpet | 10.25 / 9.25 / 8.75 | 44/0/0/12 | 44/0/0/8 |
| Blood mage | Cast | 18 / 18 / 18 | 21/16/16/16 | 21/16/16/16 |
| Dual mage | Chain | 14 / 12.75 / 11.75 | 165/132/0/132 | 165/132/0/143 |
| Dual mage | Lance | 18 / 16.25 / 15.25 | 627/551/456/456 | 627/551/494/494 |
| Dual mage | Flurry dash | 13.5 / 13.5 / 13.5 | 99/57/0/24 | 99/57/0/24 |

The Elementalist's Bolt and Cataclysm hurt no body by themselves; their lines
are 9 and 12 m in air, 7.65 and 10.2 m at 0.85, 6.75 and 9 m at 0.75. The
Cast and the Flurry dash did not get shorter. Damage fades with the metres of
water, not with the pace. The reaped plant's thorns need a pool and were not
thrown in water.

### 2. How often a player would meet it

One caster, one move, one creature that fights back; the caster holds 65 to
95% of the move's own reach from the creature's near side, throws only from
60 to 100%, at the middle of its biggest part, once every 2.5 s, for two
minutes. 20 seeds a cell, against bred kinds 4, 5 and 20 and the Brackenmaw
put in the water. Each throw is made again from the same snapshot at full
speed with the same hands; **would hit** counts the throws whose full-speed
copy hurt. **Short** is one of those that missed because the line, shortened,
ended before the body; a miss with line to spare (the shot only arrived later)
was 2% of would-hit at either pace.

| Move | Would hit (0.75) | Short at 0.75 | Median, worst, metres | Short at 0.85 | Median, worst, metres |
| --- | --- | --- | --- | --- | --- |
| Air bolt | 2503 | **87%** | 3.1, 5.5 | 64% | 1.9, 3.3 |
| Gale | 1778 | **84%** | 5.8, 8.2 | 54% | 3.1, 5.0 |
| Crescent | 2343 | **66%** | 1.9, 2.1 | 56% | 0.9, 1.1 |
| Lance | 1937 | 52% | 3.9, 4.5 | 33% | 3.2, 3.8 |
| Fan | 1816 | 52% | 0.7, 2.0 | 18% | 0.3, 1.7 |
| Chain | 3214 | 42% | 3.6, 3.8 | 23% | 3.0, 3.2 |
| Heaven-piercer | 518 | 2% | 3.7, 4.8 | 0.5% | 1.8, 1.9 |
| Whirl, Cast, Flurry dash | 2651 | 0% | | 0% | |
| **All** | **16760** | **51%** | **3.1, 8.2** | **30%** | **2.0, 5.0** |

On dry ground nothing is short (13186 throws).

| Creature | Would-hit lines mostly under water | Short at 0.75 | Short at 0.85 |
| --- | --- | --- | --- |
| Bred kind 4 | 68% | 47% | 19% |
| Bred kind 5 | 98% | 79% | 70% |
| Bred kind 20 | 95% | 68% | 32% |
| Brackenmaw | 52% | 4% | 1% |

**0.85 changes the size, not the answer.** It takes the short share from half
to under a third and the typical shortfall from 3 m to 2 m. The Air bolt,
Gale and Crescent still fall short on more than half of their good throws.

### 3. Does it read as a miss?

From the code, not from a screenshot (none was taken).

- **Nothing marks where it stopped.** `World::splashes` is called by one test
  and by nothing in `crates/game`, `crates/sound` or `crates/view`. The sound
  crate has no cue for a shot going into water or running out.
- A flying shot (Air bolt, Gale) is hidden on the frame it is spent
  (`place_bolts`, `place_gusts`, `place_discs`). Only the Cinder spray's ember
  bursts when it runs out.
- A thrown effect (Crescent, Fan) stops being drawn when its life ends.
- A line at once (Bolt, Cataclysm, Lance, Chain) is drawn from the hit volume,
  so it ends at the shortened point, in open water, with nothing there.
- The Heaven-piercer's javelin is the exception: it stays where it stopped.

So a shot that fell short looks like a shot that ended, and the reticle was on
the creature when it was thrown. Water is not on the crosshair's ray, so the
reticle gives no warning either. A player can tell only by seeing the gap
between the end of the shot and the creature, from behind, over water.

### 4. Who loses at range

Nobody dies of it; fights stall. 800 fights a column.

| | Dry | Water, full speed | 0.85 | 0.75 |
| --- | --- | --- | --- | --- |
| Won within two minutes | 538 | 448 | 341 | **264** |
| Lost | 52 | 2 | 1 | 1 |
| Health lost a fight | 12.6% | 1.3% | 1.2% | 1.2% |
| Creature's health taken | 75% | 70% | 58% | 46% |
| Throws that hurt | 76% | 70% | 51% | **36%** |

| Won of 80 | Dry | Full speed | 0.85 | 0.75 |
| --- | --- | --- | --- | --- |
| Air bolt | 60 | 60 | 34 | 13 |
| Gale | 60 | 60 | 50 | 29 |
| Crescent | 69 | 61 | 43 | 32 |
| Heaven-piercer | 80 | 55 | 46 | 43 |
| Fan | 59 | 12 | 5 | 0 |
| Chain | 59 | 55 | 33 | 27 |
| Lance | 40 | 40 | 28 | 20 |
| Whirl | 66 | 62 | 61 | 60 |
| Cast | 6 | 3 | 1 | 0 |
| Flurry dash | 39 | 40 | 40 | 40 |

The "full speed" column is the fair one: the same water and creatures, only
the pace changed. All the health lost is to the Brackenmaw (no bred kind took
any to speak of): dry it cost half a fighter's health a fight and all 52
losses; in water a caster who keeps her distance is hardly reached.

### What these numbers cannot tell

- **The short share is per throw by somebody who does not adjust.** The bot
  throws from 60 to 100% of the reach it would have on land however many times
  it has just fallen short. A person would step closer; how soon depends on
  seeing it, which is question 3. The share follows from that band: at 0.75,
  a line under water cannot pass three quarters of the reach.
- It aims at the middle of the biggest part and does not lead, dodge or pick a
  part that stands out of the water.
- Throws were made with `World::press`, so buttons, lockouts, meters and the
  Champion's string to the Heaven-piercer were not exercised, and the pace of
  one throw in 2.5 s makes "won within two minutes" slower than play.
- A wet fight and a dry one are not the same creature fight (it swims), so
  dry against water says more than what water does to shots.
- The Blood mage's Cast mostly misses on any ground at these distances, and the
  Heaven-piercer never met kind 5 at 0.75: this bot's aim, not water.
- Fighter against fighter was not measured.

## Proposed, not built: the Elementalist raises a foothold

**What.** Raise over deep water brings a stone up from the bed until its top
stands about 0.3 m over the surface, inside a swimmer's climb
(`water_climb_out`, 0.8 m). She climbs on and has her floor, and so her left
click, Landfall, jumps and Fissure's stone, back.

**What it takes.**
- *Height.* A stone is 1.8 m tall and 0.7 m in radius, one `scale` for both.
  This one needs its own height (bed to surface and a step) at the ordinary
  radius: a new field in `Structure`, about 4 bytes a slot, so 12 to a fighter
  holding three and the same again wherever the plants' array carries it; and
  in the hash. Its base rests on the bed, so the stones' gravity and resolve
  need no water rule. (The other way, a short stone hung under the surface,
  needs no byte but has to be held against gravity, and is hollow to a diver.)
- *Slots.* One of her three; a fourth replaces the oldest, as on land.
- *Depth.* A knob for the most it comes from, about 6 m. The pool under the
  great fall is 30 m: refused there, not a 30 m column.
- *Who stands on it.* Anyone: it is a solid. An enemy swimmer climbs it too.
  A creature on foot will not step into the water to reach it.
- *The rise.* The eruption's hit and throw reach a swimmer over it; the same
  telegraph, but the churn has to be drawn on the surface, not the bed.
- *The button and the aim.* Left click over deep water is now the Air bolt, so
  Raise needs another way to be asked for, to be decided. And the crosshair's
  ray goes through the surface to the bed, so the spot she points at is not the
  spot she sees: `aim.rs` needs to meet the surface for this cast.

**What could go wrong.**
- A perch no walking creature can reach, to kill it from at leisure.
- Three stones are stepping stones across a channel, or a ladder out of the
  deep: the lake and its courses stop being obstacles to her.
- A tall column pushed by Gale or Cataclysm into the shallows stands up as a
  tower or a wall. It should perhaps not move, or crumble when it does.
- The fourth raise takes the stone from under her, or from an ally.
- A swimmer between the bed and a rising stone, or pinned against a bank by
  one; and, once classes dive, a column where nothing expects a solid.
- Raise is instant on land. Instant footing over water may be too cheap.

## The drawing (not changed)

An attack, a dodge or a hit in deep water is drawn with the pose a body in the
air takes, upright, so a swimmer should be seen to stand up at each press:
[what the pose needs](swim-attack-pose.md).
