# Knockdown by kind: who can floor a fighter today

Scope: every bred kind the first hour can meet, against the five mover classes, 2027-01-02, branch
`claude/combat-recovery`. Back to [first-hunt-knockdown](first-hunt-knockdown.md) (the summary and the
size rule proposed from this). Raw output: `cargo run --release -p hunt --example knockdown_by_kind -- --all`
(`--critters` for critters). Example: `crates/hunt/examples/knockdown_by_kind.rs`.

**How it is measured.** A bred blow reaches `Fall::from_hit` as `knockback = blow.shove`, `hitstun = bred_stun` (18),
`launch = 0` (`state/bred.rs`). `shove_of` (`breed/world.rs`) is private, so the example repeats it from public
values: Charge/Rush/Plough = reach x 60 / active x length/1.8 m (the first quarry's Charge uses `first_charge_speed`);
Stomp = sqrt(g x height x length/1.8); RearSlam, BellyFlop, SacSlam, Drop, BreachDive = sqrt(g x height) x length/1.8;
every other move = `bred_knock`, 1.5 m/s. A fighter is floored when shove x armour x 18 >= ImpactThreshold (8) x class weight x 30,
i.e. shove >= 13.3 (Champion), 12.3 (Reaver), 11.3 (Elementalist), 14.0 (Blood mage), 10.4 (Dual mage); armour kept is 1.00 in the camp
arrival kit. Checked against the forced fights of kind 65 (`first_hunt_falls`): strengths 11/4/10 (Champion Charge/Stomp/RearSlam),
12/5/11, 13/6/12, 11/4/10, 14/8/13 match. **The Rush branch is not checked by a forced fight**, only by the same code path.
Fighter height `t::body_height()` = 1.80 m. Health does not matter (`from_hit` reads it only for a dead fighter);
water and a shield are ignored. The mass slider is a genome value 0.33 to 0.75 and does not enter the blow.

**The size rule is built** (2027-01-02, height, `Hit::floors`; see [first-hunt-knockdown](first-hunt-knockdown.md)): the tables below say what a shove would do, and a body under 1.80 m no longer floors whatever its shove says. The example marks it per move.

**Result in one line.** No move is floored by "some" classes: a move either floors all five (its shove is 15 to 185 against a need of 10 to 14) or none
(shove 1.5, or 5.1 for kind 3's Drop). Only Charge, Rush, Plough, Stomp, RearSlam, BellyFlop (and SacSlam, Drop, BreachDive) can floor, and
**nothing in the code looks at the body's size against the fighter's except through that shove**, where Rush's 6 to 80 m/s speed swamps it:
a 0.4 m mite's Rush has shove 24.

## Route kinds: the Underfall's crossing (4, 7, 17, 22, 23; 7 is the ford guard)

| Kind | Label (band/feeding/mode, want) | Length / height m | Mass slider | x fighter (L / H) | Smaller? (length / height) | Damaging moves (damage); floors in bold | Floors today |
|---|---|---|---|---|---|---|---|
| 4 | Large/Hunt/Ambush deep-pool ambusher that pull | 3.87 / 2.71 | 0.60 | 2.15 / 1.51 | no / no | Bite 73, **Stomp 122 (floors all, str 0-4, shove 16)**, **RearSlam 180 (floors all, str 5-8, shove 23)**, **Rush 90 (floors all, str 25-28, shove 129)** | all |
| 7 | Large/Scavenge/Charge | 4.51 / 3.12 | 0.55 | 2.51 / 1.73 | no / no | Bite 77, LegStab 85, **BellyFlop 206 (floors all, str 8-11, shove 29)**, **Rush 94 (floors all, str 29-32, shove 185)** | all |
| 17 | Medium/Hunt/Ranged | 1.21 / 0.78 | 0.42 | 0.67 / 0.43 | yes / yes | Spit 20, Bite 31, TailTrip 17, Rake 24, Pounce 34, Shoulder 20 | none |
| 22 | Medium/Hunt/Armour | 1.42 / 0.60 | 0.62 | 0.79 / 0.33 | yes / yes | Conjure 44, Bite 40, LegStab 44, Shoulder 26, **Rush 49 (floors all, str 17-20, shove 63)** | all |
| 23 | Large/Graze/Charge | 3.26 / 2.17 | 0.47 | 1.81 / 1.21 | no / no | Conjure 66, TailTrip 33, Shoulder 39, SpikeSpray 39, **Rush 73 (floors all, str 25-28, shove 130)** | all |

## The lake and its islands (5, 15, 4 the knot; 1, 11, 20, 21, 25 the islands; 17 the far edge)

| Kind | Label (band/feeding/mode, want) | Length / height m | Mass slider | x fighter (L / H) | Smaller? (length / height) | Damaging moves (damage); floors in bold | Floors today |
|---|---|---|---|---|---|---|---|
| 5 | Small/Filter/Swarm shallow-water filter feeder | 0.63 / 0.27 | 0.56 | 0.35 / 0.15 | yes / yes | TailSweep 36, LegStab 28, Shoulder 16, Inflate 11, **Rush 31 (floors all, str 7-10, shove 28)** | all |
| 15 | Medium/Filter/Charge | 1.86 / 2.07 | 0.48 | 1.03 / 1.15 | no / no | TailSpear 52, LegStab 47, Shoulder 28, Inflate 19, **Rush 52 (floors all, str 18-22, shove 74)** | all |
| 4 | Large/Hunt/Ambush deep-pool ambusher that pull | 3.87 / 2.71 | 0.60 | 2.15 / 1.51 | no / no | Bite 73, **Stomp 122 (floors all, str 0-4, shove 16)**, **RearSlam 180 (floors all, str 5-8, shove 23)**, **Rush 90 (floors all, str 25-28, shove 129)** | all |
| 1 | Small/Scavenge/Flees blind floor scavenger tha | 0.63 / 0.27 | 0.56 | 0.35 / 0.15 | yes / yes | Bite 25, Shoulder 16, Inflate 11, **Rush 30 (floors all, str 10-13, shove 36)** | all |
| 11 | Tiny/Hunt/Charge | 0.50 / 0.42 | 0.45 | 0.28 / 0.23 | yes / yes | Bite 21, TailTrip 12, Stoop 41, Buffet 19, Pounce 24, Shoulder 14, QuillFling 12, **Rush 26 (floors all, str 8-11, shove 29)** | all |
| 20 | Medium/Scavenge/Charge | 2.59 / 1.01 | 0.47 | 1.44 / 0.56 | no / yes | Conjure 57, Bite 52, RiseBite 98, Spit 34, Lash 63, **Rush 63 (floors all, str 24-27, shove 115)** | all |
| 21 | Small/Scavenge/Ranged | 0.99 / 0.57 | 0.36 | 0.55 / 0.32 | yes / yes | Spit 17, Conjure 29, Bite 26, Scythe 35, Lunge 32, Parry 26, Shoulder 17 | none |
| 25 | Large/Scavenge/Flees | 4.71 / 3.46 | 0.56 | 2.62 / 1.92 | no / no | Conjure 89, WebShot 17 | none |

## The first hunt (65 the quarry; 66, 67, 68 the three small grazers, the teacher's body with no attacks)

| Kind | Label (band/feeding/mode, want) | Length / height m | Mass slider | x fighter (L / H) | Smaller? (length / height) | Damaging moves (damage); floors in bold | Floors today |
|---|---|---|---|---|---|---|---|
| 65 | first hunt quarry | 5.00 / 3.85 | 0.75 | 2.78 / 2.14 | no / no | Bite 94, **Charge 350 (floors all, str 11-14, shove 39)**, TailSweep 136, **Stomp 158 (floors all, str 4-8, shove 21)**, BackKick 147, **RearSlam 231 (floors all, str 10-13, shove 35)**, SpikeSpray 63 | all |
| 66 | first hunt small (teacher body, no attacks) | 2.10 / 1.38 | 0.71 | 1.17 / 0.77 | no / yes |  | none |

## All of the Underfall's kinds (0 to 32) and the hunt's (33 kinds)

| Kind | Label (band/feeding/mode, want) | Length / height m | Mass slider | x fighter (L / H) | Smaller? (length / height) | Damaging moves (damage); floors in bold | Floors today |
|---|---|---|---|---|---|---|---|
| 0 | Tiny/Scavenge/Swarm carcass-fed mite swarm, in | 0.42 / 0.17 | 0.50 | 0.23 / 0.09 | yes / yes | Bite 22, RiseBite 42, Spit 15, Lash 27, **Rush 27 (floors all, str 5-9, shove 24)** | all |
| 1 | Small/Scavenge/Flees blind floor scavenger tha | 0.63 / 0.27 | 0.56 | 0.35 / 0.15 | yes / yes | Bite 25, Shoulder 16, Inflate 11, **Rush 30 (floors all, str 10-13, shove 36)** | all |
| 2 | Small/Hunt/Ambush wall clinger: holds the Lip  | 0.87 / 0.30 | 0.60 | 0.48 / 0.17 | yes / yes | Bite 30, Drop 46, Shoulder 20, **Rush 36 (floors all, str 9-13, shove 35)** | all |
| 3 | Medium/Hunt/Ambush ceiling ambusher: hangs fro | 1.97 / 0.51 | 0.45 | 1.09 / 0.28 | no / yes | Bite 43, TailTrip 23, Drop 67, Shoulder 28, **Rush 52 (floors all, str 20-24, shove 87)** | all |
| 4 | Large/Hunt/Ambush deep-pool ambusher that pull | 3.87 / 2.71 | 0.60 | 2.15 / 1.51 | no / no | Bite 73, **Stomp 122 (floors all, str 0-4, shove 16)**, **RearSlam 180 (floors all, str 5-8, shove 23)**, **Rush 90 (floors all, str 25-28, shove 129)** | all |
| 5 | Small/Filter/Swarm shallow-water filter feeder | 0.63 / 0.27 | 0.56 | 0.35 / 0.15 | yes / yes | TailSweep 36, LegStab 28, Shoulder 16, Inflate 11, **Rush 31 (floors all, str 7-10, shove 28)** | all |
| 6 | Medium/Scavenge/Ranged | 1.40 / 0.92 | 0.64 | 0.78 / 0.51 | yes / yes | Spit 27, TailTrip 22, BackKick 63, Shoulder 27, Shed 63 | none |
| 7 | Large/Scavenge/Charge | 4.51 / 3.12 | 0.55 | 2.51 / 1.73 | no / no | Bite 77, LegStab 85, **BellyFlop 206 (floors all, str 8-11, shove 29)**, **Rush 94 (floors all, str 29-32, shove 185)** | all |
| 8 | Small/Scavenge/Swarm | 0.75 / 0.39 | 0.48 | 0.42 / 0.22 | yes / yes | Bite 25, TailSweep 36, Rake 19, Pounce 28, Shoulder 17, **Rush 31 (floors all, str 12-16, shove 43)** | all |
| 9 | Tiny/Graze/Charge | 0.48 / 0.29 | 0.68 | 0.27 / 0.16 | yes / yes | Gore 34, TailTrip 14, BackKick 40, Shoulder 17, SpikeSpray 17, **Rush 32 (floors all, str 3-6, shove 19)** | all |
| 10 | Tiny/Scavenge/Armour | 0.44 / 0.23 | 0.60 | 0.24 / 0.13 | yes / yes | Bite 24, Shoulder 16, **Rush 29 (floors all, str 3-7, shove 20)** | all |
| 11 | Tiny/Hunt/Charge | 0.50 / 0.42 | 0.45 | 0.28 / 0.23 | yes / yes | Bite 21, TailTrip 12, Stoop 41, Buffet 19, Pounce 24, Shoulder 14, QuillFling 12, **Rush 26 (floors all, str 8-11, shove 29)** | all |
| 12 | Tiny/Scavenge/Flees | 0.40 / 0.21 | 0.60 | 0.22 / 0.12 | yes / yes | Bite 24, Shoulder 16, **Rush 29 (floors all, str 5-8, shove 23)** | all |
| 13 | Small/Hunt/Ranged | 0.96 / 0.75 | 0.51 | 0.53 / 0.42 | yes / yes | Spit 19, Bite 29, Shoulder 19, Inflate 13 | none |
| 14 | Huge/Hunt/Charge | 8.95 / 4.28 | 0.62 | 4.97 / 2.38 | no / no | Bite 118, Swallow 79, **RearSlam 290 (floors all, str 17-20, shove 67)**, Inflate 52, Spew 79 | all |
| 15 | Medium/Filter/Charge | 1.86 / 2.07 | 0.48 | 1.03 / 1.15 | no / no | TailSpear 52, LegStab 47, Shoulder 28, Inflate 19, **Rush 52 (floors all, str 18-22, shove 74)** | all |
| 16 | Tiny/Scavenge/Ambush | 0.51 / 0.21 | 0.49 | 0.28 / 0.12 | yes / yes | Bite 22, TailTrip 12, Rake 17, Shoulder 15, Inflate 10, **Rush 27 (floors all, str 8-11, shove 29)** | all |
| 17 | Medium/Hunt/Ranged | 1.21 / 0.78 | 0.42 | 0.67 / 0.43 | yes / yes | Spit 20, Bite 31, TailTrip 17, Rake 24, Pounce 34, Shoulder 20 | none |
| 18 | Medium/Scavenge/Ambush | 2.53 / 0.46 | 0.66 | 1.41 / 0.26 | no / yes | Bite 59, Shoulder 39, **Rush 72 (floors all, str 22-25, shove 101)** | all |
| 19 | Small/Hunt/Swarm | 0.76 / 0.30 | 0.51 | 0.42 / 0.17 | yes / yes | Bite 26, LegStab 29, Shoulder 17, Inflate 11, **Rush 32 (floors all, str 9-12, shove 34)** | all |
| 20 | Medium/Scavenge/Charge | 2.59 / 1.01 | 0.47 | 1.44 / 0.56 | no / yes | Conjure 57, Bite 52, RiseBite 98, Spit 34, Lash 63, **Rush 63 (floors all, str 24-27, shove 115)** | all |
| 21 | Small/Scavenge/Ranged | 0.99 / 0.57 | 0.36 | 0.55 / 0.32 | yes / yes | Spit 17, Conjure 29, Bite 26, Scythe 35, Lunge 32, Parry 26, Shoulder 17 | none |
| 22 | Medium/Hunt/Armour | 1.42 / 0.60 | 0.62 | 0.79 / 0.33 | yes / yes | Conjure 44, Bite 40, LegStab 44, Shoulder 26, **Rush 49 (floors all, str 17-20, shove 63)** | all |
| 23 | Large/Graze/Charge | 3.26 / 2.17 | 0.47 | 1.81 / 1.21 | no / no | Conjure 66, TailTrip 33, Shoulder 39, SpikeSpray 39, **Rush 73 (floors all, str 25-28, shove 130)** | all |
| 24 | Large/Browse/Charge | 3.18 / 3.41 | 0.55 | 1.77 / 1.89 | no / no | Conjure 69, **Stomp 104 (floors all, str 1-4, shove 16)**, BackKick 97, Shoulder 41, Shed 97, **Rush 76 (floors all, str 25-28, shove 127)** | all |
| 25 | Large/Scavenge/Flees | 4.71 / 3.46 | 0.56 | 2.62 / 1.92 | no / no | Conjure 89, WebShot 17 | none |
| 26 | Huge/Graze/Ambush | 6.39 / 3.00 | 0.49 | 3.55 / 1.67 | no / no | Conjure 99, TailSweep 129, Rake 69, Pounce 99 | none |
| 27 | Tiny/Hunt/Ranged | 0.43 / 0.13 | 0.50 | 0.24 / 0.07 | yes / yes | Spit 14, Conjure 24, Bite 22, Pounce 24, Shoulder 14 | none |
| 28 | Huge/Scavenge/Charge | 6.11 / 5.94 | 0.33 | 3.39 / 3.30 | no / no | Conjure 85, Scythe 102, Lunge 93, Parry 76, Rake 59, WingFlare 25, Inflate 34 | none |
| 29 | Large/Graze/Ambush | 4.51 / 2.76 | 0.68 | 2.51 / 1.53 | no / no | Conjure 94, Gore 113, TailTrip 47, BackKick 132, **RearSlam 208 (floors all, str 7-10, shove 27)**, Inflate 37, **Rush 104 (floors all, str 27-31, shove 157)** | all |
| 30 | Medium/Browse/Ambush | 2.10 / 1.38 | 0.71 | 1.17 / 0.77 | no / yes | Conjure 120, Shoulder 36, Inflate 24, **Rush 66 (floors all, str 20-24, shove 84)** | all |
| 31 | Huge/Browse/Ranged | 6.32 / 7.34 | 0.62 | 3.51 / 4.08 | no / no | Conjure 110, TailSweep 143, BackKick 154, **RearSlam 242 (floors all, str 16-19, shove 62)**, SpikeSpray 66, Shed 154 | all |
| 32 | Huge/Hunt/Ranged | 6.02 / 3.48 | 0.58 | 3.34 / 1.93 | no / no | Spit 62, Bite 93, LegStab 103, **BellyFlop 248 (floors all, str 11-15, shove 40)**, Inflate 41 | all |
| 65 | first hunt quarry | 5.00 / 3.85 | 0.75 | 2.78 / 2.14 | no / no | Bite 94, **Charge 350 (floors all, str 11-14, shove 39)**, TailSweep 136, **Stomp 158 (floors all, str 4-8, shove 21)**, BackKick 147, **RearSlam 231 (floors all, str 10-13, shove 35)**, SpikeSpray 63 | all |
| 66 | first hunt small (teacher body, no attacks) | 2.10 / 1.38 | 0.71 | 1.17 / 0.77 | no / yes |  | none |

## Critters (`species/*/mod.rs`, `trade_with_the_pack` in `state.rs`)

Critter blows do go through `apply_hit` and so `Fall::from_hit`, with the species table's own knockback, launch, hitstun and root
(not `bred_knock`, not a size). The valley's ranges show Gnawers (South Bank, hunting) and Hornback (Wood's Edge); Lakestilts and Gnats are
dev or arena packs. **None floors any class today**: the best is the Bull's Hook, launch 9 x stun 20 = 180, against a need of 187 (Dual mage) to 252 (Blood mage).
The Cow's kick is 9 x 18 = 162.

```
CRITTER Gnawers / Gnawer | len=1.20 h=0.60 | len/fighter=0.67 h/fighter=0.33
  MOVE Dart-bite dmg=45 kb=1.5 launch=0.0 stun=14 root=0 -> none | Champion=no ShadowReaver=no Elementalist=no BloodMage=no DualMage=no
  MOVE Hamstring dmg=25 kb=0.0 launch=0.0 stun=10 root=0 -> none | Champion=no ShadowReaver=no Elementalist=no BloodMage=no DualMage=no
  MOVE Pile-on dmg=40 kb=1.0 launch=0.0 stun=16 root=0 -> none | Champion=no ShadowReaver=no Elementalist=no BloodMage=no DualMage=no
  MOVE Gnaw dmg=0 kb=0.0 launch=0.0 stun=0 root=0 -> none | Champion=no ShadowReaver=no Elementalist=no BloodMage=no DualMage=no
  MOVE Scramble dmg=0 kb=0.0 launch=0.0 stun=0 root=0 -> none | Champion=no ShadowReaver=no Elementalist=no BloodMage=no DualMage=no
CRITTER Gnawers / Big one | len=2.00 h=1.10 | len/fighter=1.11 h/fighter=0.61
  MOVE Maul dmg=110 kb=4.0 launch=0.0 stun=24 root=0 -> none | Champion=no ShadowReaver=no Elementalist=no BloodMage=no DualMage=no
  MOVE Howl dmg=0 kb=0.0 launch=0.0 stun=0 root=0 -> none | Champion=no ShadowReaver=no Elementalist=no BloodMage=no DualMage=no
CRITTER Hornback / Cow | len=3.50 h=2.20 | len/fighter=1.94 h/fighter=1.22
  MOVE Cow kick dmg=80 kb=9.0 launch=0.0 stun=18 root=0 -> none | Champion=no ShadowReaver=no Elementalist=no BloodMage=no DualMage=no
  MOVE Buck dmg=0 kb=0.0 launch=0.0 stun=0 root=0 -> none | Champion=no ShadowReaver=no Elementalist=no BloodMage=no DualMage=no
  MOVE Stampede dmg=70 kb=4.0 launch=0.0 stun=20 root=0 -> none | Champion=no ShadowReaver=no Elementalist=no BloodMage=no DualMage=no
CRITTER Hornback / Bull | len=4.50 h=3.20 | len/fighter=2.50 h/fighter=1.78
  MOVE Paw & charge dmg=180 kb=6.0 launch=0.0 stun=20 root=0 -> none | Champion=no ShadowReaver=no Elementalist=no BloodMage=no DualMage=no
  MOVE Hook dmg=110 kb=7.0 launch=9.0 stun=20 root=0 -> none | Champion=no ShadowReaver=no Elementalist=no BloodMage=no DualMage=no
  MOVE Trample dmg=150 kb=2.0 launch=0.0 stun=20 root=0 -> none | Champion=no ShadowReaver=no Elementalist=no BloodMage=no DualMage=no
  MOVE Shoulder dmg=60 kb=9.0 launch=0.0 stun=16 root=0 -> none | Champion=no ShadowReaver=no Elementalist=no BloodMage=no DualMage=no
  MOVE Guard dmg=0 kb=0.0 launch=0.0 stun=0 root=0 -> none | Champion=no ShadowReaver=no Elementalist=no BloodMage=no DualMage=no
  MOVE Bellow dmg=0 kb=0.0 launch=0.0 stun=0 root=0 -> none | Champion=no ShadowReaver=no Elementalist=no BloodMage=no DualMage=no
CRITTER Lakestilts / Adult | len=1.40 h=3.60 | len/fighter=0.78 h/fighter=2.00
CRITTER Lakestilts / Young | len=0.70 h=1.80 | len/fighter=0.39 h/fighter=1.00
CRITTER Gnats / Gnat | len=1.00 h=0.60 | len/fighter=0.56 h/fighter=0.33
  MOVE Bite dmg=40 kb=2.0 launch=0.0 stun=18 root=0 -> none | Champion=no ShadowReaver=no Elementalist=no BloodMage=no DualMage=no
  MOVE Leap dmg=30 kb=1.0 launch=0.0 stun=20 root=0 -> none | Champion=no ShadowReaver=no Elementalist=no BloodMage=no DualMage=no
CRITTER Gnats / Queen | len=1.80 h=1.10 | len/fighter=1.00 h/fighter=0.61
  MOVE Bite dmg=40 kb=2.0 launch=0.0 stun=18 root=0 -> none | Champion=no ShadowReaver=no Elementalist=no BloodMage=no DualMage=no
```

## Small animals are thrown

Built 2027-01-02 (`claude/combat-recovery`, not committed when written). The other direction of the size rule: a bred animal **shorter
than a fighter** (`size_of` height < `body_height()`) that takes a fighter's melee blow over *its own* threshold is thrown and floored,
with the fighter's phases (Air, Floor, Rise) and none of its recovery inputs. The animal's weight is its height over a fighter's (at least the
Oven's `BredThrownWeightMin`, 0.25); the test is the fighter's (`impact::strength_of`): `max(knockback, launch) x hitstun` at least `ImpactThreshold x weight x 30`,
with no armour and no swell. The strength sets the launch (`Fall::launch`), the lying window (`ImpactProne` + half the air lock) and nothing else; `ImpactRise` is the rise.
The fall costs time, not health. Never thrown: a tall animal, the first quarry, a swarm (`swarm_of`), a herd, the first hunt's kinds
(`is_first_hunt_kind`, 65 to 68, for now), one asleep, dead, under the floor, on a wall or in the water, or one already thrown (not again until it is standing). Only
a fighter's **melee blow** (`trade_with_the_bred`) throws; an effect, a shadow's copy, a thorn or a shot does not yet.

Layout, no new `Live` byte (`world::THROWN`, `Live::tumble`): `act` 4; `index` bits 0-1 the phase (1 Air, 2 Floor, 3 Rise), bits 2-7 the strength;
`act_a` frames aloft (Air) or left (Floor, Rise); `act_b` the bearing; `roll` the flat velocity and `wall` the vertical, both in 1/512 m/s.
A thrown record is stepped by `tumble` alone (no brain, no body, no flinch); `load` reads it as a body standing where it is; `may_rest` says no; a flinch cannot touch it; at the
end of the rise it is an ordinary creature with the flinch's grace. Test: `crates/sim/tests/thrown_animals.rs`. Table: `cargo run --release -p hunt --example thrown_by_kind`.

**Falling off a ledge** (2027-01-02, for the Underfall ledge fight; the owner: "a well timed dodge near the edge is a way to beat the fight ... high risk high reward and clever play that we should encourage"). **A body goes over an edge only when something carries it**: its own **committed lunge** (`Actor::lunging`: in a strike whose travel, `struck.surge`, is at least half its length -- a Charge, Rush, Pounce, Leap, Plough, Lunge, Stoop; not a burrow, eruption, drop or blink), a **throw** (act 4 already), or a **shove** (which is a throw: `Pool::throw` is the only push a fighter's blow gives a bred body that was found). **A body that only walks** (grazing, wandering, stalking, walking home, any ordinary locomotion) is **exactly as before the ledge fall**: `fell` is never set for it, `keep_to_water` stops it where it always stopped it (`StepUp` is an exception only while it is lunging), and over dry ground it follows `place.floor` as it always did. Otherwise the world would empty itself into the lake. Not falling either: swarms, herds, the quarry, the first hunt's kinds, the run's kept ones, a clinger, swimmer, ball or one burrowed (`Actor::may_fall`, loaded each frame).
**A lunge that hit a fighter stops at the lip; only one that hit nobody goes over** (coordinator's ruling, 2027-01-02: a Rush drives its full length whether it meets anyone or not, so the dodge decided nothing). The move's own hit record is `Live.struck` (a bit per fighter hit, set in `trade_with_the_bred`, cleared when the move ends or is flinched out of; no new byte), loaded each frame as `Actor::connected`. While `connected`, `carried` is false (no fall), and `Actor::stop_at_the_lip` looks one frame ahead in `step_in`: if the next posed root would be over ground more than `StepUp` below, the move's clock jumps to the end of its active beat and the surge reached becomes the move's whole travel, kept in the record as a **negative `distance`** (`strike::aimed`: a negative distance caps `struck.surge`; no other move has one). The body holds that point, never past the lip, through its recovery and ends the move on it; the drawn body follows because `drive()` reads the same record. On flat ground nothing is cut (the check never fires). Known edge: a lunge that first hits on the very frame its root goes over still falls (the hit is applied after the step). Tests: `ledge_fall.rs` (`a_fighter_who_stands_and_takes_the_rush_stops_it_at_the_lip`, the dodged one still beaten, flat ground uncut, rollback through the stop); `LedgeCase::dodge: false` is a standing fighter who is hit (`Fight::hurt`); `world::root_of` is the posed root.
A lunging body whose posed root goes over ground more than `StepUp` (0.75 m) below where it stood (`Actor::fell`, set in `settle`; sampled under the **posed root**, so a Rush going over is caught mid-lunge) becomes a thrown record in its **Air** phase
(`world::fall_from`): position where the body went over, velocity its last root step capped at its own run (a Rush is several times that), no strength (the shortest lie), no damage.
It falls under the fighter gravity, lands, lies, rises and stands as a thrown animal does. **A land body the fall (or any throw) brings to a water surface over a column at
least `world::swept_depth` deep -- its own height or the swim depth (`WaterSwimFrom`, 1.6 m), whichever is less: 1.6 m for kind 23 (2.17 m tall), 0.6 m for a 0.6 m animal; it was the 0.45 m wading knee, which swept a 0.55 m landing -- is out of the fight, with no carcass (the water has it), and it is one of two things:**
- **Beaten** (`Pool::beaten`, the one place a kill is written) **if any standing fighter is within `bred_far` of where it went in.** That is the player's doing: a dodged charge, a blow's throw. It is what every kill records: the kind's **slain bit** (and the run foe's wound; the first hunt's and its small ones never fall). The slain bit is global, so it names no fighter: it is the fighters'. **A bred kill gives nothing else in the sim** (no drop, tally payoff or event: the Reaver's tally and the momentum are paid per blow, at the blow; first-hunt completion is its own record, which never falls). So it behaves as a normal kill: **it does not wake again** (`tend` skips a slain kind) **until the pool is forgotten** (a new run or place, `Pool::forget`), whoever leaves and returns. `Pool::swept` stays clear.
- **Swept** (`Pool::swept`, a `u32` in the struct's padding, so no byte; hashed only when set) **if no fighter is that near** (it went over with nobody fighting it, or they left while it fell): gone, not slain, not credited. It does not wake again while a fighter is within `bred_far` of its home, and the bit clears as soon as none is (`tend`), so it is at home afresh when they return. With walking not carried, this is now rare. **An unseen sweep never strands a fight**: every `BredSweptReturn` frames of the pool's clock (600, 10 s, an Oven knob) the swept bits clear and the animal wakes afresh at home, fighter by or not (gone for at most 10 s). Shallower than `swept_depth` it lands, lies, rises and wades back like any thrown animal.
Tests: `crates/sim/tests/ledge_fall.rs` (synthetic ledge: charge dodged at the lip is beaten; nobody by is swept and comes back; a walker (`Actor::step_in` walking at the lip over deep water) never falls nor leaves the top; a throw over the lip is beaten or swept, or gets up in shallow water; dry landing, shallow water, flat and 0.5 m and exactly `StepUp` controls, rollback); `water_bodies` keeps its original assertion (a land body wades no deeper than its share); net `ggrs_synctest`.
Note: `StepUp` is baked at 0.75 m (`tuned.rs`), not 2 m. **Try any ledge's numbers** with the parameterised scenario in `crates/sim/tests/support/ledge.rs` (2027-01-02):
1. In a test file: `#[path = "support/ledge.rs"] mod ledge; use ledge::{LedgeCase, Landing, run_ledge};`
2. `let c = LedgeCase { box_m: 14, width_m: 10, drop_m: 24, water_m: 3.0, kind: 23, dodge: true, watched: true };` (`drop_m` is over the water's surface, the top stands `drop_m + water_m` over the floor; `water_m: 0.0` is dry; `LedgeCase::lake()` is the default).
3. `let o = run_ledge(&c);` gives `fell, charged, frames_in_air, max_step_m, rose, landed (Dry|Shallow|Swept), swept_bit_set, beaten, record_freed, woke_again_after_return` (`watched: false` sends the fighter away as it falls: swept, woke afresh after the fighter left and returned; watched: beaten, never wakes; shallow or dry: rose and stood alive).
4. Deep water (at least `world::swept_depth(height)`, 1.6 m for kind 23) is `Swept` (beaten if `watched`) for a land body; shallower lands and recovers; dry lands and recovers; a top at or under `StepUp` does not fall. `ledge::Fight` is the same pool driven frame by frame, for finer checks.
5. Found by it: kind 20 never rushes here (idle, so never falls), and the Rush carries kind 23 about 13.6 m from its home, so the fighter is placed `box_m - 4` along a long top. Tests: `run_ledge_gives_the_right_outcome_for_a_few_lookouts` (6 and 14 m tops, drops 0 to 24 m, water 0 to 3 m, kinds 23 and 20).

**Drawn** (2027-01-02): `view::wild::fall` also poses a thrown record (`thrown`, a pure function of `Live::tumble`, `wall` and `act_b`): Air pitches the body by its vertical speed and turns it with the strength, eased to level over its own height off the floor; Floor is the death's `lay_down` in the death's mass-scaled time (afloat on its side in water); Rise runs that back to exactly standing over `ImpactRise`. No fade, no sink; a thrown record is `Act::Stand`, so no gait clock fights it. `lying_frames` repeats `thrown_lying`'s sum (the view cannot call `impact`); `crates/view/tests/thrown.rs` pins it and the continuity. Film: `--bred-hunt KIND --p1 champion` (game dev flag) with `DEMO=1 SHOT_PRESS=$(cat press.txt) SHOT_REC=from,to,2 SHOT_OUT=...`; a lying body is tilted 50 degrees, not 90 (`LIES_AT`; [feel log](../../design/feel-log.md)). Finding: the Recruit's spear in the Underfall did not throw kinds 17 or 21 in a walked fight (only `Pool::throw` and the Champion hammer did).

**A knockdown is the answer to a heavy blow** (coordinator's ruling, 2027-01-02: "thrust, it is on the floor, thrust again" is not the fight; the owner's model for
the small fights is few hits, tight windows, each mistake punished). The knob `BredThrownToughness` (2.2, Oven "Hit recovery") multiplies the weight of every kind
*above* the weight floor (`BredThrownWeightMin`, 0.25), so its threshold is 2.2 times what its height says; the vermin at the floor (1, 9, 10, 11, 12, 16, 27, under 0.45 m)
are unchanged: anything scoring 2.00 throws them. Blow score = `max(knockback, launch) x hitstun / 30` (m/s), the move table's numbers exactly as `Pool::throw` reads them.

| Kind | Height m | Threshold m/s (was) | Thrown by |
|---|---|---|---|
| 1, 9, 10, 11, 12, 16, 27 | 0.13 to 0.42 | 2.00 (2.00) | any blow scoring 2.00 or more: air hands, both spears, Reave, autos up to Descent |
| 18 | 0.46 | 4.51 (2.05) | score 4.51 or more: maul and hammer, Skewer, Black spike, Fire pillar, Annihilation, Lever... |
| 21 | 0.57 | 5.53 (2.52) | maul, hammer, Skewer, Black spike, Fire pillar, Landfall, Rush sweep |
| 22 | 0.60 | 5.84 (2.66) | the same, a hair higher (Landfall, Rush sweep 5.60 and 6.07 straddle) |
| 13 | 0.75 | 7.38 (3.35) | maul, hammer, Skewer (7.93), Black spike (7.80), Fire pillar |
| 17 | 0.78 | 7.67 (3.48) | the same as 13 |
| 6 | 0.92 | 8.99 (4.09) | Uproot (9.60), Earthbreaker, Fire pillar, Whirl; **not the maul (8.67)** |
| 20 | 1.01 | 9.84 (4.47) | Earthbreaker, Fire pillar, Whirl |
| 30 | 1.38 | 13.45 (6.11) | Bear (15), Meteor, Whirl (16.2), Fire pillar (18.1) and up |

Light blows thrown: **none** of the fighting kinds (the heaviest ordinary ones are the spear 3.60, Rising reap 3.60, Rising rend 4.20, Upcut and Guillotine 4.40, all under 4.51).
Heavy blows that throw kinds 17 and 22: the maul and hammer (8.67), Black spike (7.80, exactly the limit: 2.24 is the highest the knob can go), Fire pillar, Skewer.
**The Reaver's Reave (3.20) is a heavy blow in the ruling but no scale separates it from the Recruit's spear thrust (3.60), a light one**; it throws the vermin only.
Full rows per blow and kind, and the free-blow counts: [thrown blows](thrown-blows.md). Regenerate: `cargo run --release -p hunt --example thrown_by_kind` (`MATRIX`).
