---
status: built
decided: 2026-09-13
built: 2026-10-21
implements: knockback in duels and heavy physical hit recovery in hunts and duels
---

# Stun: what happens to whoever got hit

Every blow one fighter lands on another freezes both of them, interrupts the
victim, and shoves them. This document is about the **shove**, and about how
it changes as a round goes on, which is where the variety in a duel comes from.

This is modelled on Smash, deliberately. The [combat kernel](combat-kernel.md)
already says the mechanical test is "Smash, not Tekken", and the hit reaction
is where that choice lives: a fight made of exchanges you commit to, rather
than a fight made of input strings.

**History.** The design was written and built on 2026-09-13 on a branch that
never merged (`claude/dreamy-hawking-sqnadm`). Two of its pieces reached main
separately and differently: the freeze on contact and the input kept through
it, as the per-move *Impact freeze* column of 2026-09-26
([feel-log.md](feel-log.md), "Give blows weight"). The rest is built here,
reimplemented on the game as it stands on 2026-10-21.

## Not stagger

| | **Stun** | **Stagger** |
| --- | --- | --- |
| **When** | Every time you take damage | Only when you are read: a parry, a Clash, a cash-in |
| **How long** | A few frames to half a second | Long enough to cash in the slowest punish |
| **Where it leaves you** | Wherever the knockback puts you | Where you were standing |
| **Why it happened** | Someone hit you | You made a mistake |

Stun is the tax on being hit. Stagger is the prize for a correct read. See
[defense.md](defense.md).

## What a hit does

1. **Freeze.** Both bodies hold still for the move's *Impact freeze*, and
   buttons pressed during it are kept. Built 2026-09-26; `tests/impact.rs`.
2. **Interrupt.** Whatever the victim was doing ends. `Hit::interrupts`.
3. **Shove.** A velocity along the blow, plus any launch, decaying while the
   stun runs (`Hitstun decay`).

Everything below changes the third, and how long the second lasts.

## The swell: damage makes the next hit bigger

Smash's percent, in a game whose bar counts down instead of up.

A move's `launch` and `hitstun` in the move table are **what it does to
someone untouched**. Its `knockback` starts a little above the table, at
*Knockback at full health* (1.5). Between fighters, all three grow with the
share of their own bar the victim has already lost:

```
hurt      = 1 - health / full health          (0 untouched, 1 at death)
ceiling   = 1 + swell + blow x share of the bar this blow took
knockback = table x (start + hurt x (ceiling - start)) / weight
launch    = table x (1     + hurt x (ceiling - 1))     / weight
hitstun   = table x (1 + hurt x stun swell x decay^hits in the string)
```

**The shove starts higher and climbs more slowly** (2026-10-21, from play:
"0 damage knockback doesn't feel like you can use it at all"). The start
lifts the bottom of the line, and the ceiling at death is where it was, so a
higher start is a gentler climb rather than a bigger finish. The launch keeps
starting at the table, because the follow-ups into the air (the Champion's
leap after an upcut) are tuned to its height. So early in a round a blow
sends somebody a little flatter than its author wrote; by the end the two
agree again.

Two terms in the knockback, as Smash has: one grows with what the victim has
lost, and one with the size of the blow, so a committed move scales harder
against a hurt opponent than a poke does. Without the second, a jab would turn
into a launcher just by being thrown late.

Damage lands **before** the swell is read, so the killing blow of a round
carries the largest swell there is, and both players see the round end.

Knockback swells far faster than stun does. That gap is the combo design: as a
round goes on the stun grows and moves start to link, and the knockback,
growing faster, throws the victim out of reach again.

### And it fades through a string

Each hit taken without getting a turn back keeps `combo decay` of the hitstun
swell the hit before it had. The move table's own number is never touched, so
a hit always holds you for at least what it says. What a string loses is the
bonus the victim's lost health was paying.

Distance ends a melee string, because the victim is thrown out of reach. A
ranged move re-aims at wherever they landed, so distance cannot end its
string. This does. The count is `Player::taken`, and it clears the moment the
victim is free to act again.

## Weight

Each class divides a fighter's knockback by its own weight. The Bulwark is the
heaviest and the Dual mage the lightest.

For ordinary hits, weight divides knockback and leaves hitstun as authored. Smash derives hitstun from
knockback, so weight moves both; here frame data is authored per move, and a
class-dependent stun would mean the frame table's "on hit" column stopped
being a property of the move. So a heavy takes the same stun and travels less
far out of it, which makes heavies combo food. A platform fighter gives the
same answer.

