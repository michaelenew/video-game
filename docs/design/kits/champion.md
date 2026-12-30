---
status: implemented
decided: 2026-09-10
rebuilt: 2026-09-12
chained: 2026-09-14
shaped: 2026-09-15
weighted: 2026-09-26
reworked: 2026-10-12, and from play 2026-10-13 (exploration 0015)
pressed: 2026-10-20
formerly: Bellator, Shifter
sources: docs/archive/combat-design/shifter-skills.md
depends: ../champion.md
---

# Champion — kit

**Identity.** Range bands and flow, in three dimensions. Three weapons on three mouse
buttons, a three-hit string where every hit is a free choice of all three, a dash that
changes what all three of them do, and an air game that is the point of the class rather
than a place it visits.

## The rework -- 2026-10-12

From three of the owner's replays: the reward lived at the string's third hit,
and against a creature that guards the third hit almost never arrived (three
finishers landed of thirty thrown); Rush was barely faster than a dodge; and
nothing carried from one exchange to the next, so the right play was to hold
range and poke. The design and its three rounds of answers are
[exploration 0015](../exploration/0015_champion_momentum_and_the_charge.md);
what was built, in one place:

- **Rush** is 32 m/s for 12 frames, **braced**: a blow through most of the run
  costs half and does not stop him, one in its last four frames costs nothing
  (once a run), and 150 taken over a run breaks it. Running into a body is
  **the shoulder**, the string's first hit -- the next click is the second
  link. A third hit that lands **refunds** the Rush. The Rush stab carries what
  it catches along the rest of the run. (`state::brace_the_rush`,
  `World::shoulder`.)
- **The Beat** (a rhythm since 2026-10-20, from play): the next link pressed
  in the **sweet spot** of the window is a **true link** -- 20% more damage, 4
  more frames of freeze. The window is the chain's 26 frames counted from the
  moment he may act again (a landed link's earliest cancel, a whiffed one's
  end), and the sweet spot is `Beat, falls at` a third of the way along it,
  `Beat, lasts` 6 frames wide -- **the same frames for every weapon**: a slow
  weapon is slow by its swing, never by its beat. Only the gap's first press
  counts: a press before the sweet spot spends it, so mashing never finds it,
  and as soon as possible is an ordinary link. **It carries through the
  third**: after the third hit the window runs on, a press throws the next
  string's first hit, and on the beat that first hit is a true link too. It
  used to be a press inside the last link's impact freeze -- as soon as
  possible, which mashing found. (`find_the_beat`, `beat_clock`.)
- **Tap to combo, hold to finish** (2026-10-13): any link whose button was
  pressed for it and is held for 12 frames from the press -- about a wind-up --
  is that weapon's **finisher** (`moves::Charge::Heft`), at any place in the
  string, and it ends the string. A press a little long is still the tap; a
  wind-up shorter than the hold waits at the top for it, and Rush takes it back.
  The finishers' own wind-ups are short; their recoveries are the price.
  **Linear play is tapping**: a button held down is a finisher.
- **The finishers**, the first and second links' and then the third's, which
  are the grand finishers:

  | | Full charge, hit 1 or 2 | Full charge, hit 3 |
  | --- | --- | --- |
  | **Sword** | **Crescent** -- a 10 m blade of light down the crosshair's line | **Thousand Cuts** -- a 7 m run through them; six cuts land on the line a beat later, the last throwing up |
  | **Hammer** | **Shockwave** -- a 5 m ring of broken ground that throws up what it passes | **Meteor** -- a leap to where the crosshair is, a 7 m crater, a creature knocked off its feet |
  | **Spear** | **Repel** -- the pole swung flat all the way round him: little damage, a long shove clear (it replaced the Comet, a lunge, 2026-10-13: a dash on every hold let him go everywhere hitting things) | **Heaven-piercer** -- the spear thrown; it pins the first body it stops in and he rushes after it and tears it out |

