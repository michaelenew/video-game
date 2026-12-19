---
status: final page (creature designer), ready to build from; written 2026-12-06
species: the Lakestilts, **one species, id 14** (`species::SpeciesId::LAKESTILTS`), a pack whose two kinds are the adult and the young; the sentinel is the first adult mustered, not a kind. Grazers, the Underfall's lake under the great fall; seen from 0:00, at the lake 5:30 to 8:30
carries out: decision 0103 (trio 2's waders, cut down to small bodies; the cue that the herd alerts when the lights go dark and the shared heads-up flag from trio 1)
carries out 0105 (the herd can be startled; a dead sentinel ends the clock; the adults' jab hurts the hunter)
fixes from the critique: no head past a jump; no full-creature sentinel; defence is three small-body moves, not a full adult's hitbox; the sentinel's rhythm is irregular and cannot be pinned
---

# The Lakestilts

Tall pale waders that stand in the lake under the great fall: a herd of
adults with young. They look like furniture until a young one is touched, and
then they are the most dangerous thing at the lake. They are also what tells
the whole story of the hunt to anyone who watches the heads.

They are **small bodies in the one pack**, not full creatures, and the pack is
**one species, id 14**: an adult and a young are its two kinds (the Hornback
herd's pattern, a pack is a species), not two species with an id each. The
**sentinel** is an adult with a job, not a third kind.

## What it is

| | Adult | Young (first year) |
| --- | --- | --- |
| Crown, head up (the top of its box) | 3.6 m (the sentinel 3.8 m) | 1.8 m, a player's height |
| Head, drinking | 0.9 m over the water | 0.5 m |
| Body | a pale egg 1.4 m long, riding high on two thin legs | 0.7 m long |
| Neck | an S, stretches to 1.8 m | 0.8 m |
| Beak | a 0.7 m spike | blunt, 0.2 m |
| Wading | knee-deep, 0.8 m, ripples fanning out | |
| Weight | light on the water; not pushable | can be stood beside |

**The crown is the top of the box.** The animal's collision runs from the
soles to the crown, so an adult is hit anywhere from the water to 3.6 m. That
is the whole reason for the number: the full held jump is 3.9 m, so every
class reaches the head of every wader, and there is no part of it that is out
of reach. The tallest thing in the herd, the sentinel, is 3.8 m. (The first
drafts put the alert head at 5.2 m and above, past every jump and
unhittable.) The cost is that you cannot stand under a wader's belly: the box
reaches the floor.

**Soft and armoured.** A small body has one body and no parts. An adult is
tough (it takes several blows), a young one dies to a blow or two. The animal
is drawn with soft belly, hard legs and a hard beak; the game does not hit them
separately.

## C1 · A life

- **Lit day.** Stand knee-deep along the lake's rim facing upstream into the
  fall's spray, because what the fall throws down (fish, seed, stunned things)
  comes to them. A slow step every six to eight seconds, a head dipped to pick.
  One adult, the **sentinel**, stands apart on the shore side with its head up
  and lowers it to drink, **at no fixed beat**.
- **Shade.** The herd comes in shallow and tight, the young in the middle. The
  lights gather over them. They drink longer, heads down in turn, not together.
- **Night, and far.** A ring in the deep end, asleep on one leg with the head
  tucked. Far away the herd is not simulated at all; where it is and what it is
  doing is worked out from the frame number.
- **Calls.** A low flute note that carries across the lake: the ground call
  (calm), a double note (alert), a long falling note (alarm).

## C2 · Relations

- **Eaten by:** the Brackenmaw, from the ferns, at the rim of the herd. It is the
  herd's one real enemy.
- **Eat:** soft lake plants and what the fall throws down; they snap a light out
  of the air now and then.
- **Live beside:** the Motes, which gather over them and calm them (a herd under
  its lights is calm; a herd whose lights have gone dark is about to be taken).
  The small unafraid animal picks the herd's leavings and bolts when the herd's
  heads lift.
- **The Strider:** they part for it. It is the only thing they never defend
  against.
- **Change what they do:** the lights going dark (heads up); the sentinel's head;
  a fighter near a young (defend); a taken young (stampede); a skyfall
  (stampede); a hunter's scent (heads up, later).

## C3 · Moods

| Mood | Looks like | Switched by |
| --- | --- | --- |
| **Grazing** | heads dipping in turn, sparse steps, a low ground note | default |
| **Alert** | every head up together, still, all turned the same way; the double note | the hunter within 25 m of the nearest adult (the herd's own test, not the lights': they go dark at 8 m); or the sentinel calling; or a fighter loud near the herd. Held for about three seconds, then it settles to Uneasy (below) |
| **Uneasy** | the herd has settled back but not trusted it: heads go down to drink again **in turns**, never all at once, the ripples small, the sentinel's head still moving | three seconds after Alert, while the hunter is still within 25 m, until it leaves or the take comes. Alert held past four seconds (a player keeps raising it, the sentinel calling) is Shielding instead, and the hunter waits on that |
| **Shielding** | adults close round the young, the young in the middle | alert for more than four seconds |
| **Defending** | adults step between a fighter and a young, necks in an S | a fighter within 6 m of a young, or a young struck |
| **Stampede** | the herd runs **along the near shore**, past and outside the watch spots, and on to the far water, along one lane, starting at once | a young taken, or a skyfall, or a charge into the herd, or **a startle** (below) |
| **Mourning** | calm again, but one adult stays at the spot, bobbing, for about forty seconds | a young lost |
| **Hurt** | limps off along the shore, falling behind | health low |

**The startle.** Before the hunter's rush the herd bolts, the hunt fails, if:
a fighter is **seen** by an adult (within 16 m, inside its field, not behind
it); **a wader other than the sentinel is struck**; or a fighter makes a loud
move within 10 m of an adult.

**A loud move** (the one definition; the Brackenmaw page and the scene refer
to it here, and the herd is what hears it): a landing from a drop of more than
2 m; a sprint, or any dash or blink ability; or any attack or ability that
hits something. The game has no shout or ping, so none counts. **Walking,
running at normal speed and a short hop are not loud.**
 The pack's own hook sets one bolt flag, the
hunter reads it, and the herd Stampedes on the usual lane, **with the same two
seconds' warning as the take's stampede**: the herd's legs ripple and the water
rings before the run. The startle bolt runs the same near-shore lane, **turned
away from the startling player when that player is within 16 m and in the
lane** (the herd runs to whichever end of the lane is farther from them; a
player outside the lane or 16 m or more off does not turn it). Whoever stays
in the lane is shoved, as at the take. A fighter who
watches from the lake's edge, 16 m or more off and quiet, startles nothing.
The sentinel stands apart, so a blow on it is not a blow on the herd: if it
survives it calls the alarm and the herd goes Alert (and Shielding if held), which
makes the hunter wait; it does not bolt. **The hunter never rushes into an Alert
herd.** When the hunter's own approach (25 m) brings the heads up at about 6:00,
the dark patch stops, nothing comes, the herd settles to Uneasy over the next
few seconds, and the rush comes on the sentinel's first head-down after it has
settled. Once the rattle has sounded the take
is committed and a startle changes nothing. After a bolt the herd drinks at
the **far water** for the rest of the shade, and comes back to the near rim
when the lake has been quiet, because the fall's spray brings their food there.

**Why the herd does not simply run when the lights go dark.** It knows
something is near, not where or when. Running through knee-deep water from an
unseen thing in the ferns is slower and more dangerous than standing, so it
closes ranks and turns to face the dark. It runs when a thing has happened:
a death in the ranks, a skyfall.

## C4 · Signs

- **The heads.** Down: calm. All up together, turned one way: something is that
  way, and it is *behind* the direction they face (they face the threat). Up and
  facing different ways: the threat is already inside the herd.
- **The flute notes:** ground, alert, alarm.
- **Ripples.** The herd's ripple rings go quiet in alert and spread outward in
  a stampede, two seconds before the herd moves: the telegraph for the lane.
- **Tracks and kills.** Three-toed prints in the shallow mud as big as a player's
  chest; a down feather; a pale patch where a young stood. A drying carcass with
  the neck bent the wrong way is a kill.
- **One adult calling at the edge**, and a herd with a young short.

## C5 · A body that comes apart

None, in the game as it stands today: a small body has one body and one health.
What changes with damage is its *state*: below half health an adult limps and
drops out of the guard, and at a few hits it leaves the herd (Hurt). The drawn
animal shows it (a dragging leg). A broken leg or beak as parts is for later,
when many lives lands.

## C6 · Moves

Three defences, one scene move, and the sounds. Each defence is announced
before it lands, and at most **two adults attack at once** (the pack's tokens),
about three hits in five seconds on a fighter who walks into the herd.

| Move | The tell | The opening | The answer |
| --- | --- | --- | --- |
| **Stamp** | one leg lifts to the knee and the water round it goes still, 42 f; a 2.5 m ring that knocks off the feet | the adult is on one leg for 50 f | Get out of the ring, or jump it |
| **Jab** | the neck coils into an S with the beak lowered at you, 36 f; the beak reaches 3.5 m | the neck is out and the beak stuck for 54 f; the neck is the thing to hit | Step off the line of the beak, then hit the neck |
| **Shove-back** | the adult swings its neck away and backs onto you, 24 f | its body is low and turned, the belly toward you, 40 f | Do not stand behind a wader; or walk away, it only pushes |

The **young** have two things: *Flatten* (drop into the water so the herd can
cover it) and *Bolt* (a sprint to the nearest adult's legs). They have no
attack. The **stampede** is not an attack; it is a lane (below).

**The lane.** The herd runs along one lane along the near shore, flat, at least
6 m wide and 40 m long, in sight of the watch spots and clear of them, and it
starts the moment a young is taken (the ripples first, two seconds). The same
lane is the herd's bolt when it is startled. The lane is a
moving box (a drift, a pure function of the frame) that shoves a fighter
standing in it; the ground beside it is safe. The ripples show it two seconds
before. The herd's slow tail is the fastest thing to hit.

In the first slice the herd defends against *fighters* only: no wader's blow
is simulated against a creature (small bodies cannot hurt one yet). But at the
take the adults standing within 3.5 m of the chosen young, in Shielding, jab at
the hunter as it comes, drawn as a Jab; **the hunter's own hook reads each as
3 percent of its health taken** (at most two at once, the tokens), one jab
spoiling the Snap by 0.8 m so the young lives hurt, two spoiling it
altogether. The herd gives nothing here but the jab's position and its tell;
the damage is the hunter's page. A young out by the outflow, far from the
adults, has no jab to count.

**Every class** can do real damage to an adult: it is a standing swing at a box
down to the water, and the crown is inside the full jump. The herd is not a fight
anybody has to have. Where the harness is concerned, the line for a herd is
the next one.

## The check, in one line

**A herd that looks like furniture until its young are touched.** What the
harness should show: a scripted fighter that walks to within 4 m of a young takes
at least three hits in five seconds; one that stays out of the ring takes none.

## C7 · Ages

Young are soft, the player's height, and have no defence; they flatten and stay
put, or bolt for the adults. They are the ones taken. **Old adults** are slower
to stamp, with a longer telegraph, and the likeliest to be the sentinel; they
are what a hunter takes when no young is at the rim.

## C8 · The secret

**The sentinel's head is a clock, and the hunter keeps time to it.** The sentinel
lowers its head to drink and lifts it to look, but not at a regular beat; each
head-down lasts three to nine seconds, each head-up two to seven, and no head-up
lasts longer than eight. The Brackenmaw moves only while the sentinel's head
is down and stops dead when it lifts. Only watching teaches this, and a player
who watched knows that the dark patch's halts are not at random, and when the
sentinel next lowers its head the hunter is already moving.

It is not a trick the player can use on the fight. It is a scene cue and a clock
for the take: the hunter takes at the first head-down span after it is within
nine meters of the chosen young and the span has at least two and a half seconds
left. A player cannot pin or stall it, because the head is not a thing they can hold
still: no touch makes it look up. **But the clock is the sentinel's, and the
sentinel can be killed.** A dead sentinel has no head: the hunter's gate has
nothing to read, so the hunter does not wait for the next adult; it rushes at
once, early and clumsy (brackenmaw.md, C1). The job does not pass on, because
the rest of the herd is looking at the water and the young, not out at the
ferns, and that is the point of having one apart.

**What makes the head read at 30 m.** Two poses and one sound, so it is never
a matter of squinting at a neck. *Head down:* the neck is hooked tight, the
beak in the water, the crown at about 1.2 m, so the sentinel is a squat pale
shape. *Head up:* the neck straight, the crown at 3.8 m, the tallest thing on
the lake, a pale post against the dark. Nothing between, except a 12-frame
rise and 12-frame drop, and **the hunter stops on the first frame of the rise
and moves on the first frame of the drop** so the freeze and the lift are one
event to a watcher. The sentinel stands apart, with no lights gathered over it
(the lights gather over the herd), so it is alone against the dark water. The
sound is one: a small dry beak-tock as the head leaves the water, quiet but
carrying across the lake; the head going down has no sound, only a drawn ring
of ripples. The pose heights are the sim's (the box's top, from the head
function); how it is drawn is the Picture lead's.

## What the player sees (the first ten minutes)

| Time | The Lakestilts |
| --- | --- |
| 0:00 | From the Lip, tall shapes wading in the lake a long way off, thin and motionless. This is the middle distance |
| 1:00 | Hidden by ledges, in view in the gaps. A low note carries up |
| 3:00 | One heard, not seen: the ground call over the water |
| 4:00 | The shade. The herd is closer, lights gold over them |
| 5:30 to 8:30 | The scene at the lake; see scene-lake.md |
| 10:00 | Back to grazing, with three young where there were four. The herd turns toward the Strider |

## Built inside today's limits

**What is real now.**

- Small bodies in the one pack: up to 32 slots, no added bytes. A body is a box,
  a position and a velocity, a yaw, a health, a state, a timer and an animation
  clock in the snapshot, so a rollback does not pop its pose. An adult and a
  young are two kinds.
- A pack brain with attack tokens, roles (the sentinel is the leader's slot, with
  the "break when the leader dies" behaviour off), alarm and morale.
- Aiming at something short (a young at 1.8 m) already works; so does a swing
  reaching a 3.6 m body.
- The stampede lane is a drift, which the engine already has: a moving box that
  is a function of the frame and never in the snapshot.

**What is faked.**

- **Only the near herd is real**: ten small bodies at most (seven adults,
  including the sentinel, and three young), in the lake's near water. The rest of
  the herd (thirty adults and twelve young in the full version) is **drawn from
  the frame number**: where each stands, what it does, from the frame and a
  seed, nothing stored.
- **The far herd stands only where a fighter cannot reach**: in the deep
  water beyond the wadeable band, or on ground no one can walk to, so there is
  nothing to hit or shove that is not drawn (L9).
- **The hand-over** between far and near happens only while the herd is
  grazing, at the position the frame number gives, so nothing pops. A far herd
  that is drawn after a take is one young short, from one flag.
- **The sentinel's head** is a function of the frame and a seed, the same function
  the Brackenmaw reads. The sentinel's body plays it; the hunter reads the
  function and not the body.
- **The herd reads the hunter**, not the lights. Nothing reads a creature as a
  threat today; the pack's own per-frame hook reads the hunter's position and
  raises the heads-up flag at 25 m. That is the herd's own test: the lights go
  dark at 8 m and dim to 12, and the two are not made to agree.
- **Defence is against fighters only.** The adults' jabs at the take are
  drawn by the pack, and made real by the hunter's own hook reading the adults'
  positions as damage taken (brackenmaw.md); nothing in the pack hurts a
  creature. The herd's mourning is a timer in the pack's own memory.
- **The startle** is one bolt flag, set by the pack's own per-frame hook from
  what it already reads (a fighter's position and look, a struck body, a loud
  move). The flag is the pack's own memory, as the mourning timer is. The
  sentinel being dead is its body at zero health, which the hunter reads.
- **The take is the hunter's move**, calling the pack's hurt on a chosen young.

**What the full version needs.**

- Several real defenders at once and animals fighting each other (the jab is
  the hunter's number, not a fight).
- A wader's life cycle: breeding, growing, a mourning that is remembered.
- A herd that is hunted at other times, not scripted.
- A near herd larger than ten (the pack's separation loop is all pairs, so
  thirty-two is about eleven times the work of ten).
- Parts that break on an adult: leg, beak, wing.

## For the developer

- **Kinds.** One species, id 14. Wader adult, wader young, **two kinds in the one pack** (`species::lakestilts`, `ADULT` and `YOUNG`; stage 2 is built, see `notes/lakestilts-stage2.md`): `pack::PackDecl` takes a slice of `CritterKind`s, a muster of (kind, how many) and a leader kind, and each body carries its kind index (`critter.rs`, `pack.rs`), so adults and young are two rows of knobs in one pack and no size flag is needed. The leader is the first adult mustered, which is the sentinel. The sentinel is a role
  of an adult, chosen by index.
- **Moves.** Stamp, Jab, Shove-back; Wade, Drink, Lift (heads up together,
  twenty frames), Call (three flutes), Stampede (a lane and a drift), Mourn; for
  young: Flatten, Bolt.
- **Moods and what switches them.** The eight in the table (Uneasy included). Switches: the
  hunter's distance; the sentinel's call; a fighter seen, loud or striking a
  wader (the startle); a fighter near a young; a young
  struck or taken; a skyfall; health. A herd-level heads-up flag is shared with
  the lights and the hunter.
- **What it perceives.** Sight in a 200-degree field, a blind sector straight
  behind (a long neck turns slowly: a flank approach costs the herd 0.8 s to
  see). Hearing: a fighter's loud moves. The hunter's position. Reads nothing
  else.
- **Sounds.** Three flutes (ground, alert, alarm); wading splashes by speed;
  the stamp; a feather rattle; the herd's hush as the heads go up; the thunder of
  the stampede that starts quiet and swells. All new patches in the sound crate.
- **What the animal IS, for the Picture lead.** An egg on two thin legs, a pale
  body against the dark water, a long S-neck; the crown is 3.6 m, which is what
  the player must be able to see at the top of the box. The head's up and down is
  the whole sign, so it must read at 30 m.

**Cost.** Snapshot: **0 added bytes**; the bodies are slots in the one pack and
the mourning timer and the bolt flag are in the pack's existing memory (the
flag a bit beside the timer; if the pack's memory is full, it is one bit in
the heads-up flag's byte). Per frame: the pack brain
over up to ten bodies (about what the Ridgeback costs); a pure function for the
sentinel's head and the far herd; the lane is a drift (a function of the frame).
No allocation.
