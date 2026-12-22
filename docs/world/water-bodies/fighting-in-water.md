# Fighting in water

A trial, **off as built** (`water_fight`, Water group). Today a swimmer moves
at 0.3 of a walk and does nothing else. The owner: "A bit of slowness but don't
make it painful."

## With the knob on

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
| Shadow Reaver | Fan, Whirl, Guillotine, Executioner | **left click** (Plunge), Gallows, Tumble, Rising whirl |
| Elementalist | Bolt, Gale, Cataclysm, Fire carpet, Downdraft, Quake | **left click** (Landfall, Raise, Fissure), Updraft, fountain, earth jump, Tremor |
| Blood mage | Rend, Red claw, Black spike, Sweep, Cast, Coagulate (Heart not seen: it wants what it wants on land) | Rising rend and reap, her swim under the ground |
| Dual mage | Both autos, Chain, Storm, Lance, Flurry dash; the majors with their bars | the hop after an auto; the majors' dash out is slowed to a swim |
| Bulwark (not a mover) | Rebound, Grapple | Slam, Ram, Unload, guard, Shield step |

Two changes that come with it: a swimmer now **meets a creature's body** (today
she passes through while free), and a haul (the zip, the Flurry dash) can take
her out of the water but not under the line.

## Fights

`cargo run --release -p hunt --bin waterfight` (`--rows` for each class and
creature). Five seeds; the five movers and the Novice; creatures put on dry
ground, in 0.7-0.9 m (map (0, 330)) and in water over a head (map (0, 420)).
`bred` is kinds 4, 5 and 20, which swim; the Brackenmaw is the valley's own.
While a fighter swims with the knob on, the bot's attack press is replaced by
the next press of its class that does something there.

Settings: **a** today (wade 0.6, swim 0.3, off); **b** on; **c** on, 0.75 and
0.55; **d** on, 0.85 and 0.7. "Wade" is `water_waist_slow`, the pace at the
waist; "swim" is `water_swim_speed`.

"Kill" is the time to take all its health at the rate the fights went (so an
unfinished fight has one too). "Free" is frames she was not stunned, held or
deaf in the water. "Out" is frames the creature was beyond her class's reach.

### Against the bred three

| Ground | Setting | Won of 90 | Kill | Free | Out |
| --- | --- | --- | --- | --- | --- |
| dry | any | 85 | 17 s | 100% | 19% |
| shallows | a, b | 85 | 17 s | 100% | 49% |
| shallows | c | 85 | 17 s | 100% | 38% |
| shallows | d | 85 | 17 s | 100% | 50% |
| deep | a | **30** | 318 s | **20%** | 27% |
| deep | b | 85 | 32 s | 100% | 53% |
| deep | c | 85 | 18 s | 100% | 18% |
| deep | d | 85 | 18 s | 100% | 16% |

No fight was lost, and these three took almost nothing off anybody on any
ground (0 to 3 percent of a health bar a minute), so **they say nothing about
safety**. Today's 30 wins in the deep are all kind 4, which comes into the
shallows; 5 and 20 cannot be touched.

### Against the Brackenmaw

| Ground | Setting | Won / lost of 30 | Kill | Health lost, mean | Free | Out |
| --- | --- | --- | --- | --- | --- | --- |
| dry | any | 15 / 15 | 74 s | 64% | 94% | 5% |
| shallows | a, b | 15 / 15 | 78 s | 64% | 95% | 17% |
| shallows | c | 15 / 15 | 74 s | 55% | 95% | 14% |
| shallows | d | 16 / 14 | 74 s | 52% | 96% | 11% |
| deep | a | **0 / 0** | never | 0% | **0%** | 0% |
| deep | b | 11 / 16 | 114 s | 67% | 96% | 1% |
| deep | c | 12 / 16 | 96 s | 66% | 95% | 1% |
| deep | d | 15 / 14 | 101 s | 62% | 96% | 1% |

Today, in the deep, neither side does anything: it cannot reach a swimmer and
she cannot act. With the knob on the Brackenmaw is a real fight there, at any
of the speeds.

### By class, the bred three over a head (kill time)

| Class | dry | b | c | d |
| --- | --- | --- | --- | --- |
| Champion | 6 s | 27 s | 7 s | 7 s |
| Shadow Reaver | 8 s | 25 s | 5 s | 5 s |
| Elementalist | 3 s | 37 s | 18 s | 18 s |
| Blood mage | 6 s | 10 s | 11 s | 10 s |
| Dual mage | 87 s | 73 s | 73 s | 73 s |
| Novice | 13 s | 33 s | 14 s | 14 s |

## Recommendation

**Turn it on, with wade 0.75 and swim 0.55.** The knob is what changes the
fight: off, deep water is a place where nothing can be done. At today's 0.3 the
fight is possible but slow (twice as long, out of reach half of it), which is
the painful part. At 0.55 it takes about as long as on dry ground; 0.7 buys
nothing more on these measures and leaves less of a difference between water
and land. 0.55 is 3.9 m/s against a walk of 7.

Turning 0.55 and 0.75 on as defaults also needs `tests/water.rs` changed: it
asserts a swim is under 0.7 of the waist's pace, and that a swimmer cannot
attack.

## What a number cannot tell

- Whether 3.9 m/s feels like water or like slow ground. Play it.
- Whether the fight reads: where the surface hides the creature's tells, and
  what the drawing shows (below).
- How a person plays it. The bot does not use the slower water, does not flee
  to a bank, presses a fixed round in the water, and is a poor Dual mage and
  Elementalist on any ground. The dry and water columns are not the same
  buttons for the Reaver and the Elementalist.
- Whether the classes without a left click feel broken. The numbers do not
  show it; a player will.
- Fighter against fighter: nothing here measured it.

## The drawing (not changed)

`view::play` draws swimming only while free. An attack in deep water plays the
standing body's air attack, a dodge the air dodge and a blow the launched clip:
upright, about a third of a metre lower than the swim, so the body should be
seen to stand up and settle into the water at each press and lie forward again
after it. Not looked at in the game.
