# Bringing in the three clicks one at a time

**The trial in section 6 has been run: [results](results.md).**

**A proposal, 2026-12-23. Nothing here is settled: feel is the owner's.** Written on line 3f02e628. The owner's
words that ask for it:

> "we need the 3 click system introduced one piece at a time. One of the first things every playtester has said is
> that it was just a lot to try and get up to speed with just the 3 clicks and all the combos that are available. I am
> not sure yet, but it may be a good idea to introduce click -> ability -> click -> ability -> click, then send the
> player through a tutorial (e.g. once back at the kingdom). Though we'd need to make sure they're incentivized to
> use the clicks over the abilities sometimes early so they get used to it, and we'd need to make sure that
> introducing 5 slowly isn't even more overwhelming than 3 all at once (granted the +2 are simpler)."

**The short of it**

- The Underfall's Novice already has only **one** click. The wall the playtesters hit is the step *after* it: at the
  top of the climb a class hands over **three clicks, two keys and up to 25 moves in one press**.
- So the job is to spread that step over the hour before it. The wreck already holds what is needed: a sword's
  swing, a spear and a maul. Today each one *replaces* the left click; the proposal is that each *adds its own*.
- The two orders (clicks only, and click/ability/click/ability/click) can share one frame, and differ by two
  pieces that open a fight and never finish it.
- Machine walkers can tell us whether each piece is found, understood and used where we meant. **They cannot tell us
  whether it is overwhelming**: they read every line and have no hands. That needs people, and the same flag serves them.

## 1 · What there is to learn today

### Point by point

The seconds are blind walkers' (`docs/world/creatures/opening.md`, six walks). They use a bot to walk, so a person's
clock will be slower; nobody has timed a person.

| Point | In hand | New here, that must be learnt at once | Count |
| --- | --- | --- | --- |
| **Waking** (0 s) | bare hands: one plain swing a second | move, look, jump, crouch, dodge, left click; a wreck to go to | **7** |
| **The wreck** (16 m off, in the first look) | up to 1 weapon, 1 armour, 2 salves | take; two weapons (reach against weight); two armours (one spoils the dodge); wear on all four; a salve, and when it will not work; one slot each, so taking one sets the other down | **7** |
| **On from there, spear or maul in hand** | the left click has become a new weapon | nothing says so, but that one click is now **7 moves**: three hits in a string, one in the air, one leaving the floor, two when held | **7, untold** |
| **First fight** (24-52 s) | the same | reading a creature's wind-up; when to dodge | **2** |
| **The cage** (with the morph) | a bag, a companion | take a part, feed, hunger, what it lends, growth | **5** |
| **The crossing, the climb** (first at the apron after 149-267 s) | wearing out | climbing and catching a ledge; no new way to fight | **2** |
| **The top** | a whole class | see below | **8 to 25 moves** |

So today is: a lot at the wreck, then a long stretch with nothing new to fight with, then everything.

### What the top hands over

Counted from `cargo run -p sim --bin frametable`: moves that a class throws from its three clicks alone (standing,
in the air, leaving the floor, held).

| Class | Moves on the three clicks | Other keys | Its hall today |
| --- | --- | --- | --- |
| Champion | **21** (9 in the string, 3 in the air, 3 leaving the floor, 6 held) | E, and 4 more moves while it runs | 11 rooms, 37 tasks |
| Dual mage | about 10 | Q, E, F, R | 10 rooms, 23 tasks |
| Shadow Reaver | about 9 | Q, E | 10 rooms, 25 tasks |
| Elementalist | about 9, and raising a stone | Q, E, F, R, a side button | 10 rooms, 26 tasks |
| Blood mage | about 8 | Q, E | 11 rooms, 26 tasks |

The Champion has rules on top of the moves: a rhythm to press on, a meter that fills and is spent, and any weapon at any
place in the string. That is "all the combos".

**What the playtesters met** was, as far as the notes say, a class with its whole kit, not the Novice. Nobody has
written down which class or where. *Worth asking the owner.*

## 2 · The frame both orders share

**One piece, one situation, then a rest.** Each piece is given by something in the world, met at once by a situation
that is uncomfortable without it, and then left alone for a few minutes. A situation is a **slope, not a gate**: you can
get by it with what you had, it just costs you. (A gate would break the Underfall's own rule that the way out is always
open.)

**Each click is a distance and a job, not a list of moves.** That is all a new player is told:

