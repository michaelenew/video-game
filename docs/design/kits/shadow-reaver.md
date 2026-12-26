---
status: proposed
decided: 2026-09-09
revised: 2026-09-23 — v2's tally and cash-in built
sources: docs/archive/combat-design/shadow-reaver-skills.md, docs/archive/combat-design/class-builds.md
---

# Shadow Reaver — kit

> **The Lever, her ability, 2026-12-26, built and unplayed** — see the last
> section. It is on the ability button and on no other.

> **The promise card, played, 2026-12-16** -- see the feel log and
> [0040](../exploration/0040_reaver_setups_and_cash_ins.md). **A finisher's press holds the tally**:
> nothing fades on a body she is in the middle of a Reave, Plunge or Gallows on, so the marks that were
> there at the press are the marks it cashes. **A full tally shows five for the whole of its hold**
> (240 frames; the clock is set one over). **The Plunge's +14 counts a Channel as a wind-up.** **`Q` with
> the shadow at her heel throws it**: the shadow is flung to the crosshair's spot as the blades come out
> (`aim::lotus_path`); with the shadow out the lotus is where it is. **Gallows ends on a fighter the
> crosshair is on** (`aim::rise_to`): the drive is as long as the distance to his middle (7 m at most),
> so it lands on a jumper instead of passing to the sky behind him. **The Sentence's echo is capped at
> 15% of his full bar** (`Sentence, the echo is at most this share of his full bar`), **and `E` is 80
> damage, not 120** (R11: with the bot's best four seconds after it, the mean was 47% of a Champion's bar).

> **Setups and cash-ins, 2026-12-15, built and unplayed** — from the owner's class-advancement
> thread; the design, the menu it chose from and what it set aside is
> [../exploration/0040_reaver_setups_and_cash_ins.md](../exploration/0040_reaver_setups_and_cash_ins.md).
> **`E` is the Sentence** (`Sentence, …` in the Oven): the Executioner's slot, frames and cut
> (16 + 4 + 26), retuned to 120 damage and then, 2026-12-16, to 80; landing it, unblocked, puts a death mark on the body for
> four seconds. Whatever he loses meanwhile is banked, and when the mark runs out 40% of it is
> dealt again as damage that stuns nobody and goes through a guard, and lays two marks. **A full
> tally holds** (`Marks, a full tally holds for`, four seconds against two a mark; another
> mark landing restarts it) **and then goes all five at once**, with the bright turning ring, crown
> and flicker the renderer gives it. **The Plunge staggers** any body it lands on (30 frames, 44 on
> one caught mid-swing), and a stagger is no longer shortened by a hitstun landing in it.
> **Gallows pays 70% of the cash-in's bonus and leaves half the marks** where the Reave and the
> Plunge spend them all. Executioner, below, is the Sentence's old name.

> **Four tweaks, 2026-10-18, built and unplayed** — from the owner's Reaver thread.
> **Gallows is a drive up** (`Gallows, drives`, 7 m, through its wind-up and its cut): with the
> crosshair level or low it climbs at 45° (`Gallows, climbs at least`, an eighth of a turn) on
> the crosshair's bearing; pointed higher than that, it goes exactly at the crosshair's point
> (`aim::rise_dir`). It cuts at the top, keeps 30% of the drive's speed after it, and touches
> the shadow no more — the blink, the shadow thrown up and the dive are gone. **The shadow
> rests a second after a dash collects it** (`Send, waits after a dash collects the shadow`,
> 60 frames): nothing on right click sends it until then. **The dash jump is three quarters
> of what it was**, both ways — the carry (`Dash jump, keeps of the dash speed`, 100 → 75%) and
> the rise, a jump and the flip's hop together (`Dash jump, keeps of the rise`, 75%), which now
> rises a little less than a plain jump. **Each Fan hangs her for half the one before**
> (`Fan, hang each one after`), landing or not, until she goes a second and a half without one
> (`Fan, the run forgotten after`) — on top of the airtime's own falloff.

> **Third pass, 2026-10-12, built and unplayed** — see
> [../exploration/0014_shadow_reaver_marks_and_throws.md](../exploration/0014_shadow_reaver_marks_and_throws.md),
> which supersedes 0013 where they differ. Middle click is three throws (the Shuriken — and the
> shadow throws one too; the Tumble; the Fan, with a stall); the Plunge aims inside 45° of
> straight down and Gallows blinks to the shadow it sent up (a drive up since 2026-10-18); the Whirl reaches as far as the
> send and is one set; `space` + right is the Rising whirl. **Every shadow blade marks and only
> the finishers cash** (Reave, Plunge, Gallows), each mark worth more than the last, on one
> two-second clock. Every send comes home after three seconds; **the leash below is gone**;
> walking onto a waiting shadow collects it, and collecting bursts.

