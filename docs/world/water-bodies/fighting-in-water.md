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

| Fighter | Won / lost dry | Won / lost deep | Kill dry | Kill deep | Health lost dry / deep |
| --- | --- | --- | --- | --- | --- |
| Champion | 10 / 0 | 5 / 5 | 25 s | 62 s | 24% / 82% |
| Shadow Reaver | 9 / 1 | 10 / 0 | 77 s | 9 s | 47% / 6% |
| Elementalist | 0 / 10 | 0 / 10 | never | 135 s | 100% / 100% |
| Blood mage | 10 / 0 | 7 / 0 | 17 s | 150 s | 0% / 2% |
| Dual mage | 0 / 10 | 0 / 10 | 190 s | 271 s | 100% / 100% |
| Novice | 1 / 9 | 4 / 6 | 99 s | 137 s | 100% / 87% |
| all, of 60 | 30 / 30 | 26 / 31 | 70 s | 92 s | 62% / 63% |

Over all of them the water costs about what "a bit of slowness" should. By
class it does not: the Champion and the Blood mage are much worse off in it
against this creature, and the Reaver much better. The bot is too crude to say
why, or whether a person would find the same.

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