- **Momentum** (2026-10-13): a meter on him, fed by every blow that lands --
  on a fighter, a creature or a critter -- and more for a different weapon from
  the last, a true link and a finisher; held two seconds, then drained; a blow
  taken costs 30 %. It makes every hit he lands worth up to 20 % more (against
  a creature, damage that adds no strain: what staggers is Break's to say).
  **Every finisher spends all of it**, whatever is in it, and is worth its share
  of 75 % more damage and a bigger effect and 40 frames more stagger; a full
  meter spent knocks a fighter down and a creature off its feet. It never
  changes where a finisher goes. On the HUD under his health, and as a glow on
  the weapon in his hands -- ember, *Heated*, *Blazing*, white at full.
- **The string in the air** (2026-10-13, from play): the aerials and the
  takeoffs count in it, so ground, jump, third is three hits, in rhythm, and a
  jump no longer ends it. With two hits behind him an aerial is the third: it
  ends the string and refunds the Rush like any third, and held it is the grand
  finisher (the ground's third links thrown from the air were tried: the hunt
  bots struck a creature's back a quarter less often). **The aerials hold too**: held, an aerial is
  its weapon's finisher for its place in the string. In the air the Crescent
  keeps whatever speed the jump had; the Shockwave and the Meteor slam him
  back to the floor at 30 m/s, down the crosshair inside a cone round straight
  down, and break the ground where he lands.
- **A hold is one press, held** (2026-10-13): let go of a link's button once
  and that link is a tap, so a click during a wind-up is the next hit and never
  this one held. And the meter does not drain while a hold winds up.
- **Only a press throws a link** (2026-10-20, from play): a button held down
  throws the one move it was pressed for -- held, its finisher -- and nothing
  after it. It used to run the whole string by itself, over and over, which
  left nothing to count and nothing in rhythm. A press is **kept** for
  `Chain, a press waits for its link` (10 frames) whether or not the button is
  still down, and comes out on the first frame its link may; a tap made
  earlier than that is lost. (`Fury::fresh`, `state::champion_weapon`.)
- **The tempo bar** (2026-10-20, a training aid): under the momentum bar and
  the same size, the window for the next hit, emptying from the left from the
  moment he may act again, with two ticks round the Beat's sweet spot a third
  of the way along. It is one colour, the colour of the hit the next press
  throws: dull for the first, warmer for the second, vivid for the third --
  and after the third it drains in the first's colour, since the beat runs on
  into the next string. Under it, *Hit:* and three pips in those same three
  colours, empty until that hit lands -- so landing a hit moves the colour off
  the bar into its pip. It gives no early or late feedback; that is for the
  swing and the sound to reward, later. Every mark is read off the rule it
  draws (`state::tempo`). And the three hits look different: each swing's
  trail is bigger than the last's and the third's is gold, with a gold flare
  at the weapon's head while it comes.
- **The Rush goes toward the crosshair** (2026-10-13): flat along the floor
  toward the spot the crosshair is on (`aim::racing_path` from his feet), not
  where the stick is held.
- **Break**: against a creature his hammer blows and third links count double
  into its strain, true links half again, full charges triple -- and a full
  charge's extra goes half into poise. He is the class that puts a creature on
  the floor.
- **The Clash**: a finisher's or Earthbreaker's active frames, or a Rush's last
  frames, meeting any blow in the game -- decided where every blow lands on a
  fighter (`state::apply_hit`), so no attack needs a line of its own -- spend
  it, and he takes nothing. Whoever threw it is knocked out of it: a creature
  mid-swing that reaches him flinches, a critter mid-attack is knocked out of
  it, a fighter within 6 m is staggered. Two fighters' blows meeting where one
  is his: the longer impact freeze wins outright, and equals bounce apart.

Also fixed in the building: **a chain link that landed on a creature never
confirmed the chain**, so every string against a creature paid every recovery
in full. It does now.

## The grid

The whole input scheme, and it is worth reading as a table rather than as a list of
nineteen moves:

| | Left click | Middle click | Right click |
| --- | --- | --- | --- |
| **On foot, hit 1** | Sword — a diagonal, stepping in | Hammer — arc down | Spear — a one-armed jab |
| **On foot, hit 2** | Backcut — the same, off the other shoulder | Uproot — torn up out of the floor | Skewer — wind up, then dash |
| **On foot, hit 3** | Upcut — rising, off a short dash | Earthbreaker — the guard break, and it launches | Whirl — the shaft round the whole body |
| **In the air** | Air sword — the arc rolled vertical | Air hammer — wind up, then spike | Air spear — a fan around the aim |
| **Rushing** | Rush slash — cut as you go past | Rush sweep — dragged along the floor | Rush stab / Pole vault |
| **Leaving the floor** | Rising cut — up and away | Uppercut — launch, and hold on | Pole drive — the floor throws you |

**The button is the weapon and never changes meaning. The row is the situation.**
That is the entire thing a new player has to learn, and it is why nineteen moves fit on
three buttons with one modifier: you never choose a move, you choose a weapon, and the
situation chooses the move.

The nineteenth move shares right click with the Rush stab and is separated by where you
are pointing — a spear put into the ground vaults, a spear levelled at somebody stabs.
That is the only overloaded input in the class and it is the honest one: a pole vault *is*
a spear planted in the floor.

`Q` is unassigned. The class's identity is the three weapons and the dash, and there is
nothing left that wants a key.

## The chain — rebuilt 2026-09-14

**The first three rows are one three-hit string, and every hit is a free choice of all
three weapons.**

Connect with anything in the first row and the same three buttons throw the second row;
connect again and they throw the third. Nothing remembers what the previous hit was made
of, so *sword into spear into hammer* is an ordinary thing to do — and it is the class
fantasy written as a move list. One haft, three heads, chosen a hit at a time.

### Why the weapon being free is the whole point

Each weapon owns a different piece of space — the sword owns width, the hammer owns the
line underneath, the spear owns distance — so a **mixed** string covers three different
volumes in three beats and a **pure** one covers the same volume three times. Against
somebody moving, that is not a flavour choice, it is the difference between the third hit
landing and the third hit whiffing. Nothing has to reward mixing for mixing to be correct;
the shapes do it.

The frame data does one small thing on top of that, and it is deliberately small. **A
connected link cuts its own recovery short so the next one can start, and swapping weapons
cuts it shorter than repeating one** — because the head is re-formed out of the
follow-through rather than re-chambered. On the sword that is three frames against six; on
the hammer six against twelve. Linear play stays completely viable, which is the "strong
when played linearly" half of [the design](../champion.md#identity); mixing pays a little
better, which is the other half. The two knobs are `Chain, recovery owed on a swap (%)`
and `…on a repeat (%)` in the Oven, and setting them equal turns the incentive off without
changing anything else.

### The chain is a hit confirm

**A blocked, parried or whiffed link pays its whole recovery.** The string still continues
— the button does something, which matters — but it continues at the speed the frame table
prints rather than at the cancelled speed.

Three things fall out of that, and all three are load-bearing:

- **Every number in the frame table stays true.** On-block advantage is measured from the
  full recovery, and against a defender who blocked, the full recovery is what you pay. A
  cancel available on block would have quietly made half the kit plus on block.
- **Blocking one hit is worth doing.** It costs the attacker about thirteen frames across
  a three-hit sword string, which is a real window rather than a moral victory.
- **Whiffing is still punishable.** Throwing the opener at nothing and continuing anyway is
  a choice you can make and a choice you can be hit for.

### What a string costs and what it buys

| | Frames, start to free | Damage | Ground closed | Character |
| --- | --- | --- | --- | --- |
| Sword ×3 | 77 | 236 | 2.3 m | The fast one, and the one that walks into them |
| Spear ×3 | 120 | 255 | 2.0 m, most of it in one hit | Holds them off, crosses the gap on its own terms, and ends with them four metres away |
| Hammer ×3 | 173 | 295 | 3.1 m | The slow one, the heavy one, and it ends in the air |

Frames include the impact freezes, which the string spends as well: twelve of the sword's,
nineteen of the spear's and thirty of the hammer's.

**The hammer is the slowest string and, since 2026-09-26, the most damaging one.** It used
to be the least, on the argument that "heavy" meant stagger rather than numbers, and the
result was a weapon that was slow *and* soft and felt like neither. What makes a weapon
read as heavy turned out to be three things the sword does not have: a long wind-up you
can see coming, a blow that **sticks** — both bodies held still for a beat when it lands —
and a body that goes somewhere when it is hit. The hammer has all three now, and a string
that costs over two and a half seconds has to pay for them. See
[feel-log.md](../feel-log.md) for 2026-09-26.

**"Ground closed" is a fourth column now, and it is the one that changed the class.** A
move may carry the body forward (`Move::step`), and six of the nine do. So the question a
player is answering is no longer only "which volume covers where they are" but "which of
these am I willing to end up standing in the middle of" — and the two weapons at the ends
of that are the sword, which closes on every link, and the spear, whose opener and finisher
close nothing at all.

Live numbers: `cargo run -p sim --bin frametable`, which prints the step, the knock-up,
how far a clean hit shoves somebody in metres and how long it freezes beside the frames.

**A string dies** if you stop swinging for about half a second -- counted, since
2026-10-20, from the moment you may act again, and running on past the third hit into the
next string's first -- if you are hit, if you block, or if you dodge. It survives a Rush, which is worth knowing:
one charge buys you a reposition in the middle of a string, and the grace window keeps
running while you dash.

### The rhythm, and it is a different rhythm per weapon

The three strings are not three copies of one shape. **The rhythm is part of what a weapon
is**, and it is the second thing a player learns about each of them after the volume:

| | Hit 1 | Hit 2 | Hit 3 | The shape of it |
| --- | --- | --- | --- | --- |
| Sword | 6f, 64 | 5f, 72 | 9f, 100 | fast, faster, fast — nothing here takes long |
| Hammer | 20f, 70 | 16f, 85 | 26f, 140 | slow, slow, slower, and it ends in the air |
| Spear | 10f, 60 | 18f, 80 | 12f, 115 | poke, **read me**, clear the ring |

### Weight: the freeze and the shove — added 2026-09-26

Two more columns decide what a weapon *feels* like, and neither is the damage.

| | Freeze, hit 1 / 2 / 3 | Shove, hit 1 / 2 / 3 |
| --- | --- | --- |
| Sword | 3f / 3f / 6f | 0.4 m / 0.4 m / 0.8 m, and a knock-up |
| Spear | 4f / 7f / 8f | 0.8 m / 1.0 m / **2.5 m** |
| Hammer | 9f / 8f / **13f** | 1.0 m / 1.2 m / 1.5 m, and a knock-up |

**The freeze** is how long both bodies hold still when a blow connects — the thing fighting
games call hitstop. It is the difference between a swing that passes through somebody and
one that *hits* them, and the order is the order of the weapons' mass: the sword's cuts
barely catch, the spear's point catches, the hammer sticks. Both bodies freeze together,
so it moves no frame-advantage number, and a button pressed during one is delivered on the
frame after. Pinned by `the_heavier_the_weapon_the_longer_it_sticks` in
`crates/sim/tests/feel.rs`.

**The shove** is how far a clean hit carries somebody standing on the floor. The sword's is
less than its own step, so a sword string walks them backwards and you stay on top of
them; the spear pushes them out towards its tip, which is where it wants them; the hammer
moves them furthest of the three openers. Until this pass a sword cut moved somebody
fifteen centimetres and the heaviest link in the chain under a metre, which is why nobody
could see knockback at all.

The sword's second hit is faster than its opener because the weapon is already moving. The
spear's is **slower**, and it is the only hit in the chain that is past a human reaction:
you are meant to see it coming and have to do something, and what it buys for that is the
biggest on-hit advantage in the kit.

Each finisher also does something the first two do not. **Upcut** rises, and it pops whoever
it catches off the floor — a cheap way into the air, which is the sword's job. **Earthbreaker**
is **unblockable**, which is this class's answer to a turtle, and it **throws them up**.
**Whirl** is the only volume in the game that threatens behind you, and it clears the ring:
two and a half metres of shove, the furthest of any link in the chain.

## The takeoffs — a weapon on the way off the floor

**When a click is a takeoff — 2026-10-05, from play.** It was "the jump button down, and
eight frames after", and a hair either side of that edge was three different moves: a
rising attack from a metre up that sailed over heads, the one from the floor that was
meant, or a grounded swing followed by a buffered rising attack nobody asked for. In the air
the aerial came out as soon as the eight frames ran out, so the hammer's spike could come
out before the apex. Now:

- **On the floor, and in the first four frames of a jump** (`Rising attack, still from the
  floor`), space and a weapon in either order is the rising attack **from the floor**. A
  weapon clicked up to six frames before the jump (`Jump after a click still rises`) turns
  into it, its lockout handed back; one clicked just after puts him back on the floor he
  left, under half a metre, hidden by the plant the move starts with.
- **In the air, holding space is the rising attack**, once per trip off the ground. A
  rising attack thrown from the floor is that trip's one. Space up, it is the aerial, rising
  or falling alike.

A crouch before every jump was tried first and reverted the same day: three frames of delay
on every Champion jump changed how all of his jumping felt, which was not what was asked.

Press a weapon on the same press as jump and you get that weapon's **takeoff** instead of
its grounded or airborne move. Three moves, one per weapon, and they are three different
reasons to leave the ground:

| | What it is for |
| --- | --- |
| **Rising cut** (sword) | An angled slash up and forward, and the hardest hit of the three. No grab, no boost, nothing else in it — and a long fall if it misses |
| **Uppercut** (hammer) | Launches, and *holds on*: both fighters leave the ground together. Press space again and you both go higher, once |
| **Pole drive** (spear) | The butt of the spear cracked into the floor at your own feet. The least damage in the class and the most height, plus a shove in whatever direction you are holding |

Read from behind they are a **diagonal**, a **column** and a **vault**, which is how you
tell which one somebody threw while all three are in the air.

**The window is a few frames wide**, because "attack as you jump" is one intention and two
buttons and nobody presses two buttons on the same frame. Jump then weapon is the window;
both at once is the same frame. A takeoff spends the window, so one jump buys one of them.

Aboard the creature there are no takeoffs: jumping is how you leave its back, and a move
that spent the jump on an attack would take that away.

## What replaced the form toggle

The form used to be a **mode**: a key cycled hammer → sword → spear, and the form
multiplied the reach, damage and recovery of one shared three-move table. Nine numbers,
three moves, one button to rotate between them.

That is why the class read as linear, and the reason is worth stating because it
generalises. **A multiplier cannot make two moves feel different, because it does not
change what they do** — it changes how much. A spear with 1.55× reach is a sword that
reaches further, and a hammer with 1.35× damage is a sword that hits harder, and all three
of them were the same swing with the same shape at the same height. The choice between
them was arithmetic, so playing the class was arithmetic.

The weapons have their own moves now, with their own frame data and — the part that
actually carries it — **their own shapes**. See [Hitboxes](#hitboxes).

## The three weapons

The openers, which are what a weapon is before you have committed to a string:

| | Reach | Steps | Startup | Recovery | Damage | On hit | Character |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **Sword** | 1.85 m | 0.55 m | 6f | 9f | middling | +1 | **Move while you hit.** The fastest thing in the class at both ends, it keeps most of your walk, and it takes half a metre of ground whether it lands or not. |
| **Hammer** | 1.7 m | — | 20f | 26f | most | +11 | The crowd-control tool and the string *starter*. Longest stagger and longest freeze in the chain, a wind-up you can see from across the arena, and it slows you to a crawl. |
| **Spear** | 3.4 m | — | 10f | 14f | least | +2 | **Neutral.** The longest reach in the game, thrown one-handed, and it leaves you standing exactly where you were. Thin, and it goes over a crouching opponent. |

Read the "steps" column next to the reach: what the sword actually threatens is **3.4 m**
and what the spear threatens is **4.15 m**, so the spear still owns a band the sword cannot
touch — but the sword is the weapon that *arrives*, and after one you are half a metre
deeper than you started. That is the real difference between a spacing weapon and a closing
one, and it is a difference about where you end up rather than about how far you reach.

The hammer's +11 on hit is the whole of its job — it is the move that starts the exchange
the sword finishes. It used to do the least damage of the three, on the argument that heavy
meant stagger rather than numbers; since 2026-09-26 it does the most, because a hit you
wind up for a third of a second and then feel land has to be worth it. See
[What a string costs](#what-a-string-costs-and-what-it-buys).

**The openers and the second hits are the softest things the class throws, on purpose.** A
hit that shoves somebody out of range of the next one has ended the string whether or not
the game says so, so the knockback lives on the finishers. That rule is pinned in
`crates/sim/tests/feel.rs` as
`the_first_two_hits_leave_somebody_standing_where_the_third_can_reach_them`, and it is the
thing most likely to be broken by an innocent-looking retune.

Live numbers: `cargo run -p sim --bin frametable`.

## Moves that carry you

Six of the nine chain links move the body themselves, down the facing the move locked, and
it is one number per move (`Move::step`) rather than a per-class rule:

| | Hit 1 | Hit 2 | Hit 3 |
| --- | --- | --- | --- |
| Sword | 0.55 m | 0.55 m | 1.2 m |
| Hammer | — | 0.5 m | 1.5 m |
| Spear | — | 1.8 m | — |

**It is spent by the time the weapon lands.** The drive starts a few frames before the
hitbox appears and finishes on the frame it does, so the weight arrives with the blade;
what happens afterwards is momentum bleeding off through the recovery, which is the
follow-through rather than the step. That rule is what stops a slam sliding a metre past
its own crater with its head already in the floor.

**It is added to the stick, not substituted for it.** A cut thrown while strafing comes out
diagonally instead of snapping to the front, and one thrown while backing off is blunted —
you chose to give ground. That is most of what "you can move while you swing it" is worth
on the sword, whose mobility is the highest of the three anyway.

## Hitboxes

Every other class in the game swings a **disc at arm's length**: a flat circle at a fixed
distance in front, live for the whole active window, with no top and no bottom. The
Champion's are **capsules** — a line from the hand to the head of the weapon, thickened by
the move's radius, which moves over the active frames the way the weapon does.

That is the change that makes the three weapons different to *play* rather than different
to read:

- **The sword cuts corner to corner.** Down from over the right shoulder to past the left
  hip, then the mirror of that, then up the line the second one came down. A cut that is
  either level or vertical has to choose between owning the width of the front and owning
  the height of a body; a diagonal owns both, which is why a swordsman throws one — and
  it is why the sword is what you reach for when you do not know where they will be. A
  fighter standing inside the arc is caught by the haft; one beyond the tip is not caught
  at all.
- **The hammer sweeps down**, from over the head to floor level, in the vertical plane you
  are aiming along. It owns the line underneath it — including things low enough that a
  sword passes over them — and it owns nothing at all off that line.
- **The spear is a line**, extending along the aim over its active frames. It owns
  distance, and it is thin enough to miss with. Its finisher spends the same length the
  other way round, swept flat all the way round the body at knee height: still a line, and
  now the circle the line draws.

**The shape belongs to the weapon rather than to the move**, and what that has to mean is
precise: **no two weapons ever put out the same volume**, so the shape on the screen always
names the weapon. That is what makes nineteen moves learnable, and it is what
`no_two_weapons_ever_put_out_the_same_volume` in `crates/sim/tests/feel.rs` pins.

It is *not* that a weapon's three links are identical, and that claim was retired on
2026-09-15 for reasons that pull in both directions. The sword's two openers are mirror
images of each other, which is the whole of why the string flows — the first finishes where
the second starts. And the spear's finisher leaves the thrust behind entirely, because a
sweep round the body is the one thing a three-metre pole can do that nothing else in the
game can, and the spear had no answer to somebody who had already closed.

The exceptions outside the chain are the situations that take the plane away. Off the
ground there is no floor to cut across, so the sword rolls its arc into the vertical and the
spear sweeps its fan flat around the aim; and a Rush slash is thrown at a line of people you
are running through, which is a horizontal cut by definition.

**The clip and the volume are checked against each other**, which nothing in `sim` could do
on its own: `the_champion_swings_the_weapon_the_player_can_see` in
`crates/view/tests/kinematics.rs` reads the drawn weapon off the baked clip and the hit
volume off the live simulation and fails if they disagree about up or about sideways. It
found the spinning finisher sweeping one way in the animation and the other in the hitbox
the first time it ran.

Because a capsule has a top and a bottom, **height is now real** for this class: an attack
thrown from the air can miss somebody standing under it, and one aimed at the floor can
reach somebody below you. That is what makes the air game below possible at all.

## The weapon you can see

> **One weapon, shape-shifting (2026-10-13).** The class was always meant to have *one*
> weapon that changes shape, not three weapons carried at once. It is drawn that way now: a
> golden, mercurial liquid that coils up her right arm between moves and, in the middle of a
> move, runs into the shape of whichever weapon threw it. Nothing about play changed — the
> buttons, the moves, their frames and their volumes are exactly what they were. What follows
> is the whole of how it is drawn.

Until 2026-09-26 no weapon was drawn at all. The only thing on the screen during a swing was
the capsule, as a glowing rod the width of its radius, which made the three weapons the same
stick at three lengths — and a player who says he cannot feel the difference between the
hammer, the spear and the sword is reporting exactly that. A silhouette is the cheapest tell
there is: it is read from across the arena before a single frame of the swing has been. So
each shape the weapon takes is drawn as the thing it is, and drawn to be **unlike the other
two at a glance** (`crates/view/src/arms.rs`):

- **The sword** is a longsword: a pommel, a grip long enough for both hands, a crossguard,
  and a straight bright blade tapering to a point, about 1.2 m from the hand. Middling in
  every dimension, because it is the middle weapon.
- **The hammer** is short and top-heavy: a 1.35 m haft and a big square head set across the
  end of it, flared at both faces. It is the only shape with its mass at the end.
- **The spear** is nearly twice either of them — 2.9 m of thin shaft, a leaf-shaped head and
  a collar under it. A line, which is what its volume is.

All three are the same gold: pale and polished where the liquid has set into an edge, deeper
where it has set into a haft or a grip. They differ by shape alone, which is the point.

**Between moves it is none of them.** The liquid is a coil, three turns of a gold band wound
up her right arm from below the shoulder, past the elbow, to the wrist, and bending with it.

**In the middle of a move it becomes the weapon, in a few frames.** When a move calls a
weapon, the liquid runs off her hand into its shape: the wrist end of the coil leaves first
and reaches out to the tip, the shoulder end arrives last at the butt, and the solid pieces of
the weapon thicken out of the line the drops have drawn, nearest the hand first. It takes
`arms::FORM_IN` frames (five) or the move's startup, whichever is shorter, so **the weapon is
always whole by its first active frame** — the shape you see on the cut is the shape you were
hit by. Calling a different weapon while one is out is the same thing between two shapes: the
sword's blade thins and runs into the hammer's head over the same few frames.

**After a move it keeps its shape for three seconds** (`arms::HOLD`, 180 frames), carried
the way that weapon is carried (below), so whoever is watching gets a good look at what it
is. **Then it melts back slowly** — `arms::MELT`, 80 frames, about a second and a third — the
tip thinning first and the drops running back up her arm into the coil. The hold and the slow
melt are deliberate: the change *into* a weapon is quick because it is in the middle of a
fight, and the change *out of* one is slow because that is when there is time to read it.

**It is drawn from the snapshot.** How solid the weapon is comes from five animation clocks
in `sim::class::Quicksilver` (four packed bytes in `Mechanic::Forms`) — frames since the weapon was last called, frames since her
last move ended, and what those were when it was called, so the renderer knows what it is
running *from* (a coil, a half-melted sword, a whole spear). No rule of combat reads them.
They are in the snapshot for the reason every animation clock is: a morph run off the
renderer's own clock would replay differently each time a rollback re-simulated the frame it
started on. `SHOT_FORM=hammer,0` starts a capture with a whole hammer out, and
`SHOT_FORM=spear,130` with `SHOT_FRAME=90` lands halfway through a spear's melt.

**The weapon in her hands is where the hit test is.** On every active frame its tip is the far
end of `state::hitbox`, exactly, and it runs back from there through her leading hand — the
rule the Blood mage's scythe keeps, for the reason the debug overlay keeps it. What gives
when the volume reaches further than the weapon at rest is the part a hand could slide along:
the spear's shaft and the hammer's haft run through the leading hand rather than being held at
one point, and the sword's blade — which nobody slides a hand along — is drawn to the length
of the cut. The hammer is only drawn so much longer than itself; the one frame at the top of
an overhead whose volume reaches further than that is pointed at and not reached. Through the
wind-up and the recovery the weapon lies along the line of her two hands, head beyond the
right one, which is the convention every grip in `anim::clips::champion` is authored in. While the
shape holds after a move she has no idle of her own — she stands and walks on the clips every
class shares, whose hands are not on anything — so the weapon is carried the way that weapon
is carried, off her right hand: the sword up and forward in a low guard, the hammer's head resting on the
floor at her side with the haft leaning up into her hand, the spear stood upright with its
butt on the floor and its head well over hers.

**The rod became a trail, and the trail is the blade's path** (2026-10-20). Every picture,
where the weapon is drawn is remembered (`view::trail::Path`), and the arc is that path joined
by a curve (`view::trail::ribbon`) and painted by its own shader (`game::swing`,
`swing.wgsl`): a crescent, full at the blade and drawn to a point behind it, a hot line where
the edge passed, fine streaks fraying at the tail. So **the head of the arc is the blade on
every picture**, through the wind-up, the cut and the follow-through. An arc taken from the hit
volume, as the first one was, was somewhere the sword was not: the volume is out for three
frames, it is not where the weapon is drawn through the wind-up and the recovery, and it moved
once a frame while the picture moved between. Between two frames the weapon itself turns about
her hand from where it pointed to where it points (`arms::champion_arms_between`), so a cut
sweeps rather than ticking round in three jumps. The arc is dark through the wind-up (its
lead-in), full while the volume is out, and out over three frames of the follow-through, so the
lift back to guard is not drawn as a second cut; what the cut drew wears away behind the blade
over six frames. Each weapon has its own colour: icy blue for the sword, a hot ember for the
hammer, a thin blue streak for the spear; and each hit of the string reaches further in along
the weapon than the one before, the first never quite solid, the third and the finishers in
gold whatever threw them (`arms::band_at`, `arms::place_in_string`). The debug overlay (F1) still draws the capsule itself.

`crates/view/tests/arms.rs` holds all of this: the weapon whole, its tip on the volume's far
end and the leading hand on it on every active frame of the chain; the arc's head on the
blade and its glow through the cut; a change of shape inside
`FORM_IN` frames with no liquid lost between the two; the shape kept for at least two seconds
and melting over at least three quarters of one without a jump; the coil on the arm, both
bones of it; the three silhouettes apart (the spear far the longest, the hammer's head
outweighing everything on the other two); and nothing drawn on anybody else.

## Rush — `E`

A dash on a single stored charge. Six metres in twenty frames, in whatever direction you
are holding — not where you are looking, so it retreats and sidesteps as well as it
approaches.

Two things it does:

**It is the universal cancel.** Spent from a recovery it ends the recovery. This is the
class's "break my own pattern" tool, and it is what turns two moves into a combo: the
hammer's twenty-two frames of recovery are the price of its stagger, and Rush is how you
decline to pay it, once.

**It changes what the three buttons do.** While the dash runs, the mouse buttons throw the
Rush moves rather than the standing ones, and rushing beats every other row — a Rush move
is the one you spent a charge to reach, and a jump or a set of feet in the air should not
take it away from you.

Getting hit ends the dash. One charge, on a recharge, so spending it is always a decision.

**A Rush does not end a string.** The grace window keeps running while you dash, so one
charge buys a reposition in the middle of a chain: open, cancel the recovery, cross four
metres, and finish from somewhere they were not expecting the third hit to come from.
Throwing a *Rush move* does end it, because that is a different weapon in a different
situation.

### Rush slash — left click

Does not stop the dash. One long active window that re-arms every few frames and
alternates direction, so you cut two or three times as you run past. The samurai walks
through a line of people and they fall over behind him.

This is the only move in the game that hits more than once, and it is the only one for
which "on hit" means nothing — the exchange is not over when it connects, it is still
swinging.

### Rush sweep — middle click

The hammer's answer to somebody you are running at, and it is the one that goes
**underneath**. The head comes down outside the lead foot, scrapes the floor across the
whole front, and comes back up behind the hip without the run ever stopping. It does not
slow the dash.

The Rush row is three answers to the same question, and they are three heights: the sword
cuts across at chest level, the spear stops and puts everything into the point, and this
one owns the floor. Somebody crouching under a run-through, or standing on a ridge along an
animal's back, is what it is for.

It took this slot from the uppercut on 2026-09-14, which moved onto the hammer's **takeoff**
— see [The takeoffs](#the-takeoffs--a-weapon-on-the-way-off-the-floor). The reason is worth
keeping: a launcher behind a charge is a launcher you often do not have, and the loop the
whole class is built around started with a resource check. It starts with a button now, and
the charge is free for the reposition it was always better at.

### Rush stab — right click, level

The one Rush move that stops. All of the dash goes into the point: the longest reach and
the biggest single hit in the class, and the longest recovery to pay for it.

### Pole vault — right click, aimed at the floor

Not an attack. It has no hit volume at all. The spear goes into the ground, the run becomes
height, and you come off it higher than a jump reaches with most of your forward speed
intact.

It is a way *into* the air on a class whose best moves are up there.

## The Bear -- his ability (2026-12-26)

**Written for the intro's fight** ([the plan](../../world/intro/systems-plan.md),
scene 2 beat 3 of [the script](../../world/intro/script.md)). **Its balance, what
it costs and how it is earned are for later, and it is not on any player's
button yet**: it is pressed by a word on the wire (`Travel::ABILITY`), which a
developer sends with `0` (and a film with `X` in `SHOT_PRESS`).

A slow two-handed overhead with the hammer, a long wind-up you can read, and a
bear of pale light rears over him, about three times his height, a little
behind him. His blow is an ordinary upright swing; as it comes out the bear
swings one great paw with him, and the paw and foreleg come down along the same
line about seven metres out (`Effect::bear_arm`), hit each body once, hard,
with a long freeze. While he is held in that freeze the bear is held too.
Standing, it comes down on the floor ahead of him; off the ground it follows
the look, as the air hammer does, and he hangs through the wind-up. Its
numbers are the `Bear,` knobs in the Oven and the `Bear` row of the move table.

On a harpoon cart the same foreleg can shear a line at the engine pivot.
It must pass through the attachment point while the iron is fast or taut.
Check each side separately. A flying iron has no purchase. The cut releases
the load and the crew can reload as after an axe cut. There is no shield or
arrest of momentum. See [the recorded attempt](../../world/intro/script.md)
and [the two-engine test](../../../crates/sim/tests/irons.rs).

## Aerials

The three buttons again, and the three moves are what the air game is made of.

**Air sword.** The same arc, rolled into the vertical — down across the opponent rather
than across the front of your own body. Fast, cheap, and it shoves you the way you are
holding, so it is part of air movement rather than a pause in it.

**Air hammer.** Twenty-two frames of startup, which is the slowest thing the class has and
demands a read rather than a reaction. Against somebody **already off the ground** it does
two things at once: a much larger knockback, because a body in the air has nothing to brace
against, and a **spike** straight down. Then the floor charges them for the landing —
damage proportional to the speed they arrive at, and a stagger while they get up.

**Air spear.** A wide fan swept around wherever the mouse is pointing, left to right. Mid
range, small knockback, and **if it hits anything it kicks you the way you are holding.**
On contact rather than on the throw, which is the difference between a movement option and
a reward: you get the reposition for catching somebody.

## Playing it

The class is three loops, and they share a first beat.

**The string.** Three hits, and the decision is which weapon each one is:

> **Hammer** (twenty frames of telegraph, the longest stagger in the kit) → **Skewer**,
> because they backed off and the spear is the only thing that both reaches them there and
> crosses the ground on the way → **Upcut**, because it comes up under somebody who is
> trying to get out and it pops them.

That is the whole class in one sentence: you are choosing a *shape* per beat against where
they actually are, and the string is what gives you three beats to be right about. The
weapon also decides **where you are standing when it is over**, which is the half of the
choice that arrived on 2026-09-15: a sword string walks you 2.3 m into them, a spear string
holds you off and then crosses 1.8 m in a single beat, and the hammer's finisher puts both
of you in the air.

**The air.** The string is how you get the first hit; the air is what the third one buys,
and there are two doors into it now:

> **Hammer** (+11 on hit) → **jump + hammer** = **Uppercut**, which launches and carries
> them up → **space**, taking the exchange higher → **air hammer**, which spikes them into
> the floor → they land staggered, and you are on top of them.

> **Anything** → **anything** → **Earthbreaker with jump pressed during it**, which throws
> them up harder *and takes you with them* → **air hammer** on the way up → the same
> landing, off the end of an ordinary string rather than off a takeoff.

The second one is new and it is the cheaper door: it costs no Rush charge and no takeoff
window, only the twenty-six frames of telegraph Earthbreaker was always going to cost you, plus
a button pressed while it winds up. Decline the press and the same move is a knock-up and a
reset — which is the ordinary, safe thing to do with it.

Every step is a decision with a cost. The hammer is twenty frames of telegraph. The
uppercut commits you to the air along with them, and it costs the jump. The air hammer is
twenty-four frames of startup they can see coming, and missing it leaves you falling with
nothing. And going up with Earthbreaker means that if it *whiffs*, you have thrown the most
punishable move in the kit — the leap is paid on contact, so a whiff leaves you standing in
thirty-two frames of recovery with the jump unspent.

**Arriving first.** The reverse of the same idea: hit them *up*, then get somewhere else
fast, so they come down into an attack that is already waiting. That is what the pole
drive, the vault, the fan's on-hit shove and the Rush slash's reposition are for. You do
not chase them, you arrive first.

Linear play — pick the weapon for the range, tap it three times in rhythm, take the whole
string — is still meant to be strong, and it is: a tapped sword chain is 236 damage in
seventy-seven frames and needs one button. Holding the button is not linear play any more
(2026-10-20): held, it is one finisher. Nonlinear play is the three loops above, and it is where the ceiling
is.

## Still to build

- **The mid-animation form swap** — starting a move with one weapon and finishing it with
  another, for n² endings out of 2n animations. Still the class's headline idea in
  [../champion.md](../champion.md), and the chain has changed what it would be *for*:
  swapping between hits is already the class's texture, so a swap inside one hit now has to
  justify itself as a different thing rather than as the only way to mix weapons. The
  honest reading is that the chain took most of what the swap was reaching for, at a
  fraction of the animation cost, and what is left for the swap is the *bait* — a
  silhouette that says one thing and a tail that does another. Worth building for that, and
  no longer urgent.
- **The six-ability kit** — Drive, Sweep, Throw, Brace. Shift plus a click is unused on this
  class now.
- **Air-to-air reads.** Two Champions both airborne with hammers wound up is a game of
  chicken nobody has played yet.
- **Does the chain want a fourth hit for one weapon?** Three is symmetrical and readable.
  A weapon with a fourth would be a real asymmetry, and asymmetry is where a class gets a
  favourite. Nobody has played three yet, so this is a note rather than a proposal.

## In deep water

Over your head in water (`water::afloat`; the owner, 2026-12-22: "turn it on
with swimming at 55% and wading at 75%") she swims at 0.55 of a walk, fights as
a body with nothing under its feet, and dodges a short burst along the surface
(0.6 of the dodge's length). No guard, no jump, and no move that drives her up
or waits for a floor. Waist deep she walks at 0.75. The rules and the numbers:
[fighting in water](../../world/water-bodies/fighting-in-water.md).

- **Works:** Air sword, hammer and spear; held, the Crescent and Repel; Rush,
  Rush slash and Rush sweep.
- **Refused:** the three takeoffs and the pole vault; Shockwave and Meteor (a
  held hammer stays the air hammer).
- **Left click:** the Air sword, as in the air.