Weight divides **blocked pushback** too, which is where
[defense.md](defense.md)'s "the Bulwark resists pushback" comes from without
being written twice. It stacks with the shield's own `heavy_pushback`. Blocked
pushback never swells: the swell is about damage taken, and a block takes
none.

## Steering out of a launch

**A fighter launched by another fighter keeps their air control.** That is the
whole mechanic, and it is deliberately not a second one.

Smash calls this directional influence. The game already has the thing it
imitates: Quake air strafing turns your velocity without adding to it. Point
the way you are going and there is nothing to add; point across it and you get
the whole budget. So a launched fighter picks *where* they land, never how
far.

**It may never slow you down.** The air speed cap is about how fast a fighter
may make *themselves* go, and knockback routinely exceeds it. So the flat speed
is put back along the new heading afterwards (`steer_while_stunned`). Pressing
a direction is never worth less knockback than pressing nothing.

**It is an air privilege.** Grounded stun steers not at all: skidding is not a
moment anybody is flying through.

## A grab that launches throws on release

A held fighter is pinned to their captor, with their velocity zeroed every
frame (`drag_the_held`), so a launch handed to them on contact would be gone
before it moved them. It waits instead, in `Player::thrown`: held, you go
where your captor goes; let go, and you are thrown.

No move on 2026-10-21 both grabs and launches, so this changes nothing in play
yet. It is here so the first throw built does not have to discover it. The
Champion's uppercut is the move it was written for: its kit entry once read
"launch, and hold on".

## Where the duel rules apply

The health swell, string decay and steering depend on the attacker being
another fighter. During a hunt the monster's raw shove and launch come from
its attack. Class weight, equipment and the delivered impulse determine
whether a physical hit starts the shared heavy-hit recovery.

## Earlier measurements of duel knockback

`tests/knockback.rs`, the Champion's hammer on open floor before physical recovery:

| Victim | Carried |
| --- | --- |
| Champion, full health | 1.6 m |
| Champion, half | 2.4 m |
| Champion, a fifth | 2.9 m |
| Bulwark, full | 1.1 m |
| Dual mage, full | 2.0 m |

With the shove starting at the table (the first build, the same day) these
were 1.1, 2.2, 2.8, 0.8 and 1.4 m.

## Open numbers

All in the Oven under **Knockback**. None of them can be reasoned out.

- **The swell.** The branch ran +4.5 at death and +5 per blow share, against a
  game whose knockback was half what it is now (the 2026-09-26 pass doubled
  the heavy hits). These start at +2 and +3, so the distances above are about
  what the branch meant. The start, 1.5, came from the first play: at 1 a
  fresh hit's shove was too small to use. Whether 1.5 is enough is the next
  thing to play for.
- **Stun swell +1 at death, decay 0.3.** As built on the branch. Whether a
  Champion string at a quarter bar now links where it did not is the first
  thing to play for.
- **The weights** are the branch's: Bulwark 1.35, Blood mage 1.05,
  Champion 1, Reaver 0.92, Elementalist 0.85, Dual mage 0.78.

## Recovering from a heavy hit