| Click | Weapon | In a few words | Real numbers |
| --- | --- | --- | --- |
| Left | sword | quick, wide, close | out in 6 frames, reach 1.9 m |
| Right | spear | long and narrow | out in 10 frames, reach 3.4 m |
| Middle | hammer | slow, heavy, rocks big things | out in 20 frames; counts double toward staggering a creature |

**Not told in this hour:** the string's rhythm, the meter, holding for a finisher, moves in the air. They work if
stumbled on. They are what the kingdom's tutorial is for.

**What is simplified so that this fits.** At the wreck, weapons stop wearing out and stop replacing each other (that
is two rules and a choice removed from the busiest moment of the hour), and one of the two armours goes elsewhere. The
losing and finding of weapons was the looting's first idea, so this is a real cost: *the owner's to weigh.*

## 3 · Order one: clicks only

| | Given by | The situation that asks for it | Why the piece before it is uncomfortable | Then rest until |
| --- | --- | --- | --- | --- |
| **0. Feet** | waking | the hop down to the wreck, the dying hunter in sight | -- | the wreck |
| **1. Left: sword** | in your hand as you wake; the dying hunter's **first order: "Cut me loose."** Straps and boards, which cannot hit back | then the **first small creatures**, several at once, come to the wreck's smell | nothing to be uncomfortable with yet: wide and quick is right for several small bodies | the terraces |
| **2. Right: spear** | his **second order: "Take my spear. Don't let the next one touch you."** | a **small animal that stings anything close**: its own blow reaches about 2.5 m, past the sword (1.9) and short of the spear (3.4) | with the sword you win and lose about a third of your health; with the spear, nearly none | the plain |
| **3. Middle: hammer** | the expedition's maul, by the **cart that fell further out on the plain**, beside a second body, so it is found alone | a **slow, plated animal** on the way, which shrugs off quick blows and has to be rocked off its feet | the sword takes several times as long, and it turns to face you each time | the Brackenmaw |
| **4. All three** | the **Brackenmaw** | its rush goes past: too far for the sword. Its open flank after: the sword. Its long recoveries: the hammer | any one alone works, slowly | the climb |

**The Brackenmaw is the exam, and it is one you may walk out of.** It is too big for a Novice to be asked to kill; "make
it back off" is the pass.

**What makes the player use each click:** distance and weight. No reward, no counter, no prompt.

**Risk:** the hour's fighting is only clicks, so a player waiting for something big gets it at the top or not at all.

## 4 · Order two: click, ability, click, ability, click