> **Second pass, 2026-10-10, built and unplayed** — see
> [../exploration/0013_shadow_reaver_dual_blades.md](../exploration/0013_shadow_reaver_dual_blades.md),
> which supersedes 0011 and the bindings below where they differ. Left is the finishers
> (Reave, Plunge, Gallows), middle the neutral blades (Blade ring, Blade spin, Tumble — also
> her double jump), right the shadow (the send, which **moves** the shadow when pressed again and
> goes only where she could walk; the Whirl; the Shadow arc). `Q` is the lotus and `E` is
> Executioner again. Slash, the Kite cut, the Guillotine drop, the Swap, the Moonsault, Hang the
> shadow and Deadly mistake are retired.

> **On three clicks, 2026-10-09, built and unplayed** — see
> [../exploration/0011_shadow_reaver_on_three_clicks.md](../exploration/0011_shadow_reaver_on_three_clicks.md),
> which supersedes the bindings below where they differ. Left is the blade (Slash, Kite cut,
> Moonsault), middle the execution (Executioner, Guillotine drop, Gallows), right the shadow
> (send / recall, Swap, Hang the shadow); `Q` is the lotus and `E` is **Deadly mistake**, built.

> **v2 of the damage pattern is built, 2026-09-23, and unplayed** — see
> [../shadow-reaver-v2.md](../shadow-reaver-v2.md) and [the tally](#the-tally-and-the-cash-in--v2-2026-09-23)
> below. The shadow, the dash, the lotus and the recall do not change. What is added: the shadow
> out on the field turns its copy to whoever is in reach; every hit it lands from the field
> **marks** the target; any hit of her own on a marked target spends the marks for a burst,
> and at a full tally staggers. Her health is three quarters of the Champion's.

**Identity.** Two bodies. Every option is a function of the line between you and your
shadow. Tactical positioning in a second dimension, cashed out in burst.

**Glass.** 750 health against everybody else's 1000 — `Health` in the Oven, one multiplier per
class. A class whose whole pattern is not being there should be the one that cannot afford to
be.

## Mechanic — the shadow

**A second body that is never away.** It is at your shoulder, or it is out on the field.
There is no third state.

That changed on 2026-09-13 and it is the most load-bearing decision in the class. The
shadow used to be a `Some`/`None`: half a match was spent with no shadow at all, which
meant half the kit was greyed out, and every ability that read the mechanic carried a
branch for the case where the mechanic did not exist. A line needs two ends. Now it always
has them, and *where* the far end is is the only question the class ever asks.

| State | What it is |
| --- | --- |
| **Attending** | A translucent grey copy of you, trailing a metre behind your shoulder |
| **Going out** | Racing to the spot the crosshair picked, ten frames, and then it stops |
| **Waiting** | Standing there. The state everything else in the kit is aimed at |
| **Coming home** | Dashing back through anything in the way, cutting and slowing it |

> **Retired 2026-10-12** (0014): nothing brings the shadow home for distance now. Every send
> brings it home three seconds after it arrives, unless another send moves it first. What
> follows is the leash's history.

**Leash.** Stray far enough from a waiting shadow and it comes and finds you, on the same
path a recall takes and doing the same damage. The leash is deliberately longer than the
throw, so a shadow arrives with room to spare rather than turning round on the frame it
lands.

**Twice the throw since 2026-09-17**, where it used to be a third longer. A third was not
enough room: a shadow placed at full range came home almost as soon as it got there, so the
answer to "when do I take this" was always "now, before it leaves". The shadow is this class's
movement, and movement you have to spend immediately is not a decision. Eighteen metres of
slack against a nine-metre throw is room to leave it somewhere and go and do something else.

The dash's speed went up with it, because the dash has to be able to cross whatever the leash
is — see below.

### It copies you

**Every swing you throw, the shadow throws too, a few frames later.** From wherever it is
standing.

That is one sentence and it is most of the class:

- **Holding the shadow is a small bonus on everything your body does** — twelve per cent
  since v2, which halved it from a quarter. The cost is that the second body is at your
  shoulder instead of somewhere useful, and at your shoulder it marks nothing.
- **Sending it out is trading that for reach and for the tally.** The copy comes out over
  *there*, for a quarter of the swing, so a Reaver with the shadow well placed threatens
  ground she is not standing on — and every copy that lands out there marks the victim.
- **Out there it faces whoever is in reach.** Through the copy's wind-up the shadow turns to
  the nearest body inside the move's reach plus half a metre, and holds that once the swing is
  out; with nobody in reach it keeps her yaw. The pitch she committed to comes with it. On her
  yaw, a copy six metres away landed only on somebody standing at exactly her offset from it —
  37% of copies against a dummy circling the shadow, against 100% now (`tally range`).
  `aim::shadow_faces` decides; the Oven has a switch to play it off.

The copy is blocked, ducked and spaced by exactly the rules your own swing is. It cannot
be **parried**, because a parry is a stagger paid by the attacker and there is nobody at
that end of the blow to stagger; reading it perfectly still stops it dead.

It copies **swings only**. The other two things you throw are already the shadow's — the
Guillotine erupts *at* it, and Send shadow *is* it — and a copy of either would be the
same ability fired twice from the same place.

Input map in [../controls.md](../controls.md).

## The tally, and the cash-in — v2, 2026-09-23

**Every hit the shadow lands from the field marks the target**, up to five. The copy out on the
field, each pass of the lotus (once per pass, not per blade — a flower out and home is two), the
recall's cut. Blocked hits do not mark. One mark fades every two seconds (`Marks, one fades
every`, 120 frames), and a new mark restarts that clock, so a target who gets away from the
shadow slowly cleans himself. **Since 2026-12-15 five holds for four seconds and then goes all
at once** -- from play, "the stacks feel like they are always slipping away right before I cash
in and it is hard to tell when I have 5" -- and a drawn crown, bright pips and a last-second
flicker make five a different picture from four.

**Marks are drawn on the victim** — a ring of dark pips over the head, and rings in the F1
overlay, both read off the same count the cash-in spends. That is the counterplay made visible.

**The spent marks pop, one at a time, each a small fixed number** (2026-12-26, the owner:
"Make marks a small fixed number, same each time. The popped marks will power abilities, and I
don't want to overburden the mechanic right now or over-incentivize going for the most damaging
finisher every time"). The finisher lands at its own worth, and only that; then the marks it
spent pop 4 frames apart (`Cash-in, frames between one mark's pop and the next`), 14 each
(`every other mark pops for`) and 42 for a fifth (`the fifth mark pops for`), whatever spent
them ("Go with 14, truly small. More than double damage is material, plus the eventual utility
of powering abilities makes it quite strong still"). No share of the blow is in a pop: the
multiple of the hit that a tally used to be is gone, and Gallows' 70% of it with it. A creature
takes the Reaver's worth on a creature of each (22 and 67), a ward or armour its share. A full
tally on a Reave is 70 and 98 where it was 280 (x4), 2.4 times the plain cut. Gallows still spends half and keeps the rest, so it never spends a fifth and has no
"!". The stagger at a full tally is unchanged, and the blow still weighs what its marks will
take: the throw and the stun on a fighter, strain, poise and a leg's health on a creature. A
pop is not a blow (`sim::pops` says exactly what it is); a guard or dodge after the blow does
not stop them.

**Each pop is an event of its own in the simulation** -- whose, on whom, which mark
(`World::pops`) -- so that "a popped mark powers an ability" can hang on it. Nothing does yet.

**Her finishers on a marked target spend the marks**, and at a full tally stagger for half a
second. There
is no window and no dash required: the shadow puts marks on, her body takes them off. The
shadow's own copies mark rather than spend, or the tally could never climb. A blocked or parried
swing is not a hit and spends nothing: the tally stays on him.

**A swing pressed inside the carry strikes on arrival.** It cuts the dodge's tail short the way
the jump out of it does, and turns her to the crosshair, so arriving and striking are one
motion. It buys no safety: a blocked Slash is still −5. See the feel log.

**A full tally cashed is reaped: five of her** (2026-10-19). The Reaping is the picture of it,
both players see it, and it does nothing else — the blow that spent the marks already did all
of that. One copy of her shadow body a mark steps in out of the air round him, so that with her
they stand six round him; all five bring her Executioner down on him on the same frame, a dark
cut of shadow opening in him on each one's line, and then they fold back into her one at a time,
sliding into wherever she is now and thinning away. Her whole class is a second body copying
her; this is that at its peak.

**They spread out round what they cut, and stay her size** (2026-10-20). The copies stand on the
floor round the place the blow met, outside all of the thing that was struck, and the ring is
as wide as that thing: close round a fighter, a little wider round a leg, and all the way round
the animal for a blow on top of a creature's back -- her standing on it, the cuts opening on the
back where she struck. They are always her size. A first cut (2026-10-19) grew them instead, as
big as it took for the overhead to land at the struck height, up to twenty-five times her size;
from play, copies grown to a Ridgeback's back looked wrong -- the shadow is her, and her size is
part of what it is. The sim keeps where the blow met, the floor under it and how far the struck
part reaches out from there across the floor (`Monster::part_reach_from`); the ring is the
renderer's (`copy_spot`). `SHOT_REAP=leg` and `SHOT_REAP=back` stage it on a hunt's creature. The copies are the shadow's own skeleton and grey see-through,
posed by the same pure function, on the Reaping's clock. Under it, one long rising whoosh.

A first cut was a hooded reaper with a scythe and floor thorns, rejected the same day: the
scythe, the reap and the thorns are the Blood mage's (*the scythe that grows*, the *Rising reap*,
*Thorn lash*, the Black spike). The Reaver's own vocabulary is a second body, thrown blades and
arriving out of nowhere; a reward built from anything else steps on another class.

A sim effect (`EffectKind::Reaping`, so its clock survives a rollback) with no hit test;
`place_copies` and `reaping_cut` in the game draw it, `Reaver: Cash-in, the Reaping plays for`
is how long, and `SHOT_REAP=1` stages one for a capture.

The rhythm: **send, mark, cross, cash, send.** After the cash the target is clean and the
shadow is at her shoulder marking nothing; staying is her own swings and a small copy against a
body with more health than hers. Sending it away and dashing to it is the exit, and it starts
the next tally.

Numbers: `cargo run -p sim --bin tally`, and the Reaver's lines in `frametable`.

## Auto attack

Melee, on left click. Decent damage, thrown constantly, and it is the move the shadow
copies most. **Since 2026-10-10 it is the Reave**: a short dash and a cut with a sweet spot at
its tip — see 0013.

**The cut reaches back to her — since 2026-10-21.** From play: "the reaver's lclick doesn't
seem to be consuming stacks against the sparring bot". The dash is a fixed 2.5 m, so against
somebody walking in, a Reave from close in ran her on to them and the disc landed past them.
Her blade whiffed, only the shadow's copy connected, and a copy marks rather than spends. The
cut is now a strip on the floor from her body to the disc (`state::hitbox`), so from on top
of somebody it is the plain cut 0013 promised, and the disc's middle is still the only sweet
spot. The overlay draws the strip as its two ends and its middle.

> The archive's *first auto after reclaiming your shadow deals bonus damage scaled by
> dexterity* is the cash-in now: the first swing after the dash, proportional to the marks
> rather than to a stat, and her choice of which swing spends it.

## Abilities

### Send shadow — right click
**Startup** fast · **Recovery** short · **Range** the throw's own reach · **Mechanic**
sends the shadow out, or moves it

A real move with a wind-up you can be punished during, rather than an instant state flip —
which is what it used to be, and what made the class's whole setup free.

**Out:** the second body races to where the crosshair is pointing and stops there.

**Only where she could walk — since 2026-10-10.** From her feet toward the crosshair's spot,
along the floor: up nothing steeper than the land lets a body climb and no box taller than a
skin, over no pit, down any drop. Stopped short, it lands a body's width back from what stopped
it — at the foot of a dais it was pointed onto, at the lip of a gap it was pointed over. If not
one step is walkable, the shadow stays where it is, the crosshair flashes red for a moment
(`Send shadow, refusal shown`; a sound later), and the button is free again at once: a send
that never went out costs no lockout. From play: the send "trivialises most movement
sections". See `aim::walk_toward` and [aiming.md](../aiming.md). From 2026-10-04 it was a
forgiveness of three metres back from a spot over a drop, which put a shadow pointed up a
ledge on top of it.

**Pressed again, it moves — since 2026-10-10.** From wherever the shadow is to where she
points now, under the same rule. **And it takes an open Guillotine lotus with it**, which is
the combination the kit is built around — see below. Until 2026-10-10 the second press called
it home, dashing back through anything between, damaging and slowing it; from play, "limiting
and annoying to have to keep bringing the shadow back". The way home still cuts that way when
the send's three-second clock (since 2026-10-12) or the Whirl's end sends it.

**And it rests after a dash — since 2026-10-18.** For a second after the dash to the shadow
collects it (`Send, waits after a dash collects the shadow`), nothing on right click sends it:
the send, the Whirl and the Rising whirl all wait. From play: "after a player dashes and
collects the shadow, I need there to be a 1 second cooldown until they can send the shadow
again". Walking onto it and the shadow coming home on its own are the ordinary lockout's.

#### The press answers whatever else she is doing — added 2026-09-14

Two rules, and they are the same rule twice:

- **It cuts a recovery short.** Press it during the tail of any move and that tail ends.
  This is the Champion's Rush cancel, arrived at independently, and it is the second one
  in the game.
- **The press is remembered** for twenty-four frames, so one thrown early comes out on the
  first frame she can spend it instead of vanishing. Being hit throws it away — the memory
  is there so her own kit cannot eat the mechanic, and a stun is not her own kit.

Every other button in this kit is an attack, and an attack eaten by another move's frames
is the game correctly telling you that you were busy. **This one is not an attack.** It is
where the second body stands — and the line between the two bodies is the class's escape
from both the ordinary limits on where she can be and the ordinary limits on what she can
reach. A mechanic the rest of her own kit can lock her out of is a mechanic sitting behind
a timing test. It was one: sending the shadow meant waiting out a swing and then hitting a
single frame, and chaining anything into it was a matter of luck.

**What it does not do** is reach back into a startup or an active frame, or out of a stun.
Recovery is the part that is *over* — the animation finishing, not the decision. A cancel
that reached into the wind-up would let her take a committed swing back after throwing it,
and one that reached into a stun would make the mechanic an escape from being hit, which
is the opponent's reward and the only thing in the game that is meant to take the controls
away.

**And it buys tempo rather than safety**, which is why it needs no charge behind it the way
Rush does. Send shadow costs nineteen frames and the longest recovery it can cut short is
Executioner's twenty-six, so the exchange nets her seven: she is busy for nearly as long
either way, and what changes is that the frames do something. The trade is a recovery for
the mechanic, not frames bought back — a blocked Executioner goes from −12 to about −5 and
is still a punish.

Those two counts are knobs and the relationship is not:
`cutting_a_recovery_short_does_not_rescue_her_from_the_punish` in
`crates/sim/tests/reaver.rs` fails if the cancel ever turns a blocked commitment safe, so a
tuning pass may move either number and cannot lose the rule.

### Guillotine lotus — `Q`
**Startup** fast · **Recovery** short · **Range** at the shadow · **Mechanic** requires
the shadow; keeps it

**Twelve blades erupt from the shadow along curving paths, hang open, and then chase it
home**, cutting on the way out and again on the way back.

- **Each one is a disc.** A shuriken thrown flat: wide in the plane the flower lies in,
  and barely there across it. It was a sphere of nearly half a metre — wider than a
  fighter's own body and reaching from the shins to the chest — which read as a beach
  ball rather than a blade, and was not a shape anybody could do anything about.
- **The flower is flat.** It opens, holds and closes in one horizontal plane at the
  shadow's midriff — chest-high on nobody, waist-high on everybody, and the same height
  for the whole of its life.
- Out fast, on a spiral: each blade leaves on its own twelfth of the circle and keeps
  turning as it reaches, so the twelve of them open like petals rather than spokes.
- They hang at full extension for about two thirds of a second. That is the window a
  victim has to leave.
- **Home on a spiral of its own, turning the other way.** Coming back a blade sweeps
  against the direction it opened in, and further, so it crosses the bearing it started
  from rather than unwinding onto it. It decelerates into the shadow and deals a share of
  what it dealt going out.

**So the flower can be jumped**, and that is the counterplay the shape always implied and
never delivered. A thin slab at waist height is something a fighter can get over; a sphere
from the shins to the chest was not. Leaving sideways used to be the only answer.

**Twelve small blades rather than six big ones, at half the damage each.** The danger is
meant to be the shape it sweeps rather than any one thing landing, and a single blade is
now a scratch — under a third of her own poke. What that buys is a flower that reads as
petals: solid near the shadow, and **gapped at the rim**, where the twelve arms are far
enough apart to stand between. Measured at full extension, where you are standing relative
to a petal is worth the difference between taking nothing and taking a third of what the
middle deals. That is spatial counterplay of the kind the class is supposed to be made of,
and it is why the blades are not simply made wider to close the gaps.

That last one is a hit test as much as a look. A return that retraced its outward arm
would be sweeping ground it had already cut — ground whose occupants were cut once and
have had the whole hold to walk off it — so it could only catch somebody who stepped back
into the same line. Turning past the start means the way home crosses floor the way out
never touched, which is what makes the drag through a crowd the ability's own description
of itself rather than a second helping of the first pass.

**Two blades a pass, on anybody.** Only the first blades of a pass to reach a body cut
it, out or home, and the rest go through (`lotus_blades_a_pass`); the way home is worth
70% of the way out, to the creature as to a fighter. The Ridgeback is wide enough that
every blade reached it, which made a Guillotine on it twelve hits out and twelve home; a
fighter standing on the shadow took about four hundred the same way. See
[feel-log.md](../feel-log.md), 2026-09-26.

**The blades track the shadow's live position every frame.** Recall the shadow with a
lotus open and the twelve of them are dragged the length of the arena after it — a long
scything smear through everything in between. That is the class's biggest turn, and it is
two buttons: `Q`, then right click.

> **Implemented.** The move itself has no volume at all; it places the flower and the
> flower does the hitting, which is why the frame table shows it with no damage of its
> own. It is the one move in the game aimed *at the mechanic* rather than at the crosshair
> or along the body — the player aimed when they placed the shadow. See
> [../aiming.md](../aiming.md).
>
> It briefly erupted **on the Reaver's own body**: the move was declared a swing with a
> reach of zero, so its volume came out where she was standing.
>
> The blades used to leave the shadow's **feet** and arc up and back down over the
> eruption. Two things were wrong with that and only one of them was how it looked: a
> blade at full extension was back at ground level, so the volume spent the end of its
> travel half buried in the floor at exactly the reach where it does the most work. The
> flower is planar now, and the height it lies at is its own knob.
>
> The blades are tested as **swept lines** rather than as points, and that is a hit test
> rather than a flourish: the eruption crosses four metres in seven frames, so a blade
> sampled at a point starts the frame at the shadow and ends it a metre past whoever was
> standing there — missing the one victim the ability is named for.

### The dash to the shadow — `shift` + forward
**Startup** instant · **Range** what a dodge's frames cover at the dash's speed (the leash
until 2026-10-12) · **Mechanic** requires the shadow out; collects it, and it bursts

**With the crosshair on the shadow, a forward dodge becomes the dash to it.** Invulnerable
across the gap, at a constant speed that crosses the whole leash inside one dodge, and
arriving picks the shadow up.

**Crossing the whole leash is a property, not an observation**, and it is the reason the dash
got faster when the leash doubled. The dash *is* the dodge — it does not outlive it — so a dash
that cannot cover the distance spends the dodge and arrives nowhere, in the open and out of
invulnerability. That was written down in one comment and nowhere else until 2026-09-17; it is
`reaver::the_dash_crosses_the_whole_leash` now.

The duration is unchanged, so it is no harder to react to than it was. **Since 2026-09-23 it
stops dead on the shadow**: it used to leave her sliding at the crossing's speed, four or five
metres past where the shadow was, which made precise fighting at the far end impossible.

Pointed anywhere else, or thrown in any other direction, it is the ordinary dodge. That is
the design: the class's mobility and the universal defensive option are the same button,
so the Reaver can never be denied either — and choosing between them is a flick of the
mouse rather than a second key.

It replaces two abilities from the original list, **Shadow swap** and **Reascend**, both
of which were "get to the shadow" with a different verb attached. One movement option,
aimed.

#### Three things it did not used to do — added 2026-09-14

All three are the same sentence read properly: **the dash goes to where the second body
is.** Not to the floor under it, not only from the floor, and not only when the floor
between the two of them is flat.

**In the air as well.** A forward *air*dodge pointed at the shadow is the dash, exactly as
the grounded one is. Being off the floor is the commonest reason she is not standing where
she wants to be, and mobility that switched off the moment she jumped was mobility in the
wrong place. It is the airdodge, aimed, so it **spends the airdodge** — one commitment per
airtime is what keeps a jump from becoming flight — but it keeps the dash's own frames
rather than the airdodge's shorter ones, because a tail cut short strands her halfway.

**In three dimensions.** The line she flies is the straight line between the two bodies,
and it goes up and down as readily as along. A shadow standing on a dais is *up there*; the
old dash drove only her feet, so she ran at the side of the thing it was standing on and
stopped. Gravity and the arena are off for the crossing — she is a shadow going to her
shadow — and she arrives on the shadow's own spot rather than near it.

**And only a total obstruction refuses it.** Total means what it says: *no* straight line
from her body to its body, not "a ledge is in the way of her feet", which is every dash
onto anything. Two bodies are upright columns over fixed spots, so every line between them
has the same footprint and they differ only in how they rise — she takes any one of them
that gets through. Refused, she gets the ordinary dodge, which is the other half of the
button rather than a dead press.

Nothing in the blockout is tall enough to refuse her: the platforms and the walls are one
and a half metres and a fighter is one point eight, so she can always see over. **A
structure can.** An Elementalist's stone is exactly a fighter's height, so one raised
squarely on the line leaves no way through — which makes cutting the Reaver's line
something another class can actually do, rather than a rule nothing exercises. See
[../aiming.md](../aiming.md).

#### The carry, and the jump out of it — added 2026-09-14

**Arriving stops her on the shadow's spot, and she is free that frame — since 2026-10-04.**
The dodge's tail is cut on arrival: a held stick keeps walking, a click is a move. From play:
"I need the reaver to regain movement control instantly after a shadow dash." A shift still
held from the dash dodges again only once it has come up, so holding it through a short dash
does not throw a second dodge on landing.

**The dash jump is pressed during the dash, before she lands — 2026-10-04.** A space press in
the dash's last frames (`Dash jump, press kept before arrival`, six) is kept, and on the frame
she lands on the shadow she launches with **all of the dash's speed** in the direction she
crossed (`Dash jump, keeps of the dash speed`, 100%): about 50 m past a shadow sent 9 m on the
flat. There is no pause on the shadow. A press after landing is an ordinary jump.
**Since 2026-10-18 both of its speeds are three quarters of that**: the carry keeps 75% of the
dash, and the rise is 75% of a jump and the flip's hop together (`Dash jump, keeps of the
rise`) — from play, "shadow dash jump speeds nerfed to 75% of current values across the
board". That puts the rise a little under a plain jump's. Briefly on
2026-10-04 the press could also come in a ten-frame window after landing, with the speed bled
for each frame of it; from play that read as a stall followed by a launch, and it went.

From 2026-09-23 to 2026-10-04 the jump kept only a fifth of the dash, about ten metres a
second, and carried her ten and a half metres: an ordinary jump. That was reverted on the
user's word. The other half of the 2026-09-23 change — the dash stopping dead on the shadow
rather than sliding past it, for precise fighting — stays.

It is a **press**, and it answers only a dash. Every other dodge in the game keeps its
punishable tail, and a jump out of *that* would be a universal escape rather than one
class's tech. The dash to the shadow no longer has one: that is a real loss of punish on the
Reaver in a fight, taken on the user's word, and worth watching in versus.

### Sentence — `E` (the Executioner until 2026-12-15; middle click 2026-10-09 to 2026-10-10)

**The Sentence is the Executioner with a verdict in it.** The same committed overhead, a
little less damage (120), and a hit that gets through lays the death mark on him -- `sentence`
on the fighter, ticking down in the snapshot, drawn as a ring on the floor under him that closes
as the time goes (flickering at the last 40 frames) and, when it runs out, an echo ring going out
from him. A blocked or parried Sentence lays nothing. A second one on a sentenced body restarts
the clock and keeps the pool. It cannot be put on the creature (0040).

**Executioner** (history): 
**Startup** slow · **Recovery** committed · **Range** short · **Mechanic** stronger with
the shadow, which now always applies

Blink upward, then slash down in a long arc. The big commitment, and an overhead — it is
the class's answer to a turtle.

On `E` again since the second pass (2026-10-10); it was on middle click for a day, and on `E`
from 2026-09-14 before that. The "blink upward" half of this description is its own move,
**Gallows** (space + left click since 2026-10-10) — a drive up of its own since 2026-10-18, see
the note at the top.

### Deadly mistake — retired 2026-10-10
**Startup** fast · **Recovery** long on whiff · **Range** self · **Mechanic** requires the
shadow for the teleport

A brief counter stance. Passive: enemies that attack your shadow bleed. If struck during
the stance, you appear behind the attacker and leave your shadow where you were.

**Retired 2026-10-10**, when Executioner went back to `E`. **Built 2026-10-09 on `E`**, which
the three clicks freed. Against fighters only (REAVER-3 in
0011); the passive is not built. Struck in its active frames by a blow that was not blocked,
she takes nothing, stands `Deadly mistake, behind them` metres behind the attacker facing his
back, and the shadow waits where she stood.

## What the marks look like (the art pass, 2026-12-16)

[0040](../exploration/0040_reaver_setups_and_cash_ins.md) has the card. In short, every piece is
drawn on *him*: **one to four marks are a row of embers over his head turned to face the camera**
(counted by eye, drawn larger with distance); **five is a crimson ring** thrown into place with a
flare, which **closes and pulses faster for its last 72 frames** and **bursts outward** when it goes;
**the Sentence is a column and a cage with a ring that falls down it** as its four seconds run out,
and its echo a flash sized by what it dealt with the two marks it lays thrown in from his chest;
**a cash-in** is two rings (one on the floor) and a spray of streaks round him, sized by the marks spent, and never a ball over him or white (the second round, [0040](../exploration/0040_reaver_setups_and_cash_ins.md): the echo and the break are the same pieces, in crimson and violet kept under one so the tonemapper cannot wash them); **the lotus thrown from her heel** is one figure -- a crimson path from where she threw it to the shadow, a spoke from the flower's hub to each blade, a ring on the floor at the blades' reach; **the Plunge** puts a shock on
the floor under him and throws his body back off its heels (`view::play::reel_over`). Colours and
curves are `look::marks`; the drawing is `crates/game/src/marks.rs`. `SHOT_LOG=1` prints the frame
each of them starts on, for filming.

## Why the two buttons are swapped

This class is the only one where `E` is not the mechanic, and where right click is. It
looks like an exception to the control grammar and it is the opposite — it is sentence six
of that grammar taken seriously:

> **The mouse means *where*.**

**Sending the shadow is the only thing in this kit the crosshair aims.** It is a grounded
cast: you point at a patch of floor and the second body goes and stands on it, and where
you put it is the whole decision the class is made of. That belongs under the hand that is
already doing the pointing.

**Executioner does not care.** It is a swing off the body — the yaw is your facing, the
pitch is the camera's, and nothing about it reads the crosshair as a place. It can live on
a key, and it does.

So the split is not "mechanic on a key, abilities on the mouse". It is **aimed things on
the mouse, unaimed things on the key**, which is what the grammar said in the first place
and what four of the six classes get for free by having a mechanic with nothing to aim.

It was the other way round for a day, and the reason to prefer this one is not on paper:
sending the shadow is a *placement*, and placing something with the hand that is not
holding the mouse means committing to a spot you are about to stop looking at.

## Playing it

Send, act off the line, dash back onto it, send again. The skill is keeping the shadow
somewhere that gives you an escape *and* a threat at once, which are usually different
places — and knowing when the quarter-damage copy at your own shoulder is worth more than
either.

**Where you put the shadow is now also where you can stand.** Sending it up onto a dais and
dashing to it is a way onto high ground that costs a mechanic press rather than a jump
arc — and a jump thrown out of the carry on arrival turns the whole thing into one long
move across and up. That is the class's biggest piece of ground covered, and it is three
inputs: right click, `shift` + forward, space.

The two-button turn: `Q` opens the lotus wherever the shadow is standing, right click drags
it home through everything in between. Since right click cuts a recovery short, the turn
does not have to wait for the lotus to finish coming out — the drag is a decision made
inside the animation rather than after it, which is the same kind of decision the Champion
makes with Rush.

## Open questions

- **Replay, kept for later** (2026-10-19, the owner's). A reward picture considered for the
  full-tally cash-in and liked, but saved for something else: the action freezes for a beat,
  and the hits that built the tally reappear as frozen afterimages of her shadow, each posed
  mid-swing where it actually struck from, shattering one after another and ending on the real
  blow. It plays the player's own setup back to them -- the most direct "you did the whole
  pattern" there is, and a lesson in what the pattern was. It would need the snapshot to
  remember where each mark was struck from.

- Does the shadow have collision, or is it purely a marker? Collision makes it
  denial-able, which cuts both ways. **It has none today.**
- **How long should the carry be, and how much of the dash should the jump keep?** Ten
  frames, all of the dash and a six-frame press buffer are the values since 2026-10-04. The dash no longer slides past the shadow at all.
  Nobody has played it.
- **Where does Deadly mistake go?** It is the only ability in the kit with no input.
- **The tally's numbers.** Five marks, a fade of a second and a half, 0.4 a mark. All first guesses; see the open questions in
  [../shadow-reaver-v2.md](../shadow-reaver-v2.md).
- **Does the strike out of the carry feel like arriving, or like being stopped?** It is the
  one thing v2 added that the proposal did not describe.
- **Twelve blades and a quarter-damage copy is a lot of numbers hitting at once.** Nobody has
  played against it. The per-blade damage is deliberately small for that reason.

## In deep water

Over your head in water (`water::afloat`; the owner, 2026-12-22: "turn it on
with swimming at 55% and wading at 75%") she swims at 0.55 of a walk, fights as
a body with nothing under its feet, and dodges a short burst along the surface
(0.6 of the dodge's length). No guard, no jump, and no move that drives her up
or waits for a floor. Waist deep she walks at 0.75. The rules and the numbers:
[fighting in water](../../world/water-bodies/fighting-in-water.md).

- **Works:** Fan, Whirl, Guillotine, Executioner, and sending the shadow.
- **Refused:** Plunge, Gallows, Tumble, Rising whirl. Her forward dodge is the
  burst, not the dash to the shadow.
- **Left click:** **Reave**, the ground slash, its step taken along the surface
  at the swim's pace for the step's few frames.

## The Lever — her ability

Built for the intro's tail (`docs/world/intro/script.md`, scene 2) as a real
move. **Balance, cost and unlocking are for later**: it costs nothing, has no
lockout of its own and every number below is a first guess.

One press (the ability word, `moves::ability`). Ten frames of wind-up, then her
shadow goes out flat along the ground to the body under the crosshair, and she
crosses by it in 8 frames; nothing can touch her on the way. She stands up out
of it **on** the body with the blade in (the first blow, 30), leans her weight
on it, **wrenches** 20 frames later (the second, 60, with a long freeze), holds
for a beat and is back off it, 3.5 m on the side she came from. Where she goes
is `aim::lever_to`:

| Under the crosshair | What happens |
| --- | --- |
| The quarry's tail | Onto the plate met, or a **cracked** plate within 3 m of it. Lying, she stands on it; standing, she hangs against its side. She rides it as it moves. Both blows are ordinary blows on the plate, and the wrench also forces a cracked plate open by 35% (`quarry::Tail::open_plate`). |
| A fighter | Against them on her side, staying on them as they move. Both blows can be blocked. |
| A creature, a small or bred animal | Against the point the line met, hung there if it is high. |
| Nobody | Across to the crosshair's point, 10 m at most, the same two cuts into the air just ahead of her, and back. |

A blow that takes her out of the move ends it where she is. She cashes no
marks with it. Her shadow, out or at her heel, is not moved and does not copy
it. Where her feet come down is always in the place, clear of walls, over no pit
and with nothing solid between (`aim::lever_footing`); against a fighter at
the lip of something she stands where they do, and stepping back off she
takes no step down a drop (`aim::lever_off`).

**Drawn**: a hairline split in the plate's own surface as the blade goes in,
jumping wide on the wrench with slabs of the plate kicked up at its lips,
gone soon after she is; on a body, a small slash. It lays no hit mark on the
wound (`look::hit`, the mark that lies at the body's feet).

Frames and damage are in the Oven: the move row `Shadow Reaver / Lever`, and
`Lever, …` under Shadow Reaver.
