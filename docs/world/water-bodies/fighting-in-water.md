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