The same places, with two pieces put into the rests. Both are **stand-ins of the simplest kind** a key can hold: one press,
one obvious big effect, no timing, no combination (the owner's rule for abilities, exploration 0041 and 0042 on `main`).

| | Given by | What it does | The situation that asks for it |
| --- | --- | --- | --- |
| **1. Left: sword** | as above | | as above |
| **2. Ability on `Q`: a thrown fire pot** | the dying hunter's satchel: **"Throw it at the pack, then go in."** | lands where you point; a 6 m burst that knocks everything in it off its feet for about 2 seconds. **Little damage** | the first small creatures come back as a proper pack, too many to take on foot |
| **3. Right: spear** | as above | | as above |
| **4. Ability on `E`: a signal horn** | on the plain, on a dead bugler | a ring round you, 8 m: everything near is thrown back and turns away for a moment. **No damage** | the first time something big is on top of you |
| **5. Middle: hammer** | as above | | as above, and it is best on something the fire pot has just floored |

### What makes the player click rather than wait for the key

This is the owner's worry, and the biggest risk in this order. Four rules together, cheapest first:

1. **Neither key kills.** Each makes an opening of about two seconds, and only clicks can cash it.
2. **Landing clicks fills them.** An ability starts empty and fills from blows that land: about eight for the pot. So
   standing back and waiting gives you nothing, ever. A plain 20-second clock would teach a beginner to run in circles
   until it is ready; it is a good limiter later, and a bad first one.
3. **Each key is asked for once, soon after a click was.** The situation after the pot is one the pot is poor at (one
   animal, not a pack), so the spear gets its own moment.
4. **It shows on the body** when it is ready (the satchel smokes), so nobody has to watch a row of icons.

Rule 1 cuts against "big moves" a little: these are big in *effect*, not in damage. If the owner wants the first ability
to be a killer, rule 2 has to do the work alone, and we should expect the clicks to be neglected.

### Is five slowly more than three at once?

Not known. A way to think about it: count **decisions**, not buttons. A click asks *how far, when, which next*. A
stand-in asks only *now?* On that count, order one ends at three pieces with three decisions each, and order two adds two
pieces with one each: about a fifth more, spread over the same time. The count is a guess at load, not a measure of it. What
would show it wrong is people forgetting the spear once they have the pot, so that is what to look for.

## 5 · The seam at the top, which neither order answers

The Novice's three clicks are the Champion's three weapons. **A player who learns them and then picks the Elementalist
starts again from nothing.** Three ways out, all the owner's:

- **A. The class arrives in pieces too** (recommended to consider first): at the rock you get the class's left click and its
  idea; the next two come on the surface and in the kingdom, by the same one-situation rule. It fits the ruling that
  first classes have "few buttons" (0039). It is five small ladders to build, not one.
- **B. The Novice's clicks are made general**: "near, far, heavy" on the same buttons for every class. Checked against
  today's kits, it does not hold: the Reaver's right click sends her shadow, and the Elementalist's left raises a stone.
- **C. Accept it**, and let the kingdom's tutorial carry the class. The top then stays a wall, only a later one.

## 6 · The trial this week

### What is built

One throwaway flag, on its own branch (`claude/world-systems-clicks`), **not for the line**. Off by default. Three arms, same place, same
creatures, same armour and salves:

| Arm | Start | Clicks |
| --- | --- | --- |
| **P: staged** | `novice-p` | sword at waking; the spear at the wreck adds the right click; the maul, moved down to the plain, adds the middle one |
| **Q: all at once** | `novice-q` | all three at waking |
| **Abilities** | not built | needs two real abilities in the simulation; waits for `main` to land and the owner's word |

**P is not today's Novice, and Q is not today's Champion.** Both have the three clicks and no Rush, so the only thing that differs is
*when* the clicks are given. Today's Novice, with one click all hour, is already in the notes of earlier rounds.

The staged arm tests the **giving**, not the full ladder: there is no dying hunter yet and no animal placed to ask for a
given click.

### What is counted

Three blind walkers an arm, ten minutes of game time each. In both arms the walker must **name the click** when it asks the bot to
attack, or the bot would be the one choosing. The game writes the counts to a side file the walker never sees.

| Count | Why |
| --- | --- |
| Time from being given each click to the first swing with it on purpose, and to the first hit | is it picked up |
| Share of swings by each click over the walk; how many of the three are used in the last three minutes | does it stick, or is one click enough |
| What the walker's report says each click is for, against the table in §2 | is it understood |
| Commands refused, and how long they stood about a choice of click | where they stall |
| Health lost per kill, and deaths | does it matter |

**Reads as staged being better:** all three clicks still in use at the end, each with a purpose the walker can state. **Reads as no
difference:** the same in both arms. **Reads as worse:** the maul is never found, or never used once the sword and spear are known.

### What this trial cannot say

- **Whether it is a lot to take in.** That is the owner's actual question. A machine walker reads a page of help in no time and never
  fumbles a button. A good result here is permission to try it on people, and nothing more.
- **Three a side is small.** Only a large, plain difference means anything.
- **The help text names every key** in the game, in both arms, so the staged arm is less staged than it looks.

### The trial that can answer it

The same flag works in the real game. **Two or three people who have not played, ten minutes each, half on P and half on Q**, the
owner beside them saying nothing. Ask one question after: *"what does each button do, and when would you use it?"* Count how many of
three they can answer. That is an evening, and it is worth more than every machine walk here.

## 7 · Wants from other seats, if the owner likes the shape

- **Underfall:** the dying hunter's lines as orders (§3), a second spot on the plain for the maul, and one armour moved off the wreck.
- **Creatures:** a small animal whose blow reaches about 2.5 m; a slow plated one that a heavy blow rocks and a quick one does
  not. Whether today's bred armour already tells the two apart has not been checked.
- **Engine:** for order two, somewhere to keep two abilities' charge: World bytes, asked for first.

## 8 · Not known

- Which class, and what moment, the playtesters meant by "a lot".
- How long a person takes over any of this. Every time here is a machine's.
- Whether losing weapon wear costs the wreck its pull.
- Whether the hour has room for five situations with rests between them.
- The numbers in §3 and §4 (a third of your health, eight blows, two seconds, 6 m and 8 m) are starting guesses.