Applies to fighters hit by monsters, fighters and physical hazards. See the
[owner's recovery direction](../context/intent/recovery.md) and the
[simulation](../../crates/sim/src/state/impact.rs).

The stronger of an attack's outward and upward speeds, its authored hitstun,
the fighter's class weight and worn armour decide whether it takes the feet
away. A half-second stun at the threshold speed tumbles an unarmoured
Champion. Shorter impacts need more speed. A late-round damage swell can
carry a light poke farther without promoting it to a knockdown. Grabs and
downward spikes keep their own releases and landings. Guards keep their
footing. A generated charge brings the speed and length of the animal,
while a falling hoof or chest brings its drop height and body size.

After the hit freeze, normal gravity carries the fighter. Once the body
can right itself, a fresh jump in midair restores control on its existing
trajectory. Each doubling above threshold adds helpless time. At four
times threshold the body must come down on a normal arc. A long fall
normally restores control within 90 unfrozen ticks. For a forced fall, the
simulation reserves the level-ground flight time, using launch speed, class
gravity and terminal speed, plus two ticks for discrete motion. The limit
over a cliff is 180 unfrozen ticks.
A recoverable falling body can catch a ledge. Deep water returns the
fighter to swimming.

On landing, the fighter lies low for half the initial air lock. A fresh
jump then takes off, or a fresh dodge with a direction rolls along the
ground. Ordinary footing and armour restrictions apply. Waiting spends
the choice window on the floor and the rise getting up. The body can
take damage throughout that recovery. Further ordinary strikes can hurt
the fighter without refreshing the knockdown. A deliberate downward spike
during flight uses its own landing damage. If a prone or rising fighter
loses the ground underfoot, they regain control as they fall.

The Oven's **Hit recovery** family controls the threshold (8 m/s at 30
frames of hitstun), minimum lift at threshold (40% of jump speed),
earliest midair recovery (8 frames), added helpless
time per doubling (14 frames), prone choice window (20 frames) and
unassisted rise (14 frames). A 20-frame window accepts exactly 20 inputs, including its last tick. The rise then occupies exactly 14 unfrozen ticks at 60 Hz. The
[real-hit tests](../../crates/sim/tests/recovery.rs) compare ordinary
controls from the same contact.

**Wary, and a stagger is never replaced by a knockdown** (2027-01-02, from
review and the gate). A fighter just off a fall is *wary* until their first
grounded, actionable frame: a blow then wounds and flinches (its throw bounded
as for a fall) but cannot floor them again, so a chain of heavy blows cannot
deny every answer to the one before
([decision table](../../crates/sim/tests/recovery_decisions.rs), the
[feel log](feel-log.md)). The Reaver's Plunge is taken the same way: its prize
is a stagger, and a knockdown's frames under it made the stagger 44 or 38
instead of its own; `Fall::from_hit` already refuses a staggered fighter and
the Plunge's hit must not floor before its stagger lands. The wary bit is in
the state hash.

## Not in yet

- **The swell on the view.** The HUD prints `launch xN.N` beside a fighter's
  class between fighters. A real reading, for example the body's outline
  warming as it grows, is the view's to design.
- **Stale moves**: weakening a move that was just used. The stun half of that
  is the string decay above; the damage half is not built.

## A small animal wounds and flinches but does not floor

A bred animal shorter than a fighter (`size_of` height under `body_height()`, 1.80 m) cannot throw one off their feet: `Hit::floors` is false for its blow and
`Fall::from_hit` returns None; the wound, hitstun, freeze and shove are unchanged. Taller ones floor as before. Built 2027-01-02, see
[knockdown by kind](../context/creatures/knockdown-by-kind.md).

## A small animal is thrown by a heavy blow

A bred animal shorter than a fighter that takes a fighter's melee blow over its own threshold (the same rule, weight = its height over a fighter's, floored by `BredThrownWeightMin`, and 2.2 times as tough above the floor, `BredThrownToughness`, so only a heavy blow throws a fighting kind; no armour, no swell) is thrown and floored in the fighter's phases:
Air, Floor, Rise, and then an ordinary creature with a flinch's grace; the fall costs time, not health. A tall animal, the quarry, a swarm and a herd are never thrown. See
[knockdown by kind](../context/creatures/knockdown-by-kind.md#small-animals-are-thrown).

**A bred animal that is carried over an edge falls** (2027-01-02; the owner: "a well timed dodge near the edge is a way to beat the fight"): only when something carries it (its own committed lunge, a Charge, Rush or Pounce, a throw, a shove). A body that merely walks stops at an edge as it always did, and the world never empties itself. Over a drop of more than `StepUp` it goes into the same Air phase at its own run, falls under the fighter gravity and
lies and rises as a thrown animal does, at no cost in health. A land body that lands in water over its head (its height or the 1.6 m swim depth, the less) is gone with no carcass: **beaten, as any kill, if a fighter is within `bred_far` of it** (its slain bit is set and it does not wake again until the pool is reset), otherwise swept (not credited, at home again within 10 s). See [falling off a ledge](../context/creatures/knockdown-by-kind.md#small-animals-are-thrown).
**The dodge decides the fall** (coordinator's ruling, 2027-01-02): a lunge that **hit a fighter** (its record's `struck` bit) does not go over; at the last frame before its posed root would pass over the lip it stops there and goes into its recovery (no fall, no beating, the fighter hurt). Only a lunge that hit nobody, because its fighter dodged, goes over.

