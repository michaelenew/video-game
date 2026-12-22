---
status: direction note, merged 2026-12-20, with the owner's first answers the same day (§2). Nothing built.
started: 2026-12-20
depends: ../combat-kernel.md ("No cooldowns"), ../intent.md §4, ../parked.md, 0039_class_advancement.md
---

# 0041 -- The ability layer: an MMO shell on a fighting-game core

The owner's words come first. Everything after them is theory crafting to react
to, then the owner's answers, then what is still open.

## 1 · The idea, in the owner's words (2026-12-20)

> We built the 3 click system out of a fighting game style combat paradigm -
> frame data, hit boxes, etc. Because of that, it feels like a fighting game:
> strategy happens on the order of frames, abilities are cool but restrained (you
> can't blow up an entire screen every 45 frames). That's not a bad thing, but we
> also wanted to capture the MMO feel: a spiral staircase of character power, one
> click to big spectacle, you aren't limited by your hand speed as much as your
> understanding.
>
> I think what we can do to solve this is bring in abilities as a part of the
> character. These would be bigger, flashier, higher spectacle and higher impact.
> They'd be limited in a more traditionally MMO way, with cooldowns, recharges,
> etc. They would sit on top of the core gameplay loop of the three clicks,
> augmenting and interplaying with it. A lot of the q and e abilities are already
> this style, and control scheme wise the abilities would sit on the q, e, 1, 2, 3
> keys by default. But relative to today's q and e abilities, which for the most
> part are frame data limited and constrained, we'd look for other kinds of
> constraints (20s cooldown) and make them bigger in the moment.
>
> My hypothesis is that, even though this technically makes combat more complex
> in the abstract, it should be simpler to play. MMO combats are simpler than
> fighting games in the moment, and what we are doing is creating moments in the
> game that are power-bound by the MMO style abilities, so those moments should
> play out more like an MMO combat. The ideal is that each ability is conditional
> in a way that makes it better to weave it into the core 3 click loop, or that
> there is interplay between the 3 click loop and the ability, so that the 3 click
> loop never falls out of utility, just gets different flavors and objectives
> based on the abilities we choose.
>
> This also solves some world problems. At high levels, I think the world really
> can be skill-bound, because effectively utilizing a fighting game kit and
> interleaving your big hitter abilities gives a level of depth that most MMOs
> lack at high levels. That means the character can stop getting better at some
> point, but the world can keep going and getting more challenging.
>
> At the same time, it solves the progression problem that 3 click introduced. A
> finely tuned and interdependent system doesn't lend itself well to piecewise
> acquisition. A 3 click core with a higher powered shell of abilities we dole out
> over time works fine, because abilities don't need to interact with each other
> to be interesting and integrated since they can interact with the 3 click
> system.
>
> At a conceptual level, this is not far off of taking the traditional MMO auto
> attack (eventually vestigial for mages and linear for other classes) and
> replacing it with a more dynamic and interesting basic combat system. The 3
> clicks are your core loop, the abilities change who your character is at an
> identity level.
>
> This also solves a lot of other problems. Equipment can be interesting because
> it no longer has to interact with the finely tuned 3 click system, it can affect
> abilities. Imagine we have a special class of "stormbearer" weapon. The only
> thing that weapon can reasonably do to the 3 clicks is scale damage as a % and
> maybe give a lightning damage type (if we add that), because anything else is
> nearly impossible to balance. With abilities, we can just gate cooler abilities
> behind having a storm born weapon equipped, or say certain abilities get
> stronger with those weapons, or something like that. Now there's a real reason
> to want to get new equipment: it unlocks new ways of playing your character.
>
> Another thing is that it gives us a chance to create subclasses naturally. We
> may still have formal subclasses or diverging class paths, but we can create a
> lot of variety without altering the core of the class by just adding abilities
> that change how the class wants to operate.
>
> A few things to consider while we do this. First, it may be prudent to slow
> down the 3 click system a bit. It is definitely a little inaccessible. I think
> as we create more depth that doesn't live at the frame level, we may want to
> slow the core loop down as well to make sure both loops are accessible
> simultaneously. This is not saying we will, but we should think about it.
>
> Second, we need to carefully craft abilities around the 3 click system. It is
> important that each ability incentivizes the use of the 3 clicks. That could be
> 3 clicks reduce its cooldown, 3 clicks charge it up, or more intricate
> relationships like needing to work on an elementalist structure or taking the
> place of a champion's third attack. A really cool one for reaver would be that
> you collect the shadow marks that you detonate, and then those power your
> abilities.

## 2 · The owner's first answers (2026-12-20)

> Worth noting I am further abstracting my understanding as we develop. Things
> like everything being skill gated I set as hard rules early on because I wanted
> to avoid the MMO pure progression power issue where there is little player
> skill involved. The idea of an eventual plateau is good with me: the world
> teaches you the character piecewise, fights aren't guaranteed fair until you're
> good enough for that to matter.
>
> Q and e may not be so central to elementalist as you claim. A generic push to
> any effect is good, and it can be an ability we let people opt into, but they
> may want more, bigger abilities and be more okay kiting while those are not
> available. Cataclysm might need to be bigger and have a higher cooldown. I like
> those abilities, but they're core to the elementalist because nothing else
> fills their slots. Other abilities could be core in a different way
> (detonating, fanning, etc). I think a decent rule of thumb is that today's q and
> e can get beefed up and made into abilities, they are very much the kind of
> augment we want to target for abilities.
>
> I was actually thinking an interesting inversion could be that formal
> subclasses change the 3 clicks, but the class determines ability pools. I don't
> mind it the other way around though.
>
> Earned and clock I do not know yet. It may depend by character and ability. A
> cooldown is just earning survival, so I don't view them as diametrically
> opposed. If survival is interesting to achieve, and an ability wants the switch
> from defense to offense, we do cooldowns.
>
> Abilities are both sides and upgrades. Each class level has a ramp then a
> plateau of power, and we layer complexity in on the plateau, then they move to
> the next stage. Versus is open loadout, but we disable things like switching
> abilities mid fight. I hate games where menuing is part of the optimal gameplay.
>
> Nothing big from nothing is a hard and fast rule for the core loop only. It's
> another MMO hard line I drew trying to make sure we didn't lose the skill
> expression in cool abilities. That said, front loaded unconditional power
> should be rare or absent or have a major cost. First mover advantage is a real
> thing and unfun to play against if you don't have the same thing yourself.

What these settle:

- **The early hard rules were guards, not ends.** "Everything skill-gated" was
  there to stop character power from replacing player skill. A ramp that
  plateaus is fine: the world teaches the character piece by piece, and a fight
  need not be fair until the player is good enough for fairness to matter.
- **Today's `Q` and `E` are the template for abilities**: beefed up, made
  bigger, given a longer limiter, and opted into. The Elementalist's pushes
  (Bolt, Cataclysm) are core only because nothing else fills those slots.
- **Limiters are chosen per ability, not per game.** Earned charge and a
  cooldown are both payment; a cooldown is paid in *time survived*. A cooldown
  suits an ability that marks the turn from defence to offence, where surviving
  is itself interesting.
- **Abilities are both sidegrades and upgrades.** Each class stage is a ramp of
  power, then a plateau where complexity is added, then the next stage.
- **Versus is an open loadout, fixed for the match.** No swapping abilities
  mid-fight: menuing is never part of the best play.
- **"Nothing big from nothing" is a rule of the core loop only.** Abilities may
  be unconditional, but **front-loaded, unconditional power is rare, absent, or
  costly**, because being first to fire it decides fights and is unfun to face.
- **Abilities are big moves with a low execution floor** (2026-12-22, after the
  first concept round, [0042](0042_ability_concepts/README.md)): "Henge is cool
  but too intricate. Abilities need to be lower execution floor, big moves. At
  low levels and against monsters they're stronger because they are big and do
  more damage. At high levels the abilities become a strategic investment to
  remove options or capitalize on poor positioning because high level opponents
  will generally dodge." And of the meteors: "area denial at high levels or
  capitalizing on a stunned opponent. Timing it well to maximize damage on a
  monster cooldown window for more damage." The skill in an ability is **when
  and where**, not how: the intricacy lives in the clicks. The calibration: "something like
  henge, but in a decent circle around each structure. Easier to execute,
  bigger, but still a bit of interplay with the clicks." And the range: "between
  0 interaction (meteors) and roughly the henge proposal I made. Not all
  abilities need to be integrated (e.g. meteors arent and they rock)." So a tie
  to the clicks (§3b) is allowed up to that ceiling, never required.

## 3 · The theory crafting

### 3a · What this is: a super meter, widened

Fighting games met this problem before: a frame-level core with a layer of
big, rare, decisive moves on top (Street Fighter's super arts, Guilty Gear's
tension gauge, Smash's Final Smash). The gauge fills mostly by fighting well.
The owner's "3 clicks charge it up" is that pattern; the owner's "a cooldown is
earning survival" widens it. Every limiter is a **price paid in some currency**:

| Currency | Paid by | Suits |
| --- | --- | --- |
| **Hits** (earned charge) | landing the core loop | abilities that reward pressure |
| **Time survived** (cooldown) | living through the other side's turn | the turn from defence to offence (the owner, §2) |
| **Things in the world** (anchored) | what the loop left standing: a structure, a pool, a mark, the shadow | abilities that act on the class's object |
| **Health or a bar** | the class's own resource | the Blood mage, the Dual mage (whose `Q`/`E` already spend a full bar) |

[combat-kernel.md](../combat-kernel.md) ruled cooldowns out for two reasons: a
cooldown asks *did I have it available*, an RPG question, and it pulls the eye
to a row of icons. The first is met by choosing a currency the fight is about
(a cooldown is fine where surviving is the fight). The second is met by
showing readiness **on the body** -- the blade smoking, the stones humming --
not on a hotbar. The kernel's lockout rule has a principle worth carrying up a
layer: *waiting must never be the best play*. The core loop is always
available, so a cooldown on an ability never leaves the player with nothing to
do. That is what the clicks buy the ability layer.

### 3b · How an ability ties back to the clicks

From weakest to strongest:

| Tie | What it means | Example |
| --- | --- | --- |
| **Refund** | hits shorten the cooldown | generic; seasoning, says only "attack more" |
| **Fed** | the clicks fill its charge | the Reaver banks detonated marks to fuel abilities |
| **Anchored** | it acts on what the clicks made | a Cataclysm that is far bigger through a stone; a Blood mage ability that drinks her pools |
| **Shaped** | for a window, it changes what the clicks do | the Champion's third weapon replaced by a storm weapon |
| **Opened** | it makes an opening only the clicks can cash in, or the reverse | a big stagger worth little without a follow-up; a finisher that needs a combo landed |

Refund and Fed give the loop more *fuel*; Anchored, Shaped and Opened give it a
different *objective*, which is the owner's "different flavors and objectives".
Most abilities should be one of the last three.

The Reaver's version makes a real choice at the frame level: cash a full tally
now for damage, or bank it for something bigger. It fits the brief of
[0040](0040_reaver_setups_and_cash_ins.md) (more setups, more cash-ins).

### 3c · First-mover advantage: start the fight empty

The owner's rule (§2) has a simple structural form: **abilities start a fight
uncharged** (or a cooldown ability starts on its cooldown). The opening seconds
of every fight are then the core loop alone, which is the skill part; the first
big ability is fired by whoever earned or survived to it first, not by whoever
pressed first. Exceptions are deliberate and carry a major cost.

### 3d · The keys

Fewer clashes than it first looks. Of today's `Q`/`E`:

| Class | `Q` | `E` | Is either the class mechanic? |
| --- | --- | --- | --- |
| Elementalist | Bolt (weak push) | Cataclysm (strong push) | no -- she raises on the clicks |
| Dual mage | Abyss | Judgement | no -- each spends a full bar, already ability-shaped |
| Shadow Reaver | Guillotine lotus | the Sentence | no |
| Blood mage | Coagulate | Heart | half: a heart keeps her blood on the ground alive |
| Champion | unassigned | **Rush** | **yes** |
| Bulwark | Grapple | **the shield** | **yes** (not on offer) |

So only the Champion's Rush (and the shelved Bulwark's shield) needs a new home
if `Q`, `E`, `1`, `2`, `3` all become ability slots. The Elementalist already
uses `F`, `R` and a side button for more of her kit; where those land in the
new split is part of the same question.

### 3e · The subclass inversion

The owner's inversion (§2): **a subclass changes the three clicks; the class
owns the ability pool.** The subclass ideas in
[0039](0039_class_advancement.md) are mostly core-loop changes already -- the
trickster's copies replace the dash to the shadow, the ice-and-lightning
Elementalist is "more blaster" -- so the inversion matches what was imagined.

What it needs: abilities bind to something every subclass's clicks share.
Call it the **class contract** -- the few things every branch keeps:

- Reaver: marks exist, build, and are cashed.
- Elementalist: structures exist and her magic acts through them.
- Blood mage: what she cuts bleeds, and the blood stays on the ground.
- Dual mage: her magic is aimed at her, and she dodges it.
- Champion: momentum from hitting.

An ability written against the contract works for every branch, while tasting
different in each (a mark-fed ability played by the trickster versus the
assassin). This also places the work sensibly: the finely tuned part (the
clicks) is re-tuned a few times, once per subclass, while the many abilities
are each tuned once, against the contract. Weapons then gate and strengthen
abilities (the stormbearer), never the clicks, which avoids the combinations
[parked.md](../parked.md) warns about.

### 3f · The staircase

The owner's shape (§2): each class stage is a **ramp** of power, then a
**plateau** where complexity is added, then the next stage. It agrees with
[parked.md](../parked.md)'s "bounded ramp, then no roof", run once per stage
rather than once per game. Novice, first class and subclass (0039) are the
stages; abilities, weapons and their upgrades are the ramp and the plateau's
complexity.

### 3g · Slowing the core: speed or leniency

Two different things: **speed** (how many frames a move takes) and
**leniency** (how long a press is held for, how big hit areas are, how long a
telegraph runs). Fighting games that grew more accessible mostly changed
leniency. Try leniency first; slow the speed only if both loops are still too
much at once, and perhaps only while an ability is running.

### 3h · Creatures

By the through-line that creatures follow the classes' rules, large creatures
get the same layer: a charged, telegraphed, screen-sized move fuelled by how
their fight is going. That is the MMO boss moment, built from the players'
parts.

## 4 · Open questions

- **AB-1 · The keys.** Where does the Champion's Rush go, and how do the
  Elementalist's `F`, `R` and side button divide between core and abilities?
- **AB-2 · The currency, declared.** Per ability: hits, time survived, things in
  the world, or a bar. Proposed: declared in the move table the way
  `Move::aim()` is, so every ability has an answer and a tool can print it.
- **AB-3 · Start empty?** Do abilities start every fight uncharged (§3c)?
- **AB-4 · The inversion.** Subclass changes clicks, class owns abilities, or
  the other way round. **Undecided (the owner, 2026-12-20): made together with
  the subclass call** in [0039](0039_class_advancement.md). If the inversion
  is taken, write each class's contract (§3e).
- **AB-5 · How many slots, and when.** Five keys at the top; how many slots at
  each stage, and which stage opens which.
- **AB-6 · Leniency before speed?** (§3g.)
- **AB-7 · The kernel.** "No cooldowns" in [combat-kernel.md](../combat-kernel.md)
  and the README stays true of the core loop. Rewrite it as "no cooldowns *in
  the core loop*; the ability layer prices each ability in a declared currency"
  once AB-2 is answered.
- **AB-8 · Versus loadouts.** Open and fixed for the match (decided). Are they
  chosen blind, or after seeing the opponent's?
