---
status: living document
opened: 2026-09-10
---

# Feel log

Tuning is going to be fragmented over a long time. Without a record, the same
number gets tried twice and the reason a value settled where it did is lost —
and "why is dodge 22 frames" becomes unanswerable six months later.

**This file is the memory.** The numbers live in `crates/sim/src/tuning.rs`; the
*reasoning* lives here.

## How to use it

One entry per experiment. Write the entry when you make the change, and fill in
the verdict when you have played it. An entry with no verdict is an open
experiment, and that is fine — it is still better than an unrecorded change.

```
### YYYY-MM-DD — short name
**Changed** what moved, from what to what
**Why** the hypothesis
**Verdict** kept / reverted / partial — and what it actually felt like
```

Reverted experiments are the most valuable entries in the file. Keep them.

## What is testable and what is not

"Feels good" cannot be a test. But the *properties that must hold for the design
to work* can be, and they are, in `crates/sim/tests/feel.rs`:

- Every attack must be punishable on block, or blocking is pointless.
- The parry window must be shorter than the fastest attack's startup, or parry
  is a mash rather than a read.
- Dodge invulnerability must be shorter than the dodge, or it is never punished.
- A committed move must be committed — recovery long enough that whiffing it
  actually costs something.

Those tests pin *relationships*, not values. Numbers should move freely; if one
of these fails, either it is a bug or a design decision changed and the document
needs updating too.

`cargo run -p sim --bin frametable` prints the derived table — on-block and
on-hit advantage for every move — which is what tells you at a glance whether a
move is safe.

---

## Open questions

Things the design cannot answer and only play can. Move these into dated entries
as they get tested.

### Movement

- **Is `space` plus a weapon a modifier the whole roster should have?** It is the
  Champion's takeoff row since 2026-09-14 and the first time the jump button has modified
  anything. A whole extra row of options per class, or a precedent that should not spread.
- Should shift with no direction and no click do something? A spot dodge in place is the
  obvious candidate and costs one branch.
- Is one airdodge per jump right, or does the air want a double jump as well?
- Is 1.5× the walk the right air speed cap? It is the number holding spacing together and it
  was picked, not derived.
- Does the per-class steering spread (0.9 to 1.7) read as character, or just as some classes
  being worse? A floaty class that also steers well may be strictly better.
- Is a 6-frame default aerial hang "slight"? It is the number most likely to be wrong.
- Does the airdodge want a landing-lag tail, the way platform fighters give it one? Right now
  it ends and you are free.
- **Is 7 m/s the right walk speed?** Everything else is spaced against it. Too
  slow makes the arena feel large and approaches feel committal; too fast makes
  spacing imprecise.
- **Should there be any air control?** Currently none: your jump arc is set at
  takeoff. That is the platform-fighter-adjacent choice and it makes jumps
  readable, but it may feel stiff in 3D.
- **Does the dodge cover the right distance?** It is the only hard evasive
  option, so its distance sets the whole neutral spacing game.

### Attacks

- Is 4.2 the right speed while poking, and should it differ per class? A spear poke and a
  hammer poke arguably should not hinder the same amount.
- **Is 1.4 the right speed while committed, and should it differ per move?** ⚠️ **Newly open,
  2026-09-14.** Committed moves stopped rooting and became a crawl; all sixteen got the same
  20% of the walk, which is a uniform first guess in exactly the way the poke's 60% was.
- Should mobility vary *across* a move's phases — free during startup, rooted through active,
  slowed in recovery? That is a common shape and might read better than a flat rate. It is a
  better question than it was: now that nothing roots for its whole length, rooting *only* the
  active frames would put "you committed to a spot" back where it belongs — the frames where
  the hitbox is actually out — for a handful of frames instead of forty.
- **Is Bash at 4 frames of startup too fast to react to?** Human reaction is
  roughly 15 frames at 60 Hz, so a 4-frame move is unreactable by design. That
  is correct for a poke you are meant to *anticipate*, but it may make neutral
  feel like a coin flip.
- **Is Slam at 14 frames readable enough to punish?** It should be the move you
  learn to dodge on sight.
- **Is the grapple's 20-frame startup too slow to ever land?** It beats guard,
  so it needs to be slow — but if it never connects it is decoration.
- **Is 30 frames the right repeat lockout?** The number is a first guess and
  nothing else. Too short and spamming an auto is still correct; too long and
  the correct play becomes standing still, which is the failure mode
  `feel::the_lockout_always_leaves_something_faster_to_do_than_wait` is watching
  for. Half a second was picked because it is roughly the gap between two
  deliberate button presses, and because at that length it happens to charge
  every auto and no committed heavy.
- **Which abilities want a multiplier, and which way?** The per-move column
  exists and is 100% on all thirty of them. The autos are the obvious
  candidates for more, since they are the ones a player leans on; the moves
  that already cost forty frames are candidates for zero, since the lockout is
  invisible on them anyway and a knob that does nothing is a knob that confuses
  somebody later.
- **Should a reactivation be gated at all?** `Move::reactivate` is zero
  everywhere, so the Reaver can send the shadow and recall it on consecutive
  frames. That may be fine — the send costs 18 frames of its own — or it may
  make the send-recall pair a single fast button rather than two decisions.
- **Where do the three stranded committed moves go?** ⚠️ **Newly open,
  2026-09-16.** Shift stopped modifying clicks, so the Bulwark's Slam, the
  Elementalist's Fissure and the Blood mage's Rend have no input at all. Each
  wants a different answer — the Bulwark has a free right click only while the
  shield is thrown, the Elementalist's is a ground ability that might belong on
  a crouch, and the Blood mage has `M` untouched — and guessing all three at
  once is how a grammar gets worse. Watching which of them is *missed* is the
  cheapest way to find out whether all three should come back.

### The Dual mage's two bars

⚠️ **All newly open, 2026-09-23.** The single bar became two, with a hill between
them and three tiers on the lower one; none of these numbers has been played.
The play scripts are in the dated entries for that day.

- **Calm against the climb.** `Calm, both bars fall per second` is 6, and it is
  pulled two ways: the plan wanted stopping at three quarters to lose the blink
  inside one exchange (calm above 13) *and* alternating to reach the blink
  inside one exchange (calm under 4). If play wants both, the calm scales with
  the bar rather than being flat.
- **Is the band's cadence right?** One cast from level stays inside it, two do
  not, a finisher never does. `Band, the gap that still counts as level` is 30.
- **Is the burn a consequence or a footnote?** Fifteen a second at the cap, a
  tenth of the old one-sided burn at full depth. The low bar collapsing is
  meant to be the real cost.
- **Is four-to-one the right spread on the depth curve?** Half at empty, double
  at full. Unchanged from the single bar, and still unplayed.
- **Should size ride the whole curve, or less of it?** `Depth, how much of it
  the size takes` is 100%.
- **Is a Judgement from a full bar too much of a health bar?** The strike alone
  is about 43% of one.
- **Is "the form is the arm you last punched with" findable?** The wings and
  the track's border both say it now; whether either teaches it is a different
  question.
- **Does the pull want to be weaker than the shove?** They are within 10% of
  each other.

### Defence
- **Is the 4-frame parry window findable?** This is the single most important
  open question. Too tight and nobody uses it; too loose and it beats everything.
  Test by setting the dummy to attack (key 3) and trying to parry on reaction.
- **Is block stunlock long enough to make blocking a real cost?**
- **Does crouch see enough use?** It only beats overheads, and there is one.

### The Oven

- A knob appended to the registry lands away from its family, which is fine for the palette
  now but means the *bake order* and the *reading order* diverge over time. Worth revisiting if
  the generated file becomes hard to scan.
- Curves. Several of these want to be splines rather than scalars — knockback that varies with
  damage, acceleration that eases. The store is integers so a curve is a new `Unit` and a new
  widget rather than a rewrite.
- Should baking open a pull request rather than pushing to the branch? Pushing is right for a
  solo session and probably wrong the moment someone else is on the branch.
- The palette has no undo beyond revert-to-baked. A session that goes somewhere and wants to
  come back two steps has to remember the numbers.

### Animation

- Does the baked overhead read as *heavy*, or just as *slow*? The lag budget
  says it arrives on time; whether it lands with weight is a human judgement.
- Roll and recoil are placeholders. The roll in particular has no sense of
  the body compressing and unfolding.
- Should hitstun drive the recoil clip's playback rate, or is a fixed-length
  clip clearer to read? Fixed length is easier to reason about in frames.

### Camera

- Is the mouse sensitivity in the right range? It is currently one number with no in-game
  way to change it, which is not good enough for more than one person to play.
- Does the camera distance work at both melee and full-screen range, or does it want to
  pull in when close the way the old rig pulled back when far?
- Is the shoulder offset on the correct side, and should it swap when you put your back
  to a wall?
- Does a locked facing during a move read as commitment or as the game ignoring you?
- Does the camera-relative dodge do the right thing when you dodge *toward* the camera?
- Is 1.0 the right default sensitivity, and is an 8% notch the right step?
- Is 58° the right default field of view? It is the number most likely to differ between
  people, which is why it is a setting.
- Does the camera want to pull *in* at melee range and back out at distance, rather than
  holding one distance? The old auto-framing rig did that for free and it has not been
  missed yet — but nobody has played a real match.
- Does the crosshair sliding off centre during a committed move read as useful information,
  or just as the reticle glitching? The alternative is to freeze it in place and only dim it.
- Should the crosshair show reach — whether the thing under it is actually within range of
  the move you are about to throw?
- **Does the auto-frame pull in too aggressively when fighters close?**
- **Is the perpendicular angle right, or should it favour player one's side?**
- **Does occlusion pull-in read as a camera bug when it fires?**

### Rounds
- **Is 1000 health with these damage numbers close to the 60-second target?**
  Roughly six Slams or seventeen Bashes. Needs a real match to check.

---

## Entries

### 2026-12-31 — Valley monster damage

**Changed** The five movers use the December 8 shares on the valley's large
monsters. The Oven's Valley monsters settings give Champion 100%, Reaver
160%, Elementalist 55%, Blood mage 160% and Dual mage 140%. A direct hit,
spent mark, bleed, scorch, curse or purge takes the share once. Keep the
first job's shares for all packs, generated animals and the Underfall.
The new sliders follow the existing scalars so their IDs stay fixed. Baked
settings are keyed by name. As with other changes to the number of scalars,
the tuning hash changes and any recorded non-scalar edit needs its original
build. None of the six tracked replays at `23a8d6a56` contains such an edit.

**Why** On `23a8d6a56`, the first job's 19% Champion share left all eighteen
Ridgeback trials in `hunt/tests/fight.rs` without a broken foot, ride or win.
Even the best single foot took 267 of the 500 damage it needed. Lowering
the animal's health to 1,330 and its foot threshold to 95 alongside smaller
strain, flinch and poise thresholds brought back rides but still gave no wins.
That change would also move the fight for classes whose damage had changed
by different proportions.

**Verdict** Restoring only the five class shares reproduced all seven
original `hunt/tests/pin.rs` checksums and the six noise-driven checksums in
`sim/tests/ridgeback_pin.rs`. The Champion won three of the
eighteen hunts. On seed 7 he broke one foot, rode five times, toppled the
animal twice and won on frame 3,884. The Oven test
`retuning_the_first_job_leaves_the_valley_hunt_intact` checks the boundary.
This restores the scripted encounters. It leaves how the fights feel in
players' hands open for review.

### 2026-12-26: thrown earth, and trees that go over (ground that breaks, step 3)

Three clods a 6 m step, 0.6 to 1.5 m, thrown from the crown back and aside; 72 on
the trial line, 40 of them great enough (0.85 m) to stand on once down. 25 trees,
of which 14 go over. A flying clod does 25 (of 1000) and a falling trunk 80, once,
pushing whom it strikes off to the side. Tried and changed: a tree going over past
a lean of 0.22 took 16 of the 17 the bow reaches and left nothing to see ride up,
so 0.32; a push along the clod's own way sent the fighter ahead of it to be struck
again, so the push is sideways. The list of raised solids stayed at 32: in 4040
frames of two fighters walking the line nothing within 15 m was left out. Three
tests of the plates alone now ask for bare ground (`scenery::bare`), and the
crossing walk allows the hurt of a clod or a trunk that met the walker on the way.
None of this has been played by the owner.

### 2026-12-26: sideways and back, and two moonwalks

A run or a walk to the side or back is the recorded stride too: the hips turned
toward the way it goes and the chest left facing, or the stride run in reverse.
Measuring them found that every sidestep had drawn the other side's clip, its
planted foot sliding at fourteen metres a second against the ground's nought, and
that turning a run straight round kept the old way's legs until it stopped. Both
mended in `view::play`. How the body moves in the simulation is as it was.

### 2026-12-25: the run and the walk are recordings

The owner, of the run measured from people: *"Looks better from the side, but
from the back is still stiff"*, and *"why not just use its animation?"* From
behind, our feet had each kept its own lane and the hips had hardly tipped. The
forward run and walk are now one stride each of a real person on our skeleton
(`clips::recorded`, `docs/world/look22/running`). A wader holds its hands 6 cm
higher, to stay clear of the new walk's own. The entry below is what it
replaced; its start and stop stand.

### 2026-12-25: the run, its start and its stop, measured from people

The owner: *"Pull references for real people running and match that for
acceleration, steady state, and deceleration."* Measured beside motion capture,
our run landed on a nearly straight leg and never sank, threw the knee through
too early, turned the shoulders twice as far as a person and looked at the
floor. The forward run is now swung by the recordings' joint angles, opened for
seven metres a second. A start leans 27 degrees at most (it was 14) with the
hips 7 cm lower; a stop sits back 25 (it was 9) into bent knees, 13 cm down.
Tried and put back: a lean that lasts as long as a person's (a quarter second
longer), because the body was still tipped a second after it had stopped.
`tests/lean.rs` holds the new figures. The simulation still starts and stops in
three frames; nothing about how it plays has changed.

### 2026-12-23 — animals are there before you are

**Changed** a bred creature was drawn only while it was one of the four awake. Every kind now stands at its home
whether or not it is awake, wakes as it stood, and goes back to rest only at its home or where nobody is looking,
walking there if it has to. At rest it looks toward the way in, so one with eyes sees you come; coming from behind
works until it notices. A climber that runs out of wall falls rather than being on the floor.
**Why** the owner, playing: "I'm still seeing animals kind of pop into existence sometimes".
**Measured** 85 pops over sixteen walks, now none (`tests/no_pops.rs`).
**Verdict** open; not seen in the game. A sleeper that finds all four places taken cannot be struck until one is free: none
was left so within 12 m of a walker on the three ways.

### 2026-12-23 — animals fall when they die

**Changed** a dead creature has a clock (`breed::world::Live::died`, `Monster::died`) and falls by it instead of
standing there: a bred one rolls on to its side away from the fighter, a tall one slower; a wide one's legs give
way under it; a swarm's members drop where they were. It keeps its own colour. The hand-made go from standing to their dead
pose over the length of a stumble. Two carcasses lie on after their records are wanted for the living.
**Why** the owner, playing: "animals dying right now just means they freeze then go brownish. They need to have a
dying animation."
**Cost** 16 bytes of the pool (496 -> 512, its ceiling), for the two carcasses; the clocks are in fields the dead do not use.
**Verdict** open; looked at in the testers' picture only (`cargo run --release -p eye --example fall -- <rows>`), not
in the game. The Look lead draws the real fall over it.

### 2026-12-23 — the Brackenmaw shows what it has lost

**Changed** three stages read off the health it already has, no byte kept (`brackenmaw::worn`): under 75% hurt, under
50% badly hurt, at 35% beaten. The blow that takes it into one staggers it for 50 frames and is said once. Each stage its
body sags (0.15 m on the bad foreleg's step, half that at rest) and its neck heaves more; hurt, on the shore, it
leaves blood every 6 m as it moves. The play tool says so beside whatever it is doing.
**Why** three of the five blind walkers who fought it left within half a minute, because "its hp barely moved".
**Measured** won of forty, hands held to a person's (Champion, Reaver, Elementalist, Blood mage, Dual mage; Novice bare,
spear and jerkin): shore 34, 30, 30, 38, 28; 21, 35 (from 35, 29, 31, 39, 31; 17, 33). Arena 40, 22, 37, 40, 33; 35, 40 (from
39, 18, 35, 39, 32; 32, 37).
**Tried and not kept** its head hanging lower each stage: it came between the flank and a pair of fists, and the bare-handed
Novice went from 100 to 78 of 120 in the arena and 49 to 32 on the shore.
**Verdict** open: nobody has seen it. The blood wants drawing (Look) and the health bar wants the three marks on it (Systems).

### 2026-12-23 — a swarm is struck where it is seen

**Changed** a bred swarm is struck anywhere on the ground its members are spread over, not only at the one
undrawn body at its middle (`breed::world::balls`). One health still, and no number moved. And **a bred
creature in a rush is drawn and struck where the rush has got to**: the record keeps where a move began, up to
twelve metres back, a swarm was drawn there until the move ended, and any creature further than its own length
from it could not be struck at all.
**Why** a blind walker stood among them, was bitten for 31 a time, once from twelve metres off, and nothing they
threw landed.
**Verdict** open. Swarms are easier than they were by as much as they were unfair.

### 2026-12-23 — the Brackenmaw answers a fighter who never stops swinging

**Changed** (1) A flinch leaves it stung, and stung it does not flinch again until a blow of its own has
come out (`FightDecl::braced`); a topple, a broken leg or a burst over its strain still stops it. (2) Every
hand-made creature: a blow on a soft place while it is down no longer counts toward the next topple.
(3) It is hurt, and limps home, under 75% of its health; before, one point off did it. (4) Resting after a
chase it gave up, it stirs for a fighter within 4 m. (5) Its fall has a thud under the growl, and the bred
creatures, which made no sound at all, are heard when struck and when they die. No damage or health moved.
**Why** blind walks: a Blood mage holding one button took it from 6999 to 658 in under a minute and ended
unhurt. It is not only the Blood mage. A script that stands at it, taps the left button and never dodges, eight fights each:

| | killed it in | it was flinching or down | health lost a second, before -> now |
|---|---|---|---|
| Champion | 35 s | 42% -> 27% | 5.0 -> 12.1 |
| Reaver | 29 s | 40% -> 24% | 5.9 -> 12.8 |
| Blood mage | 31 s | 32% -> 25% | 5.3 -> 13.6, all of it drunk back |

A fighter who stands there and lands nothing loses 31 a second. Nearly every blow is over its flinch
threshold and they come quicker than its windups. **It still loses to that script in the same half
minute**; it now costs a Champion or a Reaver about 400 of their 1000 health where it cost 160.
**What is the class's and was left** the Blood mage drinks back all it takes from the blood its own blows
spill, and those are 160% on a creature (`Creature worth`). At 130%: 32 of 40 in the arena and 32 on
the shore, from 39 and 39, but 15 against the Ridgeback from 22. For the owner.
**Measured** scripted hunts won of forty (`fight --hand`), after; then three stiffer settings, none kept:

| shore | Champion | Reaver | Elementalist | Blood mage | Dual mage | Novice, bare | spear and jerkin |
|---|---|---|---|---|---|---|---|
| **as it is** | **35** | **29** | **31** | **39** | **31** | **17** | **33** |
| health 7700 | 28 | 18 | 27 | 37 | 30 | 16 | 28 |
| pounce 75, from 60 | 32 | 24 | 25 | 38 | 29 | 8 | 24 |
| all damage +15% | 29 | 10 | 32 | 34 | 27 | 7 | 24 |

| arena | Champion | Reaver | Elementalist | Blood mage | Dual mage | Novice, bare | spear and jerkin |
|---|---|---|---|---|---|---|---|
| **as it is** | **39** | **18** | **35** | **39** | **32** | **32** | **37** |
| health 7700 | 38 | 13 | 32 | 39 | 26 | 30 | 37 |
| pounce 75, from 60 | 39 | 15 | 33 | 39 | 27 | 31 | 37 |
| all damage +15% | 40 | 12 | 27 | 37 | 26 | 27 | 38 |

**Tried and not kept** letting nothing but a topple stop it while stung (a burst is meant to); poise 1500 and
the left flank at 1.5 (nothing); the Flank Snap thrown at what stands at its left shoulder (its bearing at
0.5), where it is now thrown about once in 180 moves: easier, not harder, because it is a weaker blow than
what it replaced. More health does not touch the fighter who never stops.
**Verdict** open. Six blind walks the same night (`docs/world/playtests/2026-12-23_hunt/`): three of the five who
fought it left because its health did not seem to move, so **health 7700 is withdrawn**. How hard it should be is the owner's.

### 2026-12-23 — the Brackenmaw's pounce lands at its mark, and it is set for the shore

**Changed** (1) A creature's move that carries it to a mark can stop there (`FightDecl::pulls_up`): the
Brackenmaw's pounce brakes so its middle comes to rest no nearer than 3 m short of its mark (a knob,
"leap"), which puts its forepaws on it. (2) The pounce's damage 90 -> 60. Nothing else moved.
**Why** a player meets it on the Underfall's shore, and there the script won almost nothing
([shore-hunt.md](../world/creatures/shore-hunt.md), Engine's). The arena's wall had been cutting its leap
short; on open ground it flew past her, and the second it stands open was spent out of reach.
**Measured** won of forty, hands held to a person's (`fight --species brackenmaw --hand`, `--shore`):

| | Champion | Reaver | Elementalist | Blood mage | Dual mage | Novice, bare | spear and jerkin | spear and mail |
|---|---|---|---|---|---|---|---|---|
| shore, before | 0 | 1 | 23 | 6 | 16 | 0 | 0 | - |
| shore, stops 2 m short, damage 90 | 8 | 18 | 17 | 32 | 26 | 4 | 8 | - |
| **shore, now** | **32** | **29** | **31** | **38** | **32** | **17** | **32** | **32** |
| arena, before | 34 | 17 | 26 | 38 | 28 | 23 | 36 | 9 |
| **arena, now** | **40** | **18** | **35** | **38** | **32** | **32** | **37** | **24** |

On 120 other seeds the shore gives 94, 73, 96, 110, 98 and, for the Novice, 49 bare and 84 in the jerkin.
Over water (`waterfight --keep`, pace 0.55) fleeing still loses 0 of 50; a Champion who keeps their
distance now loses 4 of 10 (0 before) and one who stands and trades wins 10 (8).
**Tried and not kept** slowing it in the shallows, its walk and its turning, down to 0.3 of dry: the
Champion went from 8 of 40 to 10 or 13, so that is not what the shallows cost (with 2 m short and the
damage at 90 the Champion won 8 where a third of the fight is in water, 33 where a twentieth is). A
longer wait between pounces helps too, but makes the fight longer. A longer
recovery (80) helps the Champion (21) and not the Novice (0 bare).
**Verdict** open: set from scripted hunts, played by nobody. The bare-handed Novice on the shore is the
row still well below the rest, and the arena is a little easier than it was.

### 2026-12-23 — the Brackenmaw fights back when it only gave a chase up, and warns a swimmer from the shallows

**Changed** (1) Going home, a blow from somebody within its lost range turns it to fight again, unless it
is beaten: at or under its break-off (35% of its health) it limps on and can be killed, as before.
(2) The long pounce over water (45 frames more of windup, 720 between) goes by its fighter's water as
well as its own. No number moved.
**Why** from nine blind walks (`docs/world/playtests/2026-12-23_creatures/`). (1) A chase that ends takes
the same way home as a beaten creature: one gave up at 91% and let itself be killed from there in fifty
blows. (2) Two swimmers in a row were hit by its first pounce, thrown from the shallows with the land's
30 frames, at half a walk's pace.
**Measured** by test only (`thread.rs`, `maw_swims.rs`): 30 -> 75 frames at a swimmer from the shallows.
**Verdict** open: the win rates in the table below were not run again. Kiting it home is no longer free,
so hunts on the shore are harder than they were.

### 2026-12-23 — the Brackenmaw set again, now that it aims

**Changed** (1) Eight of its damages to 60% of what they were: rake 100 -> 60, second rake 100 -> 60,
shoulder check 78 -> 47, snap 130 -> 78, pounce 150 -> 90, rear-up stomp 140 -> 84, flank snap 95 -> 57,
haunch swing 105 -> 63. Its health (7000) and every time and tell are as they were. (2) In a hunt of its
own, out of its senses' reach of everybody for its memory (480 frames), it goes to where the nearest
fighter is (`nose_out`). On the shore nothing changes: there the same memory ends the chase.
**Why** (1) the three mends of today (the wounded bonus, a struck creature, the pounce) took away the
faults that had been carrying it, and it was far harder than it had been set to be. The aim, provisional
until the owner says otherwise: about the win rates of before. (2) Fights now last long enough to show
an old fault: it lost sight of her and clawed for minutes at the last place it had seen her.
**Measured** hunts won of forty, hands held to a person's (`fight --species brackenmaw --hand`):

| | Champion | Reaver | Elementalist | Blood mage | Dual mage | Novice, bare | Novice, spear and mail |
|---|---|---|---|---|---|---|---|
| before today (the aim) | 36 | 19 | 32 | 33 | 29 | 34 | 38 |
| mended, damage as it was | 14 | 2 | 11 | 27 | 23 | 4 | 0 |
| **set now** | **34** | **17** | **26** | **38** | **28** | **23** | **9** |

A Novice in spear and jerkin wins 36 now. A won Champion fight lasts about four minutes. Over water
(`waterfight --keep`), Engine's three water knobs untouched, it is gentler too: at pace 0.55 a swimmer
who flees loses 0 of 50 (2 before) and one who keeps her distance 0 of 50 (8 before); the Elementalist
and the Dual mage who stand and trade still lose 10 of 10.
**Tried and not kept** 55% and 65% (too soft for the Blood mage, too hard for the Reaver); health alone,
5000 at full damage (26, 11, 22, 23, 36: worse spread); **the pause between moves is not a lever**: at
40 to 100 frames the melee classes win nearly always, in a minute, and the Elementalist nearly never.
**Verdict** open: set from scripted hunts, played by nobody. One number cannot put every class back:
the Blood mage is above the aim, the Elementalist and the Novice below it. The Novice in mail is worst,
and that is the mail (it keeps the next dodge away) as much as the creature; the script drinks no salves.

### 2026-12-23 — a wounded creature comes on; it does not swing at nobody

**Changed** one line of `Monster::appetite`: the "wounded animals commit harder" bonus is now
scaled by how well the target's distance and angle fit the move, as the closing and combo bonuses
beside it are. No knob moved. Every hand-made creature on that brain; the bred ones have their own.
**Why** added unscaled, it put every damaging move over nothing at any range from the first
hundredth of health lost, so a hurt creature stood off and swung at the air. Found by the engine
lead over deep water (`docs/world/water-bodies/keeping-it-off.md`: the Brackenmaw began up to 57 of
101 moves with her over 16 m off). On land the same: at half health with a fighter 25 m away the
Ridgeback, Mireback, Mantis, Sentinel and Brackenmaw all did it, and none does now
(`hunt/tests/wounded_closes.rs`).
**Measured** forty scripted hunts a cell, hands held to a person's (`fight --hand`), won before -> after:

| | Champion | Reaver | Elementalist | Blood mage | Dual mage |
|---|---|---|---|---|---|
| Brackenmaw | 36 -> **14** | 19 -> **2** | 32 -> **11** | 33 -> 27 | 29 -> 23 |
| Ridgeback | 18 -> 13 | 35 -> 36 | 0 -> 0 | 24 -> 21 | 0 -> 0 |
| Mantis | 34 -> 34 | 20 -> 19 | 0 -> 0 | 1 -> 1 | 1 -> 0 |

The Brackenmaw had been carried by the fault: its rear-up, flank snap and haunch swing were most of
what it threw, at nobody; now it rakes, snaps and pounces. **"Aggression when wounded" is not the
lever to ease it**: at 0 it is as hard (Champion 18 of 40, Elementalist 5). Its health and its
damage were set against a creature that wasted half its swings, and have not been set again.
**Fell out of it** the Ridgeback's back kick was mostly thrown at nobody (Bulwark 72 in forty
hunts, none landed; now 6), and is left to whoever goes astern. A Galewing grounded for good can be
seen to hop twelve metres up the plateau from its foot: always its rule, never met by the test.
**Verdict** open: right by the rule, not yet played. The Brackenmaw was set again the same day: the
entry above.

### 2026-11-08 — the Dual mage's third play: Q and E on the press, a hop that carries, a way out

**Changed** Everything in [kits/dual-mage.md](kits/dual-mage.md) §"The third play". `Q` and `E`
dash her out on the press (`Q and E, she dashes out on the press at` 18 m/s, rising 6), from the
floor and the air, and the strike comes down where she stood once its startup is spent: Judgement
14/5/14 and 200, the Abyss 12/8/12 and 8 a tick, no hang, repeat lockout 100%. Measured on a dummy
a metre off: the Abyss 180, Judgement 206, the pair 459, against 19 an auto and 80 an
annihilation; she is 4-5 m clear as it lands and free at 34 and 43 frames. The hop after an auto
is a push (`auto, hop speed` 12, from a 22 m/s haul that stopped her dead), kept by the air. The
annihilation is never grand and costs nothing; it throws her back from the way she faces (or the
way she holds), 18 along and 9 up (from 10 and 20), and off a mount. The storm leaps at 24 (from
14; it was 45) and is drawn as a flip (`view::interp::roll_of`, the last 16 frames of the leap).
She slips past bodies in any move of her own or while untouchable, and slides along a creature's
flank on her feet rather than stopping. `E` counts while held for her; `Q` on a creature's back is
`keyed_q` for everybody. Her own wings are hidden with the camera in her back.
**Why** The owner, from a twenty-minute replay against the Ridgeback: "q and e don't do anything
even at full charge"; "holding lclick sometimes does nothing"; the storm "slow and clunky ... I
need the animation to convey flipping through the air nimbly"; "the momentum you get from the auto
... you end up at a total standstill, especially in the air"; "I need to be able to use q and e in
the air"; the explosion "needs to be a disengage move ... right now I can just hop on the
ridgeback's back and spam it"; "q and e don't feel like they give her mobility at all, and the
damage isn't even close to worth it"; "I keep getting stuck in the ridgeback"; "performance is
much worse on this thread".
**What the replay said** (`hunt --bin replay`, a frame trace): the bars did fill -- from the
Flurry dash and the annihilation mostly -- but 164 annihilations, every one at full bars the
grand one, spent both each time. `Q` aboard the Ridgeback threw slot two, which for her is
Judgement on the *light* bar, so `Q` with a full dark bar did nothing there. `E` was read on its
press only, so a press in a recovery or a stagger was lost. The left holds that "did nothing" were
the other click pressed within the hold's ten frames: the chord, an annihilation.
**Performance** Her simulation is not it: 18 µs a frame against the Ridgeback, no allocation. Her
six blended, double-sided wings were never hidden with the camera pressed into her back, and on a
software rasteriser filled the screen 2.7 times, the transparent pass as dear as the opaque one.
They go now at `InsideOwnHead` 0.15 and cast no shadow. The Riverside's frames (~0.2 ms, to 0.9)
are the critter pack and the land's relief, any class: not touched here.
**On the way** Two valley frame tests: the Pair kept a stale perch word when it had no perch,
which the frame shift (rightly) does not move -- cleared now -- and writes its points rounded in
its den's frame. A test that assumed every class stays in the Bank for three seconds now asks
whether the moved world came back to where the unmoved one is. B3 is back to its quarter.
**Not yet** The flip is the renderer's turn over a clip borrowed from Phase; nobody has looked at
it in motion. Ascension is still dormant.

### 2026-11-06 — the Dual mage's second play: the storm leaps, the chain yanks, the bars are energy

**Changed** Everything in [kits/dual-mage.md](kits/dual-mage.md) §"The second play": the storm
leaps in (an arc on the floor, straight toward the crosshair in the air, 14 m/s) and carries
through rather than dashing back; the chain ride aims at the crosshair, not the floor; the chain
lasts 10 active frames and stays out 60 on whoever it bound, a second tap the yank; the strikes
start 2 m behind her and she hops as they pass, her clip a goad and a sway; the bars are energy
(nothing reads them, 20 a hit, the big holds a third, a major a full bar), the burn back past a
third apart; `Q` and `E` at her feet with a lunge out, weaker and longer.
**Why** The owner, after playing: the lightning "over-tuned on the mobility ... a jump and maybe a
flip in, then back out, and it needs to be slower"; "in the air it go a fixed distance toward
where the cursor is pointing"; "carry through by default, not dash back"; middle click "forces me
to the ground when I want to use it to go upwards or laterally in the air"; "tap then tap again
while the chain is still out should yank"; the autos "still read like the 'kalista' version";
the bars "hard to build up ... it feels bad to cash in"; "maybe 5 autos to max bars"; `Q`/`E`
"dash-moves ... she has to get close"; "lightning and lance should each consume a full third of
the bar"; "we keep the health burn if she's ever more than 1/3 out of balance".
**On the way** A reach of nought on the floor aim ran to the first terrain however far (55 m in
a test): `aim::grounded_path` now reads it as her own feet. Six knobs went in mid-list at first
and shifted every knob after them by six, the Blood mage's included; moved to the end, and the
Blood mage's values checked against main. A held click she could not pay for first threw
nothing at all; the hold now opens whatever her bar, and asks when it is full -- so the chord
still works. A feel rule (`a_move_never_snaps_you_to_its_speed`) now excuses a haul as driving
the body, since the hop is inside the strike. The flip in the storm's leap is not drawn yet.
**Verdict** open -- unplayed.

### 2026-11-04 — the Dual mage's bars build to her finishers; strikes prime the holds

**Changed** A bar fills on a landed hit (6), never on a press; the lance spends 20 of her light;
the majors spend theirs as before. Then the same day, from the owner: the storm spends 20 of
her dark the same way, and neither big hold fills anything on a hit. No calm, hill, drift or burn. Only the majors read a bar --
everything else hits at ×1. Both bars full makes the next annihilation the **grand** one (2× as
wide, 3.5× the worth: 280 at its base, both bars spent); Ascension no longer starts on its own.
A landed strike **primes** the next hold for 40 frames: thrown then, its wind-up is a quarter
(the lance 20 → 5 frames). The strikes 17 → 19.
**Why** The owner, after playing: "B and D together" (strikes as the way into the holds; the
lance with a price), and the bars "feel like a chore rather than a part of the class. You're more
effective by spamming balanced abilities at the ground until you nearly ascend then using your
regular abilities" -- "building up to some grand finisher. No longer costing her health ... you
fight to a big moment, not to always manage your bars, and building both gives you a bigger
annihilation."
**Numbers** B1 fell to 0.94 bars at 17 (it had a top-of-the-curve Ascension at the end, and every
move scaled): the strikes went to 19. B4 restated -- alternating strikes landing on a body fill
both bars in ten to twenty seconds. The grand annihilation's own hit puts a step back on each
bar: the first step of the next climb, left as it is. B2, B6, B7 and B8 measured the hill and the
burn and went with them. Pins re-pinned for her.
**Verdict** open -- unplayed. To feel for: whether 10-20 s of landing is the right distance to the
big moment; whether the grand annihilation reads as the moment; whether the storm should spend
dark as the lance spends light (it does not yet).

### 2026-11-04 — the Dual mage, after the first play: the storm dashes, and more damage

**Changed** **The storm** is a dash: hold left and she dashes to the crosshair's spot (10 m at
most, 45 m/s, untouchable on the way), the lightning comes down there as she arrives -- 48 on
the nearest body and on along the chain -- and she dashes out of it, back where she started or
6 m the way she holds. 8/2/10 frames. The storm that hunted her (a point following a beat
behind, a bolt every 9 frames) is gone, and its three knobs with it. **Damage**: the
annihilation 45 → 80; the Abyss 5 → 7 a tick and its collapse 24 → 45; Judgement 121 → 132 and
its field 4 → 6 a tick. Tried first: Judgement 140, the Abyss 8 and 60 -- a full-bar Judgement
took 261 of 1000 against B3's quarter, and the majors in turn 1.61 bars against B9's 1.5.
**Why** The owner, after a 7½-minute run (`versus-champion-27702f-a15e.replay`): the lance
"reads as just a stronger and higher range auto with more mobility"; the lightning was "hard
to hit and feels low reward" -- "the mage dashes towards the crosshairs, then gets a dash
elsewhere (default back to their original position) based on what direction they're holding.
That gives the lightning an effective range and keeps with the 'dodging hits aimed at her'
theme"; the explosions and `Q`/`E` work "but both are pretty weak damage wise"; and damage on a
Ridgeback "quite tough to rack up". Read against the run, attributing every point of damage to
a creature to her blow or her newest effect: 4,436 in about 316 s near one, ~14 a second.
Storm bolts 1,548 (65 storms), lance 1,185 (75 lances, ~16 each: half missed), dark strikes 655
(61), the chain ride 419, the Abyss 193, Judgement 178, light strikes 109 (25), annihilation 45
(7). Her lower bar averaged 24 of 100 (power ×0.79 of a possible ×1.4); 160 s at 4-9 m from the
creature, 29 s inside 4 m.
**Found on the way, fixed the next day (2026-11-05)** `tests/valley.rs`
(`a_change_of_frame_changes_nothing_in_a_hunt`) failed since her first rebuild, on nothing of
hers. Three things, each a frame the world was framed in leaking into the fight: **the hunt's
objectives** were placed at the sites of whichever arena the world was framed in, so framed
elsewhere the Last Valley's wall vanished from the terrain and the crosshair's ray went through
it (`objective::standing` and `objective::step` read the hunt's `Den` now, and move its sites by
its offset); **the Veilstalker's `FIRE_AT`** kept the last fire's point after there was none,
and nothing moved it (cleared with `FIRE_NEAR`); and **the test framed a fight 337 m from the
other place's origin**, past a centimetre's sixteen bits, which no frame in play is -- it now
frames the place nearest the fight, holds rounds where nothing could, and asserts most rounds
are framed elsewhere. Every position she added (`storm_at`, `strike_at`) is in `shift`.
**Verdict** open -- the lance-or-strikes question is the owner's, next.

### 2026-11-04 — the Dual mage's magic is aimed at her

**Changed** Her kit, from the owner's direction ([exploration/0037](exploration/0037_dual_mage_the_razor_edge.md)):
every strike comes from behind her, through where she stands, at the crosshair's point, and
she dodges it onto them. A sixth line of effect replaces Overhead: `aim::Kind::Behind`, 2.5 m
behind her middle, 0.8 m up and 0.7 m over the shoulder of its force (light right, dark left).
Dead behind, the first screenshot had the sun-disk between her camera and her, over the
crosshair; from the shoulder the lance passes beside her and the target stays in view. **Both clicks at once is annihilation** -- a 3.5 m burst at her
feet, 45, worth her lower bar, that never touches her -- and **the spring** out of it, up 20
m/s and 10 along the held direction, each spring in an airtime ×0.6 of the last, a landed hit
giving one back, landing giving all back. Left held is **the storm** (72 frames, a bolt every 9
on a point closing 0.12 of the way to her a frame, 12 a bolt, chaining 4 m); right held is **the
lance** from behind her, and a lunge clear (14 m/s the held way or back, 9 up); middle tapped is
**the chain** (12 m from behind, 18, binds with the Grasp's root), held the chain ride (the
Flurry dash, kept). **Movement off the bars**: no blink, no second jump, no slow fall, no float,
no wing beats; the hop's lift is 0.3 m at every bar. Gone from her buttons: Phase, Binary, the
Shadowstep, the takeoffs, the Devour and the Smite, and the curse and purge on her clicks.
**Ascension** is a wave rising 25 a second that each move she throws pushes back 20; past 50 the
beings strike at her unbidden every 40 frames (20 at the top), landing 24 frames after they are
marked, 60 to her if she is still there, never past one health; no drain, no refund, no
stagger. The autos 14 → 17.
**Why** The owner: the kit was "disjointed", the aerial play "a jumble of mechanics"; "movement
should be the mage herself ... and power should be behind the bars"; no teleporting; "her magic
is intended for her, she survives by dodging out of the way, which is why the class never stops
moving"; L and R "cancel and explode" when pressed together; unbidden strikes "as a punishment
for not keeping up with the venting during ascension".
**Numbers, and why they moved** The autos 14 → 17: with the curse's ticks gone, alternating for
half a round dealt 0.89 bars against B1's floor of one (1.08 at 17). B2 restated to one to two
bars (it was one and a quarter, which the curse's ticks made). The four reworked moves first
had their mobility at 100% so she could move through them; `feel.rs` holds that a committed move
hinders more than the poke, and they are back at 25-30%: the spring and the lunge set her
velocity outright, so it does not slow them. The annihilation's burst was first at her waist:
a burst reaches as a column standing on its point, so it passed over a knee-high gnat
(`tests/critters.rs`); it is at her feet. The lance's lunge looked like nothing in a first test
-- it was the eight frames of impact freeze on the hit, not the lunge.
**Instruments** The movement search's buttons gained the chord (`search::BUTTONS[7]`), and
her envelope lines were re-recorded (`--class Dual_mage`). `envelope::Extra::SecondJump` --
what the Hanging Stones, the Crown and the High Line measure as "the Dual mage's second jump"
-- is the spring now, and every tool hop is still reached. The Ridgeback pin and the bot's scripted hunt (`hunt/tests/pin.rs`) re-pinned for her
alone.
**Not done** `Q` and `E` are as they were: the owner will make them persistent ("buffs or
debuffs or interactions with the rest of the kit") later. Her moves still play the old clips.
The default escape for the tap is a spot dodge (she stays, unless a direction is held); a
hand-timed dodge for a bonus is not built.
**Verdict** open -- unplayed. To feel for: whether the spring is the "bringer" of the aerial
feeling or one more button; whether 20 m/s is big and sudden enough; whether the storm a beat
behind her reads as being hunted; whether the unbidden strikes' warning (rings closing on the
floor) is enough to leave on; whether the strike from behind reads from the other seat.

### 2026-11-04 — wall slides bleed, wall jumps climb

The owner: "The wall slides preserve all lateral momentum, which isn't right.
Changing direction during a wall slide just flips the sign of your lateral
momentum ... if you wall slide around a round object, you will keep
accelerating laterally ... wall jumps are really bad feeling. They barely get
off the wall ... something more like a Mario Odyssey wall jump."

**Changed**
- **The slide bleeds its run.** `Wall slide, keeps of its speed along, a
  frame` 0.99 → 0.94, and it now pulls toward what the stick asks rather than
  only to nothing: let go or into the wall, a run onto a wall is a third of
  itself in a third of a second; along it, it settles at the steer (5 m/s).
- **Turning round on a wall is gradual.** `Wall slide, steering arrives per
  frame` 0.2 → 0.05, and -- the actual cause of the flip -- the air steering
  no longer acts on a slide's speed along the wall. It ran ahead of the slide
  at full strength (about 1.6 m/s a frame), so the stick the other way
  reversed a run in three frames. The slide keeps its own run
  (`Player::slide_run`) and a frame's reading of the velocity may lose speed
  against it but never gain it.
- **Round a column the slide no longer speeds up.** Two causes, both fixed.
  The collision's face direction for a round or turned solid was read back
  off the push, a millimetre or two long, and at 16.16 came out up to a fifth
  longer than one (`SidePush::normal` now carries it, from the offset from the
  axis); and the push into the wall that holds a body on it is, on a curve, a
  little along the next frame's face, which the run-never-gains rule now
  refuses.
- **Wall jumps.** `Wall jump, rise` 0.6 → 0.9 of the takeoff (about 1.1 m →
  2.5 m on the Champion, a little over half his full held jump); `Wall jump,
  pushed off at` 7 → 9 m/s; **no falloff** (`Wall jump, each one after` 0.7
  is gone -- its slot is the next knob); and **`Wall jump, stick into the wall
  not heard for` 14 frames** (new): the part of the air steering pointing back
  into the wall just kicked off is dropped, since the player is still holding
  into it from the slide. So two facing walls are a ladder: every mover is
  six metres up a three-metre flue within six kicks (`tests/wall_jump.rs`);
  until now the falloff held a flue to about a jump's height. One wall alone
  is still not climbed: the same-wall drop (1 m) is unchanged.

**What it moved**
- **A gully is now climbed if you kick on every touch.** The test pilot
  (`tests/pilot`, `kick_across`) used to press on every touch; that now goes
  up and over a gully's walls. It tries that first and then what a person
  learns: let the slide bring you back to the takeoff's height before the next
  kick. Every mover crosses the Hanging Stones' gullies that way.
- **The bench's turn-around a metre higher (7.5 m) is no longer past the
  Champion and the Blood mage** (`tests/spire.rs`): no longer pinned.
- One envelope line (Champion, lab lane 8) crosses 3 cm less than its
  fixture claimed, 69.58 m for 69.61; the claim is moved to what it does.

**Verdict** open -- unplayed. To feel for: whether 0.94 bleeds too fast for a
gully run (the kick's carry along the stick, 6 m/s, is what keeps forward
speed now); whether 14 frames of lock reads as the push carrying you or as
the stick going dead; whether the gully walls (12 m over the takeoff) now
want to be climbed to a top that leads nowhere.

### 2026-11-03 — the Elementalist off the ledge: tilt, columns, lips and falls

**Changed**
- **Air steering has a floor: `Steering, the walk keys reach at least` 1.7
  m/s** (new) -- the Shadow Reaver's own steering, so the class that steers
  best is untouched. The walk keys in the air carry a body to at least that speed
  along the way it holds, whatever its class's own steering (Elementalist 1,
  Bulwark 0.9, Champion 1.2, Blood mage 1.3, Dual mage 1.4, Shadow Reaver
  1.7). How fast they get there -- the air acceleration times the class's
  steering -- is unchanged. Tried first, and reverted the same day: every
  class's steering 2.5x. It let the Shadow Reaver, the Elementalist and the
  Dual mage make the turn-arounds of the Heights and the Spire without their
  walls (`tests/heights.rs`, `tests/spire.rs`), and walk out of the Cliffs
  over its rim (`tests/rim.rs`). With the air acceleration cut to 14/2.5 to
  keep the rate of a turn, the Reaver and the Dual mage still made them: it is
  the top speed back, not the turn, that the courses are sized against. A
  floor of 2.5 still let the Reaver and the Dual mage make those turns, and a
  floor of 2 let a body walk out of the Cliffs (`tests/rim.rs`); 1.7 is the
  most the levels as built allow. More than that is a change to the courses
  as well as to the air.
- **The Updraft in the air pushes once, by its tilt.** `Updraft, steered by her
  walk` (40 m/s²) and `Updraft, steered up to` (14 m/s while the column blew)
  became `Updraft, the tilt is read over` (6 frames) and `Updraft, in the air,
  pushed along her walk up to` (12 m/s), with a new `Updraft, the tilt is read
  from before the press` (6 frames). The tilt is the best average of the walk
  keys over any 6-frame run from 6 frames before the press to the frame the
  column comes out (`state::updraft_tilt`); the push is that share of 12 m/s.
- **Valley updrafts hold a body**: `Updraft, bleeds a body's flat speed` 3 a
  second and `Updraft, draws a body to its middle` 6 m/s² at the rim, less
  nearer in. Sized so a body flown into a 1.5 m column at 4 m/s stops inside
  it, and every class still walks out at its full air speed (the walk keys add
  14 m/s² times the class's steering, which beats the drag and the pull at the
  rim for all six).
- **Anything that lifts a body in the air calls off a slam in its startup**
  (Landfall, the Plunge, the Descent, Meteor, Shockwave, the Bulwark's air
  Slam): a valley updraft, an Updraft's column, a Thermal.
- **The Thermal no longer zeroes the fall's start**, which made her immune to
  fall damage until she next stood on something.
- **Coming down on a lip lands on it** (`arena::resolve_among`): feet that were
  at or above a box's top a frame ago are put on it, however little of the
  body is over it.
- **A ledge is caught in a move's recovery**, and the catch ends the recovery.
- **Aiming**: the Elementalist's structures are off every aiming ray, attacks
  included (`docs/design/aiming.md`).
- **A jump is a press, not a hold**: `Jump, a press before landing still
  jumps for` 6 frames (new). The ground jump, and the leap off a creature's
  back, need space pressed within the last 6 frames (`state::jump_pressed`);
  held down through a landing, space no longer throws her straight back off.
  Before this the jump was level-triggered on purpose, so a held space hopped
  again on landing. **Kept for a footing carrying her up**: a held space still
  jumps off a stone erupting under her or a lift on its way up, because that is
  the structure jump -- the double (`tests/stones.rs`, the game's rehearsal)
  is space held as the stones come up under her.

**Why** From play, three replays on the Great Wood and the Glacier, and a fourth note: landing on a small platform with space
still held from the jump that got her there threw her straight off it again,
in whatever direction the keys said. Popped
straight up by an earth jump at 40 m/s she drifted at most 1 m/s holding a key
for the whole flight; now 1.7. The air Updraft's push was every frame the key stayed down
after a 14-frame wind-up, so it overshot or undershot by however long the key
happened to be held. A Thermal at 23 m cost 1 point landing; a plain Updraft
from 21 m cost 527. Of the falls past an edge near enough to touch it, most
had the body against the box with its top between her feet and her chest and
fell off the side: a fall moves a quarter of a metre a frame, and the push out
of the box took whichever way was shallower, so anything less than that over
the top went off the side.

**Verdict** open -- to be played.

### 2026-10-22 — the dodge is a fifth longer and a fifth further, for the dive roll

**Changed**
- `Dodge length` 22→26 frames and `Dodge invulnerability` 10→12, the same share
  of it free.
- `Dodge speed` 17→19.2 m/s, `Dodge decay` unchanged at 0.93: what a dodge covers
  (`dual::dodge_travel`) 3.23→3.88 m, a fifth further. The Dual mage's blink lands
  where a dodge would end, so it goes a fifth further too.
- New knobs, so nothing else moved with it: `Dash to the shadow, lasts at most`
  22 frames (the Reaver's dash had borrowed the dodge's length, which is its reach)
  and `Swim, the pop out lasts` 11 (the Blood mage's pop out of her ground had
  borrowed half of it).
- `feel.rs` `every_class_has_a_move_that_carries_the_body`: the Blood mage's blink
  to an 8 m pool is measured against what a dodge really covers (3.88 m) rather
  than speed times length (8.3 m), a bound a decaying dodge never reaches and the
  longer dodge pushed past the pool.

**Why** From play, on the dive roll drawn the same day: "the animation needs to be a
little slower ... make it go about 20% further and the animation play about 20%
slower", with explicit permission to change frame data. The roll's own timing in
`view::dodge` moved with it, a fifth later throughout.

**Verdict** open.

### 2026-10-18 — the Elementalist's QoL pass, from play

**Changed**
- **Fire pillar** 1.5x every size knob (base radius 1.1→1.65 new, 2.6→3.9
  grown; base height 0.9→1.35; column radius 0.8→1.2, 1.2→1.8; height 2.5→3.75,
  6→9; the move's own radius 2→3) and its life 180→360 frames. `Strike, worth`
  1→0.5, so the Strike -- the pillar's whole burn as one hit -- is worth what it
  was rather than doubling with the burn.
- **Lit shot, damage bonus** 50%→100%, and a lit Gale is drawn in fire now (it
  was drawn as air whatever it carried).
- **Air ball, shrinks by** 0.7→0.28 m/s (2.5x the life on open floor; about 2x
  in the proving ground, where its edge knocks size off it). `Air ball, steered
  by her walk` became `Air ball, turns while she rides`, 0.35 turns a second.
- **Updraft from the floor, lift** 21.5→26.3 m/s and the move's `self_lift`
  14→17.15 (the air one): height goes with the square, so 1.5x as high,
  measured 6.3→9.5 m. New: `Updraft, steered by her walk` 40 m/s² up to
  `Updraft, steered up to` 14 m/s while her column blows.
- New knobs: `Wind on fire` (a burning Air ball 40 a tick, a burning draft 90
  once a body), and Fissure's surge (`speed` 16 m/s, `damage at a full hold`
  +1.5x, `knockback at a full hold` +1x, `throws up at` 6 m/s).

**Why** The person's list from play: fire on a stone lit it only on the frame a
pillar was cast; two stones one behind the other made both pushes useless;
Fissure wanted to come up while it slid and to carry bodies, her own
included, as a one-move combo that grows with the hold; wind through fire did
not read as fire and the Air ball hurt nobody; the ball was too short and the
sideways-walk steering walked her out of it; the earth jump half off a stone
raised a new one; the Updraft takeoff wanted height and a direction.

**Verdict** Unplayed. `tests/elementalist_qol.rs` holds each as a property.

### 2026-10-14 — the cascade spills pools, and stains and vines grow like roots
**Changed** The Crimson cascade is pools, not rings: the impact spills 6 pools of her spent
grey, each erupts 50 frames later and spills 2 more at 0.6 of it, 2.75 m further, for 4
generations while a pool holds 12; every pool it spills goes for her nearest stain within 10 m.
The held spike's spikes land on her stains in its ring first. A lit stain cannot be walked up.
Stains are drawn as a spill with crooked roots, the Black vines as a barbed tangle.
**Why** The owner's notes: the full charge should spill pools from grey and detonate them, the
chain on a bleeding foe failed because a bleed's stains are too small to reach one another, and
pools read as geometric. The effect pool is 128 now, so a cascade can be real pools.
**Verdict** open — unplayed. Watch the bleed trail: a stain of the bleed's size drains in about
a second, so the cascade reaches only what is still on the floor.

### 2026-10-14 — a clip per move, across the roster
**Changed** Thirty-eight new clips, so no move borrows another's animation: the Blood mage's
nine (and her five old ones refitted to the moves now on their rows), the Shadow Reaver's
seven, the Elementalist's seven (her air row, the Air ball, Fire carpet, Fire fountain and
Earth jump), the Champion's six full charges, the Dual mage's five and the Bulwark's four
(`view::play::move_clip`, the contract in `view::clips`).
**Why** The owner asked for new animations across the board; every class had moves played on
the nearest clip it had, logged here as the next step.
**Known** A held field (the Hemoplague, the Carpet, the Air ball) shows its clip's first frame
for the whole hold and cuts to the recovery on release; the Black spike's tier hold shows
`ready`. The Bulwark's shield is not drawn on the preview sheets, so which way it faces in his
new clips is judged in the game, not on paper.
**Verdict** open — unplayed.

### 2026-10-13 — the Blood mage, revised from play
**Changed** Grey holds 120 frames then fades at 60/s (was 3/s, no hold). Finishers at any time,
spending all grey and the Well: row damage + 0.5 per point. Black spike one to seven spikes on a
ring up to 4 m. Chained eruptions wait 3 frames. Thralls seek 30 m (was 6), Command acts on its
first frame (startup 1). Teleport to a stain 12 m (was 22); the dodge's blink and thrown glob
removed. Hemoplague held grows 1.5 to 6 m and slows to 0.6. Carpet on the right click, damage 5 a
tick, lets go as one stain. Golem: health from what it fused, half of each punch off itself.
**Why** The owner's notes on the first build: thralls too passive and deaf to her clicks, the
Carpet's stains scattered, grey that never ran out so never had to be spent, finishers that
needed a Well that was hard to fill and were weak when they came, a dodge that crossed the map.
**Tried and reverted** A chain delay of 5 frames: a runner outran the chain along his own
bleed trail (`tests/haemorrhage.rs`); 3 keeps the catch and still reads as a chain.
**Verdict** open — unplayed.

### 2026-10-13 — the Blood mage: thralls and the Well
**Changed** The blaster's kit (0015) replaced by 0016's: the Transfusion, the sweep, Tides,
Reaper's chain, Reaper's leap and Frenzy are gone; the Haemorrhage is the left click tapped
everywhere, the Carpet of blood the left click held, Command and the Summon the right click,
the Rising reap space + right, Coagulate `Q`; a full Well (400) turns each click's longest hold
into the Thorn garden, Exsanguinate or the Blood golem. Every cost lands as a stain where it was
aimed; eruptions spill nothing; overflow from a drink fills the Well. Thralls: 7 m/s, seek 6 m
round where they were sent, a bite every 30 frames spending 30% of the thrall (at least 10) as
the blow and the stain, one blow kills. Carpet: 1.5 m growing to 6 m over 90 frames, 12 a tick
every 30 frames, slow to 0.5, 1% of red every 8 frames, breaks into 5 stains. Thorn garden root
1.5 m plus 1.5 m per full stain (raised from the first guess of 0.2, which made a root no wider
than a body).
**Why** The owner's verdict on the blaster: the stains and the detonation chain are the class,
but every eruption left a stain so the spot grew stronger the more she hit it, the start cost
most of her bar, the scythe and the hook were never worth it, Frenzy got her trampled, and the
moves did not combine. Thralls whose bites spend themselves are a summon that cannot snowball:
what they deal is exactly the blood they turn into, and it is on the floor for her to fetch.
**Verdict** open — unplayed. Watch first: whether the thralls' bite (30% every half second)
makes a summon of six last long enough to matter, and whether the Carpet's 1% every 8 frames
is a price or a rounding error.

### 2026-09-10 — opening numbers
**Changed** everything, from nothing. First playable values.
**Why** They needed to be *something* to be judged. Chosen so the relationships
in `tests/feel.rs` hold, not because any individual number is believed.
**Verdict** open — awaiting first real match.

### 2026-09-10 — baked animation, first pass
**Changed** Added an offline animation factory (`crates/anim`) and a baked
clip table for poke, overhead, guard-in, roll and recoil. Toggle with **F2**;
`BAKED_ANIM=0` starts with the old procedural poses.
**Why** Hand-keyed poses read as a slideshow. The parts that make motion look
alive — the arm trailing the shoulder, the overshoot at the end of a swing —
are exactly the parts that are miserable to key by hand, and easy for a
spring-damper to generate. Baking offline keeps `pose = f(state)`, so none of
this touches rollback.
**Verdict** kept. Reads clearly better than the procedural poses on the poke
and the overhead. Roll and recoil are adequate, not good.

### 2026-09-10 — "heavy" was making moves invisible
**Changed** `Looseness` presets no longer take a spring frequency. Each part is
now described by **lag in frames** and **ring**, and the frequency is derived.
HEAVY went from roughly six frames of lag on the torso to 2.4.
**Why** The first pass expressed weight as a low spring frequency. A spring
chasing a moving target settles into a lag of about `2·ring/frequency`, so a
low frequency does not mean *heavy*, it means *late*. The Bulwark's slam had a
14-frame startup and its silhouette had barely moved by frame 5 — the opponent
was supposed to be reading that windup and deciding whether to block, and there
was nothing on screen to read.
**Verdict** kept, and this is the useful lesson: weight should read as
follow-through and settle, never as delay. A heavy part still has to *arrive on
time*, it just carries past the mark and takes longer to stop wobbling. Pinned
by `the_lag_knob_means_what_it_says` and `heavy_parts_arrive_late_but_not_absent`.

### 2026-09-10 — the demo replay was not frame-exact
**Changed** Scripted and dummy inputs are now sampled once per simulation tick
instead of once per rendered frame.
**Why** One rendered frame can cover several simulation ticks. Reusing a single
input sample across all of them smeared the demo script's four-frame presses
into whatever the frame rate happened to be, so two runs of the same script
diverged. Two screenshots of "the same moment" were two different moments.
**Verdict** kept. `SHOT_FRAME=N` now stops the simulation on an exact frame and
the frame number is drawn next to the score, so a capture says which moment it
caught. Comparisons across a long, fragmented experiment are only worth
anything if they are reproducible.

### 2026-09-11 — the camera became the aim
**Changed** Deleted the auto-framing camera. Third-person, behind the fighter, mouse-look,
and the player owns it. Movement is camera-relative — `W` is away from the camera, not along
a world axis — and attacks go where the camera points.
**Why** The old rig framed both fighters in profile and swung on its own. It was explicitly
a *consequence* of a control scheme in which nothing needed mouse-look, and aimed attacks
break that premise. It was also 1v1-only: framing "both fighters" means nothing in coop.
**Verdict** kept. Not judged in a real match yet; the open questions below are the ones a
match has to answer.

### 2026-09-11 — a centred camera hides your opponent
**Changed** The eye sits about a metre to one side. The aim point does not move with it.
**Why** First pass put the camera directly behind the fighter. At melee range — which is
most of this game — your own body sits exactly between the camera and the person you are
fighting. Raising the camera does not fix it: a body is wider than a sightline. This is
why over-the-shoulder cameras exist.
**Verdict** kept. Worth noting the shape of the fix: the *eye* moved and the aim point
stayed on the look axis, so the crosshair is still straight ahead of the fighter and
nothing was traded away for the visibility. The test had to be rewritten to assert the aim
point rather than the camera's own axis — the old test only passed because the two used to
coincide.

### 2026-09-11 — facing locks when a move starts
**Changed** During startup, active and recovery frames, the mouse moves the camera but not
the fighter. Guard turns at a limited rate rather than snapping.
**Why** With facing tied to the mouse, an uncommitted facing means dragging a live hitbox
around during its active frames — every whiff becomes rescuable by turning after the fact,
and whiff punishment is most of the game. The guard case is the same argument: an arc you
can flip instantly is a bubble with extra steps.
**Verdict** kept, and this is the one most likely to need tuning. Whether a locked facing
feels *committed* or just *unresponsive* is exactly the sort of thing that cannot be
reasoned out. The guard turn rate in particular is a single number pulled out of the air.

### 2026-09-11 — the arena was too dark to read from the new angle
**Changed** Added an unshadowed fill light from the opposite side, roughly doubled ambient,
lightened the stone.
**Why** Not a taste change. The old camera looked down into the arena from outside it; this
one looks along the floor at the *inside* faces of the walls, which the key light never
reaches. They rendered as flat black and the fight appeared to happen in front of a void.
**Verdict** kept, but this is a stopgap — the lighting was built for a camera that no longer
exists and deserves a proper pass.

### 2026-09-11 — sensitivity, and a crosshair that does not lie
**Changed** Mouse sensitivity is adjustable in-game on `-` / `=`, shown on screen, and saved
to `~/.config/arena/settings.conf`. Added a crosshair.
**Why** Sensitivity was one hardcoded number, which does not survive two people sharing a
keyboard. The steps are multiplicative because sensitivity is felt as a ratio: 0.5 to 0.6 is
a large change and 5.0 to 5.1 is not one you can feel.
**Verdict** kept. The interesting half is the crosshair. The obvious build is a cross painted
at screen centre — but facing locks when a move starts and lags while guarding, so for a real
fraction of every match the camera points somewhere the attack will not go. A centred reticle
would be confidently wrong exactly when it matters. So it is projected from where the fighter
is actually pointed: still in the middle while facing tracks aim, sliding off when it does
not, dimmed while committed. Whether the slide reads as *information* or as *the crosshair
being broken* is a question for a real match.

### 2026-09-11 — the pole under the camera
**Changed** Looking up now lowers the camera to the ground and lets it ride along at full
distance, instead of hauling it in toward the fighter's head at a fixed height.
**Why** Reported as "it feels like there's a five foot pole under the camera", which was an
exact description of the bug. The floor clamp compared the camera arm against the ground
*without counting the eye lift*, so it fired about three metres early — a ten-degree glance
upward already triggered it — and it resolved the imaginary collision by shortening the arm.
The eye height was therefore pinned at exactly `floor + lift` while the camera slid in toward
the head. A pole, with the camera on it.
**Verdict** kept. The general lesson is the one worth keeping: **how you refuse an illegal
camera position is itself a feel decision.** Shortening the arm and clamping the height both
keep the camera above the floor, and they feel nothing alike. At a 23-degree look up the
camera now stays at 92% of its distance instead of 36%.

Two things fell out of it. Fixing the clamp let the camera reach far enough back to discover
that the shoulder offset was being applied *after* the occlusion check — so the camera could
be slid sideways into a platform that had just been cleared. That had been wrong since the
shoulder was added and was only hidden by the broken clamp keeping the arm too short to
reach anything. And at full pitch the camera now sits on the ground close behind the fighter,
who fills a good deal of the frame; whether the 57-degree pitch limit is too generous is a
question for a match.

### 2026-09-11 — it felt cramped
**Changed** Vertical field of view 45° → 58°, camera distance 6.2 m → 7.0 m. Both are now
settings, on `F3`/`F4` and `F5`/`F6`, saved like sensitivity.
**Why** Reported as cramped. The field of view was Bevy's default 45°, which is a portrait
lens pointed at an arena you are supposed to be moving around inside — it had never been set
deliberately at all.
**Verdict** kept. Worth recording what the first attempt got wrong: 62° at 7.6 m opened it up
so far that all four walls were in frame and the fighters read as small. Both knobs shrink the
subject, so they multiply rather than add, and reaching for both at full strength overshoots.
The pair that landed gives roughly two thirds the subject size of before, not half.

The more useful outcome is that this is the third camera-feel pass in a row, so field of view
and distance became settings rather than constants. They are the first numbers anyone reaches
for when a camera feels wrong, and a value you have to rebuild to try is a value that gets
tried once. Candidate framings can now be rendered straight from the settings file without
touching the code, which is how the two above were compared.

### 2026-09-11 — the dead stop on every basic attack
**Changed** A poke now slows you to 4.2 rather than rooting you (walk is 7.0, crouch 3.0,
guard 2.0). Committed moves still root — but they bleed the speed off over about four frames
instead of snapping to zero in one.
**Why** Reported as jarring. Every attack, poke included, hit a single line that set
horizontal velocity to zero, so the basic attack you throw constantly snapped you from a full
walk to a dead stop in one frame.
**Verdict** kept. Three options were on the table — much briefer, a slow, or no hindrance —
and the answer that generalises is **hindrance proportional to commitment**. No hindrance
removes the spacing cost of throwing a poke, and spacing is most of neutral. A briefer root
leaves two snaps bracketing the move instead of one. A slow keeps a real cost and is
continuous.

The separable half is worth noting on its own: the *snap* and the *rooting* were two different
complaints wearing one coat. Rooting a committed move is correct design; arriving at rooted in
a single frame is not, and fixing that costs about twenty centimetres of slide and no spacing
at all.

One thing the repository caught rather than me: printing the new speeds in the frame table
used `f32`, and the no-floats guard failed because that binary lives under `crates/sim/src`.
Formatted from the fixed-point raw value with integer arithmetic instead. The rule is worth
more than a convenient `{:.1}`.

### 2026-09-11 — hitbox wireframes that cannot lie
**Changed** The debug overlay (F1) now draws attack volumes as wireframe cylinders while they
are out, and every fighter's hurtbox all the time. The volume comes from a new
`sim::state::hitbox`, which the hit test itself calls.
**Why** Asked for, to see what is happening. The overlay that existed drew a small sphere and
was wrong in three ways at once.
**Verdict** kept. The three ways are the useful part:

It **rebuilt the box from the move table**, so it ignored the Champion's weapon form, which
multiplies reach — it drew a spear as though it were a sword. Now there is one function and
the hit test calls it too, with a test pinning that they agree at the boundary for every
class. An overlay that can drift from the rule it illustrates is worse than no overlay.

It drew a **sphere**, implying you could duck under or jump over an attack. The test compares
flat distance only; height is expressed entirely through `hits_crouching`. A cylinder says
that and a sphere does not.

It drew **only the attack radius**, but the threshold is that plus the defender's body radius
— so every hitbox looked smaller than it acted. Drawing both cylinders makes "do these touch"
mean exactly "does this connect".

One thing learned while checking it: at point-blank a move connects on the very frame its box
appears, so a landed hit is drawn dim for every frame you can see. The bright state is what a
*whiff* looks like. I spent a while comparing two screenshots of the same dim state against
each other before writing a test that settled it in a second — worth remembering that
screenshot forensics is the slow way to answer a question that an assertion answers exactly.

### 2026-09-11 — space stopped being clever
**Changed** **Space always jumps**, a vertical takeoff whatever your feet are doing. **Shift
plus a direction dodges.** Added an airdodge: shift plus a direction while airborne, once per
airtime, which wipes vertical speed rather than adding to it.
**Why** Reported from the sandbox: "I keep expecting to jump and not jumping." Space used to
mean *you move more than you otherwise would* — alone it jumped, with a direction it dodged.
That is a tidy sentence and it is wrong in the hand. You hold a direction almost all the time,
so the jump button mostly did not jump.
**Verdict** kept, and the lesson generalises past this one binding: **a button whose meaning
depends on what you happen to be doing anyway is a button you cannot trust.** "Space means
move more" was elegant as a rule and unusable as a control, and the elegance is what hid it —
it reads as one idea rather than two bindings, so it never got examined as two.

This is also the first settled decision to come back open. Dodge moving onto shift retired
"shift beats WASD when both are held", which was the rule that guaranteed a move-while-casting
option existed. Marked shifted in README §1 rather than quietly rewritten, with the knock-on
questions listed as open rather than answered: how move+attack gets differentiated now, and
aerials as variants of their grounded counterparts. Both are noted, neither is built.

Shift is now overloaded, and what disambiguates it is **a click**: shift with a click is the
stronger version of that attack, shift with only a direction is a dodge. The click is checked
first, so a committed move thrown while walking never comes out as a dodge — which is the same
class of bug as the one being fixed, and worth a test rather than a comment.

### 2026-09-11 — the movement pass
**Changed** A floatier, taller, **variable-height** jump; per-class air stats; Quake-style air
acceleration replacing direct velocity assignment; terminal velocity; and a per-move aerial
hang. Full hops now run 45–74 frames depending on class, against 36 for everyone before.
**Why** Verticality is meant to be part of the positioning game and a third of a second in the
air is a commitment that is over before you have read the situation you jumped into. Air
control was direct assignment, so you could reverse direction at the drop of a hat and a jump
cost you nothing.
**Verdict** kept. Notes worth keeping:

**The air-control formula is the whole thing.** `head_room = air_speed − (velocity · wish)`.
Because the budget is granted against the component of your motion you have *not* spent,
holding forward does nothing and strafing across your motion turns you without costing speed.
Nothing else needed to be added to make air movement expressive — the asymmetry falls out of
one dot product.

**A fixed strafe is a one-shot budget, not a rate.** With the aim held still you get about
0.9 m/s sideways and then nothing, which is roughly seven degrees of turn. The skill is in
turning the camera *while* strafing, which keeps redefining what counts as perpendicular so
the budget refills against the new heading. The first version of the test held the aim still,
measured seven degrees, and reported "there is no air control to express" — the test was
wrong, and finding out why is what made the mechanic legible.

**Capped air speed, unlike Source.** Unbounded gain became the genre there; here a player who
can reach any part of the arena from any other has deleted spacing. Capped at 1.5× the walk.
Whether that is the right number is open.

**Sustain, not cut-on-release**, for variable height. Both give you a height range. A cut makes
the short hop feel like the jump was taken away from you; a sustain makes the tall one feel
earned. Releasing is final, so the height is a decision rather than something to mash for.

One test bug worth remembering: the first "releasing jump is final" test ran for ninety frames
and caught the *next* jump, which a still-held button starts the instant you land. It was
comparing two jumps against one. Fixtures that run past a landing are measuring more than they
think they are.

### 2026-09-11 — the Oven
**Changed** Every tuned number in the game — 304 of them — is now runtime state, editable in a
palette on **F7**, with a bake button that writes `crates/sim/src/tuned.rs` and pushes on the
current branch. The hand-written constants in `tuning.rs`, the per-class air stats and the whole
move table now read from it.
**Why** Feel work is a loop and the loop was only as fast as a rebuild. In practice that meant
changing one number, waiting, and losing the comparison you were trying to make — and a session
of tuning ending as something to remember and retype rather than as a commit.
**Verdict** kept. Things worth recording:

**One representation carried the whole design.** Every knob is an `i32` — raw 16.16 bits for
fixed point, frames for frames, 0/1 for flags — with a `Unit` saying how to read it. That is
what made one store, one widget, one file format and one search index enough for three hundred
parameters. Had they each kept their own type this would have been a UI project.

**The 120 existing tests were the verification.** Converting 308 call sites from constants to
accessors is the kind of change where one mis-wired knob hides for weeks. Because the tests
exercise behaviour rather than values, a knob pointed at the wrong slot fails them immediately.
Every one passed on the first run after the refactor, which is the only reason to believe it.

**`sim` stayed float-free.** The obvious shortcut was an `f32` display helper inside the Oven,
and the no-floats guard caught it. Slider bounds are stored raw and the baked comments are
formatted with integer arithmetic instead; the `f32` conversion lives in the palette. An editor
is not a good enough reason to put the first float in a deterministic simulation.

**Mistuned peers now desync loudly.** Tuning is a rule rather than state, so rollback never
carries it — but two peers tuned differently would diverge silently and look like a netcode bug.
The tuning hash goes into `World::checksum`, which turns that into an error message.

Two small things cost more time than they should have and are worth remembering. `cargo fmt`
re-columnises generated arrays, so the file could never equal its generator until the arrays got
`#[rustfmt::skip]`; and it strips a trailing blank line, which left the file permanently one
byte different. Both were caught by the test that compares the committed file against a fresh
emit — which is exactly the test that catches a stale bake later.

### 2026-09-11 — the Oven kept stealing the mouse
**Changed** While the Oven is open the cursor belongs to you: no click captures it. Clicks
landing on the panel no longer reach the game, and typing in the search box no longer drives
the fighter.
**Why** Reported: every click in the palette re-grabbed the mouse for the camera, so changing a
number meant pressing Escape between each one — the exact opposite of the rapid loop the Oven
exists to provide.
**Verdict** kept. Two things worth recording:

**One bug, three symptoms.** The camera re-grabbing was the visible one. The same missing check
also meant a click on a slider *threw a poke*, and typing in the search box moved the fighter
and attacked — J, K and L are attack keys, so searching for "black spike" would have played a
whole sequence. Game and editor share one window and one keyboard, and something has to say
which of them an input belongs to; nothing did.

**The rule got simpler rather than smarter.** The first fix released the cursor only while the
pointer hovered the panel, which is more flexible and still wrong: the first click after F7 is
spent getting the cursor back, because the pointer is wherever the camera left it. "Open means
the cursor is yours" has nothing to learn and nowhere to oscillate. The keyboard keeps playing,
so you can drag a value and immediately feel it with W and J without closing anything.

### 2026-09-11 — aerials slow the rise instead of deleting it
**Changed** An aerial now damps vertical speed toward zero over its hang window rather than
setting it to zero, and gravity stays off for the whole window. A poke thrown in the air also
shoves you a little in the direction you are holding.
**Why** Reported: the dead stop was jarring, and cancelling the momentum outright is not the
right model. The control over jump height that attacking gives is worth keeping.
**Verdict** kept. The distinction is the useful part: **float and punch are separate knobs and
were fighting over one.** Zeroing the velocity gave punch at the cost of any sense of momentum;
leaving gravity on would have given float at the cost of impact. Damping the speed while holding
gravity off gives both, and they are now tunable independently — `Aerial hang damping` and the
per-move `Aerial hang`, plus `Aerial poke boost`, all in the Oven.

The shove belongs to the poke alone. A committed move that also repositioned you would be
strictly better than a poke, which is the sort of thing that quietly deletes a move from the
game.

**The first bake round-tripped correctly**, and the numbers that came back were a real
retuning: takeoff 8 → 17.7, gravity −24 → −42, air acceleration 11 → 14, air speed cap 1.5 →
2.03. A much snappier, heavier jump. Two things fell out of that worth recording. Appending new
scalars to the end of the enum leaves every existing index untouched, so a baked file survives
the addition with a two-line patch — worth knowing before ever inserting one in the middle. And
`a_jump_lasts_long_enough_to_do_something_with` failed, because the floatiest class went to 94
frames against a ceiling of 90. That is the harness working: a tuning decision, not a bug, so
the bound widened to 110 and the reason is recorded here. The assertion exists to catch a number
wrong by an order of magnitude, not to police taste.

### 2026-09-11 — moving between the Oven and the game
**Changed** F7 hands the cursor back; clicking the arena takes it again even with the Oven open;
Escape returns it to the Oven.
**Why** The previous rule — cursor always free while the Oven is open — fixed the slider problem
but made going back to play require closing the panel.
**Verdict** kept. Worth noting the shape: the first version was too clever (release only while
hovering the panel, which left the first click after F7 spent on getting the pointer back), the
second too blunt (never capture while open, which meant closing the panel to play). What was
missing from both was that *clicking the arena* is a different event from *clicking*. Once the
rule distinguishes those, it is three lines and there is nothing to learn.

### 2026-09-11 — the airtime ceiling came out
**Changed** Deleted the assertion that a full hop lasts between 40 and 110 frames. Four
assertions replaced it, one per thing a jump actually has to be: a short hop clears another
fighter, a full hop reaches platform-fighter heights, the rise gets you above head height within
12 frames, strafing carries you two body widths clear, and airtime exceeds reaction plus the
fastest poke.
**Why** The ceiling had no argument behind it. It caught an order-of-magnitude mistake and
otherwise went off whenever anyone tuned the jump — it fired once already this week on a real
tuning decision, and the response was to widen it, which is what a test with no argument behind
it always gets.
**Verdict** kept, and the general point is worth more than the change: **an assertion that
cannot say why it holds is a speed bump, not a guard.** "Between 40 and 110 frames" survives
exactly as long as nobody tunes anything. "The rise must clear a standing fighter's head inside
twelve frames" keeps meaning the same thing after any retune, because it is phrased in terms of
the fighters rather than the numbers.

The specific mistake in the old one is instructive: it was measuring *total airtime* as a proxy
for vulnerability, when vulnerability while jumping is about the time spent at head height where
you can be hit. Those come apart the moment gravity and takeoff speed both go up, which is
exactly what the last bake did.

Where it stands now, against a 1.8 m fighter:

| | Short hop | Full hop | Clears a head | Strafe across a jump |
| --- | --- | --- | --- | --- |
| Bulwark | 2.4 m (1.4×) | 4.1 m (2.3×) | 8f | 6.4 m |
| Champion | 3.7 m (2.1×) | 6.0 m (3.3×) | 6f | 8.2 m |
| Shadow Reaver | 4.9 m (2.7×) | 7.6 m (4.2×) | 5f | 9.4 m |
| Elementalist | 4.8 m (2.7×) | 7.4 m (4.1×) | 6f | 9.8 m |
| Blood mage | 3.8 m (2.1×) | 6.1 m (3.4×) | 6f | 8.3 m |
| Dual mage | 5.8 m (3.2×) | 8.7 m (4.8×) | 5f | 11.1 m |

### 2026-09-11 — the short hop was not short
**Changed** Added a **release cut**: letting go of jump while rising keeps only a fraction of
the remaining climb. Short hops went from about two thirds of a full hop to about a quarter.
Full hops are byte-identical — 4.1, 6.0, 7.6, 7.4, 6.1, 8.7 m before and after.
**Why** Reported: the minimum felt like half the maximum, and a quarter to a sixth would be
better.
**Verdict** kept, and this is a clean reversal worth recording. The sustain was chosen over a
cut deliberately, and the reasoning is still in the log: *"a cut makes the short hop feel like
the jump was taken away from you, whereas a sustain makes the tall one feel earned."*

That was a claim about the **feel of a small difference** and it was fine as far as it went. It
is simply the wrong tool for **range**. With only a sustain, the short hop is *exactly* the
sustain multiplier of the full one — the multiplier is the ratio, definitionally — so a
multiplier gentle enough to feel good leaves the floor at two thirds of the ceiling. There is no
setting of it that produces a quarter without dragging the ceiling along.

The cut lowers the floor and leaves the ceiling alone, because a full hop never releases while
rising. And because apex goes as velocity squared, the cut has *squared* authority over the
short hop: keeping 0.6 of the rise gives 0.36 of the height. That is why one number moved the
ratio from 0.6 to 0.25 without touching anything else.

Two assertions changed with it, and both were wrong rather than merely inconvenient:

**"A short hop clears another fighter"** is now false by design. A short hop in a platform
fighter is for throwing an aerial, not for crossing over someone — the full hop is for that. It
was replaced with a ratio bound (an eighth to a third) and a floor that an aerial must fit
inside the airtime, which is the thing that actually makes a short hop worth having.

**"A jump can be punished"** was measured on the short hop. A short hop being hard to react to
is *correct*: it is the fast, low-commitment option and platform fighters lean on exactly that.
It now measures the full hop, which is the committed one.

### 2026-09-11 — class pickers on the health bars
**Changed** A click-to-cycle button beside each player's health bar, showing that player's
class. F8 toggles them; on under `--dev`.
**Why** Tab cycled player one only, and switching player two meant a relaunch with `--p2`.
**Verdict** kept. Two notes.

They are the **third** thing sharing the pointer, after the arena and the Oven, and they route
through the same `UiFocus`. That is worth having built properly the first time: the question
"whose click is this" now has one answer rather than one per widget, so adding the next piece of
interface is a line rather than a bug.

And the manual's completeness test caught F8 before the commit — it failed with *"the game
handles keys this test does not know how to spell"*, then again with *"the manual never mentions
them"*. Exactly the two ways that could have gone stale, both caught by machinery rather than by
remembering.

### 2026-09-11 — the classes got the things that make them classes
**Changed** Five pieces, all of them the same piece: the moves that only one class has now do
what the kit documents say they do.

- **Fire pillar** (Elementalist) plants a pillar that outlives the move. It starts narrow and
  short and grows into a **wide base** and a **taller, only slightly wider column** — two
  volumes, two threats.
- **Structures** (Elementalist) are real things standing in the arena with a lifetime, not a
  list of coordinates. A fourth costs the first; the clock costs all of them eventually.
- **Black spike** (Blood mage) leaves a field that **drains and slows** anyone standing in it.
- **Uppercut** (Champion) leaps, and **takes whoever it catches into the air with it**.
- **Grapple** (Bulwark) actually grabs: the victim is pinned at arm's length and goes where
  the Bulwark goes until it ends.

**Why** They were all documented and none of them existed. The specials were, in fact,
*unreachable* — the gate on the special slot asked whether the fighter had a shield in hand,
which is true only of the Bulwark, so five of the six classes had a button that did nothing.
That is the kind of bug that hides behind a plausible-looking condition.

**Verdict** kept, with three notes worth keeping.

**Two volumes is the whole fire pillar.** A single growing cylinder makes "can I walk around
it" and "can I jump over it" the same question, and the answer has to be the same for both.
Splitting them lets the base spread wide enough to be a wall while the column stays narrow
enough that a jump is a real answer — at the cost of climbing high enough that the jump has to
be *timed*. Two numbers, two decisions.

**The slow is what makes the drain a wall.** Damage alone makes a puddle you step out of. The
slow makes leaving cost time, which is what turns it into something you put *between* yourself
and someone else. That was in the class doc as a single clause and it turns out to be the
entire mechanic.

**Growth is computed from age, never accumulated.** A pillar's radius is a function of how many
frames it has existed. An effect that grew by adding to itself each tick would drift every time
a rollback replayed those frames, and it would drift *differently* on each peer — a desync that
only appears under packet loss, which is the worst kind to find.

### 2026-09-11 — the special and the mechanic moved to Q and E
**Changed** The class special was shift + middle click and the class mechanic was middle click.
They are now **`Q`** and **`E`**.
**Why** Reported, and correct. Middle click is a scroll wheel on most hands.
**Verdict** kept, and the reason is bigger than the ergonomics.

Those two inputs *are* the class. Everything that makes a Bulwark not an Elementalist lives
there. Putting them behind the least reachable button, one of them under a modifier, said "these
are the optional ones" — and they played that way. A whole match could go by without either
being pressed, which means a whole match could go by without the class mattering.

The Oven now prints the binding in each move's family header — `Bulwark · Grapple [Q]` — because
the first question anyone asks while tuning a number is which button it belongs to, and
answering it in the header removes a lookup from every pass.

### 2026-09-11 — the special stopped working after about ten seconds
**Reported** Playing Elementalist: cast fire pillar nine or so times in a row and `Q` stops
doing anything. Raise a structure and you get nine more casts.

**Cause** Structures had been given a **lifetime**, and the fire pillar is gated on having one
out. Ten seconds after pressing `E` the structure expired and the class's main button went dead
with no feedback. Nine casts is simply how long ten seconds takes.

**Fix, by subtraction.** Structures were in the shared effects array. They do not belong there:
an effect expires on a clock, a structure is spent by raising a fourth. Two different rules, so
two different homes. Taking them out deleted the lifetime, the reconciliation pass that kept the
mechanic's slots and the array agreeing, and the eviction rule that could quietly eat a
structure when the board filled — about eighty lines of `state.rs`, all of it there to hold up a
decision that should not have been made.

**The rule worth keeping: reuse storage only when the lifetimes match.** "These are both
persistent things in the world" was the wrong axis. The right question was "what makes this go
away", and the two answers were different.

Eviction now reaches **your own** effects only. It could previously drop the oldest of anything,
which meant one fighter could delete the other's drain field by holding a button — not a
decision anybody made, just a consequence of a shared array with one rule.

Two regression tests, both phrased as the thing that broke: a structure survives fifty seconds
of doing nothing and the special still comes out, and twenty casts in a row never cost a
structure.

### Open — the autos are due a pass, as a set
Not a bug list, a rework. Recorded so the next pass starts from the measurement rather than
rediscovering it.

**Ranged autos have a hole in front of them.** A hitbox is a circle centred `reach` ahead, so a
move with more reach than radius cannot connect inside the gap. The Elementalist's Bolt is
reach 4, radius 0.7:

| Gap | Damage |
| --- | --- |
| 8.00 m | 0 |
| 5.67 m | 0 |
| 3.33 m | 45 |
| 1.00 m | 0 — standing on top of them |

Melee moves hide this because their radius covers their own reach. It is a property of the
one-circle hit test, not of any class.

**Deliberately not fixed in isolation**, because the whole set is changing:

- The Elementalist's autos should **push her structures around**, and more generally interact
  with persistent effects. That is a different shape from "a circle at range", so retuning the
  circle now would be work done twice.
- The melee classes' autos need **reshaping**, not just renumbering.
- Everyone's autos need their **timing** tuned.

Whether the hit test stays one circle, becomes a swept capsule from the fighter to the reach
point, or ranged autos become real projectiles is a decision for that pass. All three fix the
table above; they differ in what else they make possible.

> **Update, 2026-09-12: the Elementalist's third of this is done**, see the entry below —
> "aimed through terrain" rather than "push structures around", which turned out to be the
> more general shape and covers the effects interaction too. The hole-in-front-of-the-poke
> table above is untouched: this pass changed what the shot does when something is in the
> way, not the hit-test geometry against a fighter. The melee reshaping and the timing pass
> are both still open.

### 2026-09-11 — the mechanic button fired every frame you held it
**Reported** The Elementalist raises a structure once per frame while `E` is held; it should be
one per press.

**It was every class**, and each was broken in its own way. Measured, holding `E` for thirty
frames:

| Class | What you got |
| --- | --- |
| Bulwark | Shield pinned mid-throw — re-thrown every frame, so it never travelled and never planted |
| Champion | Form cycled thirty times; which one you end on is a function of how long you held |
| Shadow Reaver | Shadow placed and unplaced every frame; released on an even count, so no shadow |
| Elementalist | All three structures spent in three frames, stacked on one spot |

**Fix** The mechanic fires on the **press**. One bool on the fighter — was it down last frame —
and the edge is recomputed from the snapshot, which is what makes it survive rollback. A
renderer-side "just pressed" would report a press on every re-simulated frame and fix nothing.

**No cooldown, and this is the reason.** A cooldown was the obvious next thought and it is the
wrong tool twice over. It would be a second mechanism doing the cap's job — three structures is
already the resource, and a fourth already costs the first. And [the frame](README.md) says
abilities cost **frames**, not cooldowns; if raising a structure should cost commitment, the
honest form is recovery frames on the mechanic, which is one knob and belongs with the abilities
pass rather than bolted on here. The press edge is the whole of the reported bug.

Attack buttons still repeat while held, on purpose: mashing a poke is normal for the genre, and
a move's own recovery frames are the rate limit. The mechanic has none, which is exactly why it
needed the edge.

### 2026-09-11 — structures come up out of the ground
**Changed** A structure climbs out of the floor over about a quarter second instead of appearing
in the air. It is earth.

**How it stays honest under rollback:** the structure carries an `age` that the renderer reads.
Tempting to put the timer in the renderer, since this is pure decoration — but rollback jumps
the world backwards, and a renderer-side timer would disagree with the fighter it belongs to
after every correction.

The risk worth naming is that this is the *second* time structures have carried a counter, and
the first time it was a lifetime that silently killed the class's special. So: it **saturates**,
nothing reads it but the renderer, and there is a test asserting a structure still works after
fifty seconds — the counter cannot become a clock again without that test going red.

### 2026-09-11 — a test that keeps feel numbers in the Oven
**Changed** `crates/sim/tests/knobs.rs`. In the simulation, an `Fx` built from a literal or a
numeric `const` is a tuning value: it goes in the Oven, or in the test's exemption table with a
sentence saying why it is not. A second test asserts every exemption has a real reason.

**Why** The harness only helps with numbers it can see. One written into the code cannot be
tuned in the running game and cannot be baked from it either, so the only way to change it is a
recompile — which is the thing the Oven exists to avoid.

**It found thirty-two**, and one of them was a live bug: `arena.rs` collided against a hardcoded
body radius while the hit test used the Oven's knob, so tuning the body made fighters a
different size to walls than to attacks. The rest were ordinary invisibility — the Champion's
nine form multipliers (most of that class), the Bulwark's shield speed, range, damage and
knockback, the Reaver's leash, all three velocity decays, the Dual mage's entire meter. All now
live and bakeable.

**Verdict** kept, and the lesson is the same one the structure lifetime taught: the dangerous
numbers are not the ones in the table you are looking at, they are the ones written where you
stopped looking.

### 2026-09-11 — the first curve: structures hold, then erupt
**Changed** The structure rise is driven by a **cubic Bézier** rather than a straight ramp. Same
duration; it now stays barely out of the floor for the first half and finishes fast.

**Why** Reported after playing: it should be a short delay with visual feedback, then a fast
eruption. And more than that — this is the **hallmark the Elementalist should have**: long,
telegraphed startups; devastating follow-through; moderate frames afterwards, because the cost
was already paid at the front. Recorded in her kit.

**Verdict** kept. Two notes.

**A duration and a curve are different questions**, and the harness had only been able to ask
the first. The rise was already a knob and already the right length; it still read wrong,
because a quarter second spent sliding steadily and a quarter second spent waiting then bursting
are not the same event. That is the argument for curves in one sentence, and it is why the
original Oven plan said "numbers first, splines later".

**The solver is bisection with a fixed iteration count, deliberately.** Newton converges faster
but its step count depends on the handles, so the answer would vary with the shape — and a value
that depends on how hard it was to compute is not one two peers can agree on. Twenty halvings
puts the bracket below what 16.16 can represent, at the same cost every time.

The curve is four knobs in the Oven for now, not a widget. The data model is the part that had
to be right; dragging two handles is a palette feature and can come later without changing
anything underneath.

### 2026-09-11 — the camera could not aim
**Reported** Impossible to aim at the ground near your own character; very hard to push the
reticle further out than where it starts, because the angle goes shallow. And looking up needs
to reach nearly vertical, because verticality is part of the positioning game.

**Cause, and it was one line's worth of premise.** The aim point was pinned *flat*, at the
fighter's own height, a fixed distance ahead. Pitch moved the eye and never the aim point, so
the middle of the screen stayed in the same place whatever the mouse did — the only thing you
were steering was how obliquely you saw that one spot. Everything else followed from that.

**Fix** Screen centre is now simply the look direction. Then the two ends of the pitch range
get different rigs, blended:

*Down is close.* Looking at the ground means looking at the ground near you. A seven-metre arm
puts the ray on the floor before it reaches the fighter, so steep angles aimed **behind your own
heels**. The arm now shortens and the eye drops toward the fighter's head as pitch goes down;
at the bottom the reticle is just in front of their feet and they have risen to near the centre
of frame. That is the reported "mouse down should bring the aim closer", arrived at from the
geometry rather than bolted on.

*Up runs out of third person.* Walking the arm down behind the fighter reads well for forty
degrees and then stops: the arm is on the floor, the body is in the way, terrain shoves the
view. Past a handover angle the camera climbs into the fighter's eyes, the floor and geometry
clamps fade out, and the body stops being drawn — the Skyrim shape, and it turns out the reason
it works is that it is two answers rather than one stretched too far.

**Verdict** kept. Measured across the range: a shallow look down reaches better than six metres
further out than a steep one, and the steep one lands inside a metre and a half of the fighter.
Both were within centimetres of each other before.

**The reticle had to be rebuilt on the camera's own ray** — turned by however far facing lags
aim — rather than constructed from a distance ahead of the fighter. An independent construction
would have to re-derive the pitch, the eye lift and the shoulder offset, and the first one of
those to change would make the reticle lie. This is the second time that class of bug has come
up today: two things that must agree, each computing its own answer.

**Camera numbers stay out of the Oven, on purpose.** Tuning values are folded into the checksum
so mistuned peers desync loudly. That is right for anything deciding what *happens* and wrong
for anything deciding what you *see*: two people must be able to play each other at different
fields of view. The rig's numbers sit with the other per-player camera settings instead.

### 2026-09-11 — the camera sits back, and panning down no longer zooms
**Reported** Too close at all times; it should not zoom toward the character as you pan down;
neutral should rest ten to twenty degrees below the horizon; about 1.5× the setback with the
same height; the model's feet were being cut off and the periphery was too tight.

**Changed** The rig now orbits a point above the fighter, and that point is what does the work.

- **Arm ~11m**, up from 7. Fighters range from small to large, so seeing enough of the space
  matters as much as precision.
- **Neutral pitch rests 15 degrees below the horizon.** Level is the wrong neutral for a game
  played on the ground: resting slightly down puts the mark where the fight is and leaves the
  whole upward range for verticality, instead of spending part of it getting back to level.
- **Panning down no longer shortens the arm.** The aim comes in because the orbit centre drops
  toward the fighter, which is a different mechanism with none of the cost.

**The geometry is the whole argument.** With the camera on a sphere of radius `d` around a point
`h` above the fighter, pitched down by `θ`, the mark on the ground lands at

    h / tan(θ)

in front of them — `d` cancels. Two things fall out of that, and both are properties worth
having rather than accidents:

**Lowering the orbit centre is the right lever for "bring the aim in".** At full downward pitch
`tan θ` is large and `h` is small, so the mark collapses onto the fighter's feet. The previous
version hauled the camera in instead; it moved the mark, but only by trading away the view, and
it read as the game zooming on you for pressing down.

**Zoom and aim are independent.** A player who pulls the camera back to see more of a large
monster has not also changed where their attacks go. That makes distance an honest comfort
setting rather than a balance decision, which matters for a game meant to cover small enemies
and large ones. Asserted across a five-to-fifteen-metre range.

**Verdict** kept. Three assertions came out of it that did not exist before: the whole fighter
is in frame at rest (the reported chopped-off feet, stated as an angle against the field of
view), looking down never shortens the arm, and zooming does not move the aim.

### 2026-09-11 — Bellator is now Champion
**Changed** The class, its two documents, its Oven families and every reference in code.
`--p1 champion` matches; `--p1 bellator` no longer does.

**Why** Reported: the other classes have simpler, more ordinary names and Bellator did not fit.
Correct — and the interesting part is that the old name was not *wrong*. It is Latin for a
combatant, and the class descends from the old cities' professional duelling champions, so it
was accurate and well sourced. It was still the only Latin word on a roster of plain English
ones, which made it read as belonging to a different game. Accuracy is not the same as fitting.

**Verdict** kept. `Champion` says the same thing in the register the rest of the roster is
written in, and the lore already used the word for exactly these fighters.

Bellator survives in the front matter of [champion.md](champion.md) — which already carried
`formerly: Shifter`, so this is the second rename — and **the roster's naming is now open
across the board**. One name being out of place is a reason to look at all six: four of them
(Bulwark, Elementalist, Blood mage, Dual mage) are descriptions and two (Shadow Reaver,
Champion) are titles, and nobody has decided which register the game is in.

### 2026-09-12 — structures became stones
**Changed** A structure stopped being a marker and became a **solid**. It carries a velocity,
falls, shares the arena with the other stones and with both fighters, and costs something to
stand on top of while it comes up. New module: `crates/sim/src/stones.rs`.

**Why** Three things asked for at once, and they turn out to be one thing: stones that push
each other, stones a fighter can stand on, and a stone that warns you before it hits you. The
first two are the same rule — *whatever is in the way gets moved, along whichever axis is the
shorter way out* — which is the least-penetration rule the arena already used for walls. A
stone is a wall the Elementalist made, so it should behave like one, and `arena::resolve` grew
a body size rather than acquiring a second copy of itself with different numbers in it. The
last time a body size was written twice, attacks and walls disagreed about how wide a fighter
was, and that is the bug the knob test exists to catch.

**The eruption's own climb is what throws things.** The rise curve holds a stone barely out of
the floor for half its rise and then bursts: over the last three frames the top climbs at about
25 m/s, which is faster than anything else on the field moves. A stone or a fighter standing on
that top keeps a fraction of it (`Lift kept`, 0.4) when the burst ends, so a stone raised
underneath another pops it about a metre clear and a fighter standing over one is carried to
about 2.9 m against a 2.2 m full hop. Nothing was invented to make that happen — it is the
number the curve was already producing, handed on instead of discarded.

**Off centre throws it sideways, and that is the only source of horizontal speed today.** A
boulder coming up under the *edge* of another flips it clear rather than balancing it, in
proportion to how far off centre it sits. Without that, "a stone knocked into another" would be
a rule with nothing in the kit able to trigger it — the moves that launch stones properly are
not built. With it, an off-centre raise throws one stone into the next and the knock is
reachable in play.

**Two slows now exist, so a slow had to become a strength rather than a flag.** `Player::slowed`
was a frame count, and the multiplier lived on the drain field that set it. The churn under a
rising stone is a *warning* — slight, 0.8 — and a drain field is a *wall* — 0.45. The strongest
slow on you wins rather than the two compounding: two multiplied slows freeze you, and every
new source would quietly make the last one worse.

**Numbers.** Eruption begins at 0.15 of the rise, which lands on frame 7 of 14 — half telegraph,
half burst, matching how the curve was described when it was added. Damage 40 and a 20-frame
stagger: the stagger is the punishment, the damage is there so ignoring a telegraph is never
free. It catches each fighter once, marked per victim on the stone, because a stone erupts once.

**Verdict** open — played only through the test harness and a headless capture, which shows the
lift and the throw doing what they should. The numbers most likely to be wrong are `Lift kept`
and the eruption damage, and both are in the Oven under a new **Stones** family with the
structure knobs that were scattered through *Effects*.

**Still open.** Raise places a stone 2.5 m *ahead*, so "cast beneath yourself to launch into the
air" from the kit still has no input — the lift works, the targeting for it does not exist.
A stone lifted off centre rides up on the shoulder of the one below rather than sliding off it,
which is the same thing the arena's platforms do and may want revisiting when stones are being
thrown around in earnest.

### 2026-09-12 — the Ridgeback, and measuring a monster fight
**Changed** A creature in the arena, the machinery for standing on one, and 203 new knobs.
`H` in game, `--hunt` on the command line. See [monsters.md](monsters.md).

**Why** The frame has always said "coop against monsters" and there were none. The specific
thing worth finding out is whether a fight against something you can *climb* works at all: the
appeal is obvious and the failure modes are not.

**Verdict** kept, and the interesting part is not the creature.

**A fight report is worth more than a tuning session.** `cargo run -p hunt --bin fight` plays a
scripted hunter and prints the dozen numbers a good fight needs -- how much of what the creature
throws can be answered on sight, how long the openings are, how varied its moves are, how long
anyone stays on its back, and how many hits landed that could not have been read. Every real
problem in the first week came out of that output rather than out of playing it, including one
that playing it could not have found: a fixed-point overflow that made *every buck in the game*
do nothing, silently, because a squared 16.16 value saturates just past 181 and accelerations
run into the hundreds. The symptom was a single number reading wrong — `thrown off: 0`.

**The one measure that matters is "unanswerable hits".** A monster can score well on every other
line and still feel cheap, and when it does it will be because of damage the player had no way
to avoid. Defined as: an attack too fast to answer on sight *and* reaching further than its own
volume extends, which is what happens when the animal walks into you during a startup shorter
than human reaction. It is zero, and it is zero because the measure was written before the
tuning rather than after.

**Grip is one comparison and it replaced a whole category of authoring.** A rider comes off when
the surface under their feet accelerates harder than they can hold on through. Nothing tags a
move "this one throws people": the tail sweep throws whoever is on the tail and does nothing to
someone on the shoulder, the middle of the spine is calm because it is near the axis the shake
turns about, and none of that was written down anywhere. The tuning that followed was about
where `grip` sits relative to the shake at the work spot, and that single number moved the fight
from "the back is a safe room" to "the back is a wager" and back twice.

**Open, and only play can answer them:** whether the ride reads as the fight or as a way to skip
it; whether a person fights the front end enough to break a leg, which the scripted hunter never
does; and whether the creature having a different move set depending on where you stand is the
feature it looks like or a way to switch its moves off.

### 2026-09-12 — the characters get a skeleton
**Changed** The six free-floating boxes became sixteen joints hung off each other: two members
per limb, a spine that bends and a chest that turns on top of it. A pose is now fifty-one
angles and no positions at all. Stride length moved into `tuning.rs` as four constants
(`WALK_STRIDE`, `RUN_STRIDE`, `CROUCH_STRIDE`, `STRAFE_STRIDE`), and the simulation gained six
fields that exist only for the renderer.

**Why** Five clips is the most the old model could carry. Nothing held an elbow to a shoulder,
so every pose re-derived where the hand went, and a pose authored for one body could not play
on another — which meant six classes would have meant six sets of everything. Joint angles are
proportion-free, so one authored clip is now correct on the Bulwark's heavy frame and the Dual
mage's slight one without being re-authored.

The stride constants are not free choices and it is worth writing down why. A leg is 0.87 m
long and a hip is 0.86 m off the floor at contact, so a foot can be at most about 0.34 m ahead
of the hip before the leg runs out. Stride length follows from that, not the other way round:
1.10 m per cycle walking, 2.70 m running, and a quarter off sideways because a leg swung
sideways runs out of *hip* long before one swung forward runs out of leg. The first attempt
used 1.35 m and 2.45 m, picked by eye, and the IK quietly refused to reach on every contact
frame.

**Verdict** kept, and one bug it exposed is worth the entry on its own. The walk cycle's phase
was `distance walked / stride length`. A stride is longer at a sprint than at a walk, so the
moment the speed changed the phase jumped by whole cycles — twenty-nine metres into a match,
turning from a run into a diagonal moved a knee ninety degrees in a single frame. A phase has
to be **integrated, not divided**: the simulation now accumulates `speed / stride` each tick.
The same class of mistake is available anywhere a ratio is used where an integral belongs.

**Open:** whether seven metres per second is the right free movement speed at all. At that
speed a 1.8 m body is sprinting, and the "walk speed" knob is named for something the game
does not have — the only walk in it is the guarding one at two. Nothing is wrong with a game
where neutral is a sprint, but it should be on purpose.

### 2026-09-12 — the Elementalist's auto reads what it is aimed through
**Changed** Bolt (`L`) checks, once, on the frame it fires, what lies between the caster and
her own short hit-range against a fighter — along a line much longer than that range, since
the whole point is finding terrain the poke could never reach on its own. Aimed through a
structure, the structure blocks it and gets kicked forward instead, fast at first and dying off
over the back quarter of its travel; the bolt never reaches past it. Aimed through a fire
pillar, the pillar does not block anything — it charges the same shot, which goes on to hit as
normal, harder. Aimed through neither, the plain poke, unchanged. New module-level functions in
`stones.rs` and `effects.rs` (`first_along_shot`, `first_fire_pillar_along`, `kick`), one shared
geometry helper (`math::ray_hits_flat`), and two new transient flags on `Player`
(`bolt_fire`, `bolt_blocked`) that `resolve_hit` reads and resets every time the move comes out,
so a decision from one shot can never leak into the next.

**Why** Recorded above as open: "the Elementalist's autos should push her structures around,
and more generally interact with persistent effects." Pushing structures around and reading
effects turned out to be the same mechanism once phrased as "what is this shot aimed through" —
a single ray query answers both, ordered by whichever the line reaches first. Structures
physically stop things in this game already; pillars are a hazard you choose to walk into, not
a wall; making the bolt respect that distinction for free was the reason to build the query as a
priority-ordered aim-through check rather than two independent special cases.

**Verdict** open — implemented and covered by tests, not yet played. Three things worth
recording regardless of how it lands:

**A fast solid defeats the ordinary "don't let bodies overlap" rule, and the fix had to move
upstream of it.** The obvious place for "did the kicked stone touch a fighter" was beside the
existing churn/eruption checks in `stones::touch`, which runs *after* both fighters have moved
for the frame. It never fired: `resolve_body` — the rule that keeps a fighter from ever
penetrating a stone — had already pushed the stationary fighter back out to exactly `reach`
every single frame, since a fast-approaching solid and a body-sized keep-out zone produce
exactly that shove. The proximity check was reading a distance that the collision rule had
already restored to the boundary before it ever got a turn. The fix is a second pass inside
`stones::step`, which runs *before* anyone moves, comparing the stone's freshly-computed
position against where the fighter stood at the *start* of the tick — catching the sweep before
the push-out rule gets a chance to keep the two apart. The general lesson: a check phrased as
"is A closer to B than X" is not safe from a rule elsewhere in the same tick whose entire job is
making that never true.

**Damage is speed relative to the target, reusing the number `knock` already computes between
two stones**, rather than the stone's raw speed. A closing-speed formula is the one that already
generalises to "the target is also moving" without a special case for it, and it is also why the
new deceleration is a *ceiling* on the stone's own speed rather than a directly-assigned value:
collisions with other stones on the way should be allowed to cost it further, never hand
speed back.

**The deceleration is keyed to distance travelled, not frames, mirroring the structure rise
curve's own reasoning.** A stone parked against a wall partway through its travel should not
keep coasting at full speed just because the clock is still running, and a straight frame-based
timer would do exactly that. Progress is measured against how far it has actually gone.

**Open questions**, none of them blocking a prototype:

- Whether `bolt_aim_range` — set well beyond the poke's own hit-range on the theory that a
  ranged shot's aim should reach further than its point-blank kill zone — is anywhere close to
  the right number. It is the first knob in this pass nobody has played against yet.
- Whether the kicked stone should still deal its ordinary "stone lands on you" cover-collision
  cost on top of the knock damage, or whether the two should be mutually exclusive. Right now
  both can happen in the same encounter and nothing has tried to break that.
- Melee autos and the timing pass, unchanged from the note above — this closed one third of
  "the autos are due a pass, as a set," not the set.

### 2026-09-12 — abilities go where the crosshair is
**Changed** Area abilities stopped appearing a fixed distance straight ahead and started
landing where the player is pointing. Pitch went on the wire to make that possible, the camera
was rebuilt around it, and the crosshair stopped moving.

**Why** The old rule — spawn at `pos + facing × reach`, flattened to the floor — meant the only
way to place a fire pillar or a stone anywhere was to walk there. For a class whose whole
identity is authoring terrain, that is the wrong verb.

**The rule.** Follow the line the player is looking along, out from the point abilities come
out of, and stop at the first of the terrain or the edge of that ability's reach. One sentence,
and every case falls out of it: a spot inside your reach is placed exactly; a spot past it goes
as far along that line as it can; the sky, for something that comes out of the ground, gives
full reach flat ahead.

**The reach sphere is the interesting half.** Tracing to terrain alone lurches — aim a hair
over the lip of a platform and the hit jumps from two metres to the far wall, so a fraction of
a degree swings the ability across the arena. Stopping at the reach bounds that jump to the
ability's own range, which is the most it could ever have meant. It also gives both halves of
what a player wants at once: aim at the ground to pick a *direction*, or aim at a spot inside
your reach to pick a *place*.

**The ray starts at the fighter, not at the eye**, which is the opposite of what a
third-person shooter does. Two reasons, and the second is the binding one. It makes the aimed
line and the travelled line the same line, so pointing at the floor short of someone gives the
ray that passes through them. And the eye cannot be in the simulation at all: camera distance
is a per-player setting and the follow position is smoothed, so solving the aim from there
would have two peers at different zoom levels placing a pillar in different spots with neither
of them wrong.

**Three passes on the camera, and the first two were wrong.**

*Orbit the cast origin.* If the eye sits exactly on the ability's line then the screen's centre
ray **is** that line, which is exact and needs no machinery. It also puts the camera at chest
height: the horizon climbs to the top of the frame and you cannot see the arena you are
fighting in. Zero parallax is not worth a view from a fighter's sternum.

*Leave the camera on the look axis and move the reticle.* Honest — the mark is drawn where the
ability actually lands, sliding off centre by the parallax. Reported immediately, and correctly:
*"a jumping crosshair would feel really really bad, like the player has no real control."* The
reticle is the one thing on screen a player is deliberately holding still.

*Point the camera at the aim point.* What shipped. The crosshair is pinned to the exact centre
of the screen and the **view** absorbs the parallax instead, as a few degrees of pitch. The eye
is then free to sit where it frames the fight best.

**Which turned out to be directly behind and well above.** Reported: *"the camera appears to be
behind and to the right… it feels quite cramped because the character model is almost right on
the crosshairs no matter where you aim."* Both halves were real and they have different causes.
The over-the-shoulder slide turns the whole view once the camera points at the target, so `W`
stops walking up the screen — it is gone. And the fighter was on the reticle because the eye was
at 1.4 m over their feet: the aim point and the fighter are both on the ground with the fighter
nearer, so how far apart they sit on screen is a function of eye height. Lifted to 4 m, the
fighter's head rests about seven degrees below the crosshair.

**The handover moved to the horizon.** It used to start forty degrees up and finish at the pitch
limit, which left a wide band with the arm dragging along the floor behind the fighter. Now the
climb starts the moment the aim crosses the horizon and is complete half a radian above it, and
the body **fades** rather than popping out at a threshold — one continuous motion, the fighter
rising to the middle of the screen and thinning out as they get there.

**Numbers.** Cast height 1.25 m — chest, not eyes, so the shot does not read as first-person
fire from a third-person body. Orbit lift 1.4 → 4.0. Neutral pitch 0.26 → 0.10, which lands the
resting aim about twelve metres out: the mark sits `cast_height / tan(pitch)` ahead, and the
origin of that ray dropped from a point above the fighter's head to their chest. Raise's reach
2.5 → 4 m, because 2.5 m stopped meaning "where the stone goes" and started meaning "how far you
may aim", and 2.5 m is barely enough room to aim in.

**Verdict** open — played through the harness and four headless captures: resting framing,
aiming down at your own feet, aiming up into the fade, and the reticle pinned through all of
them. The number most likely to be wrong is `sky_full`: a twenty-degree glance upward currently
costs you sight of your own fighter, which may be too eager for a game with this much
verticality.

**What did not change.** Melee swings are still flat, at `pos + facing × reach`. A sword is a
body moving, and pointing the camera at the floor should not put the blade there. Only the moves
that *place* something are aimed.

**Still open.** A stone stands a whole body height and abilities come out of the chest, so from
the ground you are always looking at a stone's *side* and never at its top — stacking by aiming
needs you to be above the cap. That is honest geometry rather than a bug, and it may still want
an answer.

### 2026-09-12 — the camera became a prescription
**Changed** The rig stopped being a set of offsets and became a set of **zones in the vertical
aim angle**, each one stating where the fighter should appear on screen. Every boundary and
every percentage is in the Oven under a new **Camera** family. See
[controls.md](controls.md#the-camera-is-prescribed-zone-by-zone--settled-2026-09-12).

**Why** Reported, and the reason is the valuable part: *"I think this is becoming a problem
where the intent with the camera is not clear between threads so we keep causing reversions."*
Three passes in two days had each moved the camera for a good local reason and undone something
the last one bought. A rig described as "arm length, orbit lift, shoulder offset" cannot be
argued with, because none of those is a thing anybody wants — they are means. Stated as *where
the fighter sits in the frame at each angle*, the intent survives the next change, and a
disagreement is about a number rather than about what the camera is for.

**Closed form, and the geometry hands it over.** Asked for "solved per frame" the first version
did nested bisection, which was rejected on the spot and rightly: *"solved per frame needs to
mean closed form solution, to be clear."* It turns out there is one, and it is pretty. Each
condition is "see these two points a given angle apart", and the set of places from which a
segment subtends a fixed angle is a **circle through its two ends** — the inscribed angle
theorem, the same one that says every angle standing on a diameter is a right angle. Two
conditions, two circles, and the eye is where they cross: subtract them for the radical line,
intersect that with either circle, take the root that is behind the fighter. Thirty-odd
operations, exact, and nothing to bake.

It also fixed a real error. The bisection's inner loop was hunting for the distance that makes
the fighter the right size, and the closed form for that is one line — `R = k·cos ε + body·sin ε`
— which disagreed with the small-angle estimate the rest of the design had been sketched
against by nearly two metres at steep angles.

**The camera left the desync checksum, and that is now safe.** Camera numbers were deliberately
kept out of the Oven when it was built, because everything in it is folded into the checksum and
two people must be able to play each other at different fields of view. They can go in now, in
their own family that `hash` skips, and the reason is this week's other change: **aiming stopped
going through the camera.** The aim is solved from the fighter's own cast origin, so where the
eye sits changes nothing about where an ability lands. A camera knob is a personal setting in a
way it could not have been a month ago.

**What the geometry insists on.** Two things came out of the numbers rather than out of the
spec, and both are worth knowing before tuning.

*The neutral zone is two cameras.* The crosshair's mark on the ground sits `cast height /
tan(pitch)` ahead — about 7 m at −10 and 1.2 m at −45. Holding the fighter at a fixed 5% of the
screen while the mark sweeps in that far swings the eye from 51 degrees of elevation at 6.9 m to
85 degrees at 2.6 m, which is a normal third-person arm at one end and almost directly overhead
at the other. Nothing is wrong; it is what "keep the fighter still while the crosshair comes in"
means. The lever is the zone's steep boundary.

*The last few degrees of the look down are degenerate.* At the bottom of the range the crosshair
is already at the fighter's feet, so "put the feet on the crosshair" is satisfied by any camera
at all — and asking for it *exactly* demands an eye in line with them, which is an eye on the
floor. A least-elevation knob is what stops the rig chasing that, and it only applies in that
zone: at level the eye has to come down almost beside the fighter to keep their head just under
the mark.

**The distance setting survived with a new job.** The rig has no free distance any more — where
the eye goes is decided by where the fighter has to land — so `F5`/`F6` scale how much of the
screen the fighter fills. Pull back, smaller fighter, which is the same wish.

**Verdict** open. The shape is what was asked for and the waypoints are pinned by tests rather
than by screenshots, which is the point of the exercise. The number most likely to want moving
is the neutral zone's steep boundary, for the reason above.

### 2026-09-12 — the camera moves on a fixed sphere

**Changed** the eye rides a sphere of fixed radius centred on the fighter's feet, and the only
thing the rig solves is where on it. The old second condition — "the fighter fills a fixed
share of the screen" — is gone, and with it the `Head, neutral` knob; `Sphere radius (m)` takes
its place and starts at 6. The eye elevation bounds moved to 60/60.

**Why** the previous solve met two conditions at once, so it had to move the camera in and out
to do it: 6.9 m at −10 down to 2.6 m at −45. A camera that dollies while the player is only
steering is the thing that reads as "the camera is doing something". Fixing the radius removes
the freedom that was being spent on it.

**The solve got simpler, not harder.** One unknown and one condition. With the eye at
`R(cos e, sin e)` and the feet at the centre of that circle, asking for the fighter to sit a
given angle below the crosshair is `A·cos(e) + B·sin(e) = C` — the `R²` terms cancel — which is
the standard shape that collapses to a single cosine. Two roots, an `acos` either side of a
lead angle, and the camera is the flatter one that is genuinely behind the fighter. The
two-circle radical-line construction it replaces was correct but was doing twice the work for a
question that only had one unknown in it.

**What the geometry insists on, which fixing the radius did not fix.** The crosshair sits where
the aim ray meets the ground, which walks in from about 7 m ahead at −10 to 1.2 m at −45. The
camera is trying to open a gap between the fighter and that mark, and the aim is closing it. On
a sphere of radius `R` the widest *any* eye sees the pair is `atan(mark / R)`, so:

| Aim | Mark ahead | Most the sphere can open | Where the feet land |
| --- | --- | --- | --- |
| −10 | 7.1 m | over half the screen | 5% |
| −15 | 4.7 m | over half | 6% |
| −20 | 3.4 m | over half | 15% |
| −25 | 2.7 m | 40% | 21% |
| −30 | 2.2 m | 33% | 26% |
| −45 | 1.2 m | 19% | 35% |
| −85 | 0.1 m | 2% | 49% |

Two different limits bite down that list. Above about −20 the sphere could open more than half
a screen, but only from an eye swung past vertical, so what actually stops it is the **eye
ceiling** at 60 degrees. Below that the **sphere itself** is the limit and the ceiling is
irrelevant. Either way the 5% waypoint holds to about −15 at six metres and then the fighter
rides up the screen whatever the rig does. This is not the fixed sphere's fault — the previous version bought the
same waypoint by dollying to 2.6 m, and *no* fixed radius satisfies the zone as written: 5% at
−45 wants 2.5 m, and the fighter filling only a fifth of the screen wants about 9 m. The zone
as prescribed asks for both.

**The floor zone turned out to cost nothing.** Its waypoint is "pan until the camera points at
the fighter's feet", and the camera already points at the crosshair's mark, which is itself
sweeping onto the feet as the player looks down. So the *view* pans onto them with the eye
staying exactly where it is. Setting the elevation floor equal to the ceiling makes the whole
look-down range one unmoving camera, and the fighter walks from 5% to 49% of the screen without
the eye travelling a centimetre.

**That also removed a snap.** With the two bounds apart, the last degree and a half of look-down
used to swing the eye about five metres, chasing the final one percent of "feet exactly on the
crosshair" — a waypoint that is within a hand's breadth of satisfied from anywhere by then.
`the_camera_never_jumps_as_the_aim_sweeps` now sweeps four hundred samples across the whole
range and holds the eye to a fifth of the sphere per degree; the fastest thing left is the
handover into the fighter's head, which is a designed sprint.

**Verdict** open. Measured and looked at, at −10, −27 and −45: low and small, then clear of the
reticle, then mid-screen with the crosshair on the chest, which is what aiming a metre from your
own feet has to look like. The number most likely to want moving is the sphere radius, and the
table above says what it buys.

### 2026-09-12 — the eye has to keep moving, and the floor zone needs its own reason to

**Changed** sphere 6 m → 4 m; eye elevation bounds 60/60 → 40/89; and the floor zone now walks
the eye down toward its floor itself, easing from the framing's own answer at −45 to lying along
the fighter's feet at −85.

**Why** reported: past −45 the camera only panned. It was meant to keep working around the
sphere *as well*, the pan being what the floor zone adds on top. Two separate things were
stopping it, and only one of them was a number.

**The one that was my mistake.** Setting the elevation floor equal to the ceiling pinned the eye
outright. The previous entry argued that was elegant — the floor zone's waypoint is met for free,
because the camera points at a mark that is itself sweeping onto the feet — and the waypoint
*is* met. It is not the whole zone. A camera that stops moving while the player can feel they
are still turning reads as the rig giving up, and no amount of the framing coming out right
makes up for it.

**The one that was geometry, and is the useful finding.** From a sphere of radius `R` the widest
any eye sees the fighter and the crosshair's mark is `atan(mark / R)`, and the mark comes in from
about 7 m ahead at −10 to 1.2 m at −45. Ask for a wider gap than that and the solve **saturates**:
it parks the eye against the top of the sphere, where it answers nothing. Saturation is the
failure mode to watch for, and it is invisible to a framing test — a parked eye that happens to
be in the right place still frames correctly. It is why `the_neutral_zone_works_the_eye_around_
the_sphere` exists alongside the framing test, and why the floor zone needed a mechanism rather
than a number: below −35 at any playable radius, the framing has nothing left to say.

**So the floor zone walks the eye down itself.** It eases from the framing's own answer at the
handover — so there is no seam by construction — to the elevation floor at the bottom of the
range. The pan rides on top: the camera is pointed at the mark, the mark is sweeping onto the
feet, so the view comes round to the fighter while the eye comes down. Two motions, which is
what the zone was always described as.

| Aim | Feet | Eye elevation |
| --- | --- | --- |
| −10 | 5% | 41° |
| −20 | 5% | 58° |
| −27 | 5% | 73° |
| −45 | 22% | 89° |
| −55 | 32% | 77° |
| −65 | 39% | 65° |
| −85 | 48% | 40° |

**Why four metres and not less.** The neutral zone is reachable down to about −28 at 4 m, −45 at
2.5 m, and the whole prescription lands exactly at 2.1 m. But the radius is also how big the
fighter is drawn: at 2.5 m a 1.8 m body fills three-quarters of the frame and the crosshair sits
buried in their chest, which is a worse version of the complaint that started all this. Four
metres puts the feet at 5% and the head at 28% at the aim the rig rests at — which is the 5%-to-
25% framing originally asked for — and holds it over the band actually used for aiming at people
and at ground a few metres ahead.

**Verdict** open. The two tests that matter are the eye ones: at least 25 degrees of sweep around
the sphere across the reachable neutral zone, and at least half a radius of travel across the
floor zone while the feet climb a fifth of the screen. The pinned tuning fails the second with
"the eye only travelled 0.00 m", which is exactly the report.

### 2026-09-12 — the camera is an orbit with a tilt, and nothing is solved

**Changed** the whole rig. The eye no longer satisfies a condition; it is placed by a
subtraction. Each zone names a sphere — centre, radius, tilt — and the eye sits at
`tilt - pitch` around it. Sphere 7 m below the horizon, contracting to 0.2 m at the head above
it. The camera points down the look axis rather than at the aim point.

**Why** three attempts at solving the eye from the framing all ended the same way: the condition
becomes unreachable partway down the range, the solve saturates, and the eye parks against a
limit where it stops answering the mouse. Reported twice as "the camera stops moving", and both
times the fix I reached for was a number.

**The thing I had backwards.** The sphere is centred on the thing being framed, so the line from
the eye to that centre *is* the radius the eye is standing on — whichever way round the sphere
it has walked. Turn the view up off that line by a fixed angle and the centre lands at a fixed
place on the screen, at every eye position, for free. **The framing is a consequence of the tilt,
not a condition on the position.** Which leaves the position free to be the mouse, directly, at
one degree of orbit per degree of mouse, with nothing that can saturate. Every previous version
of this file describing a solve was solving a problem that did not need to exist.

**What it costs, and it is not small.** The camera no longer points at the ability's landing
point — it points down the look axis, which is what the prescription asks for. So the crosshair
and the spot a grounded ability lands on are no longer the same place:

| Aim | Crosshair marks | Ability lands | Apart |
| --- | --- | --- | --- |
| −10 | 18.0 m ahead | 7.1 m | 10.9 m |
| −27 | 6.9 m ahead | 2.5 m | 4.4 m |
| −45 | 4.4 m ahead | 1.2 m | 3.2 m |
| −70 | 1.3 m ahead | 0.5 m | 0.8 m |

The two rays are parallel — same direction, different origin — so the miss is the eye's offset
from the chest, and it only closes where the sphere has contracted onto the head. Closing it
properly means the aim tracing from the *eye* rather than from the chest, which makes the
camera's geometry simulation state: it would go into the checksum, peers would have to agree on
it, and the personal distance setting could not scale it any more. That is an architecture
decision rather than a tuning one, so it is written down here rather than taken.

**Verdict** open, and deliberately not merged on its own. The camera is exactly the prescription
and measures out at every waypoint; the aiming correspondence is the open question.

### 2026-09-12 — the crosshair is the aim, so the eye is in the simulation

**Changed** the aiming ray starts at the eye instead of at the fighter's chest, and
`sim::camera` places the eye, so the camera's geometry is simulation state. Camera knobs are in
`oven::hash` now. Camera distance stopped being a personal setting.

**Why** the previous entry shipped a camera that framed exactly as prescribed and left the
reticle sitting four metres from where a grounded ability actually landed. Both rays had the
right *direction* and different origins, so they never converged — parallel lines do not meet.
The targeting rule had already been written down and settles it: work out what the player is
pointing at, then draw the line from the ability's origin to it.

**Measured, aimed at open ground, reach 20 m:**

| Aim | Crosshair | Lands | Apart |
| --- | --- | --- | --- |
| −10 | 18.0 m | 14.0 m | 4.0 m — the range sphere, correctly |
| −20 | 9.14 m | 9.14 m | **0.00 m** |
| −27 | 6.88 m | 6.88 m | **0.00 m** |
| −45 | 4.42 m | 4.42 m | **0.00 m** |
| −85 | 0.00 m | 0.00 m | **0.00 m** |

Exact wherever the crosshair is inside the ability's reach, and clamped to the reach beyond it,
which is the rule as written.

**What it cost, which is not nothing.** Camera numbers decide where abilities land, so they are
gameplay numbers: hashed, shared, and a peer tuned differently now desyncs loudly instead of
quietly placing things somewhere else. The personal distance setting had to go with it — it
scaled the sphere, the sphere is the eye, and the eye is the aim. Field of view survived only
because the *framing* is measured against a tuned field of view of its own, so a player's choice
changes what is projected and never where the eye is.

**Two things moved that were not asked for, and are worth knowing.** Aiming down brings the
reticle in more slowly than it used to, because the ray starts seven metres behind and above the
fighter rather than at their chest: the reticle reaches their own feet at about −85 rather than
−45. And **a stone can no longer be raised directly underneath another** — pointing at where its
base would be means pointing at the stone, and a stone you point at is a surface you land on
top of. Aimed at its foot the new one comes up against its near face and still shoulders it
aside, which is the interaction the stone physics was built for; it is the dead-centre lift that
is now out of reach.

**Verdict** open. The contract the whole aiming pass exists for is exact again, measured rather
than argued, and the camera keeps the orbit from the previous entry unchanged.

### 2026-09-12 — the Blood mage's kit is its mechanic now

**Changed** the whole of the class's implemented kit, and the first implementation of the
mechanic it has been described by since it was written down.

| Key | Was | Is |
| --- | --- | --- |
| `LMB` | Rend, a melee poke | **Bloodletter** — a blade out and back, cutting on both passes |
| `Shift+LMB` | Black spike | **Rend**, moved down and given committed weight |
| `Q` | Reaper's debt | **Grasp** — four arms out in a cone that converge, rooting on all four |
| `E` | nothing at all | **Black spike**, at 9 m instead of 2.5 and a 30-frame cast instead of 18 |

And every one of the four now has a **health cost** and a **leech percentage** in the move
table: 15/40% for the auto up to 120/30% for the spike, against a thousand-point bar.

**Why** the class was described as "everything costs health and the good outcomes give it
back" and not one line of that existed in the simulation. Its abilities were free, they
returned nothing, and the one thing on the roster that was supposed to be a resource loop was
four ordinary attacks with a red colour scheme.

**Three things were broken rather than missing, and they are worth separating out:**

- **The spike drained nobody in a hunt.** Effects were applied to fighters and the creature
  was not one, so a Blood mage hunting alone put a spike in the ground, drained an empty patch
  of arena and got nothing. Half a kit doing nothing in one of the game's two modes, invisible
  because the versus tests passed. Fixed for every effect, so the fire pillar burns the
  creature too now — it did not before either.
- **Friendly fire was on for hazards.** The same fix opened it: a drain field was about to
  become the one thing in the game that could kill a team-mate. Effects now go through the
  same "is there a creature" condition direct hits already use, rather than a second flag that
  could get out of step with the first.
- **The spike had no spike.** It was drawn as a twelve-centimetre stain on the floor, which is
  a thing you find out about by standing in it. It is a cone standing in a disc now, at
  `spike_height`, and the field is tested as a slab of that height rather than as an
  infinitely tall cylinder — so it can be jumped over, and what you see is what catches you.

**Why the spike moved to `E`.** Shift + click means "the committed version of your attack" on
every class, and the spike is not that — it is a placement. Meanwhile `E` is the class
mechanic and the Blood mage's mechanic is *health*, which is not a thing you press a key to
change, so her `E` did nothing for the whole of a match. This cost a fourth column in the move
table, which five classes leave empty. That is the price and it is worth it: the alternative
was a slot that means one thing on five classes and another on the sixth.

**Why the auto is a returning blade.** It is the archive's "low CD ability", and it is the
simplest possible statement of the class: throw something away, get it back if things go
well. The payment arriving **on the catch** rather than on the cut is what makes an auto
attack a small commitment instead of a free poke — the blade is in the air for forty-eight
frames and the health is not yours until it comes home.

**Why the spike's return is continuous.** The archive pays out when the last tether breaks.
Nobody has built tethers, and a lump sum at the end is an ability you survive a timer to
collect on rather than one you build a fight around. Thirty per cent per drain tick means a
Blood mage standing in a fight is being paid the whole time it is up.

**The one number that had to move twice.** The Grasp's root started at 26 frames against the
arms' own 24 frames of hitstun, which made it invisible — it expired inside the stun that
delivered it. It is 40 now, and `a_root_outlives_the_hitstun_that_delivers_it` pins the
relationship so it cannot silently invert again during tuning.

**Verdict** open. The frame data holds every property in `feel.rs`, including a new one that
says a Blood mage ability thrown perfectly must return more than it cost — which the Grasp
failed at 35% leech and passes at 55%. None of it has been played. The costs in particular
are a guess: the class is downstream of TTK, and what fraction of a health bar a cast should
represent is exactly the question a prototype answers and a document cannot.

### 2026-09-13 — why the drain's healing is invisible, and it is not the bug

**Found** the field's return being reported as missing a second time, after the bug that was
actually causing it had been fixed. The second cause is not a bug at all, and it is worth a
dated entry because it will be reported a third time otherwise.

**Health cannot go over the bar, and the eruption gets there first.** The spike costs sixty,
the eruption returns fifty-nine of it on the frame it lands, and every tick of the field after
that is clamped away. Measured, with a target standing in the field for its whole life:

| Cast at | Eruption returns | Field returns |
| --- | --- | --- |
| 1000 / 1000 | +59 | **+1** |
| 700 / 1000 | +59 | +90 |

So the ability reads as broken in exactly the situation anybody tests it in — the first cast of
a fresh round, at full health — and works from the moment you have taken a hit.

**Which is arguably the class working.** She heals when she is hurt and gains nothing when she
is whole, so the spike is nearly free at the top of the bar and a large swing when she needs
one. That is a good shape and nobody designed it; it fell out of the cost and the leech being
close to equal.

**If it should be felt at full health**, the eruption is what eats the headroom, and the
written design already says what to do: the spike *returns a share of everything it drains*,
and arrival damage is not a drain. Stopping the eruption leeching would leave the room for the
field to fill. It needs a second leech number — one move has one today — and it cuts what the
ability returns overall, so it is a decision rather than a correction. Left to the next tuning
pass.

**Verdict** no change. Written down, and the kit document carries the table.


### 2026-09-13 — a Grasp that closes pulls you in

**Changed** `grab_hold` on Grasp means something now. Catch somebody with every one of the four
arms and they are hauled to the caster's arm's length, held for twenty frames, and rooted for
twenty more after the hands open.

**Why** the knob had been set to 20 in a bake and was doing nothing at all: the arms are an
effect, and the effect delivery path hard-coded `grabs: 0`. It carried damage, stun, blockstun,
knockback and launch, and dropped the grab on the floor. A table that can be edited and is not
read is worse than a table with a gap in it.

**The thing that decided the design.** The obvious implementation — every arm grabs — does not
work, and the reason is worth writing down because it is not a balance argument. The arms do
not all land on the same frame:

```
f38  arms landed: [1, 3]      the bottom pair
f39  arms landed: [0, 1, 2, 3]  the top pair, one frame later
```

A grab drags its victim to the caster. So a grab on the first contact moves them ten metres out
from under the arms still in flight, the top pair miss, and `parts_landed == GRASP_ARMS` is
never true — **the grab would silently delete the root**. The two payoffs go on the same
condition because the first one eats the second otherwise.

That turns out to be the better ability anyway. One or two arms is damage and you stay where you
are; all four and the cone closes, takes you with it, and leaves you in melee range of somebody
whose next swing is worth 1.4× against anything that cannot move. Rend is thirty-six frames end
to end and the window is forty, so exactly one of them fits — which is the shape a read should
pay out in.

**How it is tested.** A sweep rather than a fixture. The interesting positions are a hand's
width apart — the arms converge, so four arms and two arms are about a metre from each other —
and a test that picked one of them would be pinned to today's cone width rather than to the
rule. `only_a_full_grasp_catches_anybody` walks the victim across the cone and asserts the
biconditional at every step: held exactly when all four landed, rooted exactly when all four
landed, and it fails if the sweep never sees both cases.

**Verdict** open. The reach is ten metres, which makes this the longest pull in the game by a
distance; if it is too much, the reach is the first knob and the hold is the second.


### 2026-09-13 — the field was draining the creature into thin air, and the kit hit twice as hard as it meant to

**Changed** two things, and only one of them is tuning.

**The bug.** A Blood mage's black spike, standing in a hunt, took health off the Ridgeback and
returned her none of it. The two field effects called the creature-damage path and **discarded
what it told them**:

```rust
self.gore_the_creature(effect, 0, effect.pos, volume.radius);   // returns the damage dealt
```

Every other way she deals damage pays her: a swing, a blade in the air, an arm of a Grasp, a
field ticking on a *fighter*. Fields on the creature did not, so half her economy was missing
in one of the game's two modes.

Two things hid it, and both are worth naming because they will hide the next one:

- **Versus never sees it.** A field only meets the creature in a hunt, and the versus tests are
  where the drain was proved to work.
- **The eruption pays out on the same cast.** The spike hits once when it arrives, that hit
  leeches correctly, and it lands a few frames before the field's first tick. `assert!(health >
  before)` over a window containing both is satisfied by the wrong one. The test now starts
  measuring *after* the eruption is over, and it fails if the payment is removed — checked by
  removing it.

**The number the bug cost, on the way past.** `hits again every` was set to 1 on the spike
while chasing this, on the reasonable-looking guess that it was what made a persistent drain
persist. It is not: it is the re-hit interval for the **move's own hitbox** during its active
frames, and the spike's window is four frames, so it turned one eruption into four or five. The
field's clock is `effects.damage tick interval` and always was.

**The tuning.** With the eruption multiplied by five and a Grasp at 95 per arm, one cast of the
spike was 64% of a health bar and a Grasp was 38%. Halved, with the health costs halved beside
them so that **every ratio the last pass tuned is untouched**:

| | damage | cost | returned | dmg/cost | back/cost |
| --- | --- | --- | --- | --- | --- |
| Bloodletter | 80 → 40 | 15 → 8 | 32 → 16 | 5.33 → 5.00 | 2.13 → 2.00 |
| Rend | 130 → 65 | 60 → 30 | 65 → 32 | 2.17 → 2.17 | 1.08 → 1.07 |
| Grasp | 380 → 192 | 90 → 45 | 209 → 105 | 4.22 → 4.27 | 2.32 → 2.33 |
| Black spike | 640 → 320 | 120 → 60 | 377 → 188 | 5.33 → 5.33 | 3.14 → 3.13 |

The drift is integer rounding on two costs and nothing else. The spike's eruption absorbs the
re-hit going away: forty dealt five times is one hit of a hundred, halved from two hundred, so
reverting the accident and halving the damage are the same edit. The field's own tick went 22 →
11 with it.

**Two tests restored and one added.** A merge two days ago dropped
`the_blood_mage_pays_for_everything_and_nobody_else_pays_for_anything`,
`a_root_outlives_the_hitstun_that_delivers_it` and the bounds on the disabled multiplier —
which are precisely the assertions that keep a bake like this honest, and they were gone for
the bake that needed them. They are back, and `best_case` understands re-hit now.

The new one is `the_blood_mage_does_not_kill_in_two_buttons`, and it is the one that would have
caught this: **her per-hit numbers say very little about what a cast is worth.** Every ability
she has connects several times — two passes, four arms, twenty ticks — so 95 in the table is
380 in the hand. Nothing in the table looked wrong.

**Verdict** open. The ratios are the ones that were played and liked; only the scale moved.


### 2026-09-12 — the Blood mage's root has something on the other side of it

**Changed** a Blood mage's damage is multiplied by **1.4 against anything that cannot move**.
Disabled means rooted, staggered, held, or a creature on its side. One knob,
`disabled_damage_mul`, under Blood mage.

**Why** the entry above gave the class a root and left it as its own reward. Four arms of a
Grasp is the most expensive thing in the kit, the root is forty frames, and landing it bought
you forty frames of somebody standing still — which is worth something, but not ninety health
and twenty frames of recovery. The archive has the answer and has had it since 2016: *naturally
deals increased damage on disabled enemies*. Until this week the class had no disable of its
own, so the trait would have been a bonus against a team-mate's crowd control. It has one now.

**What counts, and the one exclusion that is the whole definition.** Hitstun is **not** a
disable. It happens on every hit anybody lands, so counting it would make the trait "increased
damage from the second hit onward" — a flat damage bonus in a costume, needing no read at all.
What is on the list is what `ability-spec.md` calls a hard stop, and the design only allows
those behind a hard condition:

| Disabled | Earned by |
| --- | --- |
| Rooted | every arm of a Grasp |
| Staggered | a parry |
| Held | a grab |
| Toppled | breaking the creature's poise, which is what the climb is for |

Blockstun is deliberately absent. They blocked, which was the correct decision, and paying the
attacker for it would make guarding worse than standing still.

**One function, five callers.** A swing, a blade in the air, an arm of a Grasp, a field
ticking, and all of the same against the creature. They were five separate pieces of damage
arithmetic and the multiplier goes through one `preying()` in all of them — a class trait that
applied to three of a class's four abilities would not be a trait, it would be a bug somebody
finds in a match.

**The two relationships that had to be pinned.** The bonus is bounded between 1.2 and 2: below
the floor nobody feels it and the Grasp is a root with no payoff, above the ceiling one read
ends the round. And **the root has to outlast her fastest startup**, or there is nothing she
can land inside it — forty frames against Bloodletter's seven and Rend's fourteen, so both
fit.

**The awkward part, and it is in the test rather than the game.** Comparing damage against a
toppled Ridgeback to damage against a standing one is not a fair comparison by default: a
toppled creature lies lower and pitched, so the same swing lands on a different part, and the
hide's vulnerability differs part to part. The fixture freezes the animal, searches for a spot
where the claw reaches the *same part* whether it is up or down, and stands the fighter there.
Worth writing down because the first two versions measured geometry and reported it as the
rule being broken.

**Verdict** open, like everything else in the class this week. 1.4 is a guess inside a bounded
range; whether the root is long enough to actually use is the play question, and if it is not,
the root's length is the first knob and the bonus is the second.


### 2026-09-12 — the zones hand over instead of swapping

**Changed** each zone's ramp is eased in and out, over a share of its own span given by a new
per-zone percentage. Floor 100, the turn 50, the handover 50; the neutral zone and first person
hold still and have nothing to ease.

**Why** reported: the transitions felt unpolished — the camera suddenly starts behaving
differently. That is exactly right, and the measurement says why. Every version of this rig has
held the eye's **position** together across a boundary. What none of them held together was its
**speed**:

| Boundary | Before | After |
| --- | --- | --- |
| −45 | 0.086 → 0.162 m/deg | 0.135 → 0.162, no step |
| −10 | 0.160 → 0.275 | eases across 0.16 → 0.27 |
| 0 | 0.270 → 0.921 | eases across |
| +10 | 0.900 → **0.000** | eases to a stop |

The +10 one is the worst and the most telling: the eye is sweeping at nearly a metre per degree
and then stops dead, because the handover's contraction hits the end of its ramp. Nothing jumps,
and it still feels like something did.

**Why easing the ramp rather than averaging two zones.** The first attempt was the literal
reading — blend the two zones' cameras across a window straddling the boundary — and it does not
work, for a reason worth writing down. **Outside its own band a zone is frozen at the waypoint it
was heading for**, which is exactly its neighbour's value, so the two zones being blended are
identical on one side of every boundary and the average changes nothing there. Worse, blending a
ramping zone against its own frozen endpoint is *algebraically the same thing* as remapping that
zone's ramp — so the window was already an easing, just one centred on the wrong place: it
reached full weight at the boundary instead of zero, which left the kink exactly where it started.

Put the easing inside the ramp and every boundary is covered by whichever side is actually
moving. The curve is the cubic `u²(2 − u)`: flat where it starts, and arriving at exactly the
gradient of the straight line it rejoins, so the two meet without a corner.

**Found on the way, and fixed:** `the_neutral_zone_holds_the_fighter_low` was already failing on
main. The framing field of view was baked to 57 while the renderer draws at 58, so the feet land
at 16.7% of the screen where the knob asks for 16. That is the design working — the framing has
its own field of view precisely so that a player widening theirs cannot move their aim — but the
test was comparing a framing-space waypoint against a render-space measurement. It converts
between them now, and the mismatch is documented rather than assumed away.

**Verdict** open. `the_eye_never_changes_pace_abruptly_at_a_zone_boundary` is the new guard: it
compares the change in pace at each boundary against an ordinary step of the mouse elsewhere, and
with the easing removed it fails at level with thirteen times the ordinary change.

### 2026-09-12 — the Elementalist's auto became a line

**Changed** the auto from a flat circle at a fixed distance in front of her to a **beam**: an
instant ray from her chest along the crosshair, out to the move's own reach. Its `reach` went
4 m → 9 m and its `radius` 0.7 → 0.35 — longer and thinner, because it is a line now. Hitstun
14 → 0 and knockback 2 → 0. `bolt_aim_range`, `fire_bolt_damage_(x)` and `fire_bolt_knockback_(x)`
are gone; seven knobs for a real fire-bolt projectile replace them.

**Why** the complaint was that aiming up did nothing: *"even when I aim upwards, the auto attack
still just follows along the ground."* It did, and the reason was one function. Every trace the
move used — against a stone, against a fire pillar, against a body — went through a flat,
height-free ray test, so the pitch of the aim was thrown away before anything was compared. The
shot went the same distance along the ground whatever the crosshair said, and the overlay drew
the same upright cylinder a fixed distance ahead, which is what made it look correct and behave
wrongly at the same time.

**The fix is a shape, not a special case.** `math::ray_hits_cylinder` is a real
three-dimensional ray against an upright cylinder with both caps, and a fighter, a stone and each
slab of a fire pillar are all upright cylinders. The aim resolver already traced stones that way;
now everything does, and the flat version is deleted rather than left around to be used again by
mistake. The arena's boxes went the same way into `math::ray_hits_box`, which is also what lets
the beam ask the Ridgeback which *part* a line reaches first.

**What it meets first is the whole move** — a fighter, a structure, or fire — rather than the old
two-way "is it aimed through a structure or a pillar" with the fighter check bolted on separately.
Three outcomes and one comparison is both smaller and the thing a player can actually state.

**The fighter case is the design change worth arguing about.** It does small damage, it takes the
move they were charging, and it hands their frames straight back: no hitstun, no stagger, no
shove. That breaks `landing_a_hit_keeps_the_initiative_or_resets_neutral`, which is a real
property and not one to wave away — so the test now excludes moves that hand out no stun at all
and a new one, `a_move_that_never_stuns_is_the_cheapest_thing_its_class_throws`, states the price:
such a move must be minus on hit and must be the smallest hit in its class. What it buys is an
interrupt, and a move that bought an interrupt *and* damage would beat the moves that pay stun for
theirs. Blockstun stayed at 6: "no stagger" is about landing it, and guard is still worth holding.

**The fire interaction is a projectile now, not a longer instant hit.** It used to be the same
hitscan shot with its damage and knockback multiplied and its range quietly swapped for the
20 m aim range — a poke that could cross the arena instantly, which is not a poke. A pillar
**lights** a bolt instead: 38 m/s, 0.3 m across, 24 m of range, 70 damage, 9 frames of stagger,
and it starts *at the pillar*. Starting it at her hand was the tempting simplification and it
would have made the whole interaction invisible.

**The picture and the rule come from the same place.** `state::hitbox` is a capsule between two
points rather than a sphere at one — a swing is the case where both ends coincide — so the game,
the debug overlay and the browser tool all draw the volume that was tested. The shot is drawn as
the thin cylinder it is, and the body tilts on to the aim through spine, chest, shoulders and
head, which is what the bolt clip's own author's note had been asking for: the off hand was "the
only thing in the pose that says which way the bolt went".

**Also fixed on the way.** `nothing_is_dirty_before_anything_is_touched` was racing the one
mutating Oven test about one run in fifteen under load — a pre-existing flake, reproduced 14 times
in 200 runs on the commit before this work. The readers take the same lock as the writer now.

**Verdict** open — none of the seven new numbers has been played against, and the beam's 9 m is a
guess at "short-to-middle". The two properties worth watching are whether the interrupt is strong
enough to be worth the total lack of pressure, and whether a pillar plus an auto is too easy a
long-range poke for a class that is supposed to want you at terrain range.

**Still open from "the autos are due a pass, as a set":** the melee classes' autos, and the timing
pass across all six. This closed the Elementalist's.

### 2026-09-12 — one aiming model, written down and enforced

**Changed** every decision about where an ability goes now comes from
`crates/sim/src/aim.rs`, through one of two functions. The specification is the new
[aiming.md](aiming.md). `crates/sim/tests/one_aim.rs` fails the build if anything else in the
simulation reaches for a ray-against-shape primitive, for the camera's eye, or for the look
direction.

**Why** aiming had been got wrong three times, and the third time was mine. The mistake has
the same shape every time: someone needs to know where an ability should go, works it out next
to the ability that needs it, and writes a ray from the **chest** along the **look angle**.
That ray is *parallel* to the crosshair's and parallel rays never converge — the reticle sits
on one spot and the ability goes to another, by metres, and the error grows with distance.

It had survived this long because grounded abilities were separately settled onto the floor,
which hides it: a fire pillar traced from the chest and one traced from the eye land in
roughly the same place once both are dropped to the ground. Building something that *flies* on
the same sentence is what exposed it.

**The model.** One raycast, from the camera through the crosshair, ignoring anything behind
the character model. It meets terrain, other players, monsters, structures, and the ability's
own max-range sphere; whatever it reaches first is what the player is pointing at. Then
exactly two kinds of skillshot:

- **grounded** — on the ground, cast exactly there; at the sphere, max range on the ground in
  the mouse's direction; on anything else, the floor beneath it. If it travels, from the
  character to that point.
- **not grounded** — on the ground, that spot raised straight up to the height the shot leaves
  at, so it flies level over the place the crosshair is on; on anything else, the point of
  intersection exactly. Straight line from the caster, and that line is its whole reach.

A melee swing is neither and is named as such, because "a sword is a body moving" is a rule
somebody would otherwise delete by accident.

**Three things fell out of it that are worth recording.**

*Fire is not on the aiming ray's list.* You can see through flame, so a pillar must never
steal the crosshair — but a shot that travels through one still notices it. Separating "where
is the player pointing" from "what is in the way of the thing they threw" is what makes both
true at once, and it is now two functions rather than one confused one.

*A level look does not point at the enemy's chest.* The camera sits above the shoulder, so at
level pitch the reticle is above head height and a shot goes over them. That is correct — it
is how a third-person camera works — but every test fixture in the suite had been written
assuming otherwise, which is a good measure of how thoroughly the old model had leaked. They
aim by sweeping for the angle that puts the crosshair on the thing now, which is what a player
does and is robust against the camera being retuned.

*The Bulwark's thrown shield had the same bug*, quietly, and is fixed by the same change: it
flies at what the crosshair is on rather than along the look angle from the chest.

**Also:** the move table gained a `flies at the crosshair` flag, so every move states which of
the three kinds it is rather than leaving each caller to work it out. `Player` carries one
`aim_path` instead of a target and a direction that could disagree — one object cannot drift
from itself.

**Verdict** open on feel; settled on structure. Nobody has played against the corrected
aim yet. What is worth watching: whether the beam ending *on* what the crosshair found —
rather than always running its full range — reads as the shot being eaten by scenery, and
whether needing to aim down slightly to hit someone at your own height is comfortable or
merely correct.
---

### 2026-09-12 — the Champion's weapon stopped being a number

**Changed** the class rebuilt. The form toggle and its nine reach/damage/recovery
multipliers are deleted; the three weapons are the three mouse buttons, each with its own
moves on the ground, in the air and out of a Rush — ten moves in total. Rush is built, on
`E`. The uppercut moved from `Q` to Rush + hammer. Autos have shaped hitboxes for the first
time.

**Why** the class's whole premise is *choosing a distance*, and nothing about playing it
made you choose one. All three forms threw the same three moves at the same three heights;
the form multiplied the numbers. That is the diagnosis worth keeping, because it is not
about this class:

> A multiplier cannot make two moves feel different, because it does not change what they
> do — it changes how much. A spear with 1.55× reach is a sword that reaches further.

What separates weapons is **shape**. A sword goes across, a hammer goes down, a spear goes
out — three different questions about where the other player is standing, and none of them
is a coefficient. So the hitbox stopped being a disc at arm's length and became a **capsule
that moves**: a line from the hand to the head of the weapon, swept over the active frames.

**Verdict** open, and already load-bearing: two thirds of the tuning below exists because
the capsule made height matter for the first time.

### 2026-09-12 — a sword that sweeps at chest height misses a low ridge

**Changed** the flat sweep is thrown from 0.7 of the cast height and travels 0.03 turns
below level (`champion.sweep_thrown_from`, `champion.sweep_travels_below_level`), rather
than from the chest, dead level.

**Why** the hunt harness caught it before a person could have. With the sweep thrown level
from the chest, the scripted hunter stopped being able to break the Ridgeback's poise at
all — zero topples across six hunts, where the old disc broke it reliably. The ridge is a
35 cm strip lying on the animal's back, and a sword swept at chest height genuinely passes
over it. That is correct physics and it made the climb pointless.

It is also what the animation has always said the move is: `champion.rs` calls Sweep "a low
horizontal cut… the hands stay at hip height". The hitbox was simply not doing what the
clip was doing. This is the first time the two have been able to disagree, because it is
the first time the hitbox has had a height.

**Verdict** kept. Topples are back and they come from the swing rather than from standing
nearby.

### 2026-09-12 — 113 and 120, or: why the poke's damage is 66

**Changed** the Champion's sword from 95 to 66, and the other autos with it — hammer 48,
spear 58.

**Why** worth writing down because the number is not arbitrary and looks it. The
Ridgeback's ridge multiplies damage by 1.75 and it flinches at 120. The old Sweep did 65,
which is 113.75 on the ridge — **just under**. A sword at 95 does 166, which flinches it
every single hit, and a creature you can keep permanently flinched never bucks you off: the
hunter got on once, stayed for 1590 frames, took zero damage, and killed it in 35 seconds.
Six hunts out of six.

One damage number crossing one threshold turned a fight into a treadmill. The fix is
one number, but the lesson is that `flinch_threshold` and `vuln_ridge` between them draw a
line across every class's poke damage, and nothing in the code says so.

**Verdict** kept. 1 hunt won out of 6, topples in most of them, rides ending in bucks.
Worth revisiting as a *creature* number rather than a fighter one — a flinch that could be
sustained indefinitely is the real bug.

### 2026-09-12 — the uppercut as a combo rather than a button

**Changed** Uppercut is no longer the class special thrown from standing (16f startup,
committed, on `Q`). It is Rush + middle click: 8f startup, no slowing of the dash, it holds
its victim for 26 frames and carries them up, and pressing space once during the hold takes
both fighters higher.

**Why** the old one did not feel good and the reason is that it was a *commitment to the
air* rather than a *continuation*. Sixteen frames of telegraph from a standstill, and if it
missed you were airborne, helpless, and had announced it. Nothing about being in the air
was a reward, because you got there by committing to getting there.

Out of a Rush it is the opposite: you are already moving, the dash paid for the approach,
and the only decision left is whether to spend the charge. Then the extra leap makes the
height itself a choice made *after* it connects, which is the one moment in an exchange
when a player has information nobody else has.

**Verdict** open. The leap is the part to watch — it may want to be spendable more than
once, or to cost something.

### 2026-09-12 — the takeoff to flight handover was a cut

**Changed** the last three frames of `jump_takeoff` blend into the flight pose they are
about to become.

**Why** found by the Champion rebuild rather than aimed at. The animation continuity guard
went from 0.428 m in one frame to 0.462 against a 0.45 bar, and the frame it failed on was
an airborne fighter doing nothing at all. The join between the takeoff clip and the
rise/apex/fall selection is a hard switch *inside one shape*, so the crossfade never saw it
and never softened it — and how bad it looked depended on how fast you were travelling when
you left the floor. Fine most of the time, a visible hitch on a jump out of a sprint.

**Verdict** kept. Worst discontinuity across a 600-frame scripted match is back under the
bar, and this one is a real seam rather than a threshold that needed raising.
### 2026-09-12 — every move declares its line of effect

**Changed** the move table gained a `line of effect` field, and three moves changed kind:
Fissure and Judgement to **grounded**, Lance to **skillshot**. `cargo run -p sim --bin
frametable` prints the column.

**Why** the aiming pass left the *kind* inferred: a move was grounded if what it left behind
was grounded, a skillshot if a flag said so, and a swing otherwise. That answered correctly for
the two abilities that plant something and quietly called everything else a swing. Going
through the roster against the kit documents found three that are not:

| Move | Kit says | Was aimed as | Now |
| --- | --- | --- | --- |
| Fissure | "a skillshot that races forward through the ground… spawns a structure at the point of impact" | swing, 7 m reach | grounded |
| Lance | "line skillshot" in both forms | swing, 4 m reach | skillshot |
| Judgement | "a delayed area strike… range medium" | swing, 3 m reach | grounded |

All three were bubbles hung several metres off the body, pointing wherever it happened to be
facing. None of them is *built* yet — Fissure does not travel, Lance is not a line, Judgement
has no delay — so what changed today is only where their volumes appear, which is now the
place the crosshair is on rather than a fixed step ahead.

**The inference is gone rather than fixed.** Deriving the answer from the effect was the sort
of rule that is right until the first ability that does not fit, and then silently wrong.
What survives from it is a *test*: `one_aim.rs` asserts that a move planting something
grounded is aimed at the ground, and that a move throwing something that travels is aimed
through the air. Those directions are always true; the reverse is not, because Fissure plants
a structure, which belongs to the mechanic rather than to the effects array.

**Found and not fixed: Guillotine lotus.** Its range is "at the shadow" — the blades erupt
where the Reaver put the mechanic. That is not any of the three: the player aimed when they
placed the shadow, not when they threw the move. It is currently a swing with a reach of
**zero**, which puts its volume on the caster's own body, so it is wrong however the question
is answered. Recorded in [aiming.md](aiming.md) under Open rather than guessed at.

**Also considered and rejected:** asserting that a swing's reach may not exceed roughly twice
its radius. It catches the "hole in front" the log already records above — a one-circle hit
test with reach past its own radius has a gap nothing can be hit in — but that is a property
of the hit test rather than of the aiming, and the rule as written failed Rend at 2.6 m
against 1.2 m, which is a tuning question and not a miscategorisation. Left alone.

**Verdict** structural, and open on feel. Nobody has thrown the three retargeted moves.

### 2026-09-12 — a swing is aimed too, with a dead zone

**Changed** melee no longer comes out flat. A swing's yaw is still the body's facing; its
**pitch follows the camera outside a dead zone below the horizon**:

```text
   above the horizon      follows exactly
   the first 45° below    stays level -- the standard arc in front of the character
   further down           follows what is left over
```

So −45° is the same swing as 0°, −46° is that swing tilted one degree down. New knob,
`aim.swing_stays_level_to (deg down)`, and a new line of effect, `aim::swing_path`.

**Why** "aim direction for melee matters a lot in the air and on hills" — and it does: a swing
pinned to the horizontal misses things plainly in front of you the moment either fighter
leaves the flat. The reason it had been pinned was the opposite error, and the dead zone is
what answers it: **the camera sits above the shoulder, so looking at somebody standing at your
own height means looking slightly down at them.** A swing that followed the camera exactly
would tilt into the floor in the most common situation in the game. Neither "ignore pitch" nor
"follow pitch" is right; the dead zone is, and it costs one number.

Written as a sum rather than a branch — `max(pitch, 0) + min(pitch + dead, 0)` — so the two
halves cannot disagree about the boundary. There is no step at the edge: a test sweeps a tenth
of a degree at a time across it and fails on any jump over 0.4°.

**Guillotine lotus got a fourth line of effect: at the mechanic.** Its kit entry has always
said "Range: at the shadow", and it was declared a swing with a reach of *zero* — so its
volume came out on the Reaver's own chest and the move did nothing it was written to do. The
player aims it when they *place* the shadow; throwing it only cashes that in, and re-aiming it
at the throw would delete the reason shadow placement is a decision. The volume follows the
shadow live, because the Reaver can recall it while the blades are out.

That makes four lines of effect, all of them functions in `aim.rs`: two that start with the
crosshair's raycast, and two pointed by something the player decided earlier.

**The animation follows.** A swing's tilt arrives at the renderer already dead-zoned, as the
angle the attack actually came out at, so the same pose layer the Elementalist's beam uses now
serves melee. A grounded cast is deliberately *not* tilted — a pillar comes out of the floor
and the caster is gesturing at the place, so looking down to plant one must not double her
over.

**Verdict** open. Nobody has swung at anything on a slope or in the air yet, and 45° is a
guess — one number for a grapple at arm's length and a spear at 1.55× reach, which may well
want to differ.

### 2026-09-12 — the dead zone is a standing rule

Merging the Champion's air game into the dead zone broke the class immediately:
`the_combo_the_class_is_built_around_is_playable` failed, because the aerial spike only
connects at **45° of tilt or more** and the look-down limit is 85°. Subtract a 45° dead zone
and the most tilt a falling Champion can reach is 40. The move became unthrowable — not worse,
unavailable.

The fix is not a smaller number. It is that the dead zone was only ever an answer to a
*grounded* fact: the camera sits above the shoulder, so looking at somebody standing on your
own floor means looking slightly down at them. Off the floor there is no shared floor to
correct for, and the thing under your reticle genuinely is below you. So `aim::swing_path`
takes `grounded`, and airborne swings follow the camera exactly, all the way down.

This is the split main's own swing shapes already make — in the air the Champion's fan is
thrown *around* the aim rather than in front of the body — and it is what the brief asked for:
"aim direction for melee matters a lot in the air and on hills."

**Verdict** open, same as the entry above. 45° on the ground is still a guess, and now the
question of whether a fighter who has just left the ground wants the zone to fade rather than
vanish is a real one. Nobody has played it.

### 2026-09-13 — bodies come off the aiming ray

**The report:** "attacking a large monster is awkward because the crosshairs tend to sit high,
so the attacks aim high if close in."

Measured before changing anything, with a hunter standing five metres from the creature's
centre — which is nose to nose, because the animal is four metres long from centre to snout.
Its **head was the first thing the camera's ray met at every look angle in a sweep from 40°
below the horizon to 40° above**, including aiming squarely at the dirt, at a point roughly
1.1 m in front of her and 3 m up. So every skillshot she threw came out as a stub about a
metre long pointed into the sky, at exactly the range where you cannot miss.

Not a tuning problem. The ray answers **"which place in the world is under the crosshair"**,
and a body is not a place — it is a thing standing in one. Putting bodies on the list made the
aim point jump to the surface of whatever was between the player and the ground, and for a big
animal that surface is metres above the thing they meant to hit. So other fighters and the
creature came off the list. Terrain, structures and the ability's own max-range sphere stay.

Nothing is lost, because *what a shot runs into* was always a separate question, asked along
the ability's own path rather than along the camera's ray. The two were never the same line —
the camera is behind and above — so a body the camera could not see was always still a body
the shot went through. Put the reticle on somebody and the shot still reaches them; what
changed is that the aim point is the ground behind them, so a level look is a level shot.

**What it buys, measured after:** from the same spot, a level look now runs into the
creature's barrel at 2.4 m — the flank, which is what a player standing on the ground is
actually trying to hit. Looking up walks the shot to the neck and then the head; looking down
past 25° puts it on the dirt in front of the animal, which is where it was pointed.

Three test fixtures had quietly depended on the old rule and were saying something they did
not mean:

- `beam.rs` read "the crosshair is on them" off the raycast. It now means what a player means
  by it — the line the reticle picks goes through them.
- `effects.rs` aimed at *half a body height above the arena floor* rather than above the
  target's own feet, which is a different point entirely for somebody standing on a platform.
- The same fixture aimed at where it had just teleported the target, one frame before the
  world dropped them onto the platform under them.

**Verdict** open, and one thing to watch: a fighter standing on open ground is now aimed at
through the floor behind them, so a shot at somebody backed against a wall ends on the wall
rather than on them. Both hit. Nobody has played it.


### 2026-09-13 — the Dual mage got both her arms

**Changed** the kit on the buttons. Left click is the **dark auto**, right click is the
**light auto**, `shift` + left is Lance, `Q` is Judgement, and `E` casts a new move,
**Sweep**. Five moves where there were three, and both mouse buttons are attacks.

Right click was doing nothing on this class. `want_guard` asks for a shield in hand and she
has no shield, so half of the mechanic — *right click moves you lighter* — had no input at
all, and the meter could only be driven one way. `E` was also dead, for the same reason the
Blood mage's was before Black spike: the mechanic is a meter steered by which button attacks,
so there is no state for a key to toggle.

**Why the autos come out of the arms.** The class holds two forces apart, one in each arm,
and the only information the player has about which one they just threw is which arm threw it
and which way the bar moved. Both volumes leaving from the middle of the chest would make
that unreadable. So a move now declares a **hand** next to its shape (`moves::hand`), and
`aim::hand_origin` steps the swing's origin out to that shoulder. Everything else in the game
is `Hand::Centre` and is untouched.

The sides are the **skeleton's**, not the world's, and that is worth writing down because it
looks like a bug until you check: the body is authored `+Z` forward with its left arm at
`-X`, which is a left-handed frame in a right-handed world, so the arm the renderer calls the
left one is drawn on the side a quarter turn *toward* strafe-right. Following the skeleton is
the only choice that matters — what an animation and a hitbox have to agree about is which
arm the player can see swinging — and `view/tests/kinematics.rs` now fails if the two ever
disagree. Left as it is rather than fixed: unmirroring the model means negating the sideways
coordinate of every authored key in every clip, which is a change with no visible payoff and
a large blast radius.

**The wing.** A new hit shape, `Shape::Wing`. It starts a little behind the fist, sweeps
outward — away from the body, on whichever side the arm is — and **grows** to the move's whole
reach across the active window, so the tip travels a spiral rather than an arc. Two and a half
arm lengths at full extension, which `view/tests/kinematics.rs` checks against the Dual mage's
own build rather than against a number typed twice.

It is its own shape rather than a swing with a big arc for two reasons that are the same
reason: a swing's head is at a fixed reach and a swing's inner end is at the shoulder. Both of
those are what make a swing *safe to step inside*, and the wing is meant to be the opposite —
the class is long and thin and loses to anyone who has closed.

Both autos share one `arc`. The **hand supplies its sign** (`aim::Hand::outward`), so the
mirror is structural rather than two knobs somebody has to keep equal and opposite.

**Steering, corrected.** The autos now steer **on contact** and everything else on the press,
which is what the design document has always said and what the implementation did not do —
before this, swinging a poke at thin air walked the bar. And the side comes from the *move*
rather than from the input bits: `shift` + left click has a modifier and a side in it, and
reading the bits meant deciding which won. `moves::dual::side` answers it once. A move with no
side — `Q`, `E` — pushes you further along the path you are already on, and does nothing at
dead centre, which is the rule the document states for scroll click and both-click.

**The animation.** The autos are one punch read twice: `Pose::other_arm` mirrors everything
above the hips and re-plants the feet where they were, so a left jab and a right cross come
off one set of keys. Mirroring the *stance* as well was the first attempt and is wrong — every
clip in that file has to start and end on the idle's own stance, so a mirrored first frame
swaps the character's footing on the frame the punch starts and swaps it back on the frame it
ends.

Sweep took three passes to get through the continuity ceiling, and the third one is the
correct animation rather than a concession: the arms now cross the front **during the active
frames** rather than before them, because that is when the hit volume crosses. The first two
versions had the body arrive early and then wait, which is both a 0.4 m per frame hand and a
lie about where the danger is.

**Verdict** open on everything with a number in it. Nobody has played it. The specific
questions: whether the wing's outward opening reads as a wing or as a wild swing, whether 50°
of arc is enough to feel like it wraps, whether the punch at five frames of startup is too
fast to see which arm it was, and whether Sweep at twelve frames is a real answer to somebody
inside the punches or just a slower one.
### 2026-09-13 — the Shadow Reaver's second body

The class's whole kit was rebuilt around one change, and the change is a deletion: **the
shadow can no longer be absent.**

**Changed**

- `Mechanic::Shadow` went from `Option<V3>` to a body with four states -- attending her,
  going out, waiting, coming home. There is no "nowhere".
- The mechanic became a **move** rather than an instant, in a fourth slot in the table:
  *Send shadow* (on `E` at first; see the entry below),
  8/3/14, reach 9 m, damage 70 on the way home. The shadow flies out in ten frames and stops;
  pressed again it dashes home at 34 m/s through anybody in the way, cutting once and slowing
  them to 0.55x.
- The leash went from 8 m to **12 m**, and had to: the throw reaches 9, so at 8 the shadow
  turned round on the frame it landed. A leash shorter than the throw is not a tuning
  mistake, it is the setup deleting itself.
- **Guillotine lotus** stopped being a disc at the shadow and became six blades that erupt
  along curved paths (4.5 m, 7 frames), hang open for 40, and chase the shadow home over 26,
  dealing 70% of what they dealt going out. 40 damage a blade, which is deliberately small:
  six numbers can land at once.
- **The shadow copies her swings**, 4 frames later, at **25%** of her damage, from wherever
  it stands.
- The forward dodge, thrown with the crosshair on the shadow, became the dash to it: 34 m/s
  constant, invulnerable, and arriving collects the shadow.
- Executioner picked up **right click**, which was dead on a class with no shield. Swapped
  back a day later; see below.

**Why** two reasons, and the second is the one that mattered.

The stated one: the class read as a setup class that spends most of a match with no setup.
`None` meant no swap, no Guillotine, no line -- and the fix the kit document had already
reached for, *the baseline dash creates the shadow*, only papered over it.

The one found while building it: **`Option` was making the code worse in the same shape it
was making the class worse.** Every ability that read the mechanic carried a branch for the
case where the mechanic did not exist, and every one of those branches was a design question
nobody had answered. Deleting the case deleted the branches.

**What the numbers are for.** The 25% is the class in one number: holding the shadow is a
flat 1.25x on everything her body does, and sending it out trades that quarter for a second
threat somewhere she is not. That is a real decision every few seconds, which is what a
mechanic is supposed to be. The 40-per-blade is a guess bounded from above: standing exactly
on the shadow through a whole lotus is six blades out and six back, which is 240 plus 168 of
a thousand, and that is meant to be the execute rather than the opening.

**Two implementation notes worth keeping**, because both were bugs first:

- The blades are tested as **swept lines**, not as points. The eruption crosses 4.5 m in 7
  frames and is fastest on the first of them, so a blade sampled as a ball starts the frame
  at the shadow's feet and ends it a metre past whoever was standing there. The one victim
  the ability is named for was the one it missed.
- The echo is **a move index and an age**, and the shadow's own startup/active/recovery are
  derived from the same table hers come from. A second state machine would have to agree with
  the first, and eventually would not.

**Verdict** open, and there is a lot here to play. Three specific worries:

1. **The lotus dragged home may be too much.** It is two buttons, it covers the length of the
   arena, and it hits everything twice. That is the intended fantasy; whether it is a fair
   one is a question for a person.
2. **The attending shadow may be hard to read.** It stands 0.9 m behind her, which from a
   camera sitting directly behind her is exactly the direction that overlaps. It separates the
   moment she moves or turns, and `reaver.shadow_trails_her_by` is the knob if it does not
   separate enough.
3. **Right click doing two things across the roster** -- guard on four classes, an attack on
   two -- is now a real inconsistency rather than a Champion-shaped exception. It is the
   cheapest of the three to reverse.


### 2026-09-14 — the Reaver's two buttons, swapped

**Changed** right click sends the shadow, `E` throws Executioner. It was the other way round
for a day.

**Why** nothing about the moves, and everything about which hand is doing what. Sending the
shadow is a **placement**: a grounded cast at a patch of floor the player picked, and where
that floor is is the decision the whole class is made of. Executioner is a swing off the
body — yaw from the facing, pitch from the camera — and reads the crosshair as an angle
rather than as a place.

Sentence six of the control grammar is *the mouse means where*. Putting the aimed half on
the mouse and the unaimed half on the key is that sentence applied, and the first
arrangement had it backwards for no reason beyond `E` being the mechanic key everywhere
else.

The specific thing that made the first arrangement feel wrong, and the one worth writing
down: **placing something with the hand that is not holding the mouse means committing to a
spot you are about to stop looking at.** You press `E`, and the pointing you did a frame ago
is already stale, because the mouse never stopped moving. On right click the press and the
aim are the same gesture.

**What it costs.** The Reaver is now the one class where `E` carries something that is not
the mechanic, which makes the grammar's fifth sentence slightly less true than it was. The
honest split is two rules rather than one — *a mechanic is an ability when pressing it is
not free*, and *which button it lands on is the crosshair's question* — and both are now in
controls.md.

It also leaves Deadly mistake with nowhere to go: right click ignores `shift`, and `shift` +
`E` is Executioner. That was true of the previous arrangement too, in mirror image.

**Verdict** open. It is a two-line change and reversible, which is most of why it was worth
trying rather than arguing about.

### 2026-09-13 — the wing became a section of a torus

**Changed** the Dual mage's autos from a line that reached out of the fist and grew, to
**a chunk of a horizontal ring around her that sweeps from behind to in front**. The active
window went 4 → 6 frames and the recovery 11 → 9 to pay for it, so the frame advantage is
unchanged: +1 on hit, −6 on block.

```
before   a capsule from just behind the fist, sweeping ~50 deg outward and
         growing from a third of its reach to all of it
now      a ring centred on her own axis, inner arc 0.26 m and outer 1.65 m,
         appearing 151 deg behind her on the punching arm's side and arriving
         directly in front of the fist six frames later
```

**Why** the first version read as an arm attack with a long arm. The class is a vessel holding
two forces, and what comes out of it should not be shaped like a limb — it should be shaped
like something that was already circling her and got let out. A ring does that and a spoke
does not, and the difference is where the volume *starts*: behind, where the player cannot see
it coming, rather than at the fist where they were already looking.

**The volume out on any one frame is the section's radius**, not a curved shape, and that is
not a compromise: a radius of an annulus is straight, so the straight capsule the hit test
already understands *is* the section at that angle. The ring is what the sweep carves. Six
frames at 30 degrees each, with the reach threshold on top, leaves no angular gap for somebody
to stand in.

**Two of its numbers are now stated against her own body** — the inner arc passes through
where the punching elbow starts, and the outer is two to three times further out than the fist
gets, measured from that elbow. Neither is a thing the simulation can check, so
`view/tests/kinematics.rs` reads them off the baked clip: 0.26 m at the elbow, 0.78 m at full
extension, and the reach of 1.65 m is 2.7× the travel. Retiming the punch or re-authoring the
cock moves the check with it. The two Oven knobs the growing version needed collapsed into one
(`wing_inner`), because a section that does not grow has only an inside.

**The plane is the floor's while she is standing**, which makes this the one attack in the game
that ignores the camera's pitch outright. Airborne it tilts with the aim, which is the split
`swing_base` already makes for a flat sweep thrown off the ground.

**Verdict** open. The specific worries: 151 degrees behind her may be so far back that the
first half of every auto is wasted on empty air, and a ring with a 0.26 m hole is a shape you
can beat by standing *on* the mage, which no other melee move in the game rewards.

### 2026-09-13 — the wing opens, the tip pays, and the bar is a bar

Five things on the Dual mage, from playing her.

**The wing is a real section of a torus now, and it opens.** It used to be the section's
radius sweeping round at a constant width; it is an angle that **grows from nothing to a
hundred and thirteen degrees** over the active window, with the leading edge coming round
toward the front. The volume is `math::Sector` — the first thing in the game that is not a
capsule — and both the hit test and the overlay read it, because a straight line through a
curve either misses the inside of it or claims the outside.

**Why bother**: the sweeping version read as a blade. An opening one reads as a wing, which is
the fantasy — the beings inside her extending the movement past where an arm could take it.
The shape had been carrying that idea and not showing it.

**The last frame is the tip, and it hits 1.75×.** The wing opens to most of its arc and stops
short; the tip covers the rest and arrives straight ahead on the final frame. So the only
thing that reaches the point directly in front of her at full extension *is* the tip. That
makes it a spacing decision rather than a bonus on a frame number — the body of the wing is
for somebody already on top of you, the tip is for somebody who thought they were out of
range. The overlay draws it in its own colour, because a decision you cannot see the result of
is not one anybody learns.

Getting there took one correction worth recording. The first version had the wing reach the
front on the frame *before* the tip, so a body standing there was caught by the wing and the
tipper could never land on anybody standing still. Two frames of the shared `swing_progress`
saturate at the end, which is right for a weapon arriving and wrong for a shape whose last
frame is meant to be a distinct event; the wing counts its own frames now.

**`Q` stopped being gated.** Judgement needed the bar deep before it would come out, which
meant the class special did *nothing at all* for the opening of every match — the player
pressing it could not tell an ability from an empty binding. A special you cannot press is not
a special. What the gate was protecting has to come back as power rather than availability,
and that is the next thing this class needs: **nothing scales with depth yet**, which is the
founding idea of the whole mechanic.

**The bar picks sides differently.** The autos have sides; nothing else does. Landing one sets
which force she is *carrying*, and every other input is made of that force and pushes the bar
that way. The old rule — the button that threw it picks the side — could not answer for `Q`
and `E`, which have no side, and answering "further along the way you were going" made the
keys feel like they were guessing. Autos move five, casts move twelve; the damage-scaled
formula that was there before was a knob nobody could find.

**And there is a real bar to look at.** Two-poled, filled out from the centre, deep thresholds
marked, and its border in the colour of the force she carries — which is deliberately a
*different* question from which side of the bar she is on. She can be deep in the dark and
still light, having just landed one light auto, and until she lands a dark one everything she
casts is light. The number in the mechanic line was unreadable in a fight, and the thing it
was reporting is what the player steers with every click.

**Ascension is a clock.** It had no exit at all: reaching the end of the bar burned her down
to one health and went on burning, with no timer, no stun, no reset, and no signal that
anything had happened. Now driving the bar to either end starts three seconds, drains about
seventy per cent of a health bar across them, pins the meter, and ends by putting her back at
the centre staggered. Everything else the design asks of it — the refund on hitting, the
larger form of every ability, the graduated stun — is still unbuilt. This is the shape, not
the feature.

**Verdict** open on all five. The specific worries: a hundred and thirteen degrees opening in
six frames may be too fast to read as an opening at all; the tip may be so much better than
the body of the wing that spacing for it is the only correct way to throw the move; and an
ungated finisher with no depth scaling makes centre a perfectly good place to stand, which is
the thing the whole class is built to punish.

### 2026-09-13 — the bar did not move, and the reason was a rule that reads well

**Reported from play:** "still not getting any movement of the bar with my attacks on dual
mage." Reproduced in one test — a mage standing where she spawns, eight metres from anybody,
pressing each of her five buttons five times:

```
LMB  dark auto   -> meter 0, carrying none
RMB  light auto  -> meter 0, carrying none
S+L  lance       -> meter 0, carrying none
Q    judgement   -> meter 0, carrying none
E    sweep       -> meter 0, carrying none
```

Every button on the class, and the mechanic never moved. Two rules, each defensible alone,
that multiply to nothing:

- **The autos steered on contact only.** With nothing in reach they steered nothing, which is
  exactly what "a whiff steers nothing" says and exactly what makes it unusable — a player
  with no target has no way to see the mechanic exist, and neither has anybody tuning it.
- **Casts took their direction from the force she was carrying, and she carried none** until
  an auto *landed*. So the casts multiplied by zero as well.

Either one alone would have been survivable. Together they made a class whose entire identity
is a resource into a class with no resource.

**Changed.** Steering happens on the **press**, for everything, autos included. And she is
always carrying one of the two forces — dark to start, which is arbitrary between two
symmetric things and is not nothing.

**What that costs.** "Landing the far-side auto is the fast way back toward centre" is a real
idea: it is what forced this class into melee exactly when it is deepest and most fragile, and
it is gone. The obvious replacement was a **bonus for landing** — the press moves you,
connecting moves you again — which keeps the pull toward melee and still lets a player in an
empty arena see their own mechanic work.

**The lesson worth keeping** is not about this class. It is that a rule which says *nothing
happens unless* needs a second rule saying what happens the rest of the time, and both of
these said "nothing". The test that now guards it does not check a number: it checks that
**every button on the class moves the bar with nothing in range.**

**Verdict** kept, and **the landing bonus is not being built.** Played against, the pull
toward melee is already there without it: she is frail, her reach is short to middling, and
staying in the band where she can trade while watching the bar is enough to manage at once.
A second rule about where the resource moves would be a rule to learn rather than a decision
to make. Steering is one sentence now — throw something, the bar moves — and the difficulty
lives where the player already is, in her body and her spacing.

Depth scaling is still the open hole, and it is a bigger one than this ever was.

### 2026-09-13 — the Grasp is aimed with time, and its catch is a trip

**Changed** three things about Grasp, which together turn it from a ten-metre snare into the
class's one setup tool.

```
before   press Q -> arms fly to the move's reach -> anything all four catch is
         teleported to the caster's arm's length, held 20f, and rooted 40f
now      hold Q up to 30f -> a marker travels 3 m to 10 m in front of you ->
         let go and the arms converge where it was -> anything all four catch
         is bound 10f where it stood, hauled in at 40 m/s, and free the frame
         the hold ends (26f in total)
```

**Why the channel.** The move had one range and it was the wrong one most of the time: at ten
metres it sailed past anybody standing at seven, and there was no way to ask for seven. Range
wants to be a decision, and the only input left to make it with is *how long the button is
down* — every other axis of the control scheme is already spent. Holding a cast button is new
grammar, so it means exactly one thing and the move table carries it: `Channel, longest hold`
and `Channel, reach at no hold` are two more columns beside `startup` and `reach`, not a
Blood-mage special case. A second channelled move inherits the whole mechanism.

**The marker is the far end of `aim_path` and nothing else.** It is re-solved every frame of
the wind-up by the same `sim::aim::skillshot_path` call the released move uses, with the reach
the hold has bought so far. That is deliberate to the point of being the design: the codebase
has three separate incidents of a reticle and an ability disagreeing because two pieces of
arithmetic were kept in step by hand. There is one object here, the renderer reads its `to`,
and there is nothing to keep in step. The one number that does get stored, `Player::channelled`,
is the *solved path's length* rather than the reach that was asked for — so a wall in the way
shortens the marker and the arms identically.

**A channel resolves instead of the countdown, not before it.** The first version ran
`step_channel` and then fell through to the ordinary input handling, which read the same
held button, called `begin_move` again, and charged the caster for the ability once per frame
of the wind-up. `casting_costs_the_blood_mage_health` caught it at 90 health for a 45-health
move.

**Why the haul.** The old grab put its victim at the caster's arm's length on the frame it
landed, which reads as the game moving somebody rather than as an ability landing on them. It
is now a bind — about a sixth of a second where nothing moves at all — and then a trip at
forty metres a second, which crosses nine metres in fourteen frames. The bind is the part that
sells it: a pause before the pull is what makes the pull look like a consequence.

**The root came off entirely, and `Player::rooted` went with it.** The catch used to be a hold
followed by a root, and the root was the longer half. But "the target regains the ability to
move immediately after the grasp ends" is the trade that makes a hard stop fair, and a root on
the end of it is the opposite. Nothing else in the game applied a root — the Bulwark's
soft-control lattice is still unbuilt — so the field, its method, and the three movement gates
that read it are gone. `disabled()` is now `Stagger | Held`, which is a shorter sentence for
the same set.

**The whole catch is now shorter than her most expensive cast takes to come out** (26 frames
against Black spike's 30), and that inverts the old feel test. It used to assert the root
outlasted her *fastest* move's startup, so there was something to land inside it. It now
asserts the hold is shorter than her *dearest* move's startup, so there is nothing she can
start on reaction to it. The ability is for dragging somebody into a spike that is already in
the ground, and the punishment for a miss is that you paid forty-five health and put nobody
anywhere.

**One number is load-bearing in a way that is easy to miss.** The hold has to outlast the
haul: `(26 − 10) frames × 40 m/s ÷ 60 = 10.7 m` against the 9 m a full-range catch has to
cross. If that slips the other way, a long Grasp drops its victim mid-air halfway home, and it
fails silently at short range. `a_grasp_always_finishes_hauling_before_it_lets_go` holds the
four knobs together.

**Verdict** open. The specific worries: half a second of channel may be long enough that a
competent opponent simply walks out of the cone while watching the marker, which would make
the move worse at every range than the fixed ten metres was at one. And the pre-commitment the
design asks for — spike first, then Grasp — depends on the spike being worth casting at nobody
in particular, which is a question about Black spike rather than about this.

### 2026-09-13 — the wing became a blade, and the tip became a ball

**Changed** the Dual mage's autos, on every axis of their shape. The band: `wing_inner` from
0.16 of the reach to **0.75**, and `radius` from 0.45 m to **0.2 m**. The ring: reach from
1.65 m to **2.1 m**, arc from 0.42 turns to **0.22**, and the middle of it moved off her — 0.3
of the reach toward the *other* arm (`wing_offside`, new) and 0.1 of it forward (`wing_ahead`,
new). Where it stops: 0.073 turns off her centre line toward the punching hand
(`wing_finish`, new) instead of dead ahead. And the tip: a **bubble** of `wing_tip_radius`
(new, 0.5 m) at the foremost point of the ring, instead of the last slice of the section.

**Why** the shape was doing three things it was not meant to be doing, and each one had the
same root — it was described as a blade and built as a region.

*It was a filled disc.* The band ran from her own elbow (0.26 m) to full range on every frame.
With the hit test's slack on top — the attack's 0.45 m plus a body's 0.5 m — the hole was
gone entirely: the volume was a solid 150° wedge two metres across, and every part of it hit
for the same amount. Nothing about that is a blade. Three quarters out, and a fifth as thick,
leaves a band that is actually a band: it now comes to 0.91 m off her axis at its nearest,
which is just past where the fist finishes, and a body still has to be roughly where the blade
is rather than merely in the same quadrant as it.

*It was a circle drawn round her feet.* The ring was centred on her, so every point of it was
the same distance away and 150° of it wrapped most of the way around her. Shortening the arc
alone does not fix that — a short arc on a ring you are standing in the middle of is still a
piece of a halo. What fixes it is moving the middle: with it 0.63 m toward her other arm and
0.21 m forward, the blade comes in at 1.5 m beside the punching fist and swings out to 2.1 m
in front, so the distance from her *changes* along the sweep. Larger radius and a narrower
angle then make it shallow rather than round. Those three go together; any one of them on its
own does nothing much.

*Both autos finished in the same place.* The section closed on straight ahead, so the dark and
light punches — which are told apart by which arm threw them, and that is the entire mechanic
— ended on the same point of her sternum. It now finishes in front of its own hand: 0.30 m off
the centre line, where the hand is 0.18 m off it.

*And the "tip" was the widest thing the move had.* It was the last 38° of the section, at full
radius: metres of arc, catching the whole front of her, easier to land than the wing it was
meant to be a reward for. It is a ball at the end of the blade now — one frame, half a metre,
at the one point out in front that the wing deliberately stops short of. The spacing story
comes out clean: inside about 1.8 m the body of the wing catches you in front, past that only
the tip does.

**Everything above is a knob**, which is the other half of this change. Four new ones in the
Oven under *Dual mage* — `wing_offside`, `wing_ahead`, `wing_finish`, `wing_tip_radius` — and
the three that place the ring (reach, arc, radius) were already per-move. Numbers this
interdependent cannot be found by arithmetic; they have to be dragged while the move is in the
air. The one trap is that reach, arc and radius are **two** rows each, one per auto, and
moving one without the other silently unmirrors the class: `crates/sim/tests/dual_mage.rs`
fails if that happens, but it fails at the test rather than in the moment.

**The arena draws the band now**, not just its leading edge. That edge used to be a line from
her elbow to full range, which was a reasonable stand-in for the volume; with the band thin it
is a half-metre stub out at the rim, and the move went nearly invisible outside the debug
overlay. `place_wings` lays twelve radial bars along `hitbox.sector` — the same shape the hit
test reads — so the thing swept past you is the thing that decided whether you were hit.

**Verdict** open, and the numbers above are a starting position rather than an answer. The
specific worries, in order: 0.22 turns opening over six frames may now be too *little* travel
to read as an opening at all; the band may be thin enough that the auto whiffs against a
moving target often enough to make steering the meter frustrating, which would be the one
failure this class cannot absorb; and a ball tip with a body's radius of slack on it may still
be more forgiving than a tip should be.

### 2026-09-13 — Cataclysm stopped inventing hitboxes

**Changed** what Cataclysm does to a structure and to a fire pillar, without touching what
decides *whether* it hits either one.

A destroyed structure used to go up in `blast_cone`: an instant cone test of its own, with two
knobs of its own (`cataclysm_cone_cos`, `cataclysm_blast_radius`) that answered a question
none of the game's other attacks needed answered the same way. It is `crate::debris` now — the
structure breaks into seven pieces, fanned along the beam's own line with `debris_spread`, each
a small thrown projectile with a real flight time. What connects depends on range and on
standing inside the fan, the way a real spray does, rather than on standing inside a bubble
that already existed by the time anyone saw it.

A fire pillar torn loose used to become a `FireTornado` struct in its own array
(`crate::tornado`), with its own pull radius, its own damage, and its own stagger — a second,
nearly-identical description of a fire pillar's hitbox sitting a few files away from the real
one. It is `EffectKind::FireTornado` now, the same `Effect` slot the pillar already occupied,
reusing `pillar_volumes()` and the pillar's own `pillar_damage` tick outright (see
`state::burn_the_pillar`, shared by both). The only new number is `tornado_pull`; the pull
radius is just `pillar_volumes().0.radius`, because asking "how far does its pull reach" and
"how far does its burn reach" as two different knobs was answering the same question twice and
risking two different answers to it.

**Why** — reported after playing it: the tornado felt like a new hazard bolted onto the pillar
rather than the pillar itself let loose, and the blast's instantaneous cone gave a destroyed
structure no visible moment between "there" and "everyone around it is already hit." Both were
symptoms of the same thing, a hitbox invented for the occasion instead of reused from one that
already existed and was already trusted.

**Removed** five scalars (`CataclysmConeCos`, `CataclysmBlastRadius`, `TornadoPullRadius`,
`TornadoDamage`, `TornadoStagger`) and the whole `crate::tornado` module. **Added** eight —
`DebrisSpeed`, `DebrisRange`, `DebrisRadius`, `DebrisSpread`, `DebrisDamage`, `DebrisStagger`,
`DebrisBlockstun`, `DebrisKnockback` — and `crate::debris`, built the same way `crate::bolt`
is: a real velocity, stepped frame by frame, because a thrown thing is not a placed one and
`crate::effects`' rule against a velocity was never about this.

**Verdict** not yet played against another person. The shotgun's spread (`debris_spread`,
1/16 turn either side of the beam) and per-piece damage are first guesses — what "close range
is a wall of debris, far range is a couple of stray pieces" actually feels like at the stick
has not been tested.

**Corrected the same day.** The first version of the fan rotated the beam's own horizontal
bearing and left its pitch untouched — the same mistake `aim.rs` exists to keep out of the
game, a ray built from a fixed axis rather than from the line of effect itself, here reappearing
one level down from where that file already guards. Aimed level it looked right and was
accidental; aimed up or down the pieces all kept the beam's own pitch and only fanned out
sideways, which is a slice of a horizontal plane, not a cone. Fixed by building the fan out of
`crate::math::frame_about` instead — sideways and up **square to the beam itself**, however it
is pitched, the same construction the Grasp's arms already spread around their own line of
effect with — and pinned by `the_debris_cone_stands_in_space_rather_than_lying_flat`, which
aims up and checks that the pieces do not all share the beam's own pitch back.

### 2026-09-13 — the Ridgeback, rebuilt

**Changed** the creature is about a third larger and stands four and a half
metres at the back on long legs; ten welded boxes became an eighteen-bone
skeleton with eighteen parts, animated through the factory; a second weak point
(the nape) and four breakable feet; a stumble between the flinch and the topple;
recent-damage thresholds for crowd control and for interrupts; per-move
lockouts.

**Why** the fight had three problems a player would name in the first minute.
The animal read as fifteen cubes glued together, because it *was* — its legs
never moved. Getting on it was a free action from the tail, so the climb was not
a decision. And the back was where the fight happened: ride share ran to 70% and
the ground game was optional.

**The height is in its legs, not its bulk, and that is the whole design.** A
standing full hop reaches 4.14 m; the back sits at 4.57. So the back is out of
reach, and the *only* part of the animal a fighter on the floor can touch is its
feet. That one geometric fact is what turns the ground phase from a chore into a
route: break a foot and it goes down on a knee for nearly two seconds with its
shoulders at 2.35 m. Making it *longer* instead would have cost the arena more
room than it has; making the legs longer cost nothing and produced the ground
game for free.

**What the harness caught, and what it did not.** `legs broken: 0` sat in the
fight report through three separate changes to the hunter's station before the
cause turned up, and the report could not tell the two possible causes apart.
Adding `damage into feet` and `worst foot` took an afternoon of guessing down to
one run: the bot was hitting nothing at all. **A level shot from somebody on the
floor goes under the belly.** The creature is on stilts and the old station was
three and a half metres out, where there is no creature at that height. A
measurement that cannot distinguish "never tried" from "tried and failed" is
worth about as much as no measurement.

**Two animation bugs that were gameplay bugs.** Both are the same shape: the
grip test reads *acceleration*, so anything that puts a corner in the pose
throws people.

- The baked table stores samples and reads them back with a lerp, so every join
  between samples is a corner. At twelve samples per phase a 34-frame shake had
  three frames between corners and threw braced riders on single frames that had
  nothing to do with how hard the animal was moving. Thirty-two samples — about
  one per frame of the longest phase — is now the rule, and the sample count is
  documented as a balance number rather than a file-size one.
- The shake's last startup key and its first whip key were both authored exactly
  on the phase boundary. Two keys at the same instant with different poses are a
  *step*, and a step is an arbitrarily large acceleration. It threw braced
  riders off the hips before the shake had started. The design document had
  already recorded this lesson once, about the old procedural pose, and it was
  re-learned anyway.

**A third that was neither.** Riders standing where two mountable parts overlap
ping-ponged between them once a frame — each swap moves the body a few
centimetres, which the buck reads as an enormous acceleration. The parts overlap
on purpose (a staircase with gaps is not a staircase), so the fix was in the two
rules that decide what you are standing on: a tread you could *step onto* is a
floor rather than a wall, and the step-up probe looks **upward only**.

**Reverted: the slam as a body slam.** Widening its hit volume to a 5.2 m ring
around the creature so it would reach its own back made standing anywhere near
it lethal — four slams is a dead fighter — and the scripted hunter died at 37
seconds having dealt 900 damage. Put back to a front slam, and the rule it was
trying to buy is now stated the other way round and pinned by a test:
**nothing the creature throws can reach its own back.** A rider is threatened by
the buck and by nothing else. That is a better rule than the one it replaced,
because it is what makes riding a phase with its own vocabulary rather than the
ground game at a different altitude.

**Reverted: the tail sweep as a mount route.** The tail attaches at 3.6 m on a
long-legged animal, so no amount of drooping it during the sweep's recovery
brings its *base* low enough to matter — the sweep's tip goes to the floor and
the part you stand on does not. The claim came out of the design document. The
sweep earns its keep a different way: its hitbox is 1.6 m and jumping it needs a
*held* jump, which is a precision test the tapped hop the bot was doing does not
pass.

**The thresholds.** `strain` is damage taken recently, decaying a couple of per
cent a frame, so a burst fills it and a trickle does not. Above one bar the
creature is susceptible to crowd control, weakened; above a higher one, a hit
breaks it out of what it is doing, live hitbox included. Both bars fall by up to
70% as its health does. The intent is the arc of a hunt — methodical while it is
fresh, frantic once it is not — and the reason it is a threshold rather than an
immunity is that half of every kit is otherwise dead weight in a hunt, and the
two halves of the game stop teaching each other anything.

**Verdict** open, and specifically open on three things. Ride share fell from
around 70% to 17%, which is the change this was most meant to produce, but 17%
may now be too *little* — the climb is expensive and the reward may not be worth
the trip. The tail hop has twenty centimetres of margin beside an animal that is
turning, and it is the only route up that does not have to be earned; it may be
the only one anyone finds, or it may be too hard to find at all. And the scripted
hunter now wins five of six where it used to win about half, which is the bot
getting a second plan rather than the creature getting easier — but a bot that
wins is a worse measuring instrument than one that does not.

### 2026-09-13 — the debris cone starts at the middle, and stops where it should

**Changed** two things about Cataclysm's debris, reported the same day the cone fix landed.

`stones::destroy` used to report a stone's `at` — its base, on the floor — as the point its
debris radiates from. A neutral, level cast throws roughly half its pieces on the downward
side of the cone, and a piece that starts on the floor and immediately points down is inside
the ground on the very first frame it exists rather than a moment later. It now reports the
stone's middle instead: `at.y` plus half of `standing_height()`. Nothing about the cone itself
changed; the point it radiates from just moved to the point that is actually inside the thing
that broke.

**Verified**, not changed: a piece already stopped dead at the first stone, fighter or the
quarry it met, per `debris::step`'s existing match on `Contact`. That was reported back as a
requirement worth pinning rather than a bug, so `debris_shatters_on_the_first_stone_it_hits`
now says so directly — a second, farther stone survives a blast that breaks the near one, and
a fighter standing behind it takes nothing.

### 2026-09-13 — the blade comes home to a person, and the Grasp's marker stops jumping

Two fixes from playing the Blood mage, and they are the same fix twice: an ability was
pointed at a *place* where the player was thinking about a *thing*.

**The Bloodletter now returns to the mage rather than to the spot she threw it from.**

```
before   out along the aim to `reach`, then back down the same line to the
         point it left, whether or not anybody was still standing there
now      out along the aim, unchanged; back to `Effect::home`, which is the
         caster's live ability origin, refreshed every frame
```

**Why** a catch is a thing that happens between two objects. The old return arrived at a patch
of air the mage had walked out of half a second earlier and paid her anyway, which made the
flight home a formality rather than the risk the ability is built on. The outward leg does not
move and must not: the throw was aimed, and re-aiming an ability that is already out is the
mistake `aiming.md` exists to prevent. Only the way back follows anybody.

**The return is a fraction of the way home, not a speed**, and that was a real choice. A chase
at a fixed speed reads more dramatically and could be *outrun* — but then the ability's
failure case would be moving, and moving is the one thing an aggressive sustain class has to
be able to do. The lerp arrives on the frame it is supposed to however far she has run, so the
risk stays where the design put it: survive the flight, do not stand still for it.

**The Grasp is now aimed as a swing rather than as a skillshot**, and its channel went from
half a second to a full one, starting at melee.

```
before   skillshot, 3 m to 10 m over 30f -- marker at the far end of the
         crosshair's ray, so it sat on whatever the ray hit
now      swing, 1.5 m to 10 m over 60f -- a ray off the chest along the facing,
         pitched by the camera through the standing 45-degree dead zone
```

**Why** the marker was showing the arena instead of the cast. A skillshot's far end is
whatever the ray stops against, so looking a few degrees further down moved the marker by
metres, and the depth the hold had bought was invisible underneath the geometry. It also
started at three metres, which meant it *appeared* out in the middle distance rather than
leaving the body — so the one thing the channel is for, watching the range grow, was the one
thing you could not see.

As a swing it has nothing to stop against: its length is the hold and only the hold, which is
what `the_marker_is_as_far_out_as_the_hold_and_nothing_else` pins, sweeping the pitch from
above the horizon to straight down. The dead zone is doing the real work. The camera sits
above the shoulder, so a player looking at somebody at their own height is already looking
slightly down; level through the first 45° means the marker runs flat across the floor at
chest height through the whole range a fight happens in, and the higher neutral camera angle
is *why* the depth reads at all. Past 45° the cast goes into the ground, which is a mistake
the player can watch themselves make.

**`one_aim.rs` had to be loosened, carefully.** It asserted that anything leaving a travelling
effect behind must be a skillshot, on the grounds that a swing "would travel along the body's
flat facing and quietly ignore the crosshair". That was written before swings were pitched at
all. The real rule is that a thrown thing has to be pointed by the player, and there are two
ways: the crosshair picks the point, or the body picks the line and a channel picks the
distance. Swing-without-a-channel is still the bug, and is still an assertion failure.

**A second of standing still is the cost**, and it is bigger than the half second was. The
whole wind-up is a telegraph in plain view of somebody who can walk out of the cone.

**Verdict** open on both. The Grasp worry from the last entry gets sharper rather than
resolved: a full second is a long time to hold still, and if opponents learn to simply back up
while watching the marker the move is worse at every depth than the fixed ten metres was at
one. The blade's worry is the opposite — a return that always lands may have made an auto
attack too safe for a class whose whole economy is supposed to be a gamble.

### 2026-09-13 — your own body dims under the crosshair, it does not vanish

**Changed** the fade on the fighter you are driving. There have always been two reasons to stop
drawing them and the stronger one wins; now only one of the two can reach the whole body.

```
before   crosshair fade and near-eye fade both ran 0 -> 1, and either could
         take the body away on its own
now      the crosshair fade is capped at 60% ("Body dims to"); the near-eye
         fade still runs to 100% and is the only thing that does
```

**Why** it was firing at full strength with the camera nine metres away. Looking down — which is
most of the time, since the floor zone runs to −85° — puts your own body high on the screen and
squarely under the reticle, so the crosshair reason saturated while the arm was at full length.
The test that pins this now reports the old behaviour as *"at −85 deg the eye is 8.30 m out and
the body is gone anyway"*, which is the bug in one line.

**The argument is about spacing, not rendering.** A body that winks out takes its own position
with it, and where you are standing is what every judgement about range is measured from: how
far the other fighter is, whether you are inside your own reach, which way you would dodge. A
dim gets the body out of the way of the shot without costing the player that. When the eye is
genuinely close there was nothing to see anyway, so that case still earns the whole body — and
it is what carries the first-person handover, which is unchanged.

**Verdict** open, and the number is the open part. Sixty per cent is a guess: enough to see the
reticle and whatever is behind the shoulder, not so much that the body stops reading as a body.
If aiming past your own head still feels obstructed the knob goes up, and the thing to watch for
at the top of its range is the fade starting to read as a disappearance again.

### 2026-09-13 — the tornado's pull did not actually pull

**Changed** two things reported the same day: the tornado came out already at full size instead
of growing into it the way its pillar does, and standing inside it did not drag you anywhere.

**The pull was real and did nothing.** `apply_effect`'s `FireTornado` arm was subtracting an
inward acceleration from a caught fighter's velocity every frame it had him, exactly as
described -- and a fighter free to act has his own velocity *set* from the stick every frame in
`step_player`, not accelerated, which overwrites whatever the pull just did before the next
frame's position update ever reads it. The fix is not in the pull, which was always correct: the
first frame the tornado reaches somebody now lands a real stagger -- the same eruption a fire
pillar already throws the instant it is cast, reused rather than invented -- and a stunned
fighter's velocity only *decays* each frame (`step_player`'s `stunned()` branch), which is the
one state the pull can actually accumulate inside. Once the stagger runs out he is free to walk
or jump clear and the pull cannot stop him -- it was never meant to hold him forever, only to
buy itself the window a fighter's own legs would otherwise close instantly.

**The size was frozen because resetting `age` to match it broke the flight.** The first fix
tried was forcing `pillar_volumes` to treat every tornado as fully grown, which read as an
instant pop rather than the pillar it came from continuing to erupt. Reusing `progress()`
instead -- the same curve a standing pillar grows on -- meant `age` had to keep counting from
when the pillar was first planted, not reset to zero at the moment it starts moving. But
`tornado_pos` was built on that same `age` to work out how far it had flown, so a pillar caught
after sitting for sixty frames would report a live position sixty frames' worth of travel away
from where it actually was -- an instant teleport the moment it converted, invisible in the one
early test that lit a tornado at age zero and never noticed. `Effect::banked`, otherwise only
the blade's, now takes a snapshot of `age` at the exact frame a pillar is torn loose, and flight
is measured against `age` minus that snapshot instead of `age` alone -- growth keeps its full
history, flight starts counting from zero.

**Two of the three test fixtures were also part of the bug.** Lighting a tornado exactly where a
fighter stood and checking it pulled him within a handful of frames happened to pass regardless,
because the assertion read a value the very next real frame would have overwritten anyway -- it
never ran long enough to notice the drag did not last. And a fixture that wants to test the pull
and the tick, not a chase, cannot light the tornado freshly small either: freshly lit is also
freshly tiny and already travelling at full speed, so standing exactly on top of one is closer
to a test of whether it outruns you. Both fixtures now light it already well grown, with
`Effect::banked` set so its flight starts from zero regardless of how grown it already is.

**Verdict** open. This is meant to be the class's answer to somebody sitting at mid range: get
caught and the tornado drags you further from the Elementalist as it travels, the opposite of
every other catch in the game, rather than merely burning you in place. Whether the stagger is
long enough to matter and short enough to still feel escapable, and whether the wide base
actually forces the jump-or-air-dodge choice the design wants rather than being outwalked, has
not been played against another person.

### 2026-09-14 — the Reaver's right click was at the mercy of her own kit

**Changed** Send shadow now **cuts short the recovery of any move it is pressed during**, and
the press itself is **remembered for twenty-four frames** rather than read on one frame and
thrown away — cleared if she is hit in the meantime. New knob:
`reaver.send_shadow,_press_stays_live`. Right click also grew a **press edge** on this class,
which it never had.

**Why** Reported: sending the shadow feels clunky to chain, because it has to be timed just
right.

It did, and the arithmetic says how badly. Right click reached the move table only on a frame
she was `Action::Free`, and her four moves are nineteen, twenty-five, thirty and forty-six
frames long. A press landing anywhere inside one of those was **discarded** — there was no
buffer of any kind — so the input was live on roughly one frame in twenty. That is not a hard
input, it is an invisible one.

The fix is two rules, and they are the same rule twice. Every other button in the game is an
attack, and an attack eaten by another move's frames is the game correctly saying *you were
busy*. **Right click is not an attack.** It is where her second body stands, and the line
between the two bodies is the class's escape from both the ordinary limits on where she can be
and the ordinary limits on what she can reach. A mechanic the rest of her own kit can lock her
out of is a mechanic behind a timing test.

**The cancel is the Champion's, arrived at from the other end.** Rush ends a recovery because a
linear class needs a way to stop being linear; this ends one because a positional class needs
its position to be available. Recovery only — a cancel reaching into a startup would let her
take a committed swing back after throwing it, and one reaching into a stun would make the
mechanic an answer to being hit.

**It needs no charge behind it, and that is the interesting part.** Rush costs one, which is
what stops it being free. This costs nothing and is still not free, because Send shadow is
twenty-five frames and the longest recovery it can cancel is Executioner's twenty-six: cutting
one short and spending the rest on the mechanic leaves her busy for about as long either way.
The trade is a recovery for the mechanic, not frames bought back — so a blocked Executioner is
still a punish, and `feel.rs`'s punishability property is untouched rather than quietly dodged.
`reaver.rs` now pins that as a relationship, because it is the thing that would break silently
if Send shadow were ever shortened.

**Twelve frames was the first value, and it was wrong in an instructive way.** With the recovery
cancellable, the only frames left that can eat a press are the startup and active ones of
whatever she is already throwing. Slash is the move she chains from constantly and takes ten
frames to become cancellable, so twelve was derived from it — and the test written alongside was
derived the same way, so it passed.

It silently dropped **`Q` then right click**, which this kit's own document calls the class's
biggest turn. The Guillotine takes sixteen frames to become cancellable, so the press expired one
frame before the lotus could be dragged. Deriving a buffer from the *commonest* input rather
than the *longest wait* is how you get a number that works everywhere except the combo — and
writing the test from the same derivation is how you get one that agrees with you.

Twenty-four comes from the longest wait instead: Executioner's sixteen and four put the first
cancellable frame twenty-two after the move begins. The test that pins it now **presses the
button** on every one of her moves rather than reasoning about phase counts, because how long a
move takes to become cancellable is a fact about the state machine and a formula for it in a test
is a second copy of that machine waiting to disagree. Measured: a single press is now honoured on
**every frame of every move she has** — 23 of 23 across Slash, 34 of 34 across Guillotine, 50 of
50 across Executioner. It was one frame per move cycle.

**Being hit clears it.** That is what lets the memory be this long. The buffer exists so her own
kit cannot eat the mechanic; a stun is not her own kit, it is the opponent's reward. Kept across
one, a press from before the hit would send the second body away on the frame she is most likely
to want it, on an input she gave in a situation that no longer exists.

**A latent bug went with it.** Right click was level-triggered here — `clicked_move` read the
button, not a press — so *holding* it sent the shadow, then recalled it, then sent it again,
every twenty-six frames. That is exactly the bug the 2026-09-11 entry below fixed for `E`, and
it came back the day this class's mechanic moved onto the mouse, because a click had no edge of
its own. It now has one, in the snapshot beside `mechanic_held` so rollback can recompute it.

**Verdict** open, and the number to drag is the buffer. Twenty-four frames is long for an input
buffer — most games sit around a quarter of that — and the justification is that this is not a
general input buffer but a specific claim that *her own kit may not lock her out of her own
mechanic*. If it turns out to be too generous, the thing to watch for is a shadow moving on a
press the player had already given up on, which is worse than dropping one, because where the
shadow stands is the whole class.

What has not been played is whether the cancel changes what she *throws*. The prediction is that
Executioner stops being a move you only use on a read — its tail is the reason it is scary to
commit to, and that tail now has somewhere to go.

### 2026-09-14 — the tornado stopped early, dragged nobody, and once vanished outright

**Changed** three things reported against the fix above, once it actually reached a player: the
tornado still ran out of time far too early depending on when it was caught, standing inside it
still left you behind rather than riding along, and aimed through a fire pillar at a dais corner
it would vanish instead of converting at all.

**Growth and expiry were still the same clock.** The previous fix made `age`/`life` answer "how
grown is it" continuously across the moment of conversion, which was right -- but `step_effects`
was still reading that same pair for "has it burned out." A pillar caught late in its own life,
already most of the way to `pillar_life`'s 180 frames, got almost no time to travel before its
budget ran out; one caught early got to travel for a while but stopped growing and expired at
the same instant, because both questions were being asked of one number. They are different
questions: how grown a tornado is was never in doubt, and how long it gets to keep existing once
it starts moving does not need to be the same budget the stationary pillar was already spending.
A new scalar, `tuning::tornado_travel_life`, answers the second question on its own clock --
frames since `Effect::banked` was stamped, the same reference `tornado_pos` already measures
flight from -- so every tornado gets the same travel window regardless of how much of its
pillar's original life was left when it was cut loose.

**The carry was an acceleration fighting a decay it could never win.** The previous entry got the
*window* right -- a stunned fighter's velocity only decays, rather than being overwritten from
the stick -- but the carry itself steered his velocity toward the tornado's own travelling
velocity by a fixed acceleration each frame, the same shape `air_accelerate` uses for a jump.
Solved for steady state, an acceleration racing a proportional decay converges on a velocity far
short of the thing it is chasing: `stun_decay` at 0.86 loses 14% of whatever speed a fighter has
every single frame, so the carry had to out-accelerate that loss before it could add anything at
all, and never fully did -- caught, a fighter fell further behind the live centre every frame
instead of riding alongside it, the exact bug the pull was supposed to have already fixed. The
fix does not go through velocity at all: the tornado's own per-frame displacement is added
straight to a caught fighter's position, the same way a rising stone carries whoever is standing
on it (`stones::resolve_body`) rather than accelerating them upward to match its speed. Moved
this way a fighter cannot fall behind, because he is not chasing the tornado's velocity, he is
*being* the tornado's velocity for that one frame. The radial pull still runs, now measured
*after* the carry rather than before it -- against the position it just moved him to, not the one
he stood at the top of the frame, which used to read the tornado's own stride as radial distance
to close and yank him forward on top of a ride that was already keeping pace on its own, the
source of a slow drift the carry's own test caught once the acceleration bug above no longer
buried it. What the pull is actually for, once the carry is doing its job, is genuine sideways
drift off the axis -- and the fixture that exercises it now stands a fighter off to one side of
the tornado's line rather than dead on it, because dead on it the carry alone already keeps him
matched and there is nothing left for the pull to close.

**The dais corner sent it through the floor.** `fire_the_cataclysm` was assigning a tornado's
travel direction straight from the beam Cataclysm was aimed along -- `beam.dir()`, whatever pitch
that beam happened to be flying at. Most casts are level, because most of what Cataclysm meets
reads as `Met::Ground` and `aim::skillshot_path` flattens the beam's height for exactly that
reading -- but aimed at the elevated top corner of one of the arena's two low platforms, sight's
ray can miss the platform's box outright (a corner is a knife's-edge for `ray_hits_box`) and
land on the max-range sphere instead, at whatever pitch the crosshair was actually on. `Met::Reach`
does not get flattened, so the beam it produces flies wherever it was pointed, pitch included --
still capable of meeting a fire pillar's column along the way, but handing the tornado a
travelling direction with a real vertical component. `tornado_pos` had never needed to guard
against that: it adds `dir` scaled by distance travelled straight onto `pos` every time it is
asked, with nothing keeping the answer at ground level, so a tornado lit with even a small
downward tilt walked its own centre through the floor within a couple of frames and
`arena::inside` read that as having wandered off the map -- the pillar it came from simply
vanished, having never been seen to move at all. A fire tornado is a ground hazard the same way
the pillar it came from was, so its direction is flattened to the horizontal plane and
renormalized the moment Cataclysm tears one loose, the same trick `bolt::light` already uses for
a shot that might have been aimed with pitch of its own. Reproduces consistently: stand beside
either platform, plant a pillar at its base corner, then aim Cataclysm at the platform-top corner
directly above that one.

**Verdict** open. The travel-time and carry fixes make the tornado read as one continuous move
the way it was always meant to, rather than one whose window and drag depended on when in a
pillar's life it happened to get caught. The dais fix is a straightforward correctness bug once
found, but it was found by a player, not a test -- the four kinds of aiming in `aim.rs` all still
assume a caster on flat, unobstructed ground when it comes to what a *travelling effect* born
from an aimed cast should do with that aim's pitch, and Cataclysm's tornado is the first thing in
the kit that keeps a cast's direction alive after the cast itself is over. Worth watching for the
same shape of bug anywhere else a moving effect inherits a beam's raw direction.

### 2026-09-14 — the lotus was a fountain, not a flower

**Changed** The Guillotine's six blades now leave the shadow's **midriff** rather than its
feet, open in **one horizontal plane** rather than arcing up and back down, and come home on a
**spiral of their own turning against the way they opened** rather than retracing the arm they
came out on. `reaver.lotus,_how_high_they_arc` is now
`reaver.lotus,_height_off_the_shadow's_feet` (1.2 → 0.9); new knob
`reaver.lotus,_turn_coming_home_(turns)` at 0.28, against an outward curl of 0.14.

**Why** Reported: the balls start at the feet of the shadow and jump up in a spiral. They did,
and the arc was doing three things none of which anybody asked for.

**The height was a real hitbox bug wearing an animation's clothes.** `arch(out)` is zero at both
ends, so a blade was at floor level when it left *and* at floor level at full extension, peaking
only in the middle. The volume is a ball of radius 0.45; at the reach where the ability does its
work it was centred on the ground and therefore half buried. The blades now sit at 0.9 m — waist
on a 1.8 m fighter, below the 1.25 m a cast comes out of, because these come out of the shadow's
middle rather than its hands — for the whole of their life.

**And a flower whose height changes while it turns is hard to read.** The thing a player has to
judge is whether they are standing in a plane that is sweeping toward them. A volume at a fixed
height is one you decide about once; one that rises and falls while it rotates has to be
re-read every frame, and in third person at four metres out that decision is not available.

**The return was a rewind, not a closing.** Bearing was `θ₀ + curl · extension` and the return
just ran `extension` backwards, so the blade unwound onto the exact bearing it left on and
retraced its outward arm. That is a hit test problem as much as a look: ground a blade has
already crossed is ground whose occupants have been cut once and have had the whole 40-frame
hold to walk off it, so a retraced return could only catch somebody who stepped back into the
same line. The turn is now its own number and its own direction — out `+curl`, home `−uncurl`
with `uncurl > curl` — so the blade crosses its starting bearing and the way home sweeps floor
the way out never touched.

Mechanically that meant splitting reach and bearing out of a single `extension` parameter, since
extension 0.5 no longer says which way the blade is pointed — it depends on whether you are on
the way out or the way back. `lotus_head` takes an **age** now and derives both from the phase,
which also deleted the `lotus_extension_before` trick of cloning the effect with its clock wound
back a frame.

**Verdict** open, and the number to watch is `uncurl`. At 0.28 each blade sweeps about 100° on
the way home against 50° on the way out, and with six blades 60° apart that means the return
covers the full circle with overlap — so a victim near the shadow can be caught by about 1.7
blades on the way back where they were caught by about one before. Per-blade damage is
deliberately small and the return is already only 70% of the way out, so this is a change in
the right direction rather than obviously too much, but it is the first thing to drag if the
recall reads as a blender. The narrow band that winds past the start *without* full coverage is
0.14–0.167, which is not much room; the honest alternative if it is too strong is fewer blades
rather than a smaller turn.

Nothing here touched `lotus_radius`, the three clocks, or the damage, so the ability's timing
and reach are exactly what they were.

### 2026-09-14 — the repeat lockout

**Changed** a move you have just thrown cannot be thrown again for 30 frames.
Per ability, not global: the rest of the kit is untouched the whole time. A new
`Offence / Repeat lockout` scalar in the Oven carries the shared number, and a
`Repeat lockout (%)` column on every move scales it — 100% on all thirty, so
today the rule is exactly "30 frames, everything".

**Why** frame data prices a move against time, so the cheapest move in a kit is
the correct one to throw most of the time, and six abilities that a player uses
one of is not a kit. Nothing in the game pushed back against repetition except
the creature, which has had a variety penalty on its own move choice since it
was built — the player side had nothing equivalent.

The shape of it was chosen against the no-cooldown decision in
[combat-kernel.md](combat-kernel.md) rather than around it. Two properties do
the work. It only ever holds the ability you just threw, so the question is
never *do I have anything* but *what else have I got*. And the clock starts on
the frame the move **comes out** rather than when its recovery ends, so a move
that already commits you for longer than the lockout never notices it: at 30
frames that is every committed heavy in the game, and what is left charged is
every auto and fast poke. Bash pays 13 idle frames on top of its 17; Grapple's
53 frames of commitment pay nothing. The rule taxes cheapness, which is what
made repetition correct in the first place.

Two abilities needed the rule bent, and the bend is the interesting part. Send
shadow and the Guillotine lotus are *activated twice* — out and home, hung and
dragged — and a lockout armed by the first press is a lockout on the second. So
an ability is not counted as used until it is spent: while any of it is still
out in the world its lockout is parked at full rather than running down, and the
press that spends the second activation is exempt. Which button reactivates
which ability is declared in `moves::reactivates` rather than inferred from what
a move leaves behind — inferring it answers yes for the fire pillar and the
black spike, neither of which can be pressed again at all.

**Verdict** open, and open in a way that needs a person rather than a test. What
the harness can say is that the relationships hold: nothing is ever locked out
for longer than it takes to throw something else, one press can never cost more
than one option, and the Reaver's recall still gets through. What it cannot say
is whether half a second reads as *use your kit* or as *the game just ignored my
click*. The HUD's frame-data line names the locked ability and counts it down,
which is there for exactly that judgement — if the answer turns out to be that
the lock needs to be felt rather than read, that is a sign the number is wrong
rather than a sign the readout needs to be bigger.
### 2026-09-14 — Send shadow: instant, and in exchange it cannot take your frames

**Changed** `send_shadow.startup` to 1 (from the 0 it was baked to, and the 8 before that).
`send_shadow.damage` back to 70 from 0. `hitstun`, `blockstun` and `knockback` stay at 0. New
`Hit::interrupts`, false for the recall and true for everything else. The `reaver_mechanic`
clip's gather is now conditional on there being startup frames to hold one.

**Why** Reported: the shadow feels much better at a frame of startup, otherwise it feels like
input lag — and to compensate it must have no immediate effect on struck enemies, or it becomes
the Melee shine and a more oppressive one, because not even her own abilities gate it. She would
never have to fully commit: hold the shadow for an opportune interrupt in case any of her own
abilities put her in a bad position.

That is exactly right, and the second half was **not** achievable by tuning. `apply_hit` writes
`Action::HitStun` over whatever the victim was doing regardless of the number, so
`HitStun { left: 0 }` is one frame of nothing and a *cancelled attack* — a full interrupt with a
zero on it. Zeroing `hitstun` looked like it removed the interrupt and removed only the stun.
Hence a real flag rather than a number, and it is about frames rather than force: knockback is
still whatever the number says, because moving somebody is not the same as stopping them.

With a lever that works, the damage does not need to be zero. The mechanic's own description of
itself is a second body dashing home through anything in the way, **cutting and slowing it** —
what it gives up is the interrupt.

**One frame rather than none.** Zero is not faster in any way a player can feel and it leaves
the animation nothing to put the release on: `phases()` is `(s-1, s, s+a)`, so a zero startup
collapses the wind-up frame and the strike frame onto frame 0 and the body has to teleport into
the gesture. It was breaking two clip tests for exactly that reason.

The clip's gather is conditional now, which is the honest authoring: a wind-up is frames the
opponent gets to read, and at one frame of startup there are none. **A body that visibly gathers
before a move that cannot be reacted to is the animation lying about the frame data.** Drag the
startup back up in the Oven and the gather comes back with it.

**Verdict** open. The prediction is that this is the shape the mechanic wanted all along — the
press answers instantly, and what it buys is position rather than tempo. The thing to watch is
whether the recall now feels *weightless* going through somebody: a cut with no stun and no
shove is a strange sensation, and if it reads as passing through them rather than through them,
the answer is probably a visual one rather than putting the stun back.

### 2026-09-14 — the blades were beach balls

**Changed** The Guillotine opens **twelve** blades rather than six, each a **disc** rather than
a sphere, at **half the damage**. `lotus,_blade_radius` 0.45 → 0.22, new
`lotus,_blade_half-thickness` at 0.08, `guillotine.damage` 40 → 20. `Effect::struck` widened
from `u32` to `u64`.

**Why** Reported: the hitboxes should be discs or short cylinders, because they are supposed to
be shuriken-like blades — right now they are really big and feel like beach balls.

They were. A sphere of radius 0.45 is wider than a fighter's own body and reached from the shins
to the chest, so six of them was less a flower than a ring of boulders. A blade is now wide in
the plane the flower lies in and barely there across it, which is what a shuriken thrown flat
actually is, and the hit test says so: width measured flat against the swept line, height a thin
slab that has to overlap the body.

**The slab is the interesting half.** The flower is planar and at waist height, so a blade this
thin is something a fighter can **jump** — which the old sphere was not. That is counterplay the
ability's own description always implied and never delivered.

**Twelve at half the damage is close to the same ability, and that is deliberate.** Doubling the
count halves the angular spacing while halving the radius halves each blade's coverage, so what
one victim actually eats barely moves; what changes is that the danger is the shape rather than
any one thing landing. Measured against a standing dummy: 66 damage at a metre out, 46 at two,
13–46 at three, 0–33 at four — and at the rim **where you stand relative to a petal is worth the
whole difference**, because twelve arms at full extension are far enough apart to stand between.

That gap is a feature and the reason the blades are not simply widened to close it: near the
shadow the flower is solid, at the rim it is petals, and reading which you are in is the spatial
decision the class is made of. It is worth watching that it does not read as the ability
*whiffing* rather than as the player having positioned well.

**`Effect::struck` had to grow.** The mask packs one bit per part per victim; at six blades and
three victims that is eighteen bits and a `u32` fitted exactly, at twelve it is thirty-six and
would have truncated in **silence** — a blade sharing a bit with another goes quiet the moment
that one lands. There is now a `const` assertion beside `LOTUS_BLADES` so the next count change
fails to compile rather than failing to cut.

**Verdict** open on both the count and the rim gaps. `lotus,_blade_radius` is the knob if the
petals turn out to be too easy to stand between, and the jump is the one to watch in play: it may
turn out that a flower you can hop is a flower nobody respects.

### 2026-09-14 — half the flower was invisible

**Changed** `EFFECT_PARTS` in the renderer is counted from the widest effect rather than
written down. No tuning moved.

**Why** Reported: only the first six blades have a model, the rest are just red discs.

The renderer spawns a fixed pool of meshes per effect and asks `effect_piece` for each one.
That pool was a literal `6`, with a comment saying "six, which is the Guillotine lotus: one
blade each" — correct on the day it was written and quietly wrong the day the flower grew to
twelve. The back six blades had no mesh to be drawn with. The red discs were the debug
overlay's own outlines, which loop over `LOTUS_BLADES` and so were drawing all twelve
faithfully; with `F1` off there was simply nothing there.

**It is worth being clear about which half was wrong.** The hit test was right the whole time —
twelve blades, cutting. So the ability was doing exactly what the entry above describes and
half of it was doing so invisibly, which is the worst version of this bug: not a thing that
fails to work, a thing that works with nothing on screen to say it is there. Everything in the
previous entry about how the flower *reads* was written against a picture nobody could see.

The rule this belongs under is the standing one about the overlay drawing what the hit test
uses, generalised: **anything that walks the parts of an effect has to get the count from the
effect.** The overlay already did. The renderer had its own copy, and a copy of a count is a
count that goes stale. It is derived now, so a thirteenth blade would widen the pool rather
than fall off the end of it — and the test beside it asserts the pool covers every piece
`effect_piece` will answer for, which is the property rather than the number.

**Verdict** kept, and it means the previous entry's verdict is still genuinely open: the thing
it describes has not actually been seen yet.

### 2026-09-14 — the dash to the shadow only ever went along the floor

**Changed** Three things about `shift` + forward on the Reaver, all of them the same
sentence read properly — *the dash goes to where the second body is*.

1. **It answers in the air.** A forward airdodge pointed at the shadow is the dash. It
   spends the airdodge and keeps the dash's own frames.
2. **It drives all three axes.** The line she flies is the straight line between the two
   bodies; gravity and the arena are off for the crossing, and she arrives on the shadow's
   own spot rather than within half a metre of it.
3. **Only a total obstruction refuses it**, which is a new question in `aim.rs`:
   `aim::clear_between`.

Plus a fourth thing that is new rather than fixed: **the carry**, a window the arrival
opens in which a jump takes the dash's speed up with her. New knob,
`reaver.dash_carry,_the_jump_window`, at ten frames.

**Why** Reported, in three parts, and the third is the one that explains the other two.

**The air.** Being off the floor is the commonest reason she is not standing where she
wants to be. A class whose mobility switched off the moment she jumped had the mobility in
the wrong place — the airborne branch of the dodge simply never asked whether the crosshair
was on the shadow. It asks now. It is the *airdodge*, aimed, so it costs the airdodge: one
commitment per airtime is the rule that keeps a jump from becoming flight, and the dash is
a bigger commitment than the one it replaces rather than a free extra. What it does not
take is the airdodge's shorter sixteen frames, because a dash has somewhere to *be* and a
tail cut short strands her halfway.

**The dais.** `dash_drive` zeroed the vertical and `step_her_dash` measured the gap flat,
so a shadow standing on a platform was, to the dash, a shadow standing on the floor
underneath it. She ran at the side of the thing it was standing on and the arena stopped
her — and then "arrived" was never true, so she never picked the shadow up either. The
fix is to drive the real gap and measure the real gap. It brings two consequences with it
and both are deliberate:

- **The crossing is not resolved against the world.** Whether there was anything in the way
  was decided when the dash began; pushing her out of the geometry halfway along is exactly
  the *partial* obstruction the rule says there is no such thing as. It is what caught her
  feet on the platform's side.
- **She lands on the shadow's spot exactly.** The arrival tolerance is half a metre wide,
  which on flat ground is invisible and on a ledge is the difference between the deck and
  the lip.

**The obstruction rule, and why it is so permissive.** "No unobstructed line from her to
the shadow" is the specification, and the interesting part is what counts as *a line*.
Feet-to-feet alone would have refused every dash onto anything, which is the bug. Both
bodies are upright columns over fixed spots, so every line between them shares one
horizontal footprint and they differ only in how they rise — which makes the four corner
lines the extremes of the family, and one of them getting through enough. At the foot of a
ledge the line from her crown clears the lip, so there is a way up and she takes it.

The cost is that it is very permissive, and in this blockout it refuses nothing at all:
platforms and walls are 1.5 m, a fighter is 1.8, so she can always see over. That is a fact
about the arena rather than a hole in the rule — and a **structure** is exactly a fighter's
height, so an Elementalist's stone raised on the line does refuse it. That turned out to be
the nicest thing in the change: denying the Reaver's line is now something another class
can do on purpose, and it is what the test pins.

**The carry.** The slide after a dash was already there — the dodge's tail decays whatever
speed you are carrying, and a dash arrives at thirty-four metres a second, so she keeps
going for a good four metres. Reported as something that *wants* to be usable. It is now:
a jump pressed inside the window takes the slide up with her, and cuts the dodge's tail
short doing it, so the frames she would have spent being punished are spent in the air.

Two decisions inside that:

- **A press, not a hold**, and only after a dash. Every dodge in the game has a punishable
  tail; a jump out of that one would be a universal escape rather than one class's tech.
- **The window is a timing, not a distance.** What is left of the dodge on arrival already
  *is* a window of this kind, but its length is however much of the dodge the crossing did
  not spend — about a frame at the end of the leash, which is the range the class is built
  around. So arriving tops the dodge up to the window's own length. It never shortens one:
  a short dash keeps the whole tail it has always had, and only the first frames of that
  tail are the window.

**Verdict** open on all four, and the numbers to drag are the carry and the slide inside
it. Ten frames is a guess. The slide is *inherited* rather than chosen — nobody picked four
metres, it is what `defence.dodge_decay` does to thirty-four metres a second — and on a
four-metre-wide dais that is most of the way to the far edge, so arriving on high ground
and immediately sliding off it is the thing to watch for. If it reads badly, the honest fix
is a knob for what fraction of the dash survives the arrival rather than shortening the
window, because the window is what makes the jump findable.

**One thing the dash can now do that it could not:** go over a wall. The blockout's walls are
the same one and a half metres as its platforms, so the crown-line clears them and a shadow
sent over one is a shadow she can follow. Leaving the arena was already possible — a full hop
reaches 3.7 m and the walls are low on purpose, so anyone can jump onto one and step off the
far side — and she is not stuck out there, because the wall is as jumpable from outside as
from in. Filed rather than fixed: if the closed arena is meant to be closed, that is a fact
about the walls rather than about this dash.

One thing deliberately not touched: the air-speed cap still clamps her the moment she
*steers* out of a dash jump, because `clamp_air_speed` runs whenever air acceleration finds
head room and a turn always does. Hold the line you left on and the boost survives in full;
fight it and it collapses to 14 m/s. That is the existing air model rather than anything new
here — the Bulwark's leap has the same edge — and changing it is a decision about every
class at once.

**Found while doing it, and fixed elsewhere the same day:**
`move.shadow_reaver.send_shadow.damage` was **0**, so the recall cut nobody against a kit
document that says it "dashes back through anything between the two of you, damaging and
slowing it". This branch wrote it up rather than guessing at a balance number;
*Send shadow is instant and cannot interrupt*, above, put it back to 70 and explains why it
had been zeroed — it was an attempt to remove the recall's **interrupt** with the only
lever available, and the interrupt turned out not to be reachable from that number at all.
Worth keeping as a pair: the same symptom read as a damage problem from one side and a
frames problem from the other, and only the second reading had a fix in it.


### 2026-09-14 — nothing roots you any more
**Changed** Committed moves keep **20% of walking speed — 1.4 m/s — instead of 0**, across all
sixteen of them. Everything else about a committed move is untouched: for its whole length you
still cannot jump, dodge, guard, or throw anything else. The walk table is now 7.0 free, 4.2
poking, 3.0 crouching, 2.0 guarding, 1.4 committed.

Second half, and the half that does the work: **the hindered speed is now arrived at rather
than assigned.** Starting a move used to set horizontal velocity to the move's speed outright,
which was a one-frame drop of 2.8 m/s for a poke and would have been 5.6 for a heavy. It now
bleeds down to the move's speed over about four frames, on the same ramp that already handled
the root, with the *direction* following the stick from the first frame and only the magnitude
lagging. `tuning::attack_root_decay` is `tuning::hindrance_decay` for that reason; its floor is
the move's own speed while you are steering and zero when you are not, which is why letting go
of the stick mid-move still bleeds you to a stop.

**Why** Reported as jarring, and it is the same report the poke drew on 2026-09-11 — "stopping
dead feels jarring; a big slowdown with no jump and no dodge should play the same and read
better". Worth recording that the earlier entry drew the line in the wrong place. It concluded
that *the snap and the rooting were two different complaints wearing one coat*, fixed the snap
everywhere and kept the rooting on the heavies as correct design. The snap half was right. The
other half was a category error: a forty-frame commitment is the longest the game ever holds
you, so it is the worst place to take the controls away, not the most defensible one.

The thing that made rooting look load-bearing is that it was doing two jobs at once and only
one of them was the standing still. Spatial commitment — you chose this, now live in it — is
`Action::actionable` refusing every other button, and that was never this number. Taking the
feet away on top of it read as the game asserting the commitment a second time, to a player
who had already felt it.

**The spacing arithmetic, because it is the obvious objection.** The longest committed move in
the game is 42 frames. At 1.4 m/s that is 0.98 m of drift, against a body radius of 0.5 and a
Slam that reaches 2.0. Facing still locks on frame one, so the drift is along one committed
line rather than a way to re-aim: creeping forward during startup buys about 0.4 m of reach on
a move whose whiff costs 24 frames of recovery. That is a skill expression at the scale of a
footsie, not a change to whether heavies are punishable. Below the guard walk on purpose — a
committed move should still be the most your feet ever cost you, and guarding is the slowest
thing you can otherwise choose to do.

**Verdict** open — wants a real match. The three things to watch: whether whiff-punishing a
heavy got meaningfully harder (the arithmetic says no, the hands are the judge), whether 1.4
reads as a crawl or as sluggish walking, and whether the four-frame ramp is visible at the
start of a heavy or just felt.

**Left open deliberately.** Every one of the sixteen got the same 20%, and there is no reason
to believe a Cataclysm and a Bash-with-a-hammer want the same number — the per-move column
exists and this is a uniform first guess, exactly as the poke's 60% was. The open question
above it is the older one and is still open: *should mobility vary across a move's phases* —
free during startup, rooted through active, slowed in recovery. Rooting only the active frames
is the version worth trying first, because it would put the "commit to a spot" property back
where it actually belongs without any of the cost above; it was not done here because it is a
new mechanic rather than a number, and this change is a number.

**What the harness now pins.** `feel::a_committed_move_is_a_crawl_and_never_a_stop` bounds the
crawl at both ends: above zero, and below the guard walk. `feel::a_committed_move_takes_the_
jump_and_the_dodge_away` drives real presses through a live `World` and is the one that matters
— it is where commitment lives now, and if it ever passes silently while the crawl is being
retuned, the retuning is free. `feel::hindrance_is_proportional_to_commitment` lost its
`committed.roots()` assertion, which is why `Move::roots()` is gone: a predicate whose only
true case the feel harness forbids is a predicate nobody can use.

### 2026-09-14 — a match opens looking at your own fighter

**Reported** The opening view is wrong. Tilt the starting angle down so it reads as an ordinary
third-person view.

**Changed** The opening pitch is its own Oven knob — *Opening pitch, below level*, **35 degrees**
— where it used to borrow `Zones::neutral_pitch`, the middle of the neutral zone, which works
out at 27.5.

**Why the borrowed number was wrong, and it is not that 27.5 is close to 35.** On this rig the
eye rides further out along the sphere the further below the horizon you look — that is the
same geometry the 2026-09-11 entry above works through, where the mark on the ground lands at
`h / tan θ`. So the opening pitch is not only which way the camera faces. It is *how far back
the camera is*, and therefore whether the first thing anybody sees is their own fighter standing
in an arena or a patch of floor with their own shield lying across the corner of it.

At 27.5 degrees it was the floor. The fighter sat just below the bottom edge, the opponent was
pinned against the HUD at the top, and the Bulwark's shield filled a third of the screen because
the eye was close enough to be inside the arm holding it. Nothing about that reads as a game you
know how to stand up in, which matters more than usual right now: it is the frame somebody
following a link sees before they have pressed anything.

**The middle of the neutral zone was never a claim about where to open.** It is a fact about the
zones — halfway between the boundaries, so there is room to steer either way without crossing
one. That is a good property for a resting angle to have and it says nothing about framing. The
two questions wanted two numbers, so they have two now, and `neutral_pitch` goes back to meaning
only what it says.

**What was looked at.** Rendered stills of the opening frame, Bulwark against Bulwark, at 5.7,
11.5, 17.2, 27.5, 34.4, 43 and 54.4 degrees below level:

- **Above ~20** — no own fighter at all. The eye has come in toward the head and the body is
  below the frame or faded.
- **27.5, where it was** — the floor shot described above.
- **34.4** — your fighter low-centre, the opponent centred on the dais, both arena walls in
  frame. This is the one.
- **43** — works, and is visibly further back and higher. Reads more like a diorama than like
  standing there, and it is two degrees off the floor boundary, so a nudge of a neighbouring
  knob would change which zone a match opens in.
- **54.4** — past `floor_from`, so the view tilts toward your own feet: cropped arena, opponent
  back up against the HUD. Worse than where it started.

35 rather than 34.4 because a knob wants a round number and the exact value inside that zone is
not what carries the reading.

**Two tests, in `view/tests/presentation.rs`** rather than one assertion on the number. The
opening angle sits strictly inside the neutral zone with margin at both ends — past `floor_from`
a match opens pointed at the ground, above `neutral_to` the eye has come in too close to see
yourself. And the property the number exists for: at the opening angle the eye is more than a
metre back from the fighter and the body is not faded. They are in `presentation.rs` and not in
`camera_knobs.rs` beside the other camera tests, because that file's one test deliberately drags
the live knobs to nonsense and back, and tests in a file share a process — read these next to it
and they see a camera mid-retune. That cost twenty minutes and a confusing "the eye opens 0.00 m
from the fighter".

**Verdict** open — chosen from stills, by someone who has not played it. The reading being
claimed here (34.4 "reads like standing there", 43 "reads like a diorama") is exactly the kind
of thing a still cannot settle. It is one slider in the Oven under *camera*, and `?shot_pitch=`
in the browser build will render any angle without a rebuild.

---

### 2026-09-14 — the Champion's chain, and a weapon on the way off the floor

**Changed** the grounded row of the Champion's grid became a **three-hit string** — nine
moves where there were three — and every weapon gained a **takeoff** thrown on the same
press as jump. Ten moves became nineteen. The uppercut moved off Rush + hammer onto the
hammer's takeoff, and Rush + hammer became a new move. Six knobs are new: `Chain survives
for`, `Chain, recovery owed on a swap (%)`, `…on a repeat (%)`, `Takeoff window around a
jump`, `Pole drive, forward boost`, and nothing else in the Oven moved except the
Champion's own rows.

**Why** the report was that the class "feels very linear", which is the same word the
2026-09-12 rebuild used about the mode toggle it removed. That rebuild was right and did
not go far enough: it made *which weapon* a real choice, and then gave you exactly one of
those choices per exchange. One press, one shape, back to neutral. The decision was real
and you got to make it about as often as you got to make a decision about anything.

A string is the cheapest possible fix for that, and the reason is arithmetic rather than
taste. **Three hits with three weapons each is twenty-seven orderings out of nine
animations.** The mid-animation swap in [champion.md](champion.md) was reaching for the
same thing and asking for blended tails to get it; this asks for ordinary clips.

#### What makes the weapon being free the mechanic rather than a flourish

Each weapon owns a different volume — the sword owns width, the hammer owns the line
underneath, the spear owns distance. So a **mixed** string covers three different pieces of
space in three beats and a **pure** one covers the same piece three times. Against somebody
who is moving, that is the difference between the third hit landing and the third hit
whiffing, and **nothing had to be added to make it true**. The shapes were already there.
That is the part worth keeping if any of the numbers below get thrown away.

The frame data does one small thing on top of it. A connected link cuts its own recovery
short so the next one can begin, and **swapping cuts it shorter than repeating** — 30% of
the recovery against 55%, which is three frames against six on the sword and six against
twelve on the hammer. The fiction is that the head re-forms out of the follow-through
rather than being re-chambered; the mechanical intent is that linear play stays completely
viable and mixing pays a little better, which is what
[champion.md](champion.md#identity) has asked for since the class was written down. Set the
two equal and the incentive is off, with nothing else changing. **That is the number most
likely to be wrong**, in either direction.

#### The chain is a hit confirm, and that is the load-bearing decision

The first version cancelled the recovery whenever the next button was pressed, and it took
about ten minutes of looking at the frame table to see what that costs: `on_block` is
measured from the full recovery, so a cancel available on block quietly makes half the kit
plus on block, and `every_attack_is_punishable_on_block` — the one property that keeps
offence honest — would have become a statement about a number nobody pays.

So the cancel is **on hit only**. Blocked, parried and whiffed links pay in full. Three
things fall out, and all three are better than the alternative:

- every number the frame table prints stays true against a defender who did something;
- blocking one hit of a string costs the attacker about thirteen frames across a sword
  chain, which is a window rather than a moral victory;
- whiffing the opener and continuing anyway is a choice you can be punished for.

The string still *continues* on a block or a whiff — it just continues at the printed
speed. That matters for feel: a button that does nothing because the last swing missed
reads as broken, and the fix is to make it slower rather than to make it silent.

#### What a string dies to

Half a second of not swinging, being hit, blocking, dodging, or leaving the floor. **Not a
Rush**, and that is deliberate: the grace window keeps running through the dash, so one
charge buys a reposition in the middle of a string and the third hit can arrive from
somewhere they were not watching. It is the best thing in the change and it was free —
`Action::Free` while grounded is what the clock ticks on, and a dash is exactly that.

#### The knockback rule nobody would think to write down

The first pass kept the hammer's opener at its old knockback of 11 and the chain did not
work at all, for a reason that is obvious once seen: **a hit that shoves them out of range
of the next one has ended the string whether or not the game says so.** Eleven metres a
second carries somebody 1.3 m, and Uproot reaches 1.8 m from a body that is already a
metre away.

So the knockback moved to the finishers — 4 on the hammer's opener, 11 on Earthbreaker —
and the hammer's identity moved with it, from "big knockback and a long stagger" to "a long
stagger, and then a finisher that moves people". That is a better hammer anyway: the payoff
is at the end of the commitment rather than at the start of it.

It is pinned as `the_first_two_hits_leave_somebody_standing_where_the_third_can_reach_them`
in `feel.rs`, and the assertion does the geometric-series arithmetic rather than comparing
the speed to the reach — because the first version of the test compared those two directly,
failed on a perfectly good number, and was measuring the wrong thing.

#### The takeoffs

`space` plus a weapon, on the ground, is that weapon's way off the floor. **This is the
first time the jump button has modified anything anywhere in the grammar**, and it is
flagged in [README](README.md#4--open) as a precedent rather than a Champion detail.

- **Rising cut** (sword) — an angled slash up and forward. The hardest hit of the three and
  nothing else in it: no grab, no shove, and a long fall if it misses.
- **Uppercut** (hammer) — the existing move, re-homed. It launches and holds on, and space
  again takes you both higher.
- **Pole drive** (spear) — the butt of the spear into the floor at your own feet. Least
  damage in the class, most height, and a shove in whatever direction you are holding.

Read from behind they are a diagonal, a column and a vault, which is how you tell which one
somebody threw while all three are in the air.

**The uppercut moving off Rush is the biggest single change here** and it is worth its own
sentence. The class's headline loop started with a resource check: hammer, *do I have the
charge*, uppercut. A loop you often cannot start is not a loop. It now starts with a button
everyone always has, and the charge is free for the reposition — which is the half of the
class Rush was always better at. Rush + hammer became **Rush sweep**, the hammer dragged
along the floor through everyone you run past, which fills the hole and gives the Rush row
three heights rather than two.

**The window is eight frames**, and it exists because "attack as you jump" is one intention
and two buttons. Jump then weapon is the order that works; both at once is the same frame.
Click first throws the grounded move, which is correct — it already did.

#### The animation, which was most of the work

Nine new clips, and the rule they are authored to is the thing to keep:

- **Hit one opens from the guard and comes back to it.** It is the only row that does.
- **Hit two never opens from the guard.** Its first key is the far side of somebody else's
  swing — hands where a cut left them, the hammer head still on the floor, the point still
  out. It has no wind-up, only a continuation, and *that is the whole read*: a body that
  did not come back to guard is a body that is not finished.
- **Hit three commits the feet.** The finishers are the only grounded moves that turn, step
  through or leave the floor behind, because they are the only ones you cannot take back.

That third rule is the one a player will actually use without noticing. Everything else in
the kit puts the feet back where it found them, so feet that move mean *this is the last
one*, from any angle and at any distance.

Four clips failed `baked_motion_is_continuous` on the first bake and all four failed the
same way — a torso or a hand crossing too much ground between two keys — which is the test
doing exactly its job. The fixes were the honest ones: **Crescent** keeps its hands near
the sternum and lets the haft go round, which is what the file's own note about grips says
and what a real swing does; **Earthbreaker** got a key halfway down, because a weight that
size does not go from held to landed in one interval; **Impale** got a key with the rear leg
swinging under the hips, because a flèche is a step rather than a hop; **Rising cut**
stopped trying to move the whole torso through sixty degrees in two frames. All four read
better afterwards, which is the usual result and is why the ceiling is where it is.

**Verdict** open, and unusually so — this is a mechanic rather than a number, and the
numbers under it are all first guesses. A held sword string is 234 damage in eighty frames
and a held hammer string is 212 in a hundred and twenty-one, which is the intended shape
(the hammer buys stagger and a guard break rather than numbers) but is a big gap to have
picked at a desk. Things to watch for, in order of how likely they are to be wrong:

1. **Is three hits too many?** A string you can be interrupted out of twice is a string
   whose third hit rarely happens. If so, the fix is not a fourth cancel rule — it is to
   move damage from the finishers onto the openers, so that being cut off costs less.
2. **Is the swap bonus findable?** Three frames on the sword may be below the threshold at
   which anyone notices, in which case it is either bigger or gone. Gone is a real option:
   the shapes already make mixing correct.
3. **Is the grace window right?** 26 frames is a guess, and it is the number that decides
   whether a string is a rhythm or a thing you mash.
4. **Does the hammer string ever get thrown?** Two seconds is a long time to be committed,
   and Earthbreaker's twenty frames of startup is the most readable telegraph in the game
   on purpose. If it never lands, the answer is probably that the *second* hit needs to be
   plus enough to make the third a true block string, which it currently is not.
5. **Is `space` + weapon a good idea at all?** It is comfortable on a keyboard and it is a
   precedent. Somebody with a controller should hold an opinion before it spreads.

### 2026-09-14 — the Elementalist off the ground

**Changed** three moves, on the three buttons she already had. Left click in the air is the
**Air bolt**, right click is the **Gale**, and `E` is **Landfall**. Four moves became seven.
Eight knobs are new, all under `Elementalist`: `Air bolt speed`, `Gale speed`, `Gale size
leaving her hand (x)`, `Landfall dive speed`, `Landfall stone, how far ahead`, `Landfall stone
rise`, `Landfall eruption, above the floor (turns)` and `Landfall eruption push`. Two of the
Oven's *slider bounds* moved with them and no baked value did: a move's `Reach` now runs to
twenty-eight metres — the width of the arena, past which more range cannot change anything —
and its `Knockback` to thirty, which is what every other knockback knob in the Oven already
runs to and what `Move::Knockback` would have had if it had not quietly inherited the shared
twelve.

**Why** the class had nothing in the air, and the README has had **Aerials** open since the
Champion answered it for itself: *airborne attacks should be variants of their grounded
counterparts rather than a separate move list.* That is a claim about one class until a second
one is built the same way. So: the button is the thing you are throwing and the row is where
your feet are, exactly as on the Champion, and a player who has learnt her standing up has
learnt most of her in the air.

#### The three decisions worth keeping if the numbers get thrown away

**Air, and why it is not earth.** Earth is what she is standing on, and off the floor she is
not standing on it. The two shots are the element she can reach up there; the way back to
earth is to go and hit it, which is Landfall. That also gives the kit's *"ice, air and
lightning are the specialisation axis for later"* its first outing without committing to a
loadout.

**Both shots travel, and nothing she throws standing up does.** Bolt and Cataclysm are instant
lines resolved on the frame they come out. These have a speed, and the reason is the situation
rather than the element: she is falling while she throws them, and an instant hit taken from a
position she cannot hold would be free. A flight time is what makes leaving the floor a trade.

**The Gale is worth what it has become.** It leaves her hand at 30% of its radius and arrives
at full size, and damage and knockback ride the same fraction — 36 at point blank against 120
at the tip. Every other projectile in the game is worth the same wherever it lands. This one
inverts the spacing, which is the same sentence Flame spitter is already written around, and
it hands the opponent an answer this class least wants to give and most deserves to be made to
give: *close*. The stun is deliberately flat, because frame data that changed with distance
would be a move nobody could learn.

#### Landfall, and the first startup in the game that ends on a place

Its row says 26 frames. What it *owes* is a 14-frame hang at the top and then a dive at 26 m/s
until her feet arrive — so from the top of her jump the wind-up is a little over half a
second, and from a short hop it is barely longer than the hang. The telegraph is as long as
the height she chose to open up, which is the property the whole move is built on: going
higher is buying reward with time the opponent gets to use.

**And they can use it, with no rule of its own.** The descent is an ordinary startup, so a hit
knocks her out of it exactly the way a hit knocks anybody out of a wind-up, and the slab she
was about to drive up never appears. That was the requirement and it needed no code — which is
the right outcome, and is worth noting because the obvious implementation (a bespoke
"interruptible" flag on the move) would have been a second way of saying something the engine
already says.

The slab is the payoff and it is **driven rather than raised**: out of the floor in six frames
against fourteen, because the telegraph was the plunge rather than the rise, and **leaning**
forty-five degrees away from her, so whoever is standing over it is thrown up and back instead
of merely staggered in place. Stones grew two fields for it — `rise` and `erupt` — and an
ordinary stone's `erupt` is zero, which is the old behaviour written down rather than implied.

**Verdict** open, and every number under it is a first guess. In order of how likely each is
to be wrong:

1. **Is the plunge's length-by-height a trade or a loophole?** Pressed low it is nearly all
   hang, which is the shortest telegraph and the same reward. If that reads badly the fix is
   probably a floor on the dive rather than a cap on the hang — she should not be able to
   *arrive* faster than a foe can answer, and how high she started should stay the thing that
   decides how long they get.
2. **Is a Gale at her own feet too weak to be worth throwing?** 36 damage is close to
   nothing, and a move that is nearly worthless at the range you are most likely to throw it
   may read as broken rather than as spacing. `Gale size leaving her hand (x)` is the one
   knob for it.
3. **Is a fourth structure's worth of terrain every time she leaves the floor too much?** The
   cap of three is a readability guess and this is a new way to spend it, on a button that
   also does something else.
4. **Does the 45° lean actually clear the space?** 13 m/s along it is a real shove on paper;
   whether it separates her from somebody who has closed, or just pops them into a spot they
   can airdodge out of, is the thing the move exists for and the thing a test cannot answer.
5. **The air row shares the grounded clips.** The Air bolt plays Bolt's flick, the Gale plays
   Cataclysm's throw and Landfall plays Fissure's *both hands driven into the ground* — which
   is very nearly right, and is why this shipped without four new recipes. Four authored
   clips is the obvious next piece of work on the class.

### 2026-09-14 — a shot aimed at the floor goes through whoever is standing on it

**Changed** two things, and the second is the reason for the first.

```
before   skillshot: a ground hit is raised to the CASTER's cast height
now      skillshot: a ground hit is raised to the middle of a fighter STANDING
         on that spot (`aim::standing_middle`)

before   Grasp: a channelled swing, dead-zoned level, 1.5 m to 10 m over 60f
now      Grasp: a channelled skillshot whose line is solved ONCE at the full
         reach, with the hold picking a point along it -- and back to 30f
```

**Why the raise moved.** The two are the same number on flat ground and nothing like it off
it. Standing on one of the low platforms, the caster's cast height is 2.75 m above the arena
floor, so every skillshot aimed at somebody below flew out level and over their head. Landing
one meant aiming at a patch of floor well short of the target, which is not a thing a player
should have to know. Measuring the raise from *the ground the ray met* makes the rule true from
any height, and it is what `controls.md` already said — "the middle of a fighter standing
there". `aiming.md` and `CLAUDE.md` said the other thing. One of the two was wrong and both are
fixed.

It is a small change even on flat ground: shots now end 0.9 m above the spot rather than 1.25,
which is a fighter's middle rather than a fighter's shoulder.

**Why the Grasp went back to being a skillshot, and what is actually different this time.**
This is the third version of its aiming and the first two each fixed the other's bug:

1. **Skillshot solved at the wound-up range.** The raycast's own answer changes as the range
   grows, so the far end walked off the floor and onto a wall and back. Holding the mouse
   perfectly still, the marker jumped about while the player was choosing a depth.
2. **Swing, dead-zoned level.** Nothing to stop against, so the line held still — but a level
   line out of a platform passes clean over anybody on the floor, which is the bug above wearing
   a different hat.
3. **Skillshot, solved once at the full reach, hold picks a point along it.** The line is the
   crosshair's, so it converges from any height; it is solved at a constant range, so it does
   not move while the mouse does not; and the hold slides a marker along it.

The third is not a compromise between the first two — it is the observation that *solving the
line* and *choosing a distance along it* are separate questions, and the first two versions
had them tangled. `a_still_mouse_holds_the_line_and_only_the_marker_moves` measures the
direction frame by frame across a channel and gets zero drift at every pitch.

**The far end of the line is also the furthest the marker can wind**, which falls out for free
and is right: a Grasp fully held at a wall six metres away converges on the wall rather than
three metres inside it. `the_marker_never_reaches_past_what_the_crosshair_is_on` pins it.

> **Wrong, and reversed the next day** — see the entry below. Capping the distance at the
> solved length puts the scenery in charge of *how far*, which is the half of the question the
> hold is supposed to own. The marker winds along the move's own reach and goes through walls.


**Not fixed: melee swings from a platform.** The Champion's spear thrown laterally off a
platform still goes out level and over a target on the floor, for the same reason version 2 of
the Grasp did — the swing dead zone. Left alone deliberately. A swing is not aimed *at*
anything, it is a body moving through an arc, and the dead zone exists because you fight people
at your own height by looking slightly down at them. Making it read a target's height would be
making a swing into a skillshot. The honest version of the complaint is that melee is an
imprecise zone and stepping off a platform is the answer; if it turns out to matter, the knob
is `swing_level_to` and the real fix is probably that the dead zone should shrink with height
above the floor.

**The channel went back to half a second.** It had been doubled to sixty frames while the
marker was still jumping about, on the theory that it was too fast to read; once the line
stopped moving, thirty was legible again and a full second of standing still was simply a long
time. The marker now covers about twenty-eight centimetres a frame, which makes placing a
specific depth a real piece of execution rather than a wait.

**Verdict** open on the Grasp, and this is the version to play rather than the last two. The
worry that survives all three is unchanged in shape but smaller at thirty frames: the wind-up
is a telegraph, and the marker being legible now makes it easier for the other player to read
the depth and step out of it too.

### 2026-09-14 — the crosshair picks the direction, the hold picks the distance, and nothing crosses over

**Changed** one line, and it undoes a rule from the entry above that should never have shipped.

```
before   the marker winds along the SOLVED path, so a ray that stopped on a
         wall six metres out capped the Grasp at six metres
now      the marker winds along the move's own reach, so the same Grasp is
         ten metres and the arms converge four metres behind the wall
```

**Why it was wrong.** The entry above got the split right and then let the two halves leak into
each other in the last paragraph. "Solve the line once, then pick a point along it" was
supposed to separate *which way* from *how far*; capping the distance at the solved length puts
the scenery back in charge of the second question. The result is an ability that quietly
becomes a different ability depending on what happens to be in front of you — a full wind-up
that reaches ten metres in the open and two indoors, with nothing on screen saying why. The
marker was honest about it, which is worse rather than better: it told the player their fully
charged cast was a stub.

**A wall is a thing to punch an ability through.** The arms are a cone that converges; there is
no reason for them to respect a surface on the way. Aim at a wall two metres away, wind to
full, and it is still a ten-metre Grasp. `a_grasp_wound_to_full_range_reaches_full_range_through_a_wall`
pins the extreme version — pointed straight down at the floor underfoot, the ten metres go
*under the arena*, and that is correct, because what the player asked for was a depth.

`the_marker_never_reaches_past_what_the_crosshair_is_on` is deleted and
`the_marker_is_as_far_out_as_the_hold_and_nothing_else` is back, which is the assertion the
first version of the channel had and the right one all along — it was only ever failing because
the *aim* was being solved at the wound-up range. Same assertion, different bug underneath it.

**Verdict** settled, on this part at least. Which way and how far are two questions, and the
only thing that should answer the second is the button.
### 2026-09-14 — the camera climbed with you, so the aim point ran away

**Changed** off the ground, the camera's sphere stays centred **below the fighter's feet, on the
height they left**, rather than riding up with them. Eight knobs are new, all under `Camera`:
`Airborne framing, full at (m)` = 3, `most it takes hold a frame` = 0.10, `most it lets go a
frame` = 0.045, and the four handles of its curve. Nothing already baked moved.

**Why.** The report was that a shot thrown from the air, aimed down, went somewhere nobody
chose. Two separate things were wrong and they compounded, which is why the symptom had no shape
to it. The first was the skillshot lift measuring from the caster rather than from the ground
the ray met — fixed the same day from the other end, by the platform case, and written up in the
entry above as `aim::standing_middle`. This is the second.

The camera's sphere is anchored to the fighter, so a jump takes the eye up with them — and at a
fixed downward pitch the patch of floor under the crosshair is set by how high the eye is. Hold
the mouse perfectly still and climb five metres and the thing you are pointing at races seven
metres away from you. There is nothing to learn there; the aim point is simply not yours.

> You climb the screen toward the crosshair instead of the camera climbing beside you — until
> you are just under it, and from there it follows again.

**How far it may hold is derived rather than tuned**, and that is the part worth keeping if the
numbers get thrown away. It is exactly the rise that carries the fighter from wherever the pitch
zone has put them on screen up to the turn zone's own top waypoint — *the head riding 5% under
the crosshair* — and no further, because past that they would be climbing over the reticle.
Which makes the awkward cases answer themselves: look steeply down and the floor zone has
already carried you to the reticle with your feet on the ground, so there is no room left and
the camera stays glued to you, which is exactly right when what you are looking at is the patch
of floor you are standing over. At a shallow aim it works out at about 2.9 m.

Measured on a full jump at 30° down: the eye moved 0.05 m while she climbed the first 3.0 m, and
the aim point held inside a metre of where it started. Before, the same climb swept it from 0.9 m
to 8.0 m ahead of her.

Two knobs shape the approach. An **S-curve in height**, so a hop barely moves it — at `full at` =
3 m a short hop fits inside the hold entirely and the camera simply does not move. And an
**asymmetric rate limit**: quick to take hold going up, slower to let go coming down, because
terminal velocity is eighteen metres a second and the last few metres of a long fall arrive in a
handful of frames. Setting the two equal turns the asymmetry off.

**The cost, stated plainly:** the framing now has memory, so it is simulation state
(`Player::aloft`), in the rollback snapshot and in the desync checksum. That is the same
argument that pulled the camera's knobs into the checksum in the first place — the eye is where
the aiming ray starts — and it is why this could not be done in `view`.

**Verdict** open; this wants playing, which is what it was built for. Things to watch, in order
of how likely each is to be wrong:

1. **Is 3 m the right height to be fully held?** It is set so that a short hop is entirely
   inside the hold and a full jump (5.7 m at this tuning) spends roughly half its climb there.
   Lower and a hop starts swinging the view; higher and the top of a jump arrives as a lurch.
2. **Does the hold read as the camera lagging rather than as you rising?** That is the failure
   mode of the whole idea, and it is the one a measurement cannot detect.
3. **Is letting go at 0.045 a frame slow enough on a long fall, or is it now visibly behind on
   landing?** At the moment the camera is about 1.4 m low as the feet touch and takes a dozen
   frames to settle.
4. **The Elementalist's Landfall dives at 26 m/s.** The framing unwinds slower than the plunge
   arrives, so the camera is deliberately trailing her all the way down. That may read as
   weight, or it may read as the view failing to keep up with the move.
5. **Does anything want this besides a fighter in the air?** Being knocked off a ledge frames
   the same way as jumping to the same height, which seems right and has not been played.

### 2026-09-14 — the Gale was a wall of air, and it is a frisbee

**Changed** three things about the Elementalist's airborne right click, from playing it. Its
`reach` went 16 m → 32 and `Gale speed` 16 → 24 m/s, both as asked. One knob is new,
`Gale full size after (m)` = 16, and one slider bound moved: a move's `Reach` now runs to 40 m
rather than 28.

**The drawing was wrong, and it was the complaint.** *"The rclick isn't a disk, or maybe it's a
disk that faces me."* It was: the mesh was squashed along its own direction of travel, so the
flat face pointed where the shot was going and the player — standing behind it — saw the full
circle head-on. A wall of air coming at you.

The hit volume was never that. `aim::first_along` swells the victim's standing cylinder by the
shot's girth in **radius** and never in height, so what a Gale occupies is a horizontal disc of
that radius sweeping along its line: the same clearance saves you by stepping aside and does not
save you by standing above it. A frisbee, flying edge-first. So the fix is identity rotation and
a thin flat disc — the drawing catching up with the rule rather than the rule changing.

Worth noting as a near miss of the overlay rule. `state::hitbox` is drawn by the debug overlay
and cannot drift from the hit test; a projectile's own mesh is outside that machinery, and drew
a shape the game does not have for a week with nothing to catch it.
`the_gale_is_a_frisbee_rather_than_a_ball` now pins the volume, which is the half a renderer
cannot lie about.

**Why the growth got a knob of its own.** The disc's size was measured against its `reach`,
which is fine until the range moves — and the range just doubled. Tied together, "fly twice as
far" also means "be half as big everywhere a fighter actually stands": at 20 m the disc would
have dropped from full size to 74% of it, and the damage with it. That is a retune nobody asked
for wearing a range change's clothes. How far a shot goes and how fast it opens are two
decisions and now they are two numbers; the opening distance kept the old reach, so the disc
opens exactly as it did and simply stays open for the second half of a much longer flight.

**Verdict** open. Things to watch:

1. **Is a 32 m disc at 24 m/s still walkable-away-from?** It crosses the arena in a little over
   a second now. The whole design of the move is that you get to decide about it.
2. **Does full-size-for-the-second-half read as flat?** The move's identity is that it is worth
   what it has become, and it now spends half its flight having become all of it. If that reads
   as a projectile with no character, the answer is to stretch the opening rather than to
   shorten the range.
3. **Does a flat disc read at all from behind it?** Edge-on is the thinnest possible silhouette
   from exactly where the player is standing. It may want to be visibly thicker than the volume
   it stands for, which would be the first deliberate lie in any of this and should be argued
   for rather than slid in.

### 2026-09-14 — the frisbee is thrown, not laid flat

**Changed** how the Gale is drawn, twice over, and nothing about what it does. Same speed, same
reach, same girth, same hit test. No knobs moved.

**The complaint after the last entry.** *"Right now it's just a giant orb… it reads more like an
orb or a shield. It's not that — it's offensive."* Two faults, and they were compounding.

**It was a sphere.** The disc shared the bolt's mesh, `Sphere::new(0.5)`, squashed to 12% on one
axis. A sphere has no flat face and no rim: every normal points straight out from the centre, so
there is no edge for the light to break on and no silhouette that changes as it turns. In an
almost-transparent material that is a glowing blob whatever you scale it to, and a blob that is
wider than it is tall is a blob. It has its own mesh now — a real disc (`Cylinder`, 0.18 thick
relative to its radius) with a rim you can see it turn on — and its own pool, because which mesh
a shot is drawn as must not be decided per frame on the rollback path.

**And it was laid flat in the world, not in the throw.** The last entry got "flat" right and
stopped one step short. The rotation was identity, so a Gale thrown *down* at somebody was a
dinner plate sliding horizontally through the air on its way to the floor — face-first again,
just face-down this time instead of face-forward. A thrown frisbee tips with the throw.

So the axis the disc spins about is now **square to the line of effect that aimed it, and in the
vertical plane containing that line**: `n = up − (up·dir)·dir`, normalised — the vertical with
whatever part of it runs along the throw taken out. Level throw, flat disc. Throw angled down at
40°, disc tipped 40° nose-down, edge leading all the way in. That is the whole rule, and it is
the user's, stated geometrically.

**It costs the hit test nothing, which is the part worth checking rather than assuming.** The
disc's sideways half-width is `dir × n`, and both `dir` and `n` lie in the same vertical plane,
so that cross product is horizontal however the throw is pitched. Tipping the disc *inside* the
plane its own path already lies in leaves the horizontal footprint exactly where it was; all
that moves is where the leading and trailing edges sit vertically, by less than the body height
`aim::first_along` already spans. Step aside and you are clear, stand above it and you are
clear — before and after. `the_gale_is_a_frisbee_rather_than_a_ball` measures that directly off
`aim::first_along` and is unchanged.

**The last entry half-predicted this and misread which half.** It asked whether a flat disc reads
at all from behind it, and guessed the answer would be to draw it thicker than its volume — the
first deliberate lie. It did not need one. What it needed was a shape with an edge, and an
orientation that turns as the shot is aimed, so the silhouette is doing work instead of sitting
still. Worth remembering the next time "make it bigger than it is" looks like the fix.

**Verdict** open. Things to watch:

1. **Does a downward Gale still read as reaching the target, or as diving past them?** Nose-down
   is right for a throw at the floor and may be too much for a throw at somebody's chest from
   just above them.
2. **Is 0.18 of the radius the right thickness?** Thin enough to be a disc, thick enough to catch
   light at a glance. The number is the drawing's alone; the volume it stands for is thinner
   still, so this is already a small lie and should not grow without an argument.
3. **Does the rim read from directly behind, where the player usually is?** The throw tips the
   disc away from face-on for anything but a level shot, which should help exactly in the case
   the last entry worried about — and does nothing for a level shot, which is the common one.

---

### 2026-09-15 — the Champion's three autos became three different shapes of pressure

**Changed** the nine grounded chain links, and three pieces of machinery underneath them.

The class had three weapons that differed in *reach and weight* and swung the same three
ways: across, down, and straight out. That is a range band, and range bands are what the
class already had. What it did not have was a reason to reach for one weapon rather than
another when the range was the same — so each weapon has been given a **job** instead, and
the frame data, the shapes and the clips have all moved to serve it.

**The sword is the one you throw while moving.** Two descending diagonals, mirrored — down
from the right shoulder, then down from the left — and then a rising cut up the line the
second one came down. Lowest startup and lowest recovery in the class by some way (6/5/9
against the hammer's 15/12/20), and **each of the three steps forward**: 0.55 m, 0.55 m,
1.2 m. A whole sword string closes 2.3 m of ground, which is the difference between "the
fast option" and "the option that gets you there".

**The spear is neutral.** A one-armed jab off the leading hand with the pommel still at the
hip — the only one-armed attack in the class, and the thing that makes it read as a poke
rather than as a short lunge. Then the odd one: a sixteen-frame wind-up, past reaction,
that dashes 1.8 m behind the point and hands out the biggest on-hit advantage in the kit
(+14, which makes the finisher a true combo). Then a spinning sweep, the shaft round the
whole body at knee height, with real knockback — the class's only answer to somebody who
has already closed, and the only volume in the game that threatens behind you.

**The hammer is weight.** A heavy overhead slam with the longest stagger in the chain
(+11 on hit); a short, mid-weight tear back up out of the floor that shoves rather than
lifts; and a finisher that dashes 1.5 m and **throws them up**. The last of those is the
new decision: **press jump during the wind-up and the knock-up is 1.6× and you leave the
floor on the frame it lands**, so the pair of you arrive in the air together and the air
hammer is waiting. Decline and it is a knock-up and a reset. Paid on contact, not on the
press, so a whiffed finisher leaves you standing in your own recovery — the rule the aerial
fan's shove already follows.

**Three pieces of machinery, and each is true of every ability at once rather than of this
class.**

*A move may carry the body.* `Move::step` is a distance down the facing the move locked,
spent over `tuning::step_lead` frames of run-up and then the frame the hitbox appears on —
so the weight arrives with the weapon. It is **added** to the stick rather than replacing
it, which is what lets a cut thrown while strafing come out diagonally instead of snapping
to the front. The follow-through afterwards is momentum bleeding off through the hindrance
ramp, not the step.

The window was the whole active period first, and the hammer's finisher is what found the
problem: it put its head through the floor on the first active frame and then carried the
body most of another metre past it, feet skating, for the five frames the volume was still
out. Ending the drive on contact is the rule that is right for both a cut that sweeps and a
slam that plants.

*A swing may be rolled off the vertical.* `Plane::Diagonal(Hand)` is the upright plane
tilted by `tuning::cut_roll`, with the hand naming which shoulder the head starts over —
one tuned magnitude and the sign from the hand, exactly the way the Dual mage's two wings
share one span. A cut that is either level or vertical has to choose between owning the
width of the front and owning the height of a body; a diagonal owns both, which is why a
swordsman throws one.

*The jump button can be read inside another move's frames.* One move does it. Whether that
generalises is an open question below.

**Two things this broke, and both were worth breaking.**

`a_weapon_keeps_its_shape_for_the_whole_chain` asserted that a weapon's three links were
all the *same* volume. They are not any more: the sword's cuts mirror each other, which is
the whole of why the string flows, and the spear's finisher spends its length swept flat
instead of thrust. What is actually load-bearing is that **no two weapons ever put out the
same volume**, so the shape on the screen always names the weapon — that is what the test
says now, and it is a stronger claim than the one it replaced.

`the_three_weapons_own_three_different_pieces_of_space` probed the sword at 3.2 m and
expected a miss. It connects now, because the step is real reach. The honest restatement is
two properties rather than one: the spear still reaches into a band the sword cannot touch
(4.15 m against 3.40), **and** a spear poke leaves you standing where you were while a
sword cut does not. Where you end up is half of what a spacing weapon is, and it took a
move that carries the body to make that visible.

**One bug fell out, and it is the reason the next paragraph exists.** The spinning finisher
swept one way in the clip and the other way in the hit volume, and nothing in the game
would have said so — `sim` cannot see an animation and `anim` does not resolve hits. The
cause was a doc comment: `Move::arc` said a positive arc runs "right to left across the
body", which is true of an upright swing and backwards for a flat one, because the body is
authored in a left-handed frame dropped into a right-handed world. The comment is fixed and
so is the arc, but the fix that matters is
`the_champion_swings_the_weapon_the_player_can_see` in `view/tests/kinematics.rs`: it reads
the drawn weapon off the baked clip and the volume off the live simulation and fails if
they disagree about up or about sideways. It found this the first time it ran.

**Verdict** open — nobody has played it. Things to watch:

1. **Is the sword's step too much pressure?** Each link closes ground whether it lands or
   not, so a held sword string walks 2.3 m into somebody. The counter is that you finish
   inside their range having spent your fastest options; whether that is a real cost is
   the first thing to find out.
2. **Is the spear's second hit readable enough at sixteen frames?** It is deliberately past
   reaction, and it closes 1.8 m. If it is not visibly a two-part move — coil, then dash —
   from across the arena, the wind-up is not doing its job and the answer is the clip
   rather than the number.
3. **Does "jump into the finisher" occur to anybody?** There is nothing on the HUD that
   suggests it and no other move in the game reads a button mid-animation. If it has to be
   taught, it may want to be the hammer's rule rather than one move's.
4. **Is +14 on hit too much?** It makes hammer-after-spear-two a guaranteed finisher, which
   is the point, but a guaranteed finisher off a move that also closed two metres may be
   the whole class.
5. **Does the spin's knockback fight the chain?** It is the one link with real knockback
   and it is a finisher, so nothing follows it — but it also ends with you standing where
   the string started, which no other finisher does.

### 2026-09-16 — shift is one verb, and Lance goes to middle click
**Changed** Shift plus a click stopped being an attack input, on every class. The Dual mage's
Lance moved to middle click. The Bulwark's Slam, the Elementalist's Fissure and the Blood
mage's Rend now have no input at all; the Shadow Reaver's Executioner was already on `E` and
lost nothing.

**Why** Shift meant two things and the way to tell them apart was whether a click happened to
be held, so what the key did depended on what the rest of your hand was doing. Every other key
in the game means one thing. It also removed the *Move + heavy attack* collision by removing
one side of it.

The Dual mage is what made it urgent rather than tidy. Her committed cast wanted a two-form
split — light and dark, decided by the force she carries — and it could not have one on shift
plus **left** click, because that input has a side: it pushed her dark whatever she was
holding, and the light form had nowhere to live. Middle click has no side, so by the class's
own rule it pushes her further along her current path, and the form is then free to come from
the arm she last punched with. Two rules stopped fighting.

**Verdict** open. Watch three things. Whether `M` is reliable enough for a cast thrown every
exchange rather than a once-a-match finisher — `U` stands in, and the answer may be that the
stand-in has to be the binding. Whether the three stranded moves are missed at all, which is
useful information either way: a committed move nobody notices the absence of may not have
been earning its slot. And whether "a click still wins when both are held" is the right
precedence now that the click is not what the shift is *for*.

### 2026-09-16 — the Dual mage's depth curve, built at last
**Changed** `state::depth`: one straight line from `depth_floor` (0.5) at the centre of the
bar to `depth_ceiling` (2.0) at either end. Everything she throws is multiplied by a point on
it — damage, knockback and pull, launch, leech, what a field drains, how long it lasts, and how
big what arrives is.

**Why** It is the class's founding idea and none of it existed: a cast at the edge was the same
cast as one at the middle, so "ride as close to the edge as you can" was a number going up on
the HUD and nothing else. Built as one function rather than per ability, because the whole
point is that it is true of everything at once.

**Two exclusions, and they are the interesting part.** Depth does not touch **how far** a move
is thrown or **how fast** it comes out. Spacing and frame data are what two players read each
other with, and a class whose range or startup slid continuously along a bar only one of them
can see is unlearnable from both sides. The first version did scale reach, and it was wrong in
a way that showed up immediately in the harness: a Judgement thrown level from depth landed
twelve metres away instead of six, and the light Lance's burst — the thing you aim *past*
somebody — moved from seven metres to ten and a half depending on a number behind her. So the
bar changes how much it hurts and how big the thing that arrives is; where you can put it is
fixed.

**A cast is worth where you were standing when you pressed the button** (`Player::thrown_at`),
not where its own push has since taken you. Throwing anything moves the bar on the press, and
the finisher moves it by 26 — so read live, a Judgement from dead centre came out at 0.89
rather than 0.5, and the one move that is supposed to be embarrassing at the centre was the
least embarrassing thing there. It would also have meant the bar on the HUD never matched what
the player got.

**The two autos are exempt from the size half**, and only that half. Their reach is pinned to
the punch that throws them — `view/tests/kinematics.rs` checks the blade starts where the fist
stops — and they are thrown every second, so a volume drifting off the animation would make the
steering wheel unreadable.

**Verdict** open. Half at the centre and double at the edge is a four-to-one spread, chosen so
the difference is unmistakable rather than because anything says four. The risk in one
direction is that the middle of the bar reads as broken rather than weak; in the other, that
nothing below the last quarter is worth casting from. Both knobs are in the Oven under
`Dual mage`.

### 2026-09-16 — one auto pulls and the other pushes
**Changed** The dark auto's knockback went negative (a pull, measured along the line between
the two bodies rather than down her facing) and it leeches 12%; the light auto shoves. The
tip of the wing now multiplies the *shove* as well as the damage (`wing_tip_shove`).
`Move::knockback` is signed, which it was not before.

**Why** The two autos are the steering wheel and they were the same punch twice. Giving them
opposite answers to the question of where the two of you end up standing makes which arm you
punch with a **spacing** decision at the same time as a meter one — which is the whole argument
for putting the mechanic on the buttons a player presses constantly. A fragile melee mage stays
attached with the dark hand and buys herself room with the light one, and cannot ask for either
without committing to a side of the bar.

**Numbers.** At the centre it moves somebody about 0.2 m, at the deep threshold 0.6 m, at the
edge 0.7 m — and the tip doubles all of those. Small on purpose: this is a punch, not a
shoulder charge, and the thing it has to do is change the range you are fighting at by about a
step.

**Verdict** open, and the number to watch is the pull. Being dragged is worth more than being
shoved at the same speed, because you are usually walking into the shove and away from the
pull. The two are within 10% of each other today, which may be a mirror that should not be one.

### 2026-09-16 — Lance is two moves, and the wind-ups are the whole point
**Changed** Split Lance into **Light lance** (9/4/18, the line pokes and a burst detonates
where it ran out) and **Dark lance** (16/4/20, no volume of its own; the line catches the first
thing it crosses and drains it until the leash parts). Two clips, authored against each other.

**Why** The kit has specified both forms since it was written and nothing on the class had a
split. What made it buildable was middle click — see the entry above.

**The wind-ups are the ability.** A person standing opposite gets the startup and nothing else
to decide between getting out from under a burst and closing to break a tether, and those are
opposite answers. So the light one rises off the right shoulder, goes early and dives down its
own line; the dark one sinks onto the rear leg, drags the left hand down past the hip and comes
through low with the palm open, and its contact pose leans *away* from the arm because
something on the end of it is about to start pulling. Same input, opposite silhouettes, and
opposite arms — dark lives in the left arm on this class.

**The leash is the one number depth does not touch.** Depth buys a harder drain and a longer
hold; how far she may stray is a rule, and it is the whole ability. A leash that grew with the
bar would hand the deep version the one thing it is meant to pay for, and at the edge it would
reach most of the arena.

**Verdict** open. The tether does not pull, on the grounds that the dark *auto* is what pulls
and two pulls would make one of them redundant — but a leash that never tugs may read as a rope
rather than a tether. And it holds fighters only: it catches a Ridgeback with its first pass
and then parts, because nothing holds a ten-metre animal on a leash, which makes the dark form
strictly the worse of the two in a hunt.

### 2026-09-16 — Sweep goes round past both shoulders
**Changed** The arc from 0.30 turns to 0.58, the active window from 6 frames to 9 and the
recovery from 16 to 14. Light throws them off their feet (the launch is the light form's
alone); dark slows them and heals her per target caught. The clip winds the hands behind the
left shoulder and carries them through behind the right, with a fourth key across the active
window.

**Why** It is the answer to somebody who has already got inside the punches, and the punches
are long and thin and thrown out in front — so the person it exists for is standing beside her
or past her shoulder, and a cut that only covered her front would miss exactly them.

**The frames moved because the geometry did**, and the animation is what found it. A hand at
arm's length sweeping 209° in six frames travels a third of a metre a frame, which
`anim/tests/clips.rs` calls a teleport, correctly. A wider sweep takes longer: nine active
frames is the same motion at a speed a body could produce, and it costs a frame on block, which
suits a panic button.

**Verdict** open. Per-target healing rather than a share of the damage is what makes the answer
to being swarmed the same move as the answer to being cornered; in a duel it is one target and
may read as a flat refund.

### 2026-09-16 — Judgement earns its status through power
**Changed** It leaves a **field** now: a wide, low-damage disc that burns anybody in it and
makes *her* fast while she is in it. Radius, damage and how long the field lasts are all on the
depth curve. Its meter push got a tier of its own — 26, against 5 for an auto and 12 for a
cast. Startup 22, recovery 28, repeat lockout 150%.

**Why** The depth gate came off on 2026-09-13 and took the finisher's status with it. The
class's own principle says the replacement is *power*, and this is that made literal: at the
centre a small radius, a small number and a field that is over before anybody walks through it;
at the edge the biggest thing in the game. The 26 is the other half — a Judgement thrown from
the deep threshold lands her well past it and one cast from the edge, which is what
"a deep finisher nearly throws you over the edge" was always describing.

**Verdict** open, and the number to watch is the total. At full depth the strike alone is
about 43% of a health bar and the field can take it past 80% if somebody stands in all of it.
It is reactable at 22 frames, −14 on block, and thrown from a position that is already burning
her — but "the biggest thing in the game" and "too much of a health bar" are one tuning pass
apart.

### 2026-09-16 — a line skillshot was a bubble on the caster's chest
**Changed** `state::hitbox` reads a skillshot's volume as the whole line from the hand to the
point the crosshair picked, unless the move is one of the two that resolve themselves the
instant they fire and stop at whatever they met.

**Why** Not a feel decision — a bug, found by playing the class rather than by a test. The
capsule was drawn to `beam.at(p.beam_reach)`, and `beam_reach` is set only by the
Elementalist's two instant beams and is zero for everything else. So the Lance, a four-metre
line skillshot, had a hitbox that was a ball at her sternum: it could only hit somebody
standing on top of her, at which range the autos are better in every way.

Worth recording as a feel entry rather than a fix, because of how it hid. Nothing failed. The
move came out, the animation played, the frame table printed a sensible row, and the only
symptom was that the ability felt useless — which is indistinguishable from a tuning problem
until you look at where the volume actually is. The lesson is the debug overlay's own rule
pointed the other way: it draws what the hit test uses, so it would have shown this
immediately, and nobody had looked.

**Verdict** kept, obviously. The same change moved a skillshot's origin to the hand that throws
it, which is what lets the two Lance forms be told apart by the arm as well as the wind-up.

### 2026-09-16 — the whole roster was drawn mirrored
**Changed** Authored poses are reflected into the arena's frame on the way to
being baked (`anim::bake::as_drawn`), and `aim::Hand::outward` flips with them so
the simulation swings from the same side. A positive flat swing arc now sweeps
toward the body's left, and the strafe clips travel to the side they are named
after.

**Why** Not a feel decision — a bug, reported as one. Left click came out of the
Dual mage's right hand.

The cause is one line of arithmetic that was never checked. A pose is written the
way a person describes a body: `+Z` forward, `+Y` up, left arm at `-X`. That is a
**left-handed** frame. The arena is right-handed, and `view::body_turn` embeds one
in the other with a rotation — which cannot change handedness, so `-X` came out on
the body's *right*. Every clip in the game was drawn as its own mirror image:
`shoulder_l` moved the arm on the right, `plant_l` put a foot on the right,
`walk_left` strafed to the right while the body moved left.

**How it survived.** `aim::across` had been deliberately written to follow the
skeleton rather than the world, with a good argument attached: what a hitbox and
an animation have to agree about is which arm the player can see swinging. The
argument is right and it was holding two wrongs in place. The simulation and the
renderer agreed with each other and both were the mirror of the body, and *every*
handedness test in the suite compared the two of them to each other. Nobody had
written the one that checks either against the world's own idea of which side of a
body is its left. Both exist now — `view/tests/kinematics.rs` and
`sim/tests/aiming.rs` — and they are the point of the entry.

It took a class where the arms *are* the mechanic to surface it. On everything
else a mirrored body is just a southpaw and nobody looks twice.

**The reflection is applied at the authoring boundary** rather than by renumbering
the six hundred lateral coordinates the recipes are written in, because those
numbers are not wrong: they say what their authors meant, in the frame they were
told to write in. What was missing was the conversion where the two frames meet.
`Pose::mirrored` was already there and already tested.

**Verified as an exact mirror**, which is the only way to change every animation in
the game without being able to look at them: every joint of every frame of all
eighty clips was solved before and after, and each one is its own reflection to
within a rounding error — 40,496 samples, zero deviation. Nothing is distorted;
each clip is the mirror image it should always have been.

**Verdict** kept. Two things fell out that are worth watching. Every character is
now handed the other way round — a stance mirrored is just the other stance, and
each clip finally matches the prose in its own recipe, but anyone who had learnt
the old silhouettes will notice. And the Bulwark's shield now hangs off the body's
left hand rather than the slot named `HandL`; it was on the right before and
nobody had said so.

### 2026-09-23 — Blood mage M1: grey health and the scythe
**Changed** Lost health on the class turns grey instead of going — every cost and every hit
moves red into a segment that fades at 12 a second and that only a pool will turn back. The
auto became Reaping sweep on left click (8/5/14, 22 damage, 2.8 m, cost 3, a tip at 65% of
the blade worth ×1.5), and Reap took Rend's row on right click (20/4/26, 110, unblockable,
an overhead, cost 55). Both reaches multiply by a line to ×1.5 at a full bar of grey, damage
to ×1.3, and the blade is drawn at that length whether or not she is swinging. The Bloodletter
moved to middle click and leeches nothing. Two clips re-authored: the overhead, and the sweep
low to high off the left hip.

**Why** The proposal's inversion — the correct answer to being wounded is to go in — needs
the wound to be a weapon, and a reach that scales is the only reading of that both players
can see. The fade's first number is the plan's own: a Reap's cost survives one exchange
(its whiff plus a dodge, 72 frames) with more than half left. Faster and the blade never
gets long enough to matter.

**Tried and kept off:** removing the `leech` column outright, which the plan asks for. The
Dual mage's dark auto and her tether heal through it and `dual_mage.rs` pins that, so the
column stays and is zero on every move of hers — `feel.rs` now asserts the zero.

**Verdict** open. Built, unverified: C1's questions (does the blade visibly grow; do you feel
more dangerous after being hit, or just lower; does the sweep's arc read as a scythe) are
the person's. The Reap's fall needed a mid key to stay inside the continuity ceiling: a
straight blend from an arched back to a folded one moved the chest a hand's width in one
frame.

### 2026-09-23 — Blood mage M2: essence pools and the drink
**Changed** Every hit she lands spills a pool under the target with a volume equal to the
damage; radius is 0.24 per root of the volume, pools drain at 10 a second, merge on overlap,
and are capped at four per mage. The effect array grew from eight slots to twelve. A move
landed over a pool drinks its column's share (sweep 35%, Reap 60%, Bloodletter 30% on the way
home, spike the whole pool), converted out of grey and never past it, and the pool loses
exactly what she got; the drink comes before the spill. `cargo run -p sim --bin essence`
prints the pool and drink tables.

**Why** The heal has to be somewhere. A pool is a place, and making the heal a place is what
turns "aggression" from an adjective into a direction on the floor.

**Reverted:** the Bloodletter drinking on its cuts as well as on its crossing. Landed on a
Reap's pool it took three shares in one throw — the out-cut, the return crossing and the
return cut — and came back with 85 against the Reap's 64. It drinks once per pool now, on
the way home only.

**Moved:** the drain from 12 to 10 a second and the sweep's cost from 6 to 3, so that the
relationship *a cast landed over a pool of its own making returns more than it cost* holds
for the sweep. At 12 a second a sweep's smear (22) was down to 14 by the time the next
sweep could land on it, and 30% of 14 was the cost exactly. The relationship is pinned in
`essence.rs`; both numbers are knobs.

**Verdict** open. C2's questions — did you know where to stand, did the heal feel earned or
automatic, does four pools clutter the arena — are the person's.

### 2026-09-23 — Blood mage M3: the blink, the haul, the spike on a pool
**Changed** A dodge with the crosshair on one of her pools puts her in it and spends it, on
the ground and in the air; the airborne one costs the airdodge and lands her. All four Grasp
arms on the creature haul her to the contact point at the reel speed. The Black spike is one
event: on bare floor the move's own disc hits, launches (9 m/s), slows and spills; on a pool
the whole pool erupts at its radius, launching and slowing everything in it and drinking all
of it. The drain field and its three knobs are gone; the spike stands for 20 frames as the
thing you can see. `feel.rs` gains *every class has a move that carries the body*, with the
Dual mage's row pending.

**Why** The three payoffs from one object: the blink is the movement, the haul is the
utility, the eruption is the damage, and none of them is a move added to fill a slot.

**Reverted:** asking `aim::pointing_at` about a pool. With the pool's radius folded into the
slack, the column it tests was six metres tall, and a blink aimed at the sky went through.
`aim::pointing_at_disc` is the same ray against a short cylinder on the pool's own disc, 1.5 m
tall — a fourth function in `aim.rs` rather than an angle worked out beside the dodge.

**Found:** the spill has to read the victim as they stood when the hit landed. Read after
the launch, a spiked victim was airborne and spilled nowhere, which made the one move meant
to seed a pool at range the one move that never did.

**Verdict** open. C3's questions — does the loop occur to you unprompted, is blink-or-drink a
real decision, does the eruption read as the floor coming up — are the person's.

### 2026-09-23 — Blood mage M4: the creature, the hunt, the costs
**Changed** The scripted hunter Reaps on right click; the hunt report gains THE BLOOD (pools
made, health drunk, health drunk while the creature was toppled). Costs to the proposal's
shape: sweep 3, Bloodletter 8, Reap 55, Grasp 60, spike 80.

**Measured** One scripted hunt as the class runs to completion (the hunters went down at 143
s, one topple, 75 rides): 5 pools made, 2417 health drunk, 32 of it while the creature was on
its side. The instrument's creature table: a sweep on a standing Ridgeback leaves 22, on a
toppled one 30, and a Reap on a toppled one 153 — the largest pool in the game.

**Verdict** open. C4 is one hunt and two versus rounds against a Champion who moves and one
who trades, and its questions — do the pools vanish before you can use them, and does that
feel like counterplay or like the class not working; do you out-heal a trader, by how much;
do you bank grey for the reach or heal as soon as you can — are the ones this entry cannot
answer.

### 2026-09-23 — Blood mage: the pool is a figure, a drink is one and done, the scythe stands up
**Changed** Three things from the first look at it, all presentation-and-rule pairs, since
the rule is that what is drawn is what is tested. A pool is a shadowy column the size of the
body it came out of — full at 110 essence, never under a third of a body, shrinking as it
drains and drawn more solid the more is left — instead of a disc 0.24 m per root of essence
across the floor. A drink **spends the pool**: the move's share of what is left comes back,
the rest is lost with it, and the pool is gone. The scythe is drawn as a haft and a flat
blade, the tip exactly at the hit volume's end while she swings and standing upright beside
her at rest; its base reach went from 2.8 m to 2.4 m. And a spike cast on a pool erupts at
0.3 m per root of the pool's essence, 3.4 m tall, at ×1.5 damage, where before it was the
pool's own radius at the spike's own damage — which on a small pool was *smaller* than the
bare spike and looked the same.

**Why** The blood spatters were far too big and spread over the ground; a pool could be hit
over and over for health, which is a heal with no decision in it; the scythe read as a
five-metre pole straight out along the facing; and there was no visible or numerical
difference between a spike on bare floor and one on a pool, which was the coolest idea in
the kit.

**What one-and-done changes underneath:** a sweep repeated on one spot no longer builds a
pool — each sweep drinks the last one's figure and leaves its own. Only the moves that do
not drink (the Grasp's four arms) pile essence on one spot, and the test that said five
hits make one pool now asks the Grasp. The shares stay meaningful the other way round: a
sweep through a Reap's pool takes a third and wastes the rest, which is a reason to save a
big pool for the Reap.

**Not done:** the figure starting as a shadow of the target's own model and coalescing. It
is a column; a fading copy of the target's skeleton is presentation and is the next step.

**Verdict** open. Unplayed since the change.

### 2026-09-23 — Blood mage: costs are a share of red, the scythe collects, the spike chains
**Changed** Four things from the second look. Every `Cost` on the class is now a percentage
of her *current* health rather than a flat number: 1 / 6 / 1 / 7 / 9, which at full health is
10 / 60 / 10 / 70 / 90 and at a fifth of a bar a fifth of that. The scythe collects: on every
active frame a sweep or a Reap drinks any pool of hers the blade passes over, nobody needed
in the way, except a pool younger than the swing itself. A bare spike is just a spike, drawn
without a skirt; an eruption keeps the disc, and now sets off every other pool inside its
radius, each of those setting off what it covers. And the weapon rides the hands the clips
put on it — the pole through the leading hand and past the trailing one, the tip at the hit
volume's end while it is out and at the live reach along the hands otherwise — and stands
at rest, butt on the floor under her left hand and the blade curving forward a little over
her head, drawn broader across the blade the more grey she carries. (It was carried low and
horizontal for an hour, to keep the blade out of the crosshair; that stopped it reading as a
scythe, which matters more.) The
sweep's drink went from 35% to 50% so a full-health sweep, whose cost is the largest it can
be, still returns more than it cost through its own pool.

**Why** At low health a flat cost was the class burning itself to death trying to get back
into the fight, and at high health it was too slow a way to open reach; a percentage does
the right thing at both ends. Swinging the scythe through a pool with nobody in it did
nothing, which is the opposite of what the weapon says. The spike and the eruption looked
the same, and an eruption that stopped at one pool made pool placement not matter. The
drawn scythe sat on a line the arms were not on and was pinned to the world's axes, and
with the blade at chest height it was over the crosshair.

**Watch for** the chain: three pools in a row is 700 essence and a launch across the whole
floor for one press. It is bounded by the pools there are and by one-and-done, but whether
a good Grasp-then-spike is a reward or a round is C3's question now.

**Verdict** open. Unplayed since the change.

### 2026-09-23 — Blood mage: the swing is essence, and right click is a bleed
**Changed** Two things. The sweep's hit volume now grows in **width** with grey as well as
reach — `Scythe width at full grey`, ×2 — and its damage curve went from ×1.3 to ×1.6 at a
full bar. The weapon itself no longer grows at all: it is iron, drawn at the row's reach in
her hands, and the volume is drawn around it as essence — the pools' own material, in the
hit test's exact capsule, more solid the more grey she carries, lingering and fading through
the first eight frames of recovery. And the Reap is gone from right click, replaced by the
**Haemorrhage**: a bolt (radius 0.7 m, 9 m in fourteen frames, 30 damage, 4% of red) spent
on the first body it reaches, which opens a three-second bleed of 8 every twelve frames,
each tick spilling a pool under the victim wherever they are. The pool cap went from four to
eight so the trail can exist. The scythe stands under the right hand now, so the left is
free to throw and cast without the weapon following it.

**Why** A weapon that got physically longer with grey looked like the model changing size
rather than the class's mechanic; the thing that grows is her blood, and it should look like
it. A wider volume is what turns grey into collection — the pools the swing passes near are
drunk — which pays the aggression the class is for. And the Reap was a second swing on a
class whose one swing already scales, while the kit's two payoff tools, the spike and the
Grasp, were both genuinely hard to land with nothing easier beside them. The bleed is the
easier thing, and it is not a payoff itself: it marks. A bleeding fighter is a fighter whose
every spike is an eruption and whose trail is a fuse.

**Measured** (`cargo run -p sim --bin essence`): a sweep's volume at 500 grey is 3.0 m long
and 0.67 m across against 2.4 by 0.45 at none, at ×1.30 damage; the bolt on a standing
dummy bleeds 120 over 15 ticks into one pool, and on a walking one into a trail 1.4 m a
stride, of which the last four strides are alive at any moment.

**Watch for** the trail's short life (a tick's pool drains in under a second) and whether
that reads as a fuse or as nothing; and the bolt landing too easily at 0.7 m, which would
make the marker free.

**Verdict** open. Unplayed since the change.

### 2026-09-23 — Blood mage: the Grasp and the Haemorrhage drink too
**Changed** Every ability that lands now collects: the Grasp drinks 60% of a pool its arms
land on, once for all four, and the Haemorrhage's bolt drinks 40% on its cut. One rule
underneath it: a hit an effect delivers drinks only pools *older than the effect*, so four
arms closing on one spot in one frame take a share of the pool that was there and nothing
of what they spill themselves. Without that the second arm drank the first arm's spill,
and a Grasp on bare floor refunded itself.

And the Grasp drinks a second time where the haul ends: the pool at her own feet that the
victim is hauled onto, which is the pool the kit's play pattern -- "Grasp them onto the pool
you are standing in" -- was always about. A drink only where the arms closed never paid it.

**Why** Two of the five abilities put nothing through the blood, which made "put an ability
through the pool" a rule with exceptions nobody could see; and the Grasp's one drink was at
the wrong end of the haul.

**Measured** on a full pool with grey open: sweep 54, bolt 43, blade 42, Grasp 61, spike 105.

**Verdict** open. Unplayed since the change.

---

### 2026-09-17 — the jump was the movement system, not the floor of one

**Changed** takeoff 17.7 → 16.2 m/s; the hold's gravity 0.56 → 0.72 and its window
26 → 18 frames; the release cut 0.6 → 0.52. Gravity itself untouched.

**Why** two complaints, and they turned out to be about different knobs.

A full hop reached from 4.1 m on the Bulwark to 8.7 m on the Dual mage. The
Champion's pole vault reaches 7.4 m and the Elementalist's structure jump was
reaching 17. So the vault — a committed move on a Rush charge, aimed at the floor
— was worth a quarter more height than pressing space, and the structure jump was
the only class technique in the game that clearly beat the universal one. A jump
this good makes every class's signature movement a flourish rather than a
technique.

Apex goes as the **square** of the takeoff speed and airtime goes as the takeoff
speed, so cutting one knob by a twelfth took a third off the height and only a
fifth off the hang. That is why the height came off here rather than out of
gravity: leaning on gravity would have kept the airtime and *raised* the vault and
the structure jump, which is the wrong direction for the thing this was for.

The second complaint was that a held jump read as an elevator — visibly climbing
at a constant rate with gravity switching on at the top. That was the sustain,
and the numbers say so plainly: at 0.56 gravity for 26 frames the rise lost only
half its speed over four tenths of a second and covered five of its six metres
doing it. A sustain has to be a *discount* on gravity rather than a suspension of
it. At 0.72 for 18 the rise visibly slows the whole way up, and the slope change
when the window closes went from 0.39 → 0.70 m/s per frame to 0.50 → 0.70.

Stiffening the sustain takes more off the full hop than off the tap, so the
release cut came down to hold the short hop at a quarter of the full one, which is
the band `combat.rs` pins.

**Where it landed** full hops of 2.7 m (Bulwark), 4.0 (Champion), 4.0 (Blood
mage), 5.0 (Elementalist), 5.1 (Reaver), 6.0 (Dual mage), over 0.7 s to 1.2 s.
Everybody still clears a standing fighter and the arena's 1.5 m platforms, and
the vault is now worth 1.9 full hops rather than 1.2.

**Two knock-ons worth watching, neither of them asked for.**

`beastcheck` printed a single apex, which was honest while the shortest hop in
the game got you most of the way up and is not now. It prints the spread, and the
spread changes the climb: the Ridgeback's tail at 3.9 m and every surface a
stumble or a broken foot opens is still a standing jump **for the floaty
classes**, and for the Bulwark it is now a topple or a platform. That was
partly true before and the diagnostic was hiding it — the Dual mage could always
reach the shoulders unaided — but the Bulwark genuinely lost the tail.

And `monster.rs` had the shake-jump's margin at four to one. A full hop is now a
little shorter than the whip rather than a little longer, so committing early
clears slightly less of it and the gap narrowed to 3.7 without anything about
the read changing. The assertion is stated against the fifty frames that test
already calls a usable window, with the ratio kept behind it at three; a margin
that moves every time somebody tunes the jump was measuring the jump.

**Verdict** open. Nobody has played it. The number to watch is the Bulwark:
2.7 m and 41 frames is the thinnest airtime in the game and the class that can
least afford a mistake in the air.

### 2026-09-17 — the structure jump, cut to three quarters. **Reverted 2026-09-18**

**Changed** the eruption's rise 14 → 16 → 17 frames and the lift a rider keeps
0.40 → 0.44. **All of it put back on 2026-09-18.**

**Why it was tried** a single structure jump and a double were both reckoned too
tall: several seconds of air time to throw long-range attacks from and to pick
the ground she was going to land on, off a button she can press at any time.
That is a run-and-hit class, and this one is supposed to be an area-control
mage. The target was about three quarters.

**Why it came back** it felt much worse to play — the double noticeably lower —
and underneath that were two mistakes, one of measurement and one of method.

**The measurement.** The baseline for the double was taken as 43.9 m. It was
58.8 m. The sweep that produced it sampled gaps of 0, 6, 10, 14 and 18 frames
between the two casts, and the optimum is at **two**, which was never tried. So
"three quarters" was computed against a number a quarter too low, and every
number derived from it was wrong in the same direction. A coarse sweep is fine
for finding out whether something is big; it is not fine for setting a target
off — and the tell was there to be noticed, because a technique whose payout
falls off steeply with the gap has its peak at one end of the range rather than
in the middle of the samples.

**The method, which is the part worth keeping.** The chain a structure jump is
made of is a **resonance**, not a sum. Each link happens because the eruption
grows upward faster than she is rising, catches her feet, and hands the
still-held jump button another takeoff. Whether that happens at all depends on
the margin between two speeds, so how many links each technique gets is
*discontinuous* in the tuning, and not even monotonic:

| | single | double |
| --- | --- | --- |
| as it was | 17.5 m | 58.8 m |
| rise 16 | 12.5 | 45.1 |
| rise 17, lift 0.44 | 12.8 | 33.0 |
| her jump ×1.15 instead | **15.0** | 52.6 |
| her jump ×1.25 instead | 16.4 | 45.0 |

Three frames on the rise roughly halved the double while the single barely
moved. Raising *her* jump made the single **fall**, because she outruns the
stone that was going to catch her and loses a link. Nothing here can be solved
for a target: every one of those rows is a different technique rather than the
same technique scaled.

**Verdict** reverted, every knob, and left alone. If these need to come down
again the way to do it is to play each setting, not to compute one. The knobs
are `Rise` and `Lift kept (x)` in the Oven under **Stones**, and the table above
is a map of where the cliffs are.

**What did not come back** is the height the cast-wide jump nerf takes out of
them, and that is a real effect worth stating on its own: every link of the
chain is a takeoff, so a smaller takeoff is subtracted once per link. With the
structures untouched and that nerf in place the double reaches **44.8 m against
its old 58.8 — about 76%**, which is the three quarters that was being aimed at
in the first place, arrived at without touching a stone. The single goes the
other way, **25.9 m against 17.5**, because the slower takeoff lets the eruption
catch her for an extra link. Measured against her own full hop, which is what
"special" means, both are further ahead than they were: the double was 7.9 full
hops and is 8.9.

Whether those absolute heights are right is a play question, and nobody has
played it.

### 2026-09-17 — deleting the double structure jump. Reverted the same day

**Changed** `stones::resolve_body` stopped reporting a fighter as grounded when
she was rising faster than the stone under her. **Reverted within hours.**

**Why I tried it** it looked like a bug from underneath. A stone's top catching
up with a fighter's feet re-grounded her; the jump is level-triggered so that
holding space hops the moment you land; so an eruption reaching a fighter who
had already jumped off it handed the still-held button another takeoff, and a
second stone raised a few frames behind the first handed a third. One press
reached 26 m. Set against `README.md` §4 — *space while airborne does nothing* —
that reads as a double jump arriving through the one surface in the world that
can climb into somebody's feet.

**Why it was wrong, and this is the part worth keeping.** Two things.

**The rule was misread.** "No double jump" is a question about space doing
something with *nothing under you*. There is something under her: the stone's
top, which is why the branch that grounds her runs at all. A body standing on a
surface can jump off it. That the surface is moving upward makes the jump
better, not illegitimate — the same sentence is already written down approvingly
in `state::advance`, where a jump off an erupting stone *stacks* on to the
carry.

**And the technique is not the implementation.** What a player does is cast two
structures two or three frames apart and time a jump while both are still coming
out of the floor. That costs two of three structure slots, telegraphs itself
twice, and pays inside a one-frame window. Whatever it looks like from inside
`resolve_body`, from the outside it is execution, and it is the most interesting
thing the class does. Deleting it took the double to 38% of its height — which
was not what was asked for and not a tuning decision at all, because no knob
would have brought it back.

**The general mistake** is worth naming, because it is easy to make again: an
emergent technique found through implementation is not thereby an accident.
Nothing about "this fell out of how the code happens to work" says anything
about whether it is good, and a house style that treats every surprising
behaviour as a defect will delete the interesting parts of a fighting game one
at a time. The question to ask is whether a player can learn it, whether it
costs something, and whether it can be answered — not where it came from.

**Verdict** reverted, and pinned. The behaviour is now specified in
`stones::resolve_body` rather than tolerated, and three tests in
`sim/tests/stones.rs` fail if it goes again: that the double is worth six full
hops and that the second cast pays for itself, that it needs the two casts close
together, and that its window stays inside four frames.

The guard is read against her **full hop** rather than against the single, and
that choice is the entry above in miniature: the single chains too, so the ratio
between them is a reading of the resonance and moves under tuning, while the gap
between having the technique and not does not — nine full hops against under
four.

### 2026-09-17 — the Reaver's shadow kept expiring before she used it

**Changed** the leash 12 m → 18 m, twice the 9 m throw. The dash 34 → 50 m/s
with it.

**Why** a leash only a third longer than the throw meant a shadow placed at full
range came home almost as soon as it arrived, so the answer to "when do I take
this" was always "now, before it leaves". The shadow is this class's movement,
and movement you have to spend immediately is not a decision.

The dash had to move with it. It ends when the dodge does — it does not outlive
it — so a dash that cannot cover the distance spends the dodge and arrives
nowhere, in the open, out of invulnerability. That property was written down in
`tuning::shadow_dash_speed` and nowhere else; it is a test now.

**Verdict** open. Two things to watch. Fifty metres a second over twenty-two
frames is the same *duration* as before, so it is no harder to react to, but the
slide the dash leaves behind scales with the speed and the overshoot past a
near shadow is now several metres. And an 18 m leash lets her leave the shadow
most of the way across the arena, which is the point and may also be too much
room.

### 2026-09-17 — the Dual mage stops walking

**Changed** a 1.3 m step on both autos, forward on the dark one and backward on
the light one. Their aerial hang 6 → 18 frames, the longest in the game, with a
new falloff so each hang in one airtime is worth 0.55 of the last. Deep or
ascended she moves 1.35× and is drawn floating.

**Why** she is a melee mage who has to get in to steer her own meter, and she
had nothing to get in with.

**The step going the way the force goes is the entry.** Forward on both was the
first version and it made the light auto's push worth nothing — she walked into
the space she had just made and the net distance between the two bodies went the
wrong way. The two autos already disagree about everything, so the step is that
disagreement carried down to her feet: dark closes the gap from both ends, light
opens it from both ends. One rule, mirrored, which is how the rest of the class
is built.

**The falloff is the other entry, and it is a rule the game did not have.** A
hang costs nothing but the move that carries it, and the repeat lockout only
stops one move being thrown twice — so a class with two interchangeable pokes can
alternate them and simply not come down. She is that class by construction. The
falloff compounds rather than capping, because a cap has an edge somebody finds
and plays against: the sum of every hang an airtime can contain is
`first / (1 - falloff)`, bounded however long you stay up, and reset on landing
like the airdodge. It applies to everybody, so the Champion's multi-aerial
strings are mildly nerfed by it too, which is correct for the same reason.

18 rather than 20 because `feel.rs` requires a hang to be shorter than the move
that rides it — a hang longer than its move is a float with an attack attached,
and it would let a whiffed aerial stay safe by remaining out of reach. The auto
is 20 frames long, so 18 is the ceiling and the margin is thin.

**One threshold for the float, not two.** Deep is the same number the burn starts
at and the same one the HUD already marks: it eats you, and you stop touching the
ground. The cost and the reward are two faces of one decision rather than two
rules that fire near each other. The renderer reads the same predicate rather
than the meter, so the pose and the speed cannot disagree about whether she is
walking.

**Verdict** open. The float's speed bonus is a guess and the wings are a blockout
— five slabs per shoulder on a slow beat, in the colour of the force she is
carrying, with no wing model behind them. The number most likely to be wrong is
the step: 1.3 m on a punch thrown every second is a lot of ground, and the light
auto's backward version may simply feel like being pushed around by your own
attack.

### 2026-09-17 — the Blood mage had no movement

**Changed** two answers, both behind live flags in the Oven. The Grasp hauls her
to a wall, a structure or the creature when its four arms catch nobody (**on**);
her dodge becomes a flat blink (**off**). The Grasp's throw 10 → 12 m and its
damage 48 → 40; the reel speed up with the throw.

**Why** every other class has one thing it does with the ground and she walks.
That was survivable while a full hop reached seven and a half metres. The jump
nerf above was specifically to make class techniques matter more, and it left her
as the one character with nothing to be good at.

**The generator is the entry, and it is worth reusing.** Movement should be a
re-reading of an ability she already has, paid for in health. The Grasp already
exists to close a gap; the haul is the same sentence with the subject swapped,
and the price is already right — the health went on the press and none of it comes
back, because nothing was cut, so using it as a grappling hook costs a whiffed
cast every time. The blink fails the test on both halves and is built anyway,
because "does she just need the distance?" is a real question and trying it is
cheaper than arguing about it.

Two flags rather than one setting because what is wanted is a judgement about
each and about the pair. Live rather than Cargo features because the question is
answered by flipping one mid-match.

**What the implementation cost.** `aim::first_along` knew about fighters, stones,
fire and the creature and not about walls, and both features ask the same question
of the arena — is there anything to pull on, is there a wall in the way. It is
answered once in the shared model. And `feel.rs` caught the Grasp's longer throw
dropping a full-range *catch* halfway home, mid-drag and suddenly able to walk,
because the hold is a fixed number of frames; the reel speed went up with the
reach.

**Verdict** open, and this is the entry most in need of somebody playing it.
Six more ideas the generator produces are written down in
[kits/blood-mage.md](kits/blood-mage.md) and none are built — the two best are
riding the Bloodletter home (the cost is the leech itself, which is the purest
statement of this class there is) and giving the leech a positional pull. Both
built answers are **flat**: what she is short of is ground rather than height,
and whether that is the right read is the first thing to find out.

### 2026-09-23 — the hunt was easy, four ways at once

**Changed** the Ridgeback stands five and a half metres at the back (was four
and a half), the metre in its legs and the tail carried level; it gallops at
12 m/s when you run and comes about before it runs; it has a seventh move, a
**back kick** aimed at the patch directly astern; the tail sweep's cone runs to
dead astern and the whip goes to whichever side you are on; every hit is bigger
and harder (bite 150 → 190, stomp 105 → 140, sweep 125 → 160, charge 160 → 210
at 20 m/s, slam 230 → 290; radii up by about a fifth); it glances every 8
frames rather than 11, leads by 1.0 rather than 0.85, and pauses 8 frames
between moves rather than 12. The shake's whip is 36 frames rather than 56.
Every collapse pose is a metre deeper. The scripted hunter climbs what it can
reach rather than the tail, stands beside the hind leg rather than behind it,
pokes then watches, and unloads only into recoveries it can see are long enough.

**Why** a report from play, in four parts: it is not fast enough to catch you;
approaching it has very little risk because its hits are telegraphed and small;
getting on its back is too easy because it is short; and there is a safe spot at
the base of its tail where nothing can hit you and you wail on it. All four were
true, and two of them were bugs rather than tuning.

**The bug under "its hits are small".** A move carried by a bone had the bone's
*whole rest offset* added to an anchor that was already authored in body space.
The bite is chosen for a target at three to nine metres and its volume started
at nine; the sweep is a tail that reaches seven metres back and its volume began
at five. So the bite whiffed at its own ideal range on every throw, and the
sweep could not touch anybody standing at the tail root — which is the whole of
the safe spot, and the design document had called that patch the ground game's
station. `it_can_still_reach_somebody_standing_where_it_is_looking` did not
catch it because it placed the fighter *at the anchor* rather than at the ideal
range, with a comment rationalising the discrepancy. The volume now rides the
bone's motion from rest, and the test could be trusted to fail.

**The metre.** At 3.95 m hips the tail's middle was 3.4 m and four of six
classes walked up it from the floor; the premise of the climb was true for one
class of six, which §9 had already said. The metre went half into each leg
segment, and every earned route was deepened by a metre so it lands where it
did (stumbling shoulder 2.67 m, toppled barrel 2.2 m, slam's crash 3.2 m, two
forefeet gone 3.8 m). What that cost: the collapse clips put feet through the
floor, twice over. Once because a kneeling leg keyed as angles is a leg two
metres longer than when the angles were chosen — fixed by folding the shin to
horizontal. Once because the legs of a collapse rang 40% past the planted pose
on a drop of a metre and a half, so a `COLLAPSE` looseness keeps the legs stiff
while the body stays limp. And the sound legs of a lamed animal stood through
the ground: a broken corner drops the hips, and the legs that are left had no
rule for getting shorter. They fold now by exactly the angle that takes the
drop out of their height — `math::crouch_turns`, the small-angle inverse of
`len(1 − cos c)`, which needs no table and is off by four centimetres at the
deepest drop the animal makes.

**The kick, rather than widening the sweep.** The tail root was safe because a
whip about the hips is calm at the hips; making the sweep's volume reach the
pivot would have been lying about the animation. A quadruped kicking backward
is a move a person can name from behind, where they cannot see its head, so the
tell is authored for that view — tail up, rump down — and its answer is a
sidestep, which is not the sweep's answer. Behind it is now two reads; beside
the hind leg it is one; in front it is the rest of the kit.

**Reverted: nine reversals over a thirty-six frame whip.** The sweep and the
shake are the ride's cost, and the shake was documented as jumpable from any
frame of its startup. It was not: a hop is about 55 frames, the whip began at 40
and ran 56, so every early jump landed inside it and was thrown — and a thrown
rider, kicked along the surface's own velocity, which at a reversal is nothing,
went straight up and straight back down onto the same back and stayed. The read
worked through a fall taken every time, for 45 health. Shortening the whip to 36
so that a hop begun late in the tell clears it was the fix; the first version
kept the nine reversals, which at four frames a swing threw braced riders off
the hips, the place the gradient says is calm. Six reversals is the same six
frames a swing it had before.

**Three more bugs the per-hit trace found, none of which a person would have
called a bug.** They would have said the ride feels random.

- *Five throws in a second.* See above: thrown up rather than off, re-landed,
  thrown again. Now: thrown off the side in the creature's heading (not the
  part's frame, which is fifty degrees over at the top of a shake), and a body
  in the stun of a throw does not land back on the thing that threw it.
- *Every ride ended with its first good hit.* A flinch is a change of clip, a
  change of clip is a step in the pose, and the grip test read the step as an
  acceleration. The rider who caused the flinch was the one thrown. A rider's
  feet are planted again on a cut, as on landing.
- *The rider walked off the front.* The scripted hunter's "to the ridge" was a
  spot in the barrel's frame, forward from the tail and also forward from the
  shoulders — so a rider who came up a stumbling shoulder, which is now the
  route, walked off the nose. It steers at the ridge as a place.

**Turning before running.** The first gallop overshot every test of the turn:
told the target was behind it, it ran forward at seven metres a second while
coming about and ended up beside the target rather than facing it. Forward speed
is scaled by how squarely it faces the target; a creature that has been got
behind turns on the spot.

**The instrument.** `landed` beside `thrown` per move, `swings` beside
`connected`, a `left under a buck` count, and a trace line per hit naming what
the hunter was doing. Two of the day's bugs were invisible without them and
obvious with them.

**Verdict** kept. The scripted hunter wins two of six at a mean of five minutes,
where it won one of six inside a hundred seconds before the pass and five of six
before the tail was raised; a bot that could not lose was the state §9 had
already flagged. Seven hits is a dead hunter and every one of the seven is a move
it could have seen. What only a person can say: whether the kick's twenty-two
frame tell is a read or a tax; whether "beside the hind leg" is findable
without being told; and whether the Dual mage floating onto a back nobody else
can reach is her identity or a hole in the premise.

---

### 2026-09-23 — the Dual mage's two bars, and the hill between them (M1)
**Changed** `Mechanic::Meter` is two bars, Dark and Light, each from empty to the old
`Meter range` (100), and the signed value, its centre and the deep threshold are gone. Every
frame the two are compared: inside `Band, the gap that still counts as level` (30) nothing
moves; outside it the higher bar rises and the lower falls by
`min(Drift per unit × excess, Drift at most)` a second (2 per unit, cap 10), the higher gaining
exactly what the lower lost, and health falls by `min(Burn per unit × excess, Burn at most)` a
second (1.5 per unit, cap 15), never past one. Both bars fall by `Calm` (6) a second, always.
The three pushes grew from 5/12/26 to 8/18/38 so the band could sit between an auto plus a cast
and two casts. `state::depth` reads the bar of the force a move is made of — an auto its own,
everything else the carried one. The HUD's one track holds two fills growing away from the
middle. `cargo run -p sim --bin goad` runs the plan's five scripts and prints the numbers
below; every measured criterion in the plan is a test in `crates/sim/tests/dual_mage.rs`.

**Why** The single bar conflated how powerful she is with how unstable she is, and nothing on
it moved on its own, so "containment" was a word in the fantasy paragraph and not a thing the
hands did. See `docs/design/dual-mage.md`, and its "Was" section for what it replaced.

**What the instrument says**, with the first values, in an empty arena:

| Script | Blink | Second jump | Wings | Leaves the band | Lower bar empty | Health lost in 30 s |
| --- | --- | --- | --- | --- | --- | --- |
| `alternate` | 486f (4.4 exchanges) | 748f (6.8) | 918f (8.4) | never | — | 720, all of it the ascension it reached |
| `one-sided` | never | never | never | 69f | 1f after (light was never fed) | 427 |
| `finisher` from the band's edge | — | — | — | 1f | 188f after | 209, before the calm brought her back |
| `idle` from three quarters | falls below it at 251f (2.3 exchanges) | — | — | never | — | 0 |
| `ascend` (greedy, lower bar first) | 442f | 670f | 859f (7.8) | never | — | 720 |

An exchange is a Judgement's startup to the end of its recovery, twice: 110 frames.

**What could not be had.** The plan asked for `idle` to fall below the first tier inside one
exchange and for `alternate` to reach it inside one; the first wants the calm above 13 a second
and the second under 4, and the climb per bar per cycle is a fixed 26 against a cycle of 115
frames. It was set at 6 — where fifteen seconds of clean alternating reaches the wings, which
is the design's own "roughly once per match", and the idle fall takes two and a quarter
exchanges. Recorded as the first knob to move, and if play wants both a fast climb and a
fragile plateau the honest answer is a calm proportional to the bar, which is a shape and not a
number.

**Verdict** open — built, unverified. **Play script C1:** *Dummy on. Alternate hands for ten
seconds and watch the two bars. Then throw two Judgements from level and watch what happens.
Catch it with the other hand. Then do not catch it.* Questions: Do you feel the hill — that the
one-sided cast started something you have to answer? Is the band wide enough to fight in and
narrow enough to fall off? Does the burn arrive as a consequence or as a surprise?

### 2026-09-23 — the tiers: a blink at half, a second jump at three quarters (M2)
**Changed** The lower bar gates what her body can do. At `Tier, the dodge is a blink from`
(50) shift plus a direction puts her where the dodge would have ended, on its first frame, and
she spends the dodge's own invulnerable window and tail standing there; `aim::blink_to` ends
it against the first stone or wall any part of her body would meet, less her own radius, and
airborne it is the airdodge and spends it. At `Tier, second jump and slow fall from` (75) a
press of space in the air jumps once more, at `Second jump` (0.8) of the first, and the fall
cap is multiplied by `Slow fall` (0.6). A tier is held while the lower bar is at or above it
and lost the frame it drops below, mid-air included. The frame table prints the tiers under
the class.

**Why** The third leg this class never had, and it comes from the object rather than from a
button: the Champion vaults on the spear, the Reaver crosses to the shadow, the Dual mage moves
on what she has goaded. On the lower bar so that both beings have to be fed.

**Two things the brief said that the build did not do, and why.** The blink has no
invulnerability knob of its own: `Action::invulnerable` reads one number for every dodge in the
game, and a second one would be a second dodge; the blink is the roll with the travelling
taken out, and it keeps the roll's window. And the blink does **not** share the dash's "any of
the four lines clear" rule — a low platform her head would clear is still a wall to her feet,
so it stops at the nearest hit on any of the four. The first cut used the dash's rule and put
her inside a platform.

**Verdict** open — built, unverified. `goad alternate` reaches the blink in 8 seconds and the
second jump in 12. **Play script C2:** *Alternate to half. Dodge. Alternate to three quarters.
Jump twice and fall. Then throw a Judgement while at three quarters and watch what you lose.*
Questions: Did you notice the dodge became a blink before you were told? Is the second jump and
the float worth holding the bars for? When the low bar collapsed after the Judgement, did losing
the tier feel like a price you chose to pay?

### 2026-09-23 — ascension on both full, and the wings (M3)
**Changed** Ascension triggers when the lower bar reaches `Tier, wings from` (95) — both
bars, level, at the top — and nothing else triggers it; the drift never can, because it only
pulls the two apart. While it runs: the dodge is refused, every press of space in the air is a
wing beat, casts read the top of the curve, `Ascension, health a frame` (4) comes off for
`Ascension, how long` (180 frames), and every hit landed returns `Ascension, health back per
hit landed` (40). It ends with both bars empty and a stagger between `Ascension, stun on the
way out, at least` (10) and `Ascension, stun on the way out` (40), shorter the more of the drain
her hits paid back. Two wings on her back, dark on the left and light on the right, each as
long as its bar and full span while ascending — `view::wings`, with `view/tests/wings.rs`
holding the drawn span to the bar at five values including empty, full and lopsided.

**Why** The nova the original design accepted in shape, with the refund and the graduated exit
it wrote and never built. And the body as the meter: the thing the tiers unlock is the thing
everyone is already looking at.

**Why 95 and not 100.** The calm runs every frame and the two bars are pushed by two different
presses, so both can never be at exactly the top on the same frame; the first cut asked for
100 and was unreachable by construction. Ninety-five is what the other bar keeps through one
move's worth of calm with room to spare, and it makes the third tier a threshold on the lower
bar like the other two.

**Verdict** open — built, unverified. `goad alternate` reaches the wings at 918 frames and
`ascend` at 859; against the dummy the same ride ends with 379 lost instead of 720, which is the
refund working. **Play script C3:** *Climb to both full — it should be hard. Fly. Cast. Come
down.* Questions: Was the ride worth the climb? Could you read your own bars off the wings
without looking at the HUD? When it ended, did the empty bars and the stagger feel like the
vent the design describes, or like a punishment for succeeding?

**Waiting on C1–C3 before M4.** The knob pass is a person's to drive; the first candidates,
in order, are the calm, the band, the drift cap and the burn cap. **Play script C4**, for
after: *One versus round against a Champion, then one as the Champion against a Dual mage.*
As the mage: did you spend the round managing the hill or ignoring it? Did you ever ascend, and
was it the right moment? As the Champion: could you read the wings — did a lopsided mage look
like a mage about to burn, and did full wings look like something to avoid or something to
punish?

### 2026-09-23 — the two bars came back overtuned, and were rebuilt to benchmarks (M4, first pass)
**Changed** After the first play of the two bars: "less damage, more health drain, slower drain
on the bars, lower resource adds for the spells". The class was restated as **benchmarks** —
player actions and their outcomes, eight of them, in `docs/design/dual-mage.md` under
"Benchmarks" — and the knobs were moved until `cargo run -p sim --bin goad` printed numbers
inside them. Each benchmark is now a test in `crates/sim/tests/dual_mage.rs`, named `b1_` to
`b7_`, and the goad prints what she dealt to the dummy alongside what it cost her.

| Knob | Was | Now | Benchmark |
| --- | --- | --- | --- |
| Pushes: auto / cast / finisher | 8 / 18 / 38 | 5 / 9 / 20 | B4, B8 |
| Band | 30 | 16 | B8 |
| Calm | 6 a second | 2 | B4, B5 |
| Drift, per unit / at most | 2 / 10 a second | 1 / 3 | B6 |
| Burn, per unit / at most | 1.5 / 15 a second | 4 / 25 | B7 |
| Depth curve, empty → full | 0.5 → 2.0 | 0.6 → 1.4 | B1–B3 |
| Autos / Lance / burst | 52 / 58 / 150 | 30 / 32 / 60 | B1, B2 |
| Judgement / its field a tick | 215 / 12 | 140 / 5 | B2, B3 |
| Sweep / dark Lance / tether a tick | 95 / 35 / 9 | 55 / 28 / 2 | B1, B2 |
| Dark Sweep's heal, a target | 22 | 5 | B2 |

**What the instrument says now** against what it said before, half a round on a dummy that
never moves: alternating deals 1.96 health bars (was 2.6, measured against a dummy the light
hand had shoved out of range; held in place the first pass was over 5) and reaches the blink
at 10.9 s, the second jump at 16.8 s and the wings at 21.2 s (were 8.1, 12.5, 15.3); one-sided
spam deals 2.24 bars (was 9.9) and costs her 0.64 of one; a Judgement from a full bar is 25%
of a bar with its field (was 40% for the strike alone); stopping at three quarters keeps the
blink for 6.8 exchanges (was 2.3); a Judgement from level ignored empties the lower bar in
10 s (was 3.1) and costs 20% in ten seconds; fully one-sided for half a round costs 75%.

**Two things found on the way.** The instrument's dummy was being shoved out of range by the
light auto on the second press, so it read half of what the same script did in a test that
held the target still; it is held still now, and the benchmarks say so. And the first cut of
the damage pass left one-sided spam costing her 160 health in half a round instead of 600:
the dark Sweep's heal, 22 a target, and the tether's leech against a target standing in
everything were paying the burn back. The heal came down to 5 with the damage. Sustain on the
dark side is the kit's identity and it stays; it cannot be the thing that makes the hill free.

**What could not be had.** The plan's wish for the blink to go inside one exchange of
stillness is gone with the slower calm; the person asked for slower bars, and the benchmark
now says two to seven exchanges. And one-sided spam is still the biggest number the class can
make because a Judgement is up every 55 frames and its lockout cannot grow without breaking
the lockout rule in `feel.rs`; if B2 still reads as too much, the answer is the finisher's own
frames.

**Verdict** open — rebuilt to benchmarks, unverified. **Play script, same as C1 with one
addition:** *Dummy on. Alternate hands for ten seconds and watch the two bars. Throw two
Judgements from level; catch it with the other hand; then do not catch it. Then spam dark
casts at the dummy for fifteen seconds and watch your own health.* Questions: Which of the
eight benchmark rows is wrong, and in which direction? Does a Judgement from a full bar still
read as too much? Is the burn a consequence now?

### 2026-09-23 — ascension lasts six seconds, not three
**Changed** `Ascension, how long` 180 → 360 frames, and `Ascension, health a frame` 4 → 2,
so the whole ride still costs the same 720 of a 1000 health bar.

**Why** Played: at three seconds there was time for two or three abilities and it was over
before it had registered as having begun, unless the player was watching the bar rather than
the fight. Six seconds is time to notice the wings, cast, and choose the last cast. The drain
halved with it because the cost of the ride was not the complaint; the length was.

**Verdict** open — halved and doubled, unplayed at the new length. Nothing else moved: the
refund per hit is unchanged, so a longer ride lands more hits and pays more back, and the
stagger on the way out is graduated against the same total drain. Two numbers moved with it.
Benchmark B1 rose from 1.96 to 2.09 health bars, the extra being three more seconds at the
top of the curve, and its ceiling went from two bars to two and a quarter rather than the
ride being weakened — the ride is the payoff. And against a target that stands in everything,
the longer ride nearly pays for itself: the goad's alternating run now loses 236 health over
half a round where it lost 501, because six seconds of hits refund most of the 720 drained.
Against a person who moves that will not happen; against one who does not, the refund per hit
is the knob to watch.

---

### 2026-09-23 — the light auto's step back lands its tip

**Changed** both autos 30 → 27 and `Wing, tip damage (x)` 1.75 → 1.5. Benchmark B1 is 2.20
health bars, from 2.41.

**Why** the two-bar branch was tuned to its benchmarks before the 1.3 m auto step from
2026-09-17 was merged under it, and the step changed one of them. Against the pinned dummy the
light auto steps *back* during its startup, which puts a target that was standing at the wing's
body onto its **tip** — and the tip is worth 1.75×. Same thirty-six frames of contact, seventy
per cent more damage from that one move, and B1 went from 2.09 bars to 2.41 against a ceiling
of two and a quarter. Nothing else in the script moved; the dark auto, both Lances and Sweep
dealt exactly what they did before.

The step stays: it is the class's own argument (dark closes, light opens) carried to her feet,
and it is the light auto finding its tip on purpose rather than by accident that makes the
mechanic legible. So the fix is that landing the tip is worth a bit less and both autos are
worth a bit less, rather than the benchmark's ceiling moving a second time. **Not played**: the
tip at 1.5× is still the best single frame she has, and whether it still *feels* like the
frame worth waiting for is the question. Against a person who moves, the step back will leave
them out of the tip's reach as often as in it.

---

### 2026-09-23 — the float moves to the three-quarter tier

**Changed** `state::floating` — her feet leave the floor and she walks 1.35× — used to fire at
*depth* on the signed bar (past the old `meter_deep`). It now fires when the lower of the two
bars is at three quarters (`tier_jump`), or while ascending. Nothing else about the float
changed; the "deep" knob it read is gone with the signed bar.

**Why** the v2 mechanic replaced the axis the trigger sat on, and the kit document had already
said the reward for being at the far end should survive whatever v2 called the far end. The
candidates were half (with the blink) and three quarters (with the second jump and the slow
fall). Three quarters, because that tier is already the one where her relationship with the
floor changes — a second jump and a slower fall are the same sentence as "her feet leave the
floor" — and putting the float there makes it one threshold with two more faces rather than a
fourth rule firing somewhere between the others. Half would have made the blink tier carry
two rewards and the jump tier one.

The ethereal fan of slabs that opened with the old float is gone: the six counted wings are
the bars now, and two sets of wings on one back said two different things. **Not played.**
Whether the walk-speed step feels right at three quarters, or wants to be at half, is a play
question on the same list as the rest of the two-bar work.


---

### 2026-09-23 — the Bulwark's shield stores what it blocks, and the health table (Bulwark v2, M1)

**Changed** Every hit taken on the shield is now stored in it as **weight**
([bulwark-v2.md](bulwark-v2.md), `crate::bulwark`). A blocked hit stores its damage; a parried
one stores twice that. Weight is capped, drains on a clock, and a heavy guard is pushed back
less. Health is per class now, through a `Health` family in the Oven, and the Bulwark's is
highest. First values:

| Knob | Value | Why |
| --- | --- | --- |
| Bulwark · Weight, the most the shield holds | 400 | A little over two committed blows, so a blocked string reads as full and a blocked poke does not |
| Bulwark · Weight, a full shield empties in | 600 f | Ten seconds: about one exchange, so a first-minute block does not pay out at the end |
| Bulwark · Weight, a parry loads | ×2 | The proposal's "more". Open: it may make the four-frame read worth too much |
| Bulwark · Weight, pushback at the cap | ×0.4 | Enough that the number moves visibly; see below for how little it moves the body |
| Health · Bulwark | ×1.25 (1250) | "Highest on the roster". Everyone else ×1, and the Reaver's row is the Reaver thread's to move |

**Measured**, by `cargo run -p sim --bin weight`:

- *Openers.* Every class's `L` blocked stores its damage exactly (Champion 64, Bulwark 60,
  Elementalist 45, Dual mage 16) and parried stores double. Two show *guard took damage*: the
  Reaver's shadow copy and the Blood mage's opener each have a part the guard does not cover.
  That is existing behaviour, not this change, but it means those two load the shield with
  only part of what they deal.
- *Load.* A Champion's sword string, five blocked: deposits 64, 71, 99, 63, 71 → weight 306,
  which is the deposits less 62 drained over 106 frames. A parry on top deposits 124. Never
  past the cap.
- *Decay.* A full shield loses 40 a second and is empty on frame 601 of a 600-frame clock.
- *Stomp.* Bite (190) and Stomp (140) blocked from in front load the shield by their full
  damage — a blocked bite is half the cap on its own. Rear-and-slam is unblockable and does
  not load it, which is right. The tail sweep, charge, shake and back kick did not reach a
  Bulwark standing at their ideal range in front, so this script says nothing about them yet.
- *Pushback.* The curve takes a blocked sword swing's knockback from 1.4 m/s at empty to
  0.6 m/s at the cap — but the body moves **18 cm at empty and 16 cm full**. Most of the shove
  is the Champion's own step walking into the guard, which moves both bodies whatever the
  shield weighs. **Finding:** against the sword, "a heavy shield resists pushback" is true of
  the number and barely visible on the screen. Heavier knockback (the hammer, the creature)
  should show it better; if it still reads as nothing, the trait wants to act on the
  attacker's step as well, which is a change to the body-push rule and not a knob.

**Why** Blocking produced not-being-hit, which a dodge produces for less. This is the first
half of making it produce something: the deposit. The withdrawal — Slam and Throw spending
it, the planted wall sized by it — is M2 and M3, so today weight is visible and changes
pushback, and nothing spends it.

**Verdict** open — **built, unverified**. Awaiting the first play (checkpoint C1 in
[plans/bulwark-v2.md](plans/bulwark-v2.md)): *can you see the shield loading, does the parry
feel like a bigger deposit, does the decay feel like a clock or a leak.*

---

### 2026-09-23 — Slam on middle click spends the weight; the leap brings the shield back (Bulwark v2, M2)

**Changed** Slam is bound to middle click and spends the shield's weight. First values:
`Slam, damage per weight` ×0.5; `Slam, shake radius added when full` 1.6 m; `Slam, damage per m/s
fallen` 6; `Slam, staggers from` 90 % of the cap; `Slam, stagger at the cap` 45 frames. Three
more changes the milestone could not be met without, each a decision rather than a knob:

1. **The leap turns the shield around.** `E` on a shield in flight throws him toward it *and*
   sends it homing back, so the two meet and he arrives with it in hand, in the air. Before,
   the leap (15 m/s) was slower than the throw (19 m/s) and landed short every time, and
   every Bulwark move needs the shield in hand — so "throw, leap, slam", the loop both the kit
   and the proposal are built on, could not be done at all.
2. **A Slam thrown in the air lands with the feet.** Once its wind-up is spent it waits for the
   floor, the way Landfall does. Without it the flat shake connected while he was still half a
   metre up, so the fall bonus was paid on about 2 m/s of a 6.6 m/s fall. A Slam pressed a
   frame before landing still owes all fourteen frames of its wind-up — letting the landing
   skip them made it an instant 170, and a test now pins that.
3. **A crouch does not duck Slam.** It was flagged as a high move (`hits_crouching` off) while
   the kit said a crouch does not duck it. A shake through the floor is not something you duck
   under; the kit won. The Bulwark's answer to a turtle is still Grapple, so
   `every_class_can_beat_a_turtle` is unchanged.

**Measured**, `cargo run -p sim --bin weight slam`:

| Weight | Damage | Shake radius | Weight after | Staggered |
| --- | --- | --- | --- | --- |
| 0 | 170 | 1.4 m | 0 | no |
| 100 | 219 | 1.8 m | 0 | no |
| 200 | 269 | 2.2 m | 0 | no |
| 300 | 319 | 2.6 m | 0 | no |
| 400 | 369 | 3.0 m | 0 | yes |

Out of the leap: caught in the air, fell at 4.1 m/s — 194 empty, 389 full with the stagger. Out
of a full jump, empty: 15.7 m/s, 260. Into a crouch: 170. A blocked Slam leaves the same
blockstun at every weight, and all of `feel.rs` passes unchanged — the frames did not move.

**Seen**, headless capture of the demo's Slam on its first active frame with the overlay on
(`SHOT_FRAME=166 SHOT_WEIGHT=… DEBUG_OVERLAY=1 DEMO=1`): the red shake ring is visibly twice as
wide at 299 weight as at 0, and it is the ring the hit test uses.

**Why** This is the withdrawal. A full Slam is now the largest hit the Bulwark has, and it is
largest because of what he took — a Slam at 400 deals 369, more than twice the empty one, and
the full-shield stagger is the area stagger `bulwark.md` wanted a class to own.

**Watch** A full Slam out of a leap is 389 of a Champion's 1000 — the biggest single blow on the
roster now. It costs 400 of blocked damage, which has to be taken first, and a Slam's wind-up
is fourteen frames anybody can see coming, with a shield that has visibly gone dark. If it
reads as a round-ender, the lever is `Slam, damage per weight`, not the cap.

**The hunt.** The scripted hunter (`cargo run -p hunt --bin fight -- --class bulwark`) now plays
the class's plan: a Bulwark at a foot holds its guard between openings, and a blow felt on the
shield is answered with Slam on the first free frame. Its report gained *blows guarded*, *weight
stored* and *weight spent*. Default seed, before and after:

| | Before (no guard) | After |
| --- | --- | --- |
| Outcome | unresolved at 1200 s | died at 520 s |
| Damage dealt | 1471 | 1675 |
| Blows guarded / stored / spent | — | 4 / 640 / 440 |

A traced run shows the loop happening: a tail sweep taken on the guard (+160), then a Slam
spending 148 into a hind foot for 244 — against 170 empty. The leg that broke was finished by
pokes, not by the Slam. **Finding:** standing at the foot with the guard up deals damage more
than twice as fast and dies in half the time, because the guard does nothing against the
unblockable rear-and-slam and a Bulwark planted at the foot is under it. Across four seeds the
guarding hunter dies at 520–590 s where the dodging one died at 660–1000 s or outlasted the
budget. Whether that is the right trade for the class is a design question, not a bot one.

**Verdict** open — built and measured, unplayed. The remaining felt question: whether an empty
Slam is still worth pressing at 170 over 1.4 m for a 14-frame wind-up.

---

### 2026-09-23 — the loaded throw, and the planted shield as a wall (Bulwark v2, M3)

**Changed** The throw reads weight and a planted shield is a solid. First values: `Throw,
speed at the cap` ×0.6; `Throw, damage per weight` ×0.5; `Throw, knocks down from` 50 % of the
cap; `Throw, knockdown` 40 frames; `Wall, size empty` 0.8 of a stone; `Wall, size full` 1.6.

**How the wall is built.** Not a second collision path. `stones::gather` — which every body,
aiming ray, bolt, gust and piece of debris already walks — puts a Bulwark's planted shield
into its owner's first slot as a stone standing at full height and scaled by its weight. A
Bulwark never has stones of his own, so the slot is always free, and because the field is
rebuilt every frame and only written back into Elementalists' mechanics, nothing can kick,
carry or erupt it. Stones gained a `scale` (one for all of hers) and every place that read the
Oven's stone radius or height reads the stone's own now. The renderer draws the stones from
the same field, so the wall is drawn at the size it is tested at.

Four decisions the milestone forced, each pinned by a test:

1. **Planted means on the floor.** A shield used to plant where its flight ended — at hand
   height on a level throw, 2.3 m up. As a wall that was a solid everybody walked under.
2. **A recall goes home through whoever is in the way**, once each. It used to plant where it
   struck on the way back, which was invisible while planted shields floated; with them on the
   floor, a recall through anybody never came home — `a_thrown_shield_plants_and_can_be_recalled`
   found it. The contact also no longer hurts a partner in a hunt, the rule every other blow
   already follows.
3. **A wall holds its weight.** Weight drains in hand and in flight, not planted. A solid that
   shrank over ten seconds would slide out from under whoever stood on it. It makes a wall a
   bank — recall it and the weight comes home for a Slam — and the price of the bank is having
   no shield in hand for anything, which on this class is everything.
4. **Cataclysm does not break it.** It stops against it. The proposal wrote it bypass-only.

**Measured**, `cargo run -p sim --bin weight wall`:

| Weight | Throw arrives | Throw damage | Knocks down | Wall radius | Wall height | Walker | Bolt | Recalled: walker / bolt |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 5 f | 85 | no | 0.6 m | 1.4 m | stopped | stopped | through / through |
| 100 | 6 f | 132 | no | 0.7 m | 1.7 m | stopped | stopped | through / through |
| 200 | 7 f | 182 | no | 0.8 m | 2.1 m | stopped | stopped | through / through |
| 300 | 8 f | 232 | yes | 0.9 m | 2.4 m | stopped | stopped | through / through |
| 400 | 9 f | 281 | yes | 1.1 m | 2.8 m | stopped | stopped | through / through |

Every throw that strikes plants empty. The Bolt is fired at the pitch that reaches the Bulwark
with the shield recalled, so "stopped" means stopped by the wall and not missed. The Reaver's
dash is refused across a full planted shield, the sibling of the stone test.

**Seen**, headless captures of the demo: the planted shield as a grey column with the shield
standing on top of it; and, with the shield loaded to 400 just before the demo's throw (a
throwaway local patch, not committed), the throw striking the far Bulwark — the HUD reading
`STAGGER` and the planted shield `weight: 0`.

**Watch** An empty wall is 1.4 m, shorter than a fighter, so it stops a walk and a level shot
but is a line you can see and hop over; only a loaded one denies the Reaver's line. That is
the intent — big cover is earned — but it means the "cover for the party" promise needs blows
taken first.

**Verdict** open — built and measured, unplayed.

---

### 2026-09-23 — the knob pass without a player, and the class done (Bulwark v2, M4–M5)

**Changed** Nothing numeric. The M4 knob pass was meant to be driven by play; there was none,
so it was driven by what can be measured, and nothing measured asked for a knob to move.

**What was measured, and why each number stays.**

- *A full Slam against the roster.* The biggest single hits elsewhere are 165–210 (Grapple 210,
  Cataclysm 190, Executioner 185). A full Slam is 369, 389 out of the leap — about 1.8 times the
  next. It costs 400 of blocked damage first, it is a 14-frame wind-up from a visibly dark
  shield, and it returns exactly the proposal's "half of what it took". Its stagger leaves the
  Bulwark about 19 frames ahead: enough for Bash (Slam + Bash = 429, under half a bar, the
  line `feel.rs` draws for a combo), not enough for Grapple. Left alone.
- *The hunt*, eight seeds, the default and the seven after it: the hunter guards 2–6 creature
  blows a hunt and Slams 3–8 times; **in 6 of 8 runs a Slam lands the blow that breaks a leg**,
  which is the plan's M4 criterion. Every run the hunter dies, at 518–625 s — the guard does
  nothing about the unblockable rear-and-slam, and a Bulwark planted at a foot is under it.
  That is a class-design finding (see *Open*), not a knob.
- *Drain.* Ten seconds from full. Creature blows arrive minutes apart in a hunt, so the hunter
  Slams straight after the block rather than banking; in versus, a string's worth of blocks
  arrives inside it. Left alone.

**The browser build runs the class.** `./crates/web/build-game.sh` built (the module
validates), and headless Chromium loaded it with `?p1=bulwark&p2=bulwark&demo=1&shot_frame=166
&shot_weight=400&debug_overlay=1`: Slam active, weight 299, the same shake ring and the same
32 frames of hitstun on the dummy as the desktop capture of the same frame.

**Also fixed along the way**: the desktop game panicked on launch on `main` — `hud::update`'s
frame-step text query was not provably disjoint from the round counter's, which Bevy refuses.

**Open — the felt questions no measurement answers.** Whether blocking feels like loading
rather than waiting; whether a loaded throw is a decision or the obvious button; whether the
wall's size reads as what was taken; whether an empty Slam is worth pressing; whether the
opponent can read the shield's weight from across the arena (the capture says it can be
*seen*; whether it *reads* is the question). And the one the proposal made a stop condition:
whether this is enough of a reason to use a shield alone. If a player says it is not, the
fallback is the grappler, and that is a new document.

**Verdict** built and measured; felt verdict open.

### 2026-09-23 — the Reaver's shadow aims itself, and a health table (v2, M1)

**Changed** Out on the field, the shadow turns its copy of her swing to the nearest body inside
the copied move's reach plus `Shadow turns to a body this far past reach` (0.5 m), tracking
through the copy's wind-up and holding once it is out. At her heel it keeps her yaw, as
before. The decision is `aim::shadow_faces`; the swing is carried over by
`aim::copied_swing`, which turns her line onto the new yaw and keeps its pitch. A flag,
`Shadow turns its copy to a body`, switches it off, so the before and after can be played in
one match. And a **Health** family in the Oven: one multiplier per class on `Max health`, read
by `tuning::health_of`. The Reaver at 0.75 (750); everyone else at 1.

**Why** `docs/design/shadow-reaver-v2.md`: a copy thrown from six metres away on her yaw landed
only on somebody standing at exactly her offset from it, so the shadow's utility at range was
real and unusable, and the tally below is worthless without it. Glass, because a class whose
whole pattern is not being there should be the one that cannot afford to be.

**The Bulwark's number was left at one.** Both plans say it goes above one, and the Bulwark
thread owns it. Setting it here would have moved every test that uses a Bulwark as the dummy
and measures damage against the universal bar, which is that thread's change to make.

**What the instrument says** — `cargo run -p sim --bin tally range`: the shadow six metres
out, a dummy walking a circle round it inside reach, the Reaver swinging at the air every 36
frames. Self-aim off: **9 copies of 24 landed (37%)**. On: **24 of 24 (100%)**.

**A bug the creature found.** The creature's "nearest point" was first measured flat across the
floor, so a shadow standing under a Ridgeback's neck turned to the head five metres overhead
and swung at the air. It is measured in three dimensions from the height the swing leaves at
now. `reaver::the_shadow_marks_the_creature_from_the_field` is what caught it.

**Verdict** open — built, unverified. **Play script C1:** *Send the shadow to mid range beside
the dummy. Stand off and swing at the air. Then move the dummy around the shadow.* Questions:
Do the copies now land on something? Does the shadow turning read as it fighting, or as it
twitching?

### 2026-09-23 — the tally (v2, M2)

**Changed** `Player::marks` and `mark_clock`, and the same pair on the creature. Every hit the
shadow lands from the field adds one, up to `Marks, most a body can carry` (5): the copy out on
the field (not blocked), the lotus once per pass (the first blade of a pass to reach somebody
marks them; the other eleven do not), the recall's cut (not blocked). One fades every
`Marks, one fades every` (90 frames); a new mark restarts the clock. The attending copy deals
`Shadow damage, attending` (12%, was 25%) and marks nothing. Pips: a ring of dark pellets over
the marked body's head, read straight off `marks`, and rings in the F1 overlay.

**What the instrument says** — `stall`: a full tally left alone goes 5 → 0 in 450 frames,
one every 90. `pattern`: five swings on a rhythm fill the tally. `stick`: eight swings in melee
with the shadow at her heel dealt 552 (69 a swing) and marked nothing.

**Verdict** open — built, unverified. **Play script C2:** *Send, then watch the dummy as the
copies land. Walk away and watch the marks fade. Then fight from the shadow's shoulder for the
same time.* Questions: Can you read the tally on the body without the HUD? Does the fade feel
like a clock you are racing? Does fighting with the shadow at your heel feel like the wrong
way to play now?

### 2026-09-23 — the cash-in, and the strike out of the carry (v2, M3)

**Changed** Arriving at the shadow by dash opens `Cash-in, window after the dash arrives`
(10 frames, the carry's length). The first swing she *throws* inside it is the one that
cashes, when it lands: damage × (1 + marks × `Cash-in, damage per mark` (0.4)), the marks are
spent, and at a full tally the victim is staggered for `Cash-in, stagger at a full tally`
(30 frames). A full tally triples the swing: Slash 185, Executioner 554. Blocked or parried,
it spends the window and not the marks. The recall and the leash open nothing.

**And a swing pressed inside the carry cuts the dash's tail short, plants her and turns her
to the crosshair** — `shadow::swing_out_of_the_carry`. This was not in the proposal, and it is
the decision in this entry most worth a person's confirmation. Two things were tried first and
did not work, both measured with `tally pattern`:

1. *A window counted from arrival, swing after the dodge.* The dash leaves her in the dodge's
   tail for exactly the carry's ten frames, so the window closed before she could start a swing.
   On paper, at the plan's own first value.
2. *A window counted only in frames she was free to act.* That made the swing possible and
   useless: the slide under the dash carried her **4.9 m** past the shadow, and a Slash thrown
   the moment she was free missed a dummy standing beside it by 3.5 m. Every scripted cash-in
   missed.

The jump out of the carry already cuts the tail and keeps the slide, to go somewhere. The
swing now cuts it and **spends** the slide, to strike here. With that, `pattern` arrives 10
frames after the dash press, 0.5 m from the dummy, and Slash cashes for 185 (×2.98) with the
stagger; `greedy` cashes Executioner for 554. Send to cash is 197 frames, 180 of them the five
marking swings. It buys no safety: a blocked Slash is still −5.

**The window is the swing thrown, not the swing landed.** Measured on the landing, Executioner's
sixteen-frame wind-up would need a window nearly three times Slash's, and the choice between
them would be about fitting a timer rather than about risk.

**What did not hold, roster-wide.** The plan asked `feel.rs` for "a class's largest hit is
gated behind something the opponent could see coming", for the whole roster. It is pinned for
the Reaver (`a_classs_largest_hit_is_gated_behind_something_the_opponent_could_see_coming`),
and it does not hold for the Champion today: his largest hit is Rush stab, 165 in nine frames
behind a charge. What counts as a visible gate for him is his thread's call; recorded rather
than decided. The full cash-in *is* the largest single hit in the game and still under the
most fragile bar on the roster (554 against 750) —
`a_full_cash_in_is_the_biggest_hit_in_the_game_and_still_not_a_round`.

**Verdict** open — built, unverified. **Play script C3:** *Run the pattern: send, let it mark,
dash, Slash inside the slide. Then again with Executioner. Then dash and wait a beat before
swinging.* Questions: Is the window findable, and is missing it your fault? Does swinging out of
the slide feel like arriving and striking, or like being stopped? Does the greedy cash feel
worth its risk? Does the stagger at a full tally feel earned?

### 2026-09-23 — marks on the creature (v2, M4, first part)

**Changed** The creature carries marks with the same cap and fade as a fighter. The copy from
the field, the recall and the lotus mark it; her cashing swing spends them on whichever part
it lands on. It cannot block, so the cashing swing always spends. What a full tally does to a
body that size is left to its own flinch and poise rules — a hit three times the size is what
those already read — rather than a stagger of its own.

**Not built from M4:** the knob pass, which wants a person's answers from C1–C3 first, and the
hunt bot playing the pattern. `cargo run -p hunt --bin fight -- --class reaver` completes, but
the scripted hunter never sends the shadow, so it cannot show her crossing to cash on a leg;
teaching it the pattern is its own piece of work. The creature's half is pinned in
`reaver::a_cash_in_lands_on_the_creature_too` instead.

**Verdict** open. **Play script C4** is in `plans/shadow-reaver-v2.md`.

### 2026-09-23 — any hit cashes; the dash window is cut

**Changed** The cash-in window is gone, and with it the `Cash-in, window after the dash
arrives` knob. **Any hit of the Reaver's own body on a marked target spends the marks**:
×(1 + 0.4 a mark), and the stagger at a full tally, exactly as before. The shadow's copies
still mark rather than spend. Blocked or parried swings are not hits and spend nothing.

**Why** On review: the marks are the setup and her hit is the payoff, and gating the payoff
behind "a swing thrown in the ten frames after a dash" was a rule the proposal wrote and play
had not asked for. It made the burst a timing test layered on top of the pattern rather than
the pattern itself. Reverted from the M3 entry above, which is kept as the record of what was
tried: the window counted from arrival, the window counted in free frames, and the window as
the swing thrown rather than landed. All three are moot now.

**What stays** The strike out of the carry. It was built to make the window reachable, but
the reason underneath is independent of it: the dash's slide leaves her nearly five metres
past the shadow, so without it the dash cannot put her next to anybody standing there.

**What the instrument says** `tally` is unchanged in its numbers — `pattern` cashes Slash for
185 and `greedy` Executioner for 554, both staggering — because those scripts already swung on
arrival. The tests that pinned the window are replaced by: any hit spends, an unmarked hit is
plain, every hit cashes rather than only the first, a blocked hit spends nothing.

**Open, and worth the person's eye at C3:** with no gate, stepping in and hitting a marked
target is as good as crossing to it. Whether the dash still feels like the verb of the class
or becomes one way among several to arrive is a play question.

### 2026-09-23 — the dash stops on the shadow, and the dash jump is a lunge

**Changed** Arriving by dash zeroes her velocity: she stops on the shadow's spot instead of
sliding on past it. The carry — the ten-frame window after arrival — is unchanged, and a jump
inside it now takes `Dash jump, keeps of the dash speed` (20%, new knob) of the crossing's flat
velocity, banked on arrival, instead of the whole slide.

**Why** From play: the follow-through made precision combat hard, and the dash jump cleared the
arena. The dash is fifty metres a second; it used to leave her four to five metres past the
shadow, and a jump in the carry took all fifty up with her. Measured now
(`reaver::the_dash_jump_does_not_clear_the_arena`): a dash jump across the whole arena's width
carries her **10.5 m**, against 28 m of arena. A fifth of the dash is ten metres a second, about
one and a half walks — a lunge rather than a launch.

**What else moved** The strike out of the carry no longer has a slide to spend, so it is only
the tail cut and the turn to the crosshair. `tally pattern` is unchanged: she already swung on
arrival.

**Verdict** open. Questions for the next play: is ten frames enough to find the jump? Is a
fifth the right lunge, or does the dash jump want to be vertical more than horizontal?

### 2026-09-25 — the Ridgeback, made dangerous

**Changed** every tell is shorter: bite 34 → 24, stomp 13 → 11, sweep 36 → 32, charge
34 → 26, slam 52 → 46, kick 22 → 20. The shake's forty is the ride's design and is untouched.
Every hit is bigger and a quarter harder: bite 190 → 240 in a 2.8 m volume (was 2.2), stomp
140 → 175 at 3.0 m (2.4) and 2.6 m high (2.2), sweep 160 → 200 at 3.8 m (3.2), charge
210 → 260 at 3.4 m (2.8), 3.8 m high (3.4) and 26 m/s (20), slam 290 → 360 at 4.2 m (3.8)
and 3.6 m high (3.0), kick 170 → 210 and 3.2 m high (2.8) **with its 2.4 m radius kept**.
Recoveries came in by a few frames each (bite 34 → 30, stomp 26 → 24, sweep 46 → 42,
charge 44 → 42, slam 54 → 52, kick 34 → 30). It turns at 0.34 turns/s (0.28), gain 2.6 (2.2),
acceleration 1.5 (1.1); it gallops at 15 m/s (12); it glances every 7 frames (8), pauses 6
between moves (8), and commits harder when wounded (120, was 90). The slam is locked out for
150 frames from its start — the first lockout on a damaging move that outlasts the move. The
bite's windup moved out of the chest and into the neck, and the creature's clips were rebaked
over the new frame counts. The scripted hunter judges a tell by where it will be when the move
lands rather than where it is standing when it sees it.

**Why** a report from play: *everything is still too telegraphed, too small, and too slow.*
The harness agreed once it was asked per move. Across twelve hunts the bite had landed once in
192 throws, the charge never in 230, the slam twice in 375. Three of six damaging moves were
decoration, and a player who found the flank had found the whole fight.

**Measured one family at a time first**, against the committed numbers, six seeds each, because
"make it dangerous" is five different levers and they do not cost the same. Shorter tells alone
left the scripted hunter winning two of six as before. Bigger volumes alone dropped it to none,
and all of that was the kick: at 2.6 m a hunter lagging a hundred and thirty degrees round
behind a faster-turning animal is inside it, and it lost every hunt standing in kicks. The turn
rate alone cost nothing. A four-frame pause between moves left two of six hunts unresolved at
ten minutes — the pause is the player's turn, and four frames of it is none. The damage alone,
oddly, won three of six: shorter fights, fewer rides, fewer falls.

**Three things the harness found.**

- **A lockout shorter than the move is decoration.** A cooldown counts from the frame the move
  starts, and the sweep, kick, stomp and slam all outlast theirs, so none of the four had ever
  bound once; setting the sweep's to 70 changed nothing to the frame. The slam's is real now —
  150 against a 103-frame move, a forty-seven frame gap — because with wounded aggression
  scaling with a move's damage, the biggest hit went eight times running on one seed. The
  others are left as they were and named here as decorative. Real lockouts on the sweep and the
  kick were tried and reverted: the kick filled the sweep's gap and landed twenty-eight times in
  448.
- **The bite could not come under thirty-four frames without throwing a braced rider off the
  shoulders.** The clip heaved the hips thirty centimetres and pitched root, spine and chest
  through eleven degrees each between coil and strike; compressed into twenty-two frames that is
  two and a half times the acceleration, and the shoulders are where a rider going for the nape
  stands. The coil is in the neck now — 38° back and 34° through against 32 and 28 — and the
  body leans three degrees. Measured, a braced rider on the shoulders holds through the bite at
  every startup down to fourteen frames. The slam still throws a braced rider at every startup,
  which is its design, and the sweep still throws nobody off the back.
- **The slam catches a hunter running in from the front.** It is thrown at the lead point, and
  the hunter judged a threat by the distance at which it saw the tell — so a slam laid across
  the spot it was running to was "out of reach" until the frame it landed. Fifty-two frames
  gave it time to notice by accident; forty-six did not. It now judges by its own speed toward
  the animal over the frames the tell has left, which is what a person who has eaten one does.
  That is the one lesson taught this pass, and it is why the hunter is hit *less* often per
  minute than before (1.4 against 1.7 across twelve hunts) while dying in four to nine hits
  where it took seven to nine.

**Reverted.** Kick radius 2.6 (above). Sweep at 26 to 30 frames: the hop needs fifteen frames
of reaction and seven of rise to clear 1.6 m, and thirty leaves nothing for a poke already
thrown, so sweeps landed on a hunter in the air. Slam at 42 frames and 4.6 m: from the front a
sidestep no longer left it, eighteen of 307 landed. Walk 7, lead 1.2, decisiveness 68, glance
6, think 4: each cost a hunt or two for nothing a person would notice. Damage a tenth lower: no
difference to the outcome, so the full quarter stayed.

**Verdict** kept. The scripted hunter wins one of the six test seeds and one of twelve overall,
against two of six and two of twelve before; `the_fight_is_neither_free_nor_hopeless` passes on
that one seed. Thinner than it stood on, and both were thin: the bot has a fixed reaction and
one plan and cannot learn, so its win rate is a floor. What it measures held — no unanswerable
hit in twelve hunts, five of six moves readable, openings twice the punish, every move used, no
move over a third of the whole. What a person will notice: the bite is a snap, the slam lands
where they were running, the flank is still the place to stand and the sweep is still the read
there, and four hits is the fight. Whether that is dangerous or cheap is theirs to say, and the
answer decides whether the damage or the tells is the next knob.

### 2026-09-25 — the Ridgeback hunts

**Changed** It chases: a gallop of 17 m/s (was 15) and a pursuit term that
matches a target moving away. The windup of every forward move follows you at
nine tenths of its turn rate, leading to where you will be when the hit lands;
the hit locks. It keeps its target unless somebody is much nearer. It meets an
approach (a closing target raises its appetite for forward moves) and presses a
set-up (a staggered or rooted one does too, and skips its turn-round pause).
After a rear move it takes forty frames to come about. **An eighth move, the
spike spray**: the tail comes over the back and flings spikes out along the
facing at 60 m/s from four metres to twenty, rooting for 120 frames. The tail
sweep became the mid-range set-up: less damage (150), a hundred-frame stagger,
a volume that reaches both flanks to seven or eight metres. The slam is the
slow, huge one (48 frames, 5 m, 110 recovery); the bite lunges and recovers
for 90 frames; the charge runs at 30 m/s for 40 frames. It plants for moves,
launches into a charge, and brakes short of a wall. In the game, a hunt starts
without the training dummy unless somebody has its keys. The fight report
divides the fight into four windows and a test pins their bands; a new test
file, `crates/sim/tests/hunted.rs`, pins the rest.

**Why** a report from play: damage was better, but it was still too slow and too
small. A fighter's walk beat the fastest thing it did, so backpedalling and
shooting was free; it got distracted and wandered off; walking up to it worked;
and walking out of its moves worked. Asked for, in so many words: a charge much
faster than a fighter; a slow, scary front move; a mid-range tail that staggers
into a follow-up; a long-range spray that roots so it can charge; and a fight
that is about four tenths threatening, a fifth safe to walk into, and the rest
open to a poke or to movement tech.

**Four real bugs, three of them older than this pass.**

- *The charge never charged.* It accelerated at the walking rate, 9 m/s² then
  16, so a 20 m/s charge reached four metres a second by the end of its active
  window and covered a metre and a half. That is why it had landed zero times in
  230 throws in the first baseline of the day. It is launched now, at 600 m/s²:
  under twice a rider's grip, because the first version set the speed in one
  frame, which is an unbounded acceleration and threw braced riders.
- *It charged into walls.* Twenty metres of charge in a twenty-eight metre arena
  ran into the edge, where the position clamp stopped it in a frame and threw
  braced riders again. It brakes within its stopping distance of the wall.
- *The "distraction" was the training dummy.* Nearest-wins targeting plus an idle
  body standing in the arena: back off further than the dummy stood and the
  animal walked to the dummy. The harness had always removed absent hunters;
  the game had not.
- *Galloping over a body picked it up.* A fallen fighter was scooped onto the
  animal's back as though they had landed there, and the report counted the
  corpse's "rides". The dead do not mount, and a rider killed aboard falls off.

**The harness had to learn the fight too.** Its old plan — walk to a station
beside the hind leg and poke — met an animal that tracks, chases and punishes
approaches, and it swung twice in a fight. It waits at a standoff now, dodges
at the hit rather than at the tell, jumps the sweep, judges a threat by the
move's real volume (it had judged by the distance the move is thrown at, and
the slam flattened it from eight and a half metres every time), goes in only on
a window it can see will still be open when it arrives, counts the creature's
beat between moves as part of that window, dashes in when the gap is worth it,
and leaves before the window closes. And it is a few frames early or late at
random on every dodge and jump: **a perfect-timing bot dodged every reactable
move there is**, so the sweep, slam, bite and spray landed zero times across
twelve hunts and "landed" meant nothing.

**The report's "unanswerable" was also measuring the wrong thing.** It compared
the hunter's distance *when the move began* against the move's reach, so a
hunter walking into a stomp at a full run counted as the creature's fault. It
measures from where the creature stood when it committed now; walking into a
stomp is what the stomp is for.

**The dodge windows, measured**, as the frames on which a dodge can be pressed
and get clear: bite 4 and slam 4 at six active frames, which is a coin toss;
bite 6, slam 6, charge 9 and spray 7 with the bite and slam out for four. The
charge's width sits between 1.8 m, where walking sideways gets clear, and
2.4 m, where a dodge's ten invulnerable frames end inside it. It is 2.0.

**Reverted.** Windup tracking at half the turn rate: a sidestepper at ten metres
walked out of the charge. Leading the windup by the startup alone: the same,
because the charge keeps travelling after the windup ends. A 26 m/s charge at
2.4 m: undodgeable once it actually moved. A 3.0 m stomp: with the animal facing
you, "in front of it" became everywhere, for a move nobody can react to. The
sweep's old volume, behind the hips only: it never reached the flanks, so it
could not be a mid-range move and never landed. Pauses of 28 and 36 frames: they
moved the shares toward the targets and made the bite land seven times in eight,
because the bot spent its dodge leaving and had none left. Bite damage 260 and
240: with tracking, the lunge and the follow-up, a decent bot died in 20 to 40
seconds.

**Verdict** kept, and unplayed. The scripted hunter wins four hunts in twelve and
none of its losses has an unanswerable hit in it. Every threat mode lands on a
decent player at a rate they would feel. The shares are 46 / 13 / 19 / 21
against a target of 40 / 16 / 24 / 20. What only a person can say: whether a
minute is a fight or a mugging; whether a tell that follows you reads as an
animal or as a homing missile; whether "wait at the edge and go in on the
recovery" is what they find themselves doing; and whether being rooted from
twenty metres and charged is a lesson or a tax.

### 2026-09-25 — the hunt opens with a moment to notice you

**Changed** For the first three seconds of a hunt (`hunt_grace`, 180 frames) the
Ridgeback stands its ground, turns to face the hunters, and throws nothing. A
hit ends the moment at once.

**Why** a report from play: it charged and hit players before they could adjust
their camera. The spray and the charge were its first moves on frame one.

**Reverted, the same hour: letting it walk toward you through the moment.** A
fighter who spent the moment getting their bearings — or the scripted hunter,
walking to its usual place to wait — was standing in front of it when the moment
ended, so the ambush happened three seconds later instead of not at all. Hunts
ended in thirteen to nineteen seconds.

**The harness.** The scripted hunter now holds back until it sees the creature's
first move, which is what a person getting their bearings does. The fight
report's rhythm and window shares start when the moment ends, since an animal
not allowed to attack is not a sample of how it fights. And the one test that
judges a win rate runs eighteen hunts rather than six: over thirty hunts the
bot won thirteen both with and without the moment, but the six fixed test seeds
happened to all be losses afterwards, which at four wins in ten happens about
one time in twenty. It wins four of the eighteen.

**Verdict** kept, unplayed. Whether three seconds is long enough to find the
camera, and whether a creature that stands and stares reads as noticing you or
as idling, is a person's question.

### 2026-09-25 — one fire pillar at a time

**Changed** While an Elementalist's fire pillar is burning, pressing it again does
nothing: no startup, no eruption, no second pillar. It uses the gate the Reaver's
shadow and lotus already use, so its repeat lockout starts when the pillar burns
out. A tornado torn loose by Cataclysm does not count as a pillar.

**Why** a report from play: stacking pillars was too free a win.

**Verdict** kept, unplayed. `one_fire_pillar_at_a_time_and_a_second_press_does_nothing`
pins it. Whether she wants the tornado counted too, so that a pillar thrown with
Cataclysm is still her one pillar, is open.

### 2026-09-26 — reading the Ridgeback: floor markers and real spikes

**Changed** Every windup marks the floor its hit will cover: the footprint
faintly, a fill growing from the middle that reaches the edge as the hit lands,
and a lane for the charge and the spray. The markers are drawn over the arena so
a platform cannot hide them. The spray's spikes are models: a crest rises along
the tail through the windup, then a volley flies down the lane. The spray's
windup is 40 frames rather than 30.

**Why** a report from play: the fight was better, but the hits were much larger
than they looked, and the spikes needed a windup and more apparent models.
Measured, the bite's hit is a circle six metres across in front of a one-metre
head, the slam's ten metres across, and the spray's volley began in front of the
chest while the tail that throws it was behind the hips.

**Not done: shrinking the hits to the body.** The fight was tuned on these
volumes, and the report said the fight was better. Drawing them was the change
that left the fight alone.

**Verdict** kept, unplayed. The marker's shape comes from the hit test, and a
test holds the marker drawn on the last windup frame to the hit that lands on
the next. What only a person can say: whether a floor marker reads as fair
warning or as a crutch, and whether the fill's timing gets used as a dodge cue.

### 2026-09-26 — the lotus on the Ridgeback, and a stone's lid under the crosshair

**Changed** Two things from one report. First, the Guillotine lotus cuts the
creature with at most two blades a pass, out or home (`lotus_blades_a_pass`, a
new Oven knob, 1–12). Second, and bigger: the lotus never marked the creature
struck at all. Whether an effect's hit on the creature is spent was answered by
"does it travel", and the lotus sits on the shadow rather than travelling, so
every blade touching the animal cut it again on every frame. One Guillotine next
to its head took about 1,430 health. With that fixed it takes 235; with the cap,
62 — two blades out and two home, the same order as a fighter takes.

To an attack, the top of an Elementalist stone is no longer ground. Somebody
standing just in front of a stone put the crosshair through them and onto its
lid, a body's height up, and a skillshot aimed at ground is raised to the middle
of a fighter standing there: Cataclysm went 2.7 m up and over their head at point
blank. The lid is now met exactly, like a wall. Placing still reads it as ground,
so a stone still stacks on a stone.

**Why** a report from play: "the shadow blades do way too much damage to the
ridgeback — probably cap at 1 or 2 hits per in/out", and "it's possible to whiff
a Cataclysm because of the height difference".

**Tried first, reverted: taking stones off an attack's ray altogether**, as the
report worded it. It fixed the whiff and broke the Bolt's kick: aiming high on a
stone's face is how you send it up (`a_stone_goes_where_on_it_you_were_pointing`),
and with stones off the ray the crosshair went through the face to the floor.

**Verdict** kept, unplayed. `the_lotus_cuts_the_creature_a_couple_of_times_a_pass_not_twelve`
and `an_attack_at_somebody_in_front_of_a_stone_reaches_them` pin
them. Open: whether the cap should be one rather than two.

### 2026-09-26 — the lotus cap on fighters, and the way home on the creature

**Changed** The two-blades-a-pass cap applies to fighters as well as the
creature: one knob, `lotus_blades_a_pass`, renamed from `lotus_quarry_blades`. And
a blade coming home cuts the creature for `lotus_return_damage` (70%) of its way
out, as it already did a fighter; it was cutting the creature at full damage.

**Why** a follow-up to the entry above: the return share should hold for the
Ridgeback too, and fighters should be capped at the same number.

**Measured** one Guillotine, the victim held still:

| | before | after |
| --- | --- | --- |
| Fighter standing on the shadow | 396 | 66 |
| Fighter 3 m out | 13 | 13 |
| Ridgeback, the shadow by its head | 62 | 51 |

The fighter on the shadow is the big one: every blade crosses a body standing
at the centre of the flower. Out at the petals one blade reaches them and the
cap changes nothing, so the rim-gap counterplay is untouched.

**Verdict** kept, unplayed. `only_the_first_blades_of_a_pass_cut_a_fighter` pins
the fighter side. The lotus is now a much smaller threat to somebody standing on
the shadow; whether it still reads as the class's big turn is a person's question.

### 2026-09-26 — weight: the impact freeze, knockback you can see, and three weapons that feel like three

**The complaint**, from play: the Champion's attacks did not feel real, the hammer, spear
and sword were not felt as different weapons — "they're all pretty fast" — and the stagger
and the knockback were hard to detect. And more generally: the whole game would feel better
with more knockback, especially on heavy hits, so that everything feels more powerful and
positioning is a constant thing.

**What was actually wrong**, measured rather than guessed:

1. **Nothing stopped on contact.** A blow landed and both bodies carried straight on through
   it at full speed, so a hit read as a swing through air that took some health off a bar.
2. **Knockback barely moved anybody.** A hit sets a speed; the speed kept 86% of itself a
   frame and stopped dead when the stun ran out. The sum of that is about a tenth of a metre
   per unit of speed, so the sword's and hammer's openers (speed 1.5) moved people **fifteen
   centimetres**, and the heaviest link in the Champion's chain (Whirl, 8) under a metre.
   Every class had the same problem; the Bulwark's Slam, the biggest shove in the game, was
   1.3 m.
3. **The Oven had a dead knob.** `Defence → Knockback decay` was read by one test and by
   nothing in the simulation; the slide was `Defence → Hitstun decay`. Anybody trying to
   fix (2) from the running game would have moved the one that does nothing.
4. **The hammer was only a little slower than the others and the least damaging of them**,
   so it was slow and soft at once and felt like neither.

**Changed**

- **The impact freeze** (hitstop), a new per-move column: `Impact freeze` in each move's
  row in the Oven, `Move::hitstop`. When a blow connects, the attacker and the victim both
  hold exactly still — action, clocks, position — for that many frames, and the knockback
  is spent after. Both freeze together, so **no frame-advantage number moves**. A blocked
  blow freezes for `Offence → Impact freeze on block` (60%) of it; the creature's blows
  freeze their victim for `Offence → Impact freeze, the creature's blows` (6f) and the
  creature not at all; a fighter's blow on the creature freezes nobody. Buttons
  pressed during a freeze are kept and pressed on the first frame after it. Every move
  outside the Champion started from its damage (2 + damage/22, 3 to 12 frames).
- **The struck body shudders** through the freeze: `view::interp::shudder_of`, seven
  centimetres forward and back, alternating, dying away as the freeze runs out. Only the
  one who was hit; the attacker is frozen too and reads as solid. Presentation only — it
  moves the drawn hips, never the body, the camera or the aim.
- **Hitstun decay 0.86 → 0.90**, and the dead knob removed. A shove now carries about a
  sixth of a metre per unit of speed and keeps going long enough to read as travel.
- **Knockback, the whole roster.** Every heavy hit (a hundred damage or more) doubled; the
  lighter ones ×1.4. Slam 11 → 22, Executioner, Cataclysm and Judgement 10 → 20, Fire
  pillar 8 → 16, Fissure 6 → 12, Grapple 6 → 12; Bash, Slash, Air bolt, Landfall and the
  Reaping sweep ×1.4. The thrown shield 7 → 10, the fire bolt 3 → 4. The creature about
  ×1.15: bite 10, stomp 8, tail 5, charge 18, rear-and-slam 14, back kick 15. The Dual mage's
  two autos went the *other* way, −4.4 → −3.4 and 4.8 → 3.7, so that they move people the
  distance they did before: their spacing was tuned to the centimetre (`the light auto's
  step back lands its tip`) and the slower decay alone had pushed the dark auto's pull into
  the body-contact cap.
- **The Champion, weapon by weapon.**

  | | Startup, hit 1 / 2 / 3 | Freeze | Shove | Damage |
  | --- | --- | --- | --- | --- |
  | Sword | 6 / 5 / 9 (unchanged) | 3 / 3 / 6 | 0.4 / 0.4 / 0.8 m | 64 / 72 / 100 |
  | Spear | 9 → 10 / 16 → 18 / 12 | 4 / 7 / 8 | 0.8 / 1.0 / 2.5 m | 60 / 80 / 115 |
  | Hammer | 15 → 20 / 12 → 16 / 20 → 26 | 9 / 8 / 13 | 1.0 / 1.2 / 1.5 m | 70 / 85 / 140 |

  Recoveries grew with the hammer's startups (22 → 26, 18 → 22, 28 → 32) so that every
  link is still punishable on block; the hammer's second link steps 0.9 m rather than 0.5 so
  the string keeps up with its own shove. Air hammer 22 → 24 startup; Rush stab shoves
  2.9 m, Air hammer 1.3 m. `Knockback on an airborne target` 1.8 → 1.5, because it now
  multiplies numbers twice the size.
- **The frame table** prints the shove in metres and the freeze in frames beside every
  move (`cargo run -p sim --bin frametable`), off `Move::shove`, which spends a knockback
  the way the simulation does.

**What the strings cost now**, played out in the simulation on open floor:

| | Frames, start to free | Of which freeze | Damage | Where they end up |
| --- | --- | --- | --- | --- |
| Sword ×3 | 65 → 77 | 12 | 236 | 1.5 m away: you walked them backwards and stayed on them |
| Spear ×3 | 101 → 120 | 19 | 244 → 255 | 4.1 m away: cleared out |
| Hammer ×3 | 128 → 173 | 30 | 220 → 295 | in the air |

**New properties**, in `crates/sim/tests/feel.rs`:
`a_heavy_hit_moves_somebody_a_distance_you_can_see` (a hit worth a hundred that neither
lifts nor grabs moves them at least 1.5 m) and `the_heavier_the_weapon_the_longer_it_sticks`
(hammer > spear > sword on the freeze at every link; the sword the fastest at every link).
The freeze's own contract is `crates/sim/tests/impact.rs`: both bodies freeze for the move's
length and together, nothing moves during it, the knockback survives it, a block freezes
for less, and a button pressed inside it does exactly what it does pressed on the frame
after.

**Reverted in the same pass: the creature, at first.** The first cut gave the creature's
blows ×1.35 knockback and froze a fighter for their own move's length whenever they hit
it. `crates/hunt/tests/fight.rs` caught both: the scripted hunter lost all eighteen hunts,
nobody ever got on the animal's back, and nobody toppled it. Putting the creature's
knockback back fixed five of the six failing properties — a hunter thrown clear on every
blow never reaches the leg it is climbing — and the sixth was the freeze: a fighter held
still for up to thirteen frames inside the reach of a thirteen-metre animal that had not
stopped. What stayed is a ×1.15 on its knockback, with the whole hunt suite passing, and no
freeze on either side of a blow on the creature. Its flinch and its poise are what show a
hit landing on it.

**Found on the way, and worth knowing before anybody writes a knockback test**: the usual
fixture — walk one fighter into the other — pushes the victim up against the side of a
platform, and a body pinned to a wall slides nowhere. It looks exactly like knockback that
does not work. `impact.rs` stages its fights out on open floor at z = 8 for that reason.

**Verdict** open — nobody has played it. Things to watch:

1. **Is the hammer too slow now?** A held hammer string is 173 frames, nearly three
   seconds, and its opener is twenty frames of telegraph. It is meant to be the weapon you
   commit to, but a string nobody finishes against a person who is moving is a weapon
   nobody picks. If it is, take the recovery down before the startup — the startup is the
   read.
2. **Is thirteen frames of freeze on Earthbreaker too long?** Long freezes feel wonderful
   on the first hit and like lag on the hundredth. And over a connection with real latency
   a rollback that lands inside a freeze is more visible than one that lands in a slide.
3. **Does the sword's 0.4 m shove against its 0.55 m step feel like pressure or like
   pushing a box?** The intent is that you stay on top of them. If the string feels like
   chasing, the shove wants to come down rather than the step go up.
4. **Is doubling heavy knockback too much in the corners?** Nobody has a wall game yet — a
   body shoved into a wall stops and nothing else happens. Three metres of Slam in a
   twenty-eight metre arena will put people against walls much more often, and the absence
   of anything happening there will start to be noticed.
5. **Do the Reaver and the Bulwark feel their heavies differently now?** They got the same
   freeze and knockback treatment by formula, not by hand.

### 2026-09-26 — a sparring bot, and walls lower than a jump

**Changed** Nothing in the Oven. Added a bot that fights a fighter
(`crates/hunt/src/duel.rs`, keys 5–7) — see [sparring.md](sparring.md). It is a
player rather than a feel value, so its numbers live in the `hunt` crate like
the hunter's.

**Why** Most of the open questions in this file are "needs a person", and the
first thing a person needs is somebody to fight.

**Tried first, changed: a patient bot.** The first cut spent most of each
fight circling at the edge of the other's longest reach, where only a spear
could touch anyone: the Champion mirror threw 21 moves in three minutes and won
no rounds. Pressing forward got more weight and every plan got more appetite
for swinging when something is in reach; the same mirror now throws 120–140 and
finishes rounds.

**Found** The arena's walls are 1.5 m and the lowest full hop is 2.7 m, so a
jump beside a wall can land outside the arena. A bot did it and spent two
minutes walking round the outside. The bot now does not jump near a wall; the
arena itself is unchanged, and whether it should let anybody out is open.

**Verdict** built, unplayed. `crates/hunt/tests/duel.rs` holds that it never
sees the present, is not the same twice, stays in the fight, and that its levels
are ordered. Whether it is fun to fight is a person's question.

### 2026-09-26 — the sparring bot plays its class

**Changed** Every class's bot uses its mechanic: the Champion's Rush and chains,
the Bulwark's guard, throw, leap, recall and Slam, the Reaver's shadow, lotus
and dash, the Elementalist's stones, the Blood mage's pool blinks, the Dual
mage's bars. See [sparring.md](sparring.md) §"Its class".

**Why** From play: "Needs to use class mechanics. I need to see how fighting a
player feels."

**Found** Three things on the way. The Dual mage's lance takes the colour she
is carrying, whatever the move table names it; weighed as its table colour it
was refused every time the dark bar led, and she stood at range throwing
nothing. The Champion's spear out of a Rush while looking at the floor is the
Pole vault, and it clears the walls; the bot kept going over them until its
Rushes looked level. And a bot walking into a platform's side walked into it
forever; it now jumps anything it has been walking into for a fifth of a
second.

**Tried, reverted: sending a lopsided Dual mage into the Press plan.** It kept
her bars level and had her pressing for more than half of every fight, which
is one plan. Walking in whatever the plan does the same job.

**Verdict** built, unplayed. The uneven pairings came out lopsided — the Reaver
and the Elementalist win most of theirs — and whether that is the bot or the
classes is a person's question.

### 2026-09-30 — Elementalist v2, M1: four inputs, the Cinder spray, fire in the air

**Changed** Four input bits — both mouse side buttons (`I` and `O` stand in),
`F` and `R` — read on the desk and in the browser, as pressed buttons rather
than modifiers. **Cinder spray** on middle click in both rows: an ember that
bursts on the first thing it meets or at its range into a cloud of embers that
hangs and burns on a tick. **Ignition**: an Air bolt or Gale whose line crosses
a pillar, a patch or a cloud comes out lit — half again the damage, a small
cloud where it lands. The Gale **shoves each stone it passes** once, by the
beam's kick rule at four fifths, and keeps flying. Knockback on both air shots.
See [elementalist-v2.md](elementalist-v2.md).

**Why** "The aerials are actually quite weak in this regard right now because
they're just dumb projectiles." The air row composed with nothing she built;
now it composes with fire, and fire is a button.

**Found** `elemental`'s `spray`: the ember bursts at 12.1 m with nothing in
the way and at 3.9 m against a stone five metres off, which it lights. The
bolt is 55 plain and 82 lit, the Gale 69 and 103. The Gale moves a stone four
metres.

**Tried, reverted: the Cinder at 30 damage.** It sat under the Air bolt's 45
and `feel.rs` rightly called the no-stun move the softest hit; the spray is
not the soft option, it is the *set-up*, so it went to 45 and the softest-hit
rule now reads over moves that do damage at all.

**Verdict** built, unplayed. C1's questions stand: does the air row have
teeth, does the cloud read as hers, is the flare a decision.

### 2026-09-30 — Elementalist v2, M2: the charges

**Changed** `Q` held past the pillar's startup is the **Strike**: the pillar
waits in her hands at the crawl with the aim live for up to a second, and
letting go plants it with its remaining burn taken off and paid as one hit — a
full hold is 565 against the pillar's 175 and leaves nothing standing. `E`
held past the churn is **Fissure**: the stone keeps churning, and letting go
races a crack out from it, two to ten metres by the hold, with the stone at
its end and rough terrain along the line. A hit during either hold ends it
with nothing placed. `moves::Charge` names the three kinds of hold the game
now has (the Grasp's reach, the Strike's fraction, the crack's length).

**Why** "The thing that feels so good about the elementalist is that feeling
of freedom from composing basic elements." The charges are the kit's reward
for spacing: a hold is paid for in ground, about seven metres of it a second
against a walk, and a player who built the space gets a strike nobody else
has.

**Found** `elemental`'s `charge`: 0/25/50/75/100% holds hit for
175/272/370/467/565 and leave 180/135/90/45/0 frames of pillar; the crack runs
2.1/4.1/6.1/8.1/9.4 m; she drifts 0.8–1.9 m at the crawl; the safe gap is
2.0/3.7/5.5/7.2/9.0 m. The frame table prints that gap beside both rows.

**Tried, reverted: Fissure's startup at 8.** The clip's hands could not get
into the floor in eight frames without breaking the continuity ceiling; it
went back to twelve, which is what the crack's telegraph wanted anyway.

**Verdict** built, unplayed. **C2 is the plan's stop condition**: if a full
Strike does not feel earned, that is a new document rather than a knob.

### 2026-09-30 — Elementalist v2, M3: Updraft and Downdraft, the two rings

**Changed** `F` standing is the **Updraft**, a column on her own body that
lifts everyone in it by their own weight, her included, and lofts a stone. `F`
airborne is the **Downdraft**, the column following her down: it drives her at
the floor, spikes an airborne body, presses a lofted stone and breaks a
resting one. Landing while it blows breaks the air outward as a **ring** that
shoves and staggers; landing in fire puts the fire out and sends a **ring of
fire** racing out from her feet. Landing after the column has died bursts
nothing.

**Why** From review: an Updraft at range "can't be aimed" at somebody who can
walk out of it, so it went on to her body; "downdraft brings her down and, on
landing during the effect, gusts air outward"; "downdraft into any fire area
should extinguish the flames and cause a rapidly expanding ring of fire."

**Found** `elemental`'s `lift` and `ring`: the apexes run Bulwark 1.86,
Champion 2.22, Reaver 2.42, Elementalist 2.63, Blood mage 2.27, Dual mage
2.80 m; a stone two metres out lofts to 0.89 m, and one a metre out — under
her feet — does not, which is the press turning into her own ride. The
Downdraft off a full hop lands in 50 frames against 54 on its own, which is
less than it sounds; the drive is a knob. The air ring shoves 0.77 m at 1.5
and 3 m and nothing at 5 (its radius is 3); the fire ring hits 60 and shoves
0.8 m at all three, grows 0.3 m a frame to 6 m, and the pillar she landed in
is gone.

**Tried, reverted: Updraft and Downdraft with the pillar's recovery.** Both
came out negative on hit and `feel.rs` refused them; hitstun went to 18 and 14
and recovery to 14 and 10, which reads right for a column of air.

**Verdict** built, unplayed. The four frames the Downdraft saves off a hop is
the number to look at first: if it does not read as *coming down*, the drive
goes up.

### 2026-09-30 — Elementalist v2, M4: Quake and Tremor, fire on earth

**Changed** One effect placed two ways. **Quake** on the second side button
shakes a patch where the crosshair is, out to nine metres: anything moving
through it faster than a metre a second is staggered once, standing still is
fine, and when the shake ends it erupts on everyone inside and leaves a stone
at its centre. **Tremor** on `R` is the same patch on her own feet, so the
stone comes up under her and takes her with it. **Fire on a stone lights it**
— a pillar cast on it, an ember bursting beside it, a lit shot passing — and a
lit stone burns whoever stands on it for five seconds and bursts into burning
debris and a cloud of embers when anything shoves or breaks it. An unlit
stone kicked is still only kicked.

**Why** "Tremor is cool", and fire plus earth needed a niche: a lit stone is
her terrain denied to the opponent as cover, which is the one ruling in
[elementalist.md](elementalist.md) answered.

**Found** `elemental`'s `quake`: the patch lands where the crosshair's sight
does, to the half metre; standing still is fine and walking is staggered; the
eruption hits 90 and the stone is at the centre; Tremor's patch and stone are
on her feet and carry her 3.2 m. A stone placed a metre from her erupted under
her in the first draft of the test — the stone's radius plus hers — and the
fixtures stand stones two metres out.

**Verdict** built, unplayed. Whether ninety at the end of a forty-frame
telegraph is a threat or a dare is a play question.

### 2026-09-30 — Elementalist v2, M5: the dodge into a stone

**Changed** A dodge thrown toward one of her own stones, crosshair on it,
within a dodge's reach, **breaks through**: the stone is gone as she passes,
its slot is free, and its footprint is rough ground along her line — burning
ground and a cloud of embers if it was lit. In the air it is the airdodge and
costs it. The Reaver's dash and the Blood mage's blink, pointed at the class's
object.

**Why** "Dodge through the structure breaks it down and leaves rough terrain."
It is the one thing in the kit that beats a string rather than a hit.

**Found** The first cut broke a stone she dodged *away* from: the camera
behind her shoulder was inside the stone's column and the crosshair read as on
it. The dodge now has to be toward the stone, which is what "into" meant.
`elemental`'s `break`: one stone before and none after, a 1.4 m scar that
slows a crosser to ×0.55, and a cloud left when the stone was lit.

**Verdict** built, unplayed. The scar is one stone wide; whether that is
enough to matter to a pursuer is the number to play.

### 2026-09-30 — Elementalist v2, M6: the instrument, the clips, the docs

**Changed** `cargo run -p sim --bin elemental` runs the six scripts the plan
asked for — charge, lift, ring, spray, quake, break — and prints every
criterion as a number. Seven Elementalist clips, each authored for its move
and checked distinct on the contact sheets: the Cinder's overhand flick, the
Updraft's palms rising and held, the Downdraft's tucked drop, Quake's stamp
and low push, Tremor's stamp and arms driven down into the deepest crouch in
the file, the pillar's rise overhead and Fissure's hands into the floor. The
kit document, the controls table, the README, the manual and the two status
headers say what is built. Every new magnitude is a knob and the bake is
current. The instruments' decimal formatter lost the sign on values between
minus one and zero; `elemental` and the frame table print it now.

**Not done** The sparring bot does not press the four new buttons; the hunt
report cannot reach them yet.

**And the tools.** The web build script needs `wasm-bindgen` on the path and
this machine did not have it, which is the third time a check has been
skipped for that reason. So the install steps now live in one script,
`scripts/setup-tools.sh` (`web`, `shot`, `browser`), that the Pages workflow,
a cloud session's setup and a new machine all run; CLAUDE.md says to decide
up front whether a task ends in a browser build or a screenshot and to start
the install in the background before doing anything else. With it run: the
browser build validates, `scripts/web-smoke.sh` loads the page in headless
Chromium with no console error and the controls panel naming the four inputs,
and `scripts/screenshot.sh` renders the Elementalist standing beside a stone.

**Verdict** built, unplayed. C1–C5 are a person's, in order, and C2 first.


### 2026-10-01 — Species: the Ridgeback becomes a table (bestiary P1 and P8)

**Changed** Nothing a player can feel, on purpose. Every creature is a
`Species` table now — skeleton, parts with flags, legs, moves with flags, clips,
knobs — and the Ridgeback is the first (`crates/sim/src/species/ridgeback/`).
The four special cases by name became declared flags: the sweep
`mirrors_to_target_side`, the shake is `scaled_by` its force, the ridge and the
nape are `weak_point`s, the feet are `breakable`. The world holds two creatures
(the Pair's slot). The Oven's seventy Ridgeback scalars and its move table moved
to the Ridgeback's own baked file; the numbers every creature has are
`species::Common`, read per species. The hunter's plan and the report's words
are the Ridgeback's card in `crates/hunt/src/plans/`; the anim recipes, the
pose table and the renderer's paint are per species too. See
[species.md](species.md).

**Why** Ten creatures are next, built two at a time on separate branches. Each
lives in its own files and touches four registries by uncommenting two lines
that are already there.

**Found** The bit-identical bar held without a single number moving: two pins
hash every frame of a hunt (every class against noise, and the scripted hunter
over four seeds) and match the code before the change; the fight report for
every class, twelve seeds each, solo and duo, diffs empty; the re-baked pose
table is the same table. The snapshot grew from 2,680 to 2,856 bytes for the
second slot; one creature shrank from 184 to 180, because health is kept for
breakable parts only. `beastcheck` reads its routes off the table now rather
than naming six, and prints the same heights where the two overlap. The recipe
for adding a creature was dry-run with a copy of the Ridgeback registered as the
Pair: it compiled, baked and was measured with no edit outside its own files
and registry lines — and the species test caught that a creature fresh from its
first bake has every hide knob at zero, which is now what its failure says.

**Reverted** Nothing.

**Verdict** built; the Ridgeback is unchanged by construction. A person should
look at §6 of species.md: the shared ranges on the common knobs, a broken part
always stumbling, and the report reading only the first creature.


### 2026-10-01 — Arenas: the proving ground becomes a table (bestiary P2, world W0)

**Changed** Nothing a player can feel in the first arena, on purpose. The
arena is an `Arena` table now — bounds, solids with a material each, floor
regions, spawn marks — and the old `const` arena is the first, "the proving
ground" (`crates/sim/src/arena/`). The world keeps an `ArenaId` in the
snapshot and every geometry question reads it: the resolve, the floor under a
planted shield, projectiles leaving, the creature's walls, the aiming ray, the
camera, the renderer. A ceiling is a solid hanging from the roof. A dev arena,
the range, has one of everything at 240 × 50 m. The picker: `--hunt
<creature>`, `--arena <name>`, `H`, and `Shift+H` to step through creatures,
which travels as a byte on the wire so a peer goes on the same frame. See
[arenas.md](arenas.md).

**Why** Ten creature branches are next, and each authors its own arena. Each
is a file and two registry lines.

**Found** The bit-identical bar held: both pinned hunts unchanged, the fight
report for every class, twelve seeds each, solo and duo, diffs empty against
the code before. The creature's clamp and its room-to-brake read the bounds
the arena gives, written so `lo + margin` is bit-for-bit the old
`-(half - margin)`. The snapshot grew 8 bytes (2,856 to 2,864), the input 2 (6
to 8 in memory, 6 to 7 on the wire). A fight in the range costs 142 µs a frame
at worst against 102 µs in the proving ground (budget 520 µs), with 34 solids
scanned linearly. The first range test caught the world still calling the
creature's step without its arena, so it was clamped to fourteen metres in a
240 m valley.

**Reverted** A shadow re-attending its owner at the hunt marks: the old code
leaves it at the versus mark, and changing that would have moved the Reaver's
pin. Left as it was; noted in arenas.md for whoever wants it.

**Verdict** built; the proving ground is unchanged by construction. A person
should look at arenas.md §5: ceilings as solids, bounds that are not walls,
and what each creature branch still owns (the sim's eye under a vault,
creatures colliding with solids, materials read by the fight).


### 2026-10-01 — Small bodies and packs (bestiary P3), and aiming at something short (A1, A2)

**Changed** Nothing a player can feel where only fighters stand, on purpose.
The world gained ten critter slots and a pack brain: a critter is a 48-byte box
on its feet, a pack glances, cuts a ring round each fighter's back, hands out
attack tokens, scatters, routs and regroups, spawns into freed slots, can be
owned by a monster, and its bodies can stand on a creature's parts. A dev pack,
the gnats (`--hunt gnats`), stands it all up. The aim model learned that
"there" has a height: `aim::stands_at` is the last body the crosshair passed
through, a ground-aimed skillshot goes to its middle, and a standing swing
pointed at it dips (`aim::stoop`). Critters are on `first_along`'s list. See
[critters.md](critters.md) and [aiming.md](aiming.md).

**Why** Four creatures are packs or bring them, and a knee-high body could not
be hit: every skillshot aimed through one went to a fighter's middle and over
its back, and every standing swing stayed level over its head.

**Found** The bit-identical bar held: both pinned hunts unchanged, the fight
report for every class, twelve seeds each, solo and duo, byte for byte, and the
full single report with its play sequence for every class. `critcheck`, a
critter stood in front of every class with a fighter as the control, found
more than the arithmetic in the Gnawers' §1a did:

- the Gnawers' proposal -- dip the swing to the body's *middle* -- tipped it
  steeper than it meets a fighter, because a swing leaves the hand at cast
  height; it meets a short body at the same *share* of its height now;
- a flat disc (the Reaver's Slash) has no height, so a dip only pulled it in
  toward her: pointed at something short it goes out level;
- a dipped thrust lost a few centimetres of reach across the floor, enough to
  miss at the very edge; it keeps its reach now;
- the Dual mage's wing lies flat at the shoulder standing and ignored the dip:
  it comes down by the drop now;
- `aim::look_onto`'s six rounds leave the crosshair a metre above a point forty
  degrees down -- over a gnawer at three metres. The bot keeps them (its fights
  are pinned on them); `look_onto_closely` settles a steep look for the tools;
- the pack walked into the proving ground's platforms and stood there: a
  blocked critter now slides round, keeping its side until it is clear;
- one segment-against-box test with a square root per probe cost the Reaver's
  Guillotine a millisecond a frame against a full pack; squared distances and a
  bounding check before it brought a full pack to the Ridgeback's cost.

After that, every move touches a 0.6 m gnat wherever it touches a fighter,
except lunges that carry the fighter through it and the Guillotine.

**Reverted** Raising `look_onto`'s rounds, for the bot's pins. Dipping a flat
disc like a line.

**Verdict** built; nothing moved for fighters by construction. A person should
look at critters.md §7: the box, the share-of-height dip, the Guillotine passing
over a 0.6 m body (lower `lotus_height`, or let it be the Big One's tool), and
lunges running through critters.

### 2026-10-01 — The hunt's shared machinery: floor, senses, falls, defended things (bestiary P4, P5, P6's falls, P7, A5)

**Changed** Nothing a player can feel in any fight that exists, on purpose. The
world gained one region, the hunt's **lore** -- 24 cells each fight lays out
for itself -- and on it floor hazards (discs and strands, kinds declared by the
species, with slow, root, damage, pull, lift, blocks-sight, fire that spreads
and burnt tar that becomes a solid), a noise ring made by diffing each
fighter's body across the frame, and defended things (a wall, a cart on a
road). Creatures got a perception filter per species and hearing; `aim.rs` got
`sight_clear` and `in_view` (A5); the eye is held under a ceiling; creatures can
collide with solids (opt-in); lengths across the 240 m valley no longer
saturate; the sparring bot reads its walls off the arena. **One fall rule for
the whole game**: from the last thing stood on, free to 9 m, 25 a metre past
it, halved for a slow landing. A dev creature, the sentinel (`--hunt
sentinel`), uses every piece. See [hazards.md](hazards.md).

**Why** The ten creatures after the Ridgeback are to be built two at a time,
each touching only its own files; everything they share had to exist first, and
fit the 4 KiB snapshot with room for each one's own state.

**Found** The bit-identical bar held: both pinned hunts unchanged, the fight
report for every class, twelve seeds each, solo and duo, and the gnats, byte for
byte. On the way:

- **The first fall rule moved the pins.** Free below 6 m from the *apex* of the
  fall (the Siegeshell's number, the Galewing's measure) charged the Champion
  for his own 7.9 m leap in a random-input hunt, and the scripted Dual mage
  for jumping off the Ridgeback's back -- her hunts got a third shorter. From
  the apex is the wrong measure: a fighter's own jump is not a fall. Measured
  from the *footing* it still moved them: **the Ridgeback's shoulders reach
  8.73 m at the top of the rear** (5.5 m is the back standing), and the
  scripted hunter rides up there. So the free height is 9 m, above anything the
  proving ground can stand a fighter on, and a test computes that from every
  frame of every clip so it stays true.
- **A sinkhole pulled a fighter into the proving ground's platform and the
  test read it as no pull.** The machinery was right; the test stood on the
  wrong lane.
- **A cloud as a capsule blocked a line passing over it**: two metres above a
  four-metre column read as inside it, because a capsule's top is round. It is
  an upright cylinder now (`math::segment_meets_column`).
- **The cart crawled at 1.8 m/s on a 2 m/s knob**: its progress was kept in
  centimetres and lost a third of a centimetre a frame. It is fixed point now.
- **A dev creature's bite at a gate never landed**: it lunged into the gate,
  which is a solid, and its `bumped` hook knocked it out of the move. Right
  behaviour, wrong distance in the test.
- A frame with every hazard slot full, burning and spreading, in the range
  costs 26–70 µs in release, about what two creatures there do; nothing
  allocates.

**Reverted** The apex-based fall rule, and free below 6 m.

**Verdict** built; nothing moved for fighters by construction. A person should
look at hazards.md §8: the 9 m free height (the Galewing asked for 7.5), 25 a
metre (the documents asked for 30 and 18), the Ridgeback not colliding with
solids, hazards reaching a creature by its centre, and the sentinel in the
`Shift+H` cycle.


### 2026-10-01 — Trophies and tempers (world W1, W2)

**Changed** A beaten creature can be hunted again **tempered**: three tempers
above the creature as tuned, each four shares of the creature's own brain knobs
in the Oven's new "Tempers" family -- glance (% of its own), lead (% of its
own), decisiveness (+ points), and how far the strain thresholds fall (% of its
own fall). A pack takes the glance and lead shares on its own glance, lead and
critters' cadence. Kept: I = 90 / 110 / +5 / 80, II = 75 / 125 / +15 / 55,
III = 60 / 145 / +25 / 30. Health, hide and moves never change. A won hunt
writes the player's trophy for that creature at that temper, and `T` offers
temper N once N-1 is beaten. See [world.md](world.md) §6 and
`crates/sim/src/temper.rs`.

**Why** world.md §4: the ceiling with no roof, on exactly the knobs monsters.md
§7 calls the difficulty model -- cleverer, not tougher -- at no content cost.

**What the harness caught** (`fight --temper n --repeats 30`, Champion, the
scripted hunter, which wins about half its hunts as tuned):
- **The first guess, I = 80 / 120 / +10 / 75, II = 65 / 140 / +20 / 50,
  III = 50 / 160 / +30 / 25, was a cliff and then a plateau**: 16, 7, 7 and 5
  of 30. Temper I took more than half the wins and II and III added nothing a
  thirty-run sample could see.
- **One knob at a time at temper I**: lead 120% alone took it from 16 to 10;
  glance 80% to 13; decisiveness +10 to 14; desperation 75% to 16 -- nothing,
  because the scripted hunter does not lean on crowd control late in the fight.
  The lead is most of a temper, which is what monsters.md §7 says a lead is:
  the creature trusting where you are going.
- **Halving the first step and spreading the rest** gave a ladder: 20, 12, 8
  and 1 of 40. The Reaver: 4 and 1 of 20 at 0 and III. Two Champions: 15 and
  13 of 20 -- coop is still the way through a temper you cannot do alone. The
  dev pack: 16 and 9 of 20, and the hunts it wins at III are shorter (18 s
  against 32 s), because a pack that closes faster also dies faster.
- The desperation share does nothing the scripted hunter can measure. It is
  kept because it is the one share a person will feel at the end of a hunt
  (the creature stays methodical as it tires), and that is a question for play.

**Reverted** The first temper values (above).

**Verdict** built; nothing moves at temper 0, by construction (the byte is not
hashed while it is zero, and both pins are unchanged). For a person: is temper
III fair or only long (one win in forty for the scripted hunter); does the
desperation share read in play; and world.md §8's open question, whether "the
same creature, cleverer" is the ceiling wanted.

### 2026-10-01 — The Gnawers: the first pack creature, tuned by harness

**Changed** A creature: six knee-high gnawers and the Big One in the Commons
(`--hunt gnawers`), on the critter machinery, with a hunter plan and report
lines of its own ([creatures/gnawers.md](creatures/gnawers.md) §13). Against
the document's first guesses, after the passes below: bodies 160 and 500
(from 120 and 360); the dart's crouch 28 frames (from 24), from 2.1 m and only
from inside ±37° of the fighter's facing; tokens handed out before a bite, the
body closing to its windup; the hamstring launched from 2.5 m behind; the
pile-on locked to one spot and kept through a death in the heap; the maul
needing no token; the token rest 60 frames (from 30). Generic: a critter's
lunge at its speed from the first frame, `aim::in_view`'s line of sight from
the character's chest.

**Why** The harness, pass by pass. A ring at five metres with a dart that
reached four never bit a fighter who stood still. A crouch at 2.8 m was out
of a sword's reach, and one that slid the last metre in on its momentum was
not where the hunter saw it. At 24 frames the Champion stopped none of a
hunt's crouches: its sword is at knee height on its second active frame. Half
of all bites began off the hunter's screen -- some from the flanks, most
because `in_view` looked through the wall at the hunter's back. A pile-on was
either always dodged (the hunter dodged on the slow, before it was called) or
always landed (the leapers followed the dodge); one locked lane made the dodge
at the crouches the answer. The Big One scattered toward the hunter and
howled at its feet, and the leader-dead rout ended hunts at twenty seconds. A
routed pack did not fight, so a hunter who followed it home won for free: a
rout cornered at the den turns now. A hunter jumping a maul at the south wall
went over it: a hedge rings the meadow.

**Found** 24 hunts per class: Champion, Reaver, Elementalist, Blood mage and
Bulwark win all of them in 33 to 57 s, with 31 to 87 per cent of their health
left; zero unanswerable hits and zero hidden commits for every class; the
windows 26–29 / 37–49 / 9–13 / 15–24 % against 30/25/20/25. The Dual mage
wins 2 of 24, as against the Ridgeback, because the scripted hunter does not
play her bars. Coop (nine and the Big One, three tokens) is won in 22 s.

**Reverted** Gnawers at 200 and the Big One at 600: the fights did not get
longer (they end at the Big One) and the bolt classes lost. Three tokens with
a ninety-frame rest: the windows moved toward §9's, no hunt got harder, and
open question 2 is a person's. Choosing the Dual mage's hand by range (her
dark auto runs through a gnawer inside two metres): she burned to death; the
lower bar decides. The crouch at 2.8 m. A pile-on whose leapers tracked.

**Verdict** built; short and easy for the scripted hunter, which reads two
raised tails better than a person will. The first questions for a person are
in gnawers.md §13: is it too easy, is 28 frames too readable, does the tail
coming in read, and is a cornered rout fighting at the den right.

### 2026-10-01 — The Mireback: the first creature on the floor, tuned by harness

**Changed** A creature: the toad that takes the floor away, in the Mire
(`--hunt mireback`), with tar, burning tar, slag and coals on the hazard list,
four braziers, a hunter plan and report lines of its own
([creatures/mireback.md](creatures/mireback.md) §13). Against the document's
first guesses: health 10 000 (from 11 000); the crown and its warts at 6.4 m
(from 7.0); legs soft; the brow on the root; self-burn by footprint, up to
three pools; the flop at 450 appetite and a 360-frame cooldown, the walk away
from fire when the flop is not ready. Generic: fire spreads after its
`Spread` frames and shape to shape; a creature that lands on bodies shoves
them out sideways (`lands_on_bodies`); a face pointing at the floor is no
surface on a creature that rolls over (`rolls_over`). Both opt-in, so the
Ridgeback's pins hold.

**Why** The harness, pass by pass. A pool that had just caught lit its
neighbours the same frame, so a fuse ran the arena in a second. The flop's
crash pressed a fighter under its belly through the floor (least penetration
chose down), and a fighter dodging past a wallow was mounted on the underside
of its flank and thrown. A solid forearm made a ledge at hip height the
hunter climbed by accident. The flop was most of the toad's damage and won
fights ran past three minutes at 11 000. The hunter itself needed teaching
before its numbers meant anything: it counted fire ticks as landings, swung
inside windows too short to finish in, kindled braziers from behind the
plinth and walked off the arena, and stood in its own fire.

**Found** 24 hunts per class: Champion 15 won in about two minutes, Bulwark
12, Reaver 13 (three minutes), Elementalist all 24 in 44 s, Blood mage 1,
Dual mage 0 (the last two as against the Ridgeback: the hunter does not play
their bars or pools). Threatening 45 % against 35; one unanswerable flop in
24 for three classes; self-burn about 45 % of what it loses; a wart burst in
14 of 15 wins; the floor peaks under half, so the losses are not the clock.
Coop 10 of 12; temper 3, 6 of 12. `swallow_greed` changes nothing measurable.

**Reverted** Self-burn capped at two pools: it did not slow the
Elementalist, and the Champion lost two more hunts. The hunter dodging five
frames early instead of three, and the brain thinking every 32 frames
instead of 40: neither moved the numbers the right way. The face-up
rule for mounting in the shared rig: it threw a braced rider off the
Ridgeback's shoulders mid-shake, so it is the Mireback's flag now. Pushing a
body down out of a creature that lands on it: up was right for the toad and
wrong for the Ridgeback's pin, so it is the flag above.

**Verdict** built; a tier-2 fight for three classes, tier 1 for the
Elementalist. For a person: is 45 % threatening oppressive in the hands, does
the flop's ring read early enough, is her one-minute fight her identity, and
the document's own §12.

### 2026-10-01 — The Sandmaw: the worm that hunts by ear, tuned by harness

**Changed** A creature: the worm under the sand, in the Pan (`--hunt
sandmaw`), with a noise ring it hears, a feel radius, a sinkhole, a beach and
a swallow, a hunter plan and report lines of its own
([creatures/sandmaw.md](creatures/sandmaw.md) §13). Against the document's
first guesses: health 13 000 (from 5 200); the spit 6 active (from 10); the
swallow's tell 30 frames (from 24) and a blow inside the open ring gags it;
strain bled at 1 % a frame (from 2) and the interrupt at 700 (from 900); the
beach 240 frames (from 180). Generic, every one off in `FightDecl::PLAIN`: a
creature's parts can have no body this frame (`presence`), its posture can
pick its clip, its hearing has a multiplier, a swallowed fighter's input is
the species' to read, a move can test its own hit, and a face steeper than
the species' own `Steepest` -- or below the floor -- is no surface.

**Why** The harness, pass by pass, and the hunter more than the worm. At
9 000 health the scripted hunter won one in twelve: it baited and then stood
on its own landing; it stamped back and forth at the rim, which is the
loudest thing in the Pan; it dodged a long bite with its invulnerability spent
before the bite was; it swung at a swallowing mouth from where the neck
was in the way. With those taught it won half, and the spit's ten active
frames were the ten invulnerable ones of the dodge exactly -- six makes it a
timing. The gag at 24 frames was a two-frame window for a fifteen-frame
reaction; at 30 it is a reaction. A stand nobody hit was most of the fight:
the hunter swung only inside windows over before the worm could act, and a
standing worm can always act. Taught to poke a stand (every move from a stand
has a 20–30 frame tell), it won 11 of 12 in under two and a half minutes, so
the health went up. Before any of this the worm rose with its tells out of
the sand, the hunter climbed its standing column and its rising tail, and a
knob added to the Oven shifted every baked value after it -- the move table
read wrong numbers until the bake was rebuilt from nothing.

**Found** 24 hunts per class: Champion 19 won in 202 s, Bulwark 23 in 229 s,
Reaver 6 (the spit lands half the time), Elementalist 4 in over nine minutes
though she beaches it at every rise with a stone, Blood mage 0, Dual mage 0
(the last two as against the Ridgeback and the Mireback: the hunter does not
play their bars or pools). Zero unanswerable hits and zero quiet-unfelt bites
in every class. Threatening 49 % perceived against 35; walk-up 7 % against
20; a beach every two minutes, not every one; felt is 83 % of what it acts
on. Coop 12 of 12 in 95 s; temper 3, 6 of 12.

**Reverted** The interrupt at 750 and the beach at 240 on their own, with
health at 10 000: no change to the beaches at all, because nobody was hitting
the stands; kept once the hunter did. The gag swing aimed at the head's
flat position: the look turned round toward the worm and the swing found the
neck. Throwing the swing two frames before the dip's end: with three frames
of slop, half the swings came out after the grab.

**Verdict** built; tier 2 for the Champion and the Bulwark, harder for the
Reaver, a long fight for the Elementalist. For a person: is a stand
"threatening" (it can act at once) or "a window" (every move from it is a
long tell) -- the threat and walk-up bands turn on it; is a stone beach every
rise her identity; and the document's own §12.

### 2026-10-01 — The Hornback herd: rocks, lanes and a bull, tuned by harness

**Changed** A creature: eight cows and a bull in the low meadow (`--hunt
hornback`), on the critter machinery, with floor signs, a ride on a cow, a
hunter plan and report lines of its own ([creatures/hornback.md](creatures/hornback.md)
§13). Against the document's first guesses: the bull's health 2000 (from 3500);
it interposes ten metres out (`Standoff`) and charges from nine to fifteen; the
charge pulls up short of the arena's edge and stuns on the bank's face; the guard
turns swings only. Generic: six `PackMind` hooks (`mirrored`, `guarded`,
`telegraph`, `surface`, `frames_until_free`, `spares`), riding a critter, species
floor signs (`sim::sign`), and `feel_the_floor` no longer holding a body in the
air over a solid hazard with no lift.

**Why** The harness, pass by pass. At 3500, and at 2500, no class finished inside
two minutes (the Champion took 149 s at 2500). A stampede landed hits outside its
drawn lane -- through a cow's slant, past the lane's end, across the band -- until
the lane became the hit test's own answer. Every cow behind the first trampled a
fallen hunter; one does now. A hunter could not land on a cow's back because the
herd pushed airborne bodies out of their boxes too. The bank read as the edge and
charges into it pulled up. A cow held out of a lee could end inside the rock
behind it. The Blood mage poked a stunned bull with a 22-point sweep; she spends
the stun on Black spikes now, while her health holds a third.

**Found** 24 hunts per class: the Champion wins 22 in 109 s, the Elementalist 23
in 89 s, the Bulwark 19 in 191 s, the Reaver 16 in 159 s; the Blood mage 5 and the
Dual mage 1. Zero unanswerable hits and zero hidden commits for every class. One
charge in three goes into a solid for the Champion, two in three for the
Elementalist, and four fifths of the Champion's damage goes in during stuns. The
windows 33–38 / 7–8 / 18–28 / 29–42 % against ~30 / the rest / ~30. Two Champions
win 12 of 12 in 122 s; temper 3, 10 of 12 in 95 s.

**Reverted** Bull health 3500, then 2500. A "leaving" hysteresis in the hunter's
plan, tried while tuning its posts and taken back.

**Verdict** built; long for the Bulwark and the Reaver, and lost by the two mages,
one for a known harness gap and one for a plan that does not use her pools. The
first questions for a person are hornback.md §12's, and whether 2000 is a bull or
a cow with horns.

### 2026-10-01 — The Hornback's crossing: escorting a cart through the migration

**Changed** The defend variant (`--hunt hornback-escort`): a cart (1500, 2 m/s,
escorted within 6 m) on an 80 × 36 m road. The herd walks beside the road 12 m
ahead of the cart and crosses it every 15 s, each wave drawn on the road 5 s ahead
and run as a bellow's stampede that goes into the cart and round every rock; the
bull charges the cart when it is nearer the herd than any hunter and no blow is on
its mind (its strain), 300 and a stun. The plan escorts it off the bull's line,
ahead; leaves it while a drawn lane is within four metres of its front; and walks
across the bull's line while a charge winds up with the cart behind.

**Why** First runs lost the cart to charges: the hunter escorted on the line from
the bull through the cart, and a charge at the hunter ran on into it. Stepping
across the line only after the head dropped was too late, and only inside the
lane missed the windups that had not turned to it yet. Stopping two metres short
of a lane let a knockdown beside the cart roll it in.

**Found** 12 crossings per class: 7 to 11 won (the Champion 11, the Dual mage 11,
the Elementalist 7), 55–68 s; two Champions win 1 of 12 -- a bellow at two escorts
lays its lane over the cart and their way out of it keeps the cart rolling.

**Reverted** The stop post on the far side of the cart when the near one was in a
lane: the hunter was then further from the herd than the cart, and the bull went
for the cart (the Champion 4 of 12, the Bulwark 3). It steps back along the road
now.

**Verdict** built; the two-hunter crossing is a plan question first, and perhaps
a rule's (should a hunter standing in a lane count as escorting?).

### 2026-10-01 — The floor's lift held every falling fighter up; the Sandmaw's undertow retuned

**Changed** `World::feel_the_floor` lifts a fighter only where something lifts
(`u.lift > 0`). The first version compared the lift underfoot -- zero, with no
lift anywhere -- against the fighter's fall, found zero above every fall, and set
the fall to nothing each frame, in every fight with a hazard on the floor: a
falling body came down at one frame's gravity a frame. Found by the Hornback,
whose boulders are hazards (a hook's launch drifted down; nobody could land on a
cow). The Sandmaw's undertow 2.4 m in radius, from 3.

**Why** The Sandmaw's rule that a hop from the undertow's middle clears its edge
on every class held only because of the float. With real falls a hop leaves the
sand at the half-speed walk it took off from, and the Bulwark's carries 2.5 m. Its
"jump from it" knob is a slow capped at one, so 1.6 did nothing; the document
names the radius as the Bulwark's lever.

**Found** Sandmaw, 12 hunts each at 2.4: the Champion 9/12 in 190 s, the Bulwark
12/12 in 215 s, zero unanswerable (its §13 has 19/24 in 202 s and 23/24 in 229
s). Mireback, 12 Champion hunts: 11/12 in 138 s, one unanswerable (its §13: 15/24
in 121 s, one). The Hornback was tuned with the fix throughout.

**Reverted** The sinkhole's jump at 1.2, 1.4 and 1.6: clamped to one, no change.

**Verdict** fixed; the undertow is a fifth narrower, and whether the Bulwark's
hole should be closed this way is still sandmaw.md §12 question 4.

### 2026-10-01 — The Pair: two cats, one of them always behind you, tuned by harness

**Changed** A creature with two bodies: the Pair, in the Den (`--hunt pair`),
with a pair brain in the lore (roles, the swap, the feint, the ambush, the
twin pounce and its crash, the stagger, the bond and the interpose, the howl
and the enrage), sight and a scarred eye, a hunter with a **view**, and report
lines of its own ([creatures/the-pair.md](creatures/the-pair.md) §13).
Against the document's first guesses: health 2 400 a cat (3 600 with two
hunters); the pounce 30 / 14 / 50 for 110 at 1.4 m, the flick at frame 13,
the mark settling at frame 12; the dive leaving at 22 and live 6; the twin
pounce 46 / 6 / 50, leaving at 40; the ambush 120, its lane 2.5 m past you
and laid at the commit; the swat 1.0–2.6 m and planted; the feint licensed by
a mate 0.17 turns round and on its feet. Generic, every one off in
`FightDecl::PLAIN` and both pins and every other creature's reports
byte-identical: `bodies`, `keeps_height`, `pace`, `glance`, `lob_height`,
`Part::sheds`, `Presence::passable`, a lobbed volume's skid, a report that
reads every creature, and `Tally::observe_with`. The report's unanswerable
now needs a connection: a Blood mage's own price was being charged to the
last commit.

**Why** The contract, mostly, and the harness's view made it checkable.
Every pass that found an unanswerable hit found the same thing in a new
place: a marker that was not on the screen for fifteen frames before the hit.
A pounce at 24 frames after a frame-ten flick left a fifteen-frame reaction
no dodge under the arc; a dive or twin pounce live for sixteen frames could
not be cleared by ten invulnerable ones; a circle drawn inside a platform
could not be stood in; a lane that stopped at your feet or swung on during
its tell; a cat attacking a stale sample, so its lane began under a fighter
who had since walked behind it; a swat committed at a sample half a metre
out of date. Then the tuning: at 2 200 health the Champion and the Bulwark
won eleven in twelve in two minutes; at 3 000, one in five. The cats lost
the hunter behind every platform until sight was taken from the crown as
well as the middle, and stood still in a stalemate at a hold distance just
outside every move's range until the pounce's span reached it.

**Found** 24 hunts per class: Champion 16 won in 159 s, Bulwark 12 in 186 s,
Reaver 4, Elementalist 4 in over four minutes, Blood mage 0, Dual mage 0
(as against every creature: the hunter does not play their pools or bars).
Zero unanswerable hits, by both clauses, in all 144, coop and temper 3.
Threatening 78–81 % against 45: the pair is free when either cat is. Both
cats in view three quarters of the fight; the twin pounce two or three times
a hunt, nearly always crashed; feints three or four a hunt and almost never
bitten. Several moves land under one in ten against a hunter that answers
every marker perfectly.

**Reverted** The hunter refusing any punish with the other cat within 5 m of
the one it would hit: it won one hunt in forty-eight; kept as "a free cat
within 3.5 m of where you would stand". Health 3 000 and 2 600, either side
of where it landed. The feint's licence at the mate's angle alone (0.17 turns,
still *free*): feints went from eight to nine in twelve hunts; it was the
mate being in its own windup that withheld them.

**Verdict** built; tier 3 for the four classes the harness plays (three in
eight won). For a person: is the tail flick readable at speed; is the glint a
crutch; is threatening the right measure of a fight where one of two is
always free; and the document's own §12.
### 2026-10-01 — The Broodmother: a clock with legs, tuned by harness

**Changed** A creature: the spider in the Hollows (`--hunt broodmother`), six
sacs on clocks that burst into brood (the Gnawers' gnawer, under her own pack
mind), the leg stab and its flurry, the lunge, the screech that always leads to
the sac slam, the web shot and line with patches and strands, the list, the
clutch, the collapse, the enraged fight; a hunter with three plans and its own
lines ([creatures/broodmother.md](creatures/broodmother.md) §13). Against the
document: a sac 250 at x2 (two Champion hits, from 150 and three); her hide
x0.45, legs x0.7; a pop inside the slam no longer flinches her out of it; no
broodling starts a windup while she lies in the slam; the brood die with her.

**Why** The window was not usable. The hunter waited at the footprint's edge
radially out from its middle, so it stood five to seven metres from the sac it
wanted; it walked straight through the footprint on a chord and dodged out at
the crash; it stuck on a shelf and an abdomen corner for whole windows; it
walked on a steer taken from the walk's direction while looking at the sac,
which walked it sideways. With those taught (the edge straight out from the
flank level with the sac, a tangent round the footprint, a step in on the crash
counted off the tell, a sidestep when a walk does not move it), it reached the
sac and landed two hits a window -- and the first pop flinched her out of the
recovery, which closed the window it was earned in. Three hits never fitted;
two do. Once it popped sacs, the fights it won were short, so the hide went up.
Every hidden bite it took in a window came from a crouch begun off the screen
while the camera was on a sac: no windups while she is down.

**Found** 24 hunts per class, balanced: Champion 7 in 143 s; every other class
0 (the hunter does not play the Elementalist's stone, the Reaver's throw, the
Blood mage's pools or the Dual mage's bars and float). The Champion's three
plans: balanced 7, brood only 1, mother only 0 -- the split is what the fight
is. Threatening 44 %; walk-up 33 %; 30 pops in 113 slam windows. Unanswerable
1-2 in 24 for four classes, every one a broodling's hamstring or dart with its
lane under the hunter for 7-14 frames. Coop 12 of 12 in 66 s.

**Reverted** The slam's recovery at 115 (from 90): no more pops, because the
hunter still arrived late. The brood cap at 6: the Champion won less, not
more. The Elementalist's free pop from the floor: from in front her abdomen is
on the shot's line, so it hit her and not the sac (§7 means it from a stone).
The window's sac chosen by lowest health: the walk to it cost the window; the
nearest, a metre added per hundred of health left, is kept.

**Verdict** built, short of tier 3 in the length of a won fight and of zero
unanswerable hits. For a person: whether the colours read (the sacs are the
brightest things in the cave), and whether the screech reads as a tell or as a
script (§12, 4).

### 2026-10-01 — The Veilstalker: the animal you never see, tuned by harness

**Changed** An unseen creature: the Veilstalker, in the Ashwood
(`--hunt veilstalker`), drawn at the strength `World::shown` gives each part,
with a trail in the snow and the ash, paint where hits land, regions that
mottle for good, smoke that blocks sight, braziers that tip into coals, a
panic in fire, quills stopped by trunks, a mimic that is a decloak with
nothing in it (`World::apparition`), a retreat after two hits, and a view
gate on the glanced look so no decloak happens off a hunter's screen
([creatures/veilstalker.md](creatures/veilstalker.md) §13). Against the
document's first guesses: health 7 000 (11 200 for two), lunge 260, spear
190, rake 140 + 140, pounce 220, quill 70, mottle at 800, a stalk of 90-150
frames at 11 m begun after the hunt's grace. Generic, every one off for
everybody else: `FightDecl::apparition`, `aim::in_view_from`,
`aim::off_look`, `Tally::until_free`, the cooldown range to 900.

**Why** The contract first. Every blind hit the harness found was a stale
glance trusted too far: a decloak just behind a trunk's edge (now a metre
either side, `ViewMargin`), a strike thrown out of a bound that skidded
behind a trunk (now the stopping point is gated too), a camera that swept a
few degrees and swung the eye behind the bark (`ViewSweep`), quills over a
trunk from a decloak half hidden. Then the tuning: a hunter that reads the
floor perfectly is only hit when it is slow, and at the document's numbers
the Champion won ten to twelve in twelve with half his health. The lunge
never landed until the hunter's timing was made a judgement -- off by a
tenth of the frames it judged across -- because the harness dodged a lunge
on the same frame from any distance, which nobody does.

**Found** 24 hunts per class: Champion 6 won in 336 s, Bulwark 8 in 463 s,
Reaver 3, Elementalist 5, Blood mage 0, Dual mage 0 (the harness does not
play their pools or bars): 22 of 144, tier 4, in five and a half to eight
minutes. **Zero blind hits and zero unanswerable** in all 144, coop (12 of
12) and temper 3 (5 of 12). Threatening 44-48 %, poke 7-10, way in 6-8
against twenty, walk up ~40 against thirty. Five Bulwark hunts in 24 ran
out the twenty minutes with nothing thrown: the animal stood against a
trunk on its stalking circle, its way-point inside a stride, facing the
hunter through the bark. It walks round a trunk now, to a point past it
and never inside a stride, and none run out.

**Reverted** Lunge advance 40 and rake reach 80 (`exp1`): no change in what
landed, since the hunter answered the silhouette, not the reach. Health
7 000 with the document's damage: the Champion still won ten in twelve. The
footfall test's walking condition, read too wide: a foot reaching over the
cordwood wall comes down on its top, not on snow -- the test now asks for a
foot over the floor, as its sentence says.

**Verdict** built; tier 4. For a person: does a translucent shimmer read on
a laptop at 9 m/s; does the view gate feel eerie or exploitable (§12 1); is
the way-in window really walk-up; and the Elementalist's fire, which the
harness does not cast.
### 2026-10-01 — The Mantis: a creature that guards, sees late, and remembers, tuned by harness

**Changed** Built the Mantis ([creatures/mantis.md](creatures/mantis.md) §13):
a guard seam every hit site asks (`Monster::take_blow`), eyes on a delay line
15-21 frames late, the coil and lunge, the scythe pair and its held variant, the
counter off a parry, Leap and Dive, flare, pivot, prayer, Ready and a habit ring
written only by blows that met its guard; one-sided guard once a blade breaks;
the Shrine. A duellist plan with three ablations (`MANTIS_PLAN=repeater|jumper|
dodger`) and the habit flag off (`MANTIS_HABIT=off`). Against the document:
health 7,000 (8,400 with two), every scythe's damage x0.83, the guard held at
most 120 frames and rested 40 after, a late-seen move raising the guard past its
parry 35 % of the time, the habit remembering a Champion's weapon rather than
his link.

**Why** The plan found the guard break and the whiff punishes faster than §9
guessed: at the written health it won far too often, and at the written damage a
hunt was lost before the guard was learned. Without a longest hold two Blood
mages kept its guard up for nearly the whole hunt; without the late raise every
string ran into an open body, and with it always on every string was a wall.
Remembered by chain link, a sword opened every time read as three moves, and the
repeater out-earned the duellist.

**Found** Champion solo about one in fifteen over 216 hunts, duo half over 44;
won fights 3-4 minutes solo, 2 duo. The duellist beats every ablation (48 seeds:
5 wins, 5,507 dealt; repeater 0 and 4,593, jumper 0 and 1,914, dodger 0 and
5,207, habit off 0 and 5,359). Ready is right 148 of 366 times against the
repeater and never against the plan. Zero unanswerable hits for every class,
solo and duo -- once the report stopped charging a Dual mage's spell cost to a
counter that cut her partner. The harness caught: the guard's first frame
missed when it went up before frame 60 (a stale clock); the hammer parried at
D=21 by an off-by-one; the lunge staggering at the end of a lane with nothing in
it; the hunter pressing from a poke's length to the creature's middle, held off
by its cocked blade and never swinging into Ready. The Bulwark wins 18 of 24:
his Slam on a whiff is worth twice anybody's.

**Reverted** Health 6,500 and 6,800: no measurable change on 96 seeds against
7,000, inside the seeds' noise. Two-hunter health 9,100-9,800: a third or less;
8,200: two in three.

**Verdict** built. For a person: the Bulwark mirror is the easiest fight rather
than the hardest (§12, 9), the fight length (§12, 7), and whether the notches
read as fair (§12, 1).

### 2026-10-01 — The Galewing: the fight overhead, tuned by harness

**Changed** A flyer: the Galewing, on the Cliffs (`--hunt galewing`), with its
flight in its frame hook, a circle that drifts over its target, one air move
decided per approach, the Stoop, the talon pass and its carry, the Downwash
and its lees, the feather volley, the Screech and the buffet on the floor,
wing bars and poise, the crash, the perch on the tower, and the sky ride with
its wingbeats, roll and swoop ([creatures/galewing.md](creatures/galewing.md)
§13). Falls use the built rule (free to 9 m, 25 a metre). Shared, and
bit-identical where nothing flies: `swing_path` against the surface underfoot,
`top_under` below the feet, `Terrain::floor_below`, `aim::on_screen`, spawning
on the ground under a mark, and the floor markers drawn on the floor rather
than at zero.

**Why** The contract first. Every unseen tell the report found was the
instrument or the hunter, not the bird: a lane drawn on the tower's top because
its start was beside the tower (now on its target's floor); a hunter under a
standing bird craning up at its chest, the floor off the bottom of the screen
(now it fights level); a Blood mage's own price and a fall in old hitstun
counted as hits (now only a fresh stun from a move that does damage); a disc
whose middle was inside a ledge; and floor markers counted hidden behind a
ledge when they are drawn over it. Then the tuning: the Stoop is the fight's
damage, and its landing rate was exactly the hunter's dodge slop -- three
frames either side put it at three in ten and the Champion at one win in
thirty; two late and three early is a sixth.

**Found** 24 hunts per class and plan: Champion 4 (A) and 7 (B) in about
eight minutes, Bulwark 0 and 2, Reaver 0 and 2, the mages 0. Zero
unanswerable and unseen in all of them. Out of reach is two thirds for the
melee classes and six per cent for the Elementalist, against a third.
Threatening four fifths. A rider on its roots toppled it every time it stood
-- a kill in forty seconds -- until a crash was made to wait for the next
flight.

**Reverted** Wind regained at 1.0 a second (from 1.5): ten points off out of
reach, half the Champion's wins gone. A five-second dwell on the floor after
a Stoop: the same trade, with more buffets landed. Plan B boarding the moment
the bird was down: it stopped hitting, and won nothing; it boards at the
gather now.

**Verdict** built; tier 4 for the Champion. For a person: is two thirds out
of reach a waiting room (§12 2); does twenty centimetres under the talons read
as a skill (§12 3); does a level horizon through the roll feel like riding a
bird (§12 4); and the classes past the Champion, which the harness does not
play.

### 2026-10-01 — A swing on a creature's back is level with the back (A4)

**Changed** `aim::swing_path` measures a standing swing's dead zone against
the up of the surface underfoot (`aim::underfoot_up`): the floor's `+y`
everywhere off a creature, the mounted part's own up on one. Built for the
Galewing's banked back ([creatures/galewing.md](creatures/galewing.md) §6,
bestiary A4).

**Found** Bit-identical on the floor; the Ridgeback's scripted hunts that
ride (`crates/hunt/tests/pin.rs`: Champion 0x2545F491 and 7, Bulwark 101)
moved, as bestiary A4 says they would -- the back tilts under a rider through
the shake and the walk, and a swing on it now follows the back. Re-pinned.
The noise-driven `ridgeback_pin.rs` and the Dual mage's hunt are unchanged.

**Verdict** kept; for a person on the Ridgeback's back: does a swing that
follows the back through the shake feel like aiming, or like the animal
moving your sword.

### 2026-10-01 — The Siegeshell: a hill that walks to the wall, tuned by harness for two

**Changed** A creature: the colossus in the Last Valley (`--hunt siegeshell`),
a tripod walk that is the clock, footfall rings on the beat, the stamp and the
drag on a second channel, ankles that break and buckle, the stumble and its
stair, vents on the shell, parasites roosting on it (the Gnawers' gnawer),
the shrug and the shiver, three anchors, the Opening, the Shed, the Plough, the
Siege beam and the wall; a plan for one hunter and for two
([creatures/siegeshell.md](creatures/siegeshell.md) §13). Against the
document: anchors 7000 (from 2400); a buckle cannot stumble it again for 900
frames; crevices refill one every 2400, six at most, four at the start; the
beam waits 1800 between breaches. Aim A3, landed on its own: the Ridgeback's
pins did not move.

**Why** At the document's anchors a pair broke all three in the first half of
the walk, so a won fight was four minutes. At 7000 the pair died first: the
attrition was the parasites (eight at the start and one every twenty seconds),
so fewer of them. Then the fights that reached the wall were over in a minute,
two beams ten seconds apart; with thirty seconds between breaches a fight at
the wall is a fight. The plan braced through the shiver instead of jumping it:
it swung at the anchor during the tell, and a rider in a swing's recovery
cannot leave, so it holds still until the jump.

**Found** Two Champions 8 of 24 in 557 s; one Champion 0 of 24. As a pair, 12
seeds each: Reaver 11 in 260 s, Elementalist 7 in 328 s, Dual mage 1, Bulwark
and Blood mage 0. Windows aboard about a third threatening, on the floor under
a tenth: the ground hunter spends the back half at a broken leg, which throws
nothing. Unanswerable: the parasites' off-screen windups only, about one a
pair's hunt; the creature's own three kinds zero.

**Reverted** Stamp reach 11-12 m and a 60 % stamp chance, so the next leg over
stamps at a hunter buckling a broken one: the floor's threatening share went
from 10 % to 14-17 %, and the pair's wins from 4 in 8 to 2 in 12. Cling radius
4.5 m: drags three times as often and no better a floor. Anchors 7000 with the
parasites as they were: one pair in twelve.

**Verdict** built, a third won as a pair in the band; short of tier 5's solo
one in twenty, of the floor's threatening share, and of zero unanswerable
hits. For a person: the beat as rhythm or chore (§12, 6), 0.8 m/s as walking
(§12, 5), and the Reaver.

### 2026-10-01 — The scripted hunter plays all six classes

**Changed** A class layer for the scripted hunter, `crates/hunt/src/class.rs`
(`hunt::Hands`): a creature's plan still says *what* to do, and the layer
says *how* this class does it, at the places every plan already had -- where
it swings (`hit`), waits (`idle`), walks in on a window (`close_in`), dodges
(`leave`), and could block (`guard`) -- with `finish` running last on every
frame. Wired into all ten plans; buttons learned by pressing, as the sparring
bot learns them; aim through `aim::look_onto`; held to a plan's camera where
it has one. The report gains THE CLASS, and `fight --repeats` a line of it.
`tests/class.rs`; three new pins in `tests/pin.rs` (a Reaver, an Elementalist,
a Blood mage hunt); the Dual mage's pin re-pinned. Documentation:
[bestiary.md](bestiary.md) §8, every creature's §13, `CLAUDE.md` and
[aiming.md](aiming.md) brought up to what `aim.rs` holds (five lines of effect,
not four -- `racing_path` -- and twenty-seven other functions).

**Why** Every creature's report said the same thing: the hunter played the
Champion's fight with every class, so four classes lost almost every hunt and
the report said nothing about them.

**Found** (24 hunts a class a creature; [bestiary.md](bestiary.md) §8 has the
whole table.) The Champion's hunts are bit-identical everywhere; the Bulwark's
moved only where the layer guards for him or answers a guarded blow with Slam
(the Hornback, the Sandmaw, the Broodmother). **The Elementalist's fire pillar decides most
fights**: 24 of 24 against five creatures, 22 against the Veilstalker, because
no creature steps out of one. **The Dual mage** went from 2, 1 and 0 to 20, 14 and
10 against the Gnawers, the Hornback and the Broodmother once both hands were
played. **The Reaver** doubled against the Ridgeback, the Pair, the Veilstalker
and both Galewing plans. **The Blood mage** wins only against the Gnawers and
the Hornback: her kit is thin against something that does not bleed. Several
plans had measured her by her poke slot -- the Bloodletter, seven metres -- and
swung her scythe at the air; the layer measures her by the scythe. The
Mireback's unanswerable counts had moved on main before this (1/0/1/0/1/2
against the 1/1/1/0/0/0 its §13 recorded); four classes take a first one
against the Hornback.

**Reverted** Each of these measured worse and is out: **ascension** for the Dual
mage (the first Mireback hunts that let her climb to both bars full lost seven
hundred health to the wings' drain); **spiking any pool** (a scythe's pool is 22
and the spike costs ninety); the **Grasp** as a routine way in (one arm's worth,
forty or fifty, on a creature, for seventy of her red -- kept for long windows
only); the **shadow sent inside a window** rather than between them (the Reaver
fell from 15 to 8 against the Hornback); the shadow sent **past** the work so
the way home ran through it (no better, and simpler without); a **cover stone**
in front of the Elementalist (it cost her hunts on all four creatures tried);
**half a recovery** of slack for a ranged move's window (the Elementalist won 2
Ridgeback hunts in 24 for 7); **whole commitments** for the Dual mage's
finishers and the Blood mage's spike (14 Hornback wins fell to 7, and 16 to 4);
and a **Bulwark's guard against the Pair** (12 wins to 3: one shield, two cats).

**After main merged** (the Siegeshell, aim A3): the Siegeshell's plan is wired
too, and a pair of Dual mages went from 1 to 9 of 12 against it, a pair of
Reavers from 11 to 12; the Bulwark and the Blood mage win nothing there in any
company. A3 made the top of a creature's part seen from above a place, so an
Elementalist's bolt aimed onto the beached Sandmaw's back from a stone, or off
the Ridgeback's ridge from the saddle, stopped on the hide: her Sandmaw fell
from 20 to 1 and her Ridgeback from 7 to 3. The layer now sends such a shot
past the part's edge to the floor beyond, and a rider's past the mount's
(`Hands::spot`): 11 and 6. Of the rest only the Galewing's Elementalist and
Reaver rows moved, by a hunt or two; every other row is bit-identical.

**Verdict** kept. For a person: is the pillar on a creature that stands in it
the Elementalist's identity or a hole in every creature at once; is the Blood
mage's kit meant to fight creatures at all; is the Dual mage's tempo-bound fight
right against creatures that leave few windows; and the Reaver's Mantis -- her
shadow beside its guard is played and still wins nothing.

### 2026-10-01 — The scripted Bulwark throws his shield

**Changed** The class layer (`hunt::class`, `Hands::throw_in`) gives the
Bulwark his mechanic where a creature plan walks in on a window from range
(`close_in`): five to eleven metres off, on a window long enough for the
whole of it, with the shield in hand and the work on his screen, he throws the
shield at the work, lets it fly six frames, leaps to it (it turns and meets
him) and Slams out of the leap at the work. A dodge the plan asks for in the
middle gives the throw up, and a shield left planted is recalled the next
frame he is free (`shield_home`). He rests 150 to 240 frames before the next.

**Why** It was the one class tool the hunter never used (bestiary §8, "Not
built: the shield thrown"), and the kit's own sentence for it is "throw to
commit, leap to follow".

**What the harness caught** The thrown shield **does not strike a creature**:
`World::advance` tests a flying shield against the other fighter only, and
skips it in a hunt. Three creature documents assume otherwise (the Galewing's
wing on a pass, the Broodmother's sac, the Siegeshell's planted climb). The
simulation was left alone -- this pass changes no sim behaviour -- and the
question is `CLASS-5` in [review.md](review.md). So the throw is his way in,
not a ranged blow. With only the class's ordinary rest it was thrown about
once a second against the Ridgeback (1431 throws in 24 hunts); the longer
rest halved that and changed no row by more than a hunt.

Same seeds, the guard-only build against this one (Bulwark, 24 hunts; the
crossing and the pairs 12): the Ridgeback 0 → 1, the Gnawers 24 → 24, the
Hornback 20 → 19 (170 s → 163 s), the crossing 8 → 7, the Mireback 16 → 18,
the Sandmaw 24 → 22, **the Pair 12 → 21** (186 s → 161 s), the Broodmother
(balanced) 0 → 1 with sac pops 5 in 139 slam windows → 49 in 109, the
Veilstalker 8 → 9, the Mantis 18 → 18 (never called), the Galewing 0 → 0 and
2 → 2, the Siegeshell 0 → 0 alone and as a pair (never called), the Mantis
pair 11 → 11. The guard-only build reproduced bestiary §8's Bulwark rows
exactly, so the before is the table's.

**Re-pinned, deliberately** `crates/hunt/tests/pin.rs`'s Bulwark hunt (seed
101) moves, because the Ridgeback plan's walk-in now throws; the Champion's
two pins and the other four classes' did not move. Two tests hold the new
behaviour: the Bulwark throws, leaps and Slams against the Pair
(`every_class_plays_its_own_kit_against_a_creature`), and his shield never
lies planted two seconds running (`the_bulwarks_shield_comes_home`).

**Reverted** Nothing in the end; the rest between throws was raised from the
class's 24-48 frames to 150-240 (above).

**Verdict** kept. It wins where a gap has to be crossed before a window
closes (the Pair, the Broodmother's sacs) and costs a hunt where a throw cut
short leaves him without his guard (the Hornback, the Sandmaw). For a person:
should a thrown and recalled shield strike a creature (`CLASS-5`), and should
the throw cost frames (`CLASS-6`).

### 2026-10-01 — The thrown shield strikes creatures and critters (`CLASS-5`)

**Changed** A thrown or recalled shield is a blow on a creature and on a
critter, as it has always been on a fighter in versus: thrown, the first body
it meets takes `bulwark::throw_damage` (its weight in it) and the shield
plants there empty; recalled, each body it passes through takes
`shield_damage` once and it comes on home. It goes through the swing's own
path rather than a new one -- the volume is `state::shield_hitbox` (the
stretch it flew this frame, `shield_radius` thick), a creature's part is
`part_under` and `Monster::take_blow`, a critter is `Body::touched_by`, its
pack's `guarded` and `pack::struck` -- and the debug overlay draws that
volume. A flight remembers whom its recall has been through in a new `met`
word on `Shield::Flying`, folded into the hash beside `struck` so a flight
that meets nobody hashes as it did. Versus is untouched.

**Why** Three creature documents assumed it (the Galewing's wing on a pass,
the Broodmother's sac, the Siegeshell's climb), and a projectile that passes
through the thing it is thrown at reads as a bug.

**What the harness caught** A guard handed the shield's own position as the
point the blow came from never guarded it: the Mantis reads a blow from closer
than its body radius as "from under its belly". So the blow comes from where
the shield was thrown or planted (back along its flight by as far as it has
flown, on the floor), the way a sword's comes from the swordsman's feet.
`thrown_shield.rs` holds it: open, the Mantis takes the throw; guarding, it
turns it. Then the fight reports, Bulwark, same seeds, before and after: the
Ridgeback 1 → 1, the Gnawers 24 → 24, the Hornback 19 → 20 (163 s → 154 s),
the crossing 7 → 8 of 12, the Mireback 18 → 18, the Sandmaw 22 → 22, **the
Pair 21 → 23**, the Broodmother (balanced) 1 → 0 (sac pops 49 in 109 slam
windows → 43 in 129), the Veilstalker 9 → 9, the Mantis 18 → 18 and 11 → 11
as a pair, the Galewing 0 → 0 and 2 → 1, the Siegeshell 0 → 0 alone and as a
pair. The leap comes six frames after the throw, two metres out, so the
shield seldom reaches anything outbound; what changed is the shield that
turns to meet him cutting what lies between (the Pair's cats) and, against
the herd, a throw meeting a cow on its way (29 throws, 8 leaps, 21 recalls).
No pin moved: the Ridgeback pins (`ridgeback_pin.rs`, `hunt/tests/pin.rs`)
are bit for bit as they were.

**Reverted** The blow from the shield's own position (above).

**Verdict** kept. For a person: whether a loaded throw should break a guard
on a creature as a loaded Slam does (it does not: it is a blocked hit, as in
versus); whether a critter knocked by a loaded throw should lie down even
when the blow would not have flinched it (it does not); and the hunter, which
still leaps before the shield arrives and so seldom uses it as a ranged blow.

### 2026-10-01 — A bite from off the screen is answered by its marker, or not at all

**Changed** Every pack (`sim::pack`): a windup that began off a fighter's
screen lands on that fighter only if its marker -- the body's own lane, or a
fight's sign for something coming -- has been under them for a reaction
(fifteen frames); otherwise it goes through them (`pack::watch`,
`pack::unanswered`, [critters.md](critters.md) §2). A body that has committed
keeps the fighter it wound up at through the next glance. The screen's half
width is one number, `tuning::SCREEN_HALF_VIEW`, which the fight report now
reads too. In the report, a hidden commit is asked of the fighter the bite
reached rather than of its target, and a move that marks itself spent without
reaching anybody (the scramble) is no hit. The Mireback's own rule, a flop
from fresh tar, now asks for tar that was not on the floor at the commit and
was under them the frame before the crash.

**Why** The contract's one hard number. The Broodmother's brood and the
Siegeshell's parasites dealt one or two unanswerable bites in 24 hunts for
most classes, and the Siegeshell's pairs about one a hunt. Every one was a
hamstring, dart or pile-on whose windup began **behind one of the Hollows'
pillars**, or **below the bottom of the screen of a hunter looking up at a
sac**, with the lane reaching them 3 to 14 frames before the bite. The
Veilstalker and the Pair never wind up off the screen; a pack cannot be held
to that, because the hamstring is *for* your back. So the rule is the
report's own two clauses, kept by the referee rather than the brain: nothing
the pack decides reads the camera, only the exchange asks whether a hit counts.

**What the harness caught** Fixed the brood, and coop still counted three in
the Gnawers' Dual mage pair: a pile-on retargeted at the next glance to the
other hunter (hence "keeps its target"), then bites that reached the hunter
who had seen them counted against the one who had not (hence "asked of the
fighter it reached"), then a scramble up a stone that reached nobody. The
Mireback's flops "from fresh tar" were the crash's own ring of pools -- laid on
the crash frame, or merged into an old pool that grew under the hunter -- and,
in coop, Dual mages floating down into old tar during the windup: tar that was
on the floor to be seen.

**Found** Zero unanswerable, six classes, solo 24 and coop 12, for the
Gnawers, the Hornback, the Mireback, the Broodmother and the Siegeshell. The
Gnawers' and the Hornback's solo numbers did not move a frame (no hit of
theirs was ever caught by the rule); the Broodmother's Champion won 5 of 24
rather than 7 (two hamstrings fewer, on different seeds), the Siegeshell's
pairs as before.

**Verdict** kept. For a person: whether a bite going through you from behind
reads as luck or as the rule it is -- the lane under you is the only warning
you were owed, and you were not under it long enough to have had it.

### 2026-10-01 — The windows are each body's own, and of the frames they are about

**Changed** The fight report's four windows. In a fight of more than one body
each frame is counted once for each body alive, in that body's own band
(`hunt::report`); the old reading -- the bodies free when any is -- is kept as
its own line, *threatening, together*. A creature's tally can leave a frame
out of the windows (`Tally::windowed`): the Galewing leaves out the frames it
is out of the first hunter's reach, as its §9 always said. The Galewing's
gather, lift and flight to the perch count as what is left of the move and
its pause, not as threats. Nothing else measured moved: the Ridgeback, the
Mantis, the Veilstalker, the Hornback, the Gnawers, the Mireback, the
Sandmaw, the Broodmother and the Siegeshell print the same windows to the
frame, re-run on the same seeds.

**Why** Three creatures sat at four fifths or two thirds threatening against
targets of 35 to 45 %, and each was asked whether the measure or the
creature was wrong. **The Pair**: the measure -- the harness won two in
three through openings the min-of-two said were not there; each cat's own
window is 55–58 % threatening, walk-up a quarter, and the second cat's cover
is measured where it is taught (both in view, off-screen hits, *together*).
**The Galewing**: the measure, twice -- a bird out of reach offers no window
either way, and a 45-frame gather on the floor with its wings down is the end
of a walk-up, not a threat; in reach it is 52–66 % threatening, walk-up a
sixth as asked, and the rest is real (passes, and the dwell after a Stoop
with the buffet ready). **The Sandmaw**: neither -- its own §9 measure (the
report's *threatening (perceived)*, 46–49 %) is right, and a standing worm
answers whoever closes with the swallow, the lash or the Sound's knockdown, as
§2 and §5 build it. The target was written for a stand that was only a
window; it now reads ~45–50 %.

**Reverted** The Sandmaw's `surface_max` at 150 and at 100 (from 240):
threatening 50 and 50 % against 49, won 15 and 17 of 24 against 18. A stand
ends at its first standing move or its Sound long before either.

**Verdict** kept. For a person: whether a Pair at a quarter walk-up per cat
feels like a fight with openings, and whether the Sandmaw's stand reads as
the window §4 promises or as the worm's most dangerous moment.

### 2026-10-01 — Every class played: the last unanswerable hits, and the fire pillar

**Changed** Nothing new in the creatures: the merge of the class-playing
hunter (`hunt::class`) brought the Hornback's first unanswerable hits (one in
24 for the Bulwark, the Reaver, the Blood mage and the Dual mage) and the
Mireback's 1/0/2/0/3/0 by class. Re-measured on this branch, both are zero for
every class, solo and in pairs: the bull's were windups begun off the
hunter's screen, which the pack's referee already sends through her; the
Mireback's were every one its old fresh-tar measure (with only that measure
put back, they return: Blood mage 3, Reaver 2, Champion 1). The Gnawers, the
Broodmother and the Siegeshell, every class, solo and coop: zero.

**Found** Asked whether any creature fails its own design against the
Elementalist's fire pillar (she wins 24 of 24 against five): none does. The
pillar lands on a creature her bolts have already flinched; once free, the
Mireback flees the burning tar it lights, as its §5 says, and the Veilstalker
panics as its §4 says (a flinched animal cannot walk out of the base as a
slinking one would, which its §7 names as the lever). The Mantis, the Pair,
the bull and the Gnawers have no rule about fire and stand in it -- the
Mantis 85 % of a pillar's frames, a cat 57 % -- and nothing in their
documents says they should not. Recorded in [bestiary.md](bestiary.md) §8 as
the owner's call: one rule for the cast (a creature that can move does not
stand in fire it has seen), or the pillar's burn on a creature.

**Verdict** kept; nothing changed for the pillar.

### 2026-10-01 — The Galewing's waiting room, measured as one

**Changed** The Galewing's *out of reach* line: a bird the class could touch
from the floor under it, walked to, is in reach (a grounded bird across the
plateau, a low pass ten metres off). Melee classes 49–59 % out of reach, from
55–67; nothing in the creature changed.

**Why** §9's measure is the waiting room. A bird you can walk to is not one.

**Reverted** A 90° line-up arc with a 4-second dwell after a Stoop: the
Champion's out of reach to 43 %, and plan B from 7 wins in 24 to 1 -- the
ride stops being the better wager §9 asks it to be. The dwell alone (52 %,
plan B 1); patience aloft 250 (47 %, plan A 0 of 24); wind at 2.5 a second
and perching at 15 (40 %, plan A 2). A Wing buffet at 28 frames for coop: the
pair still takes 82 buffets in twelve hunts -- they jump on time and fall
out of the jump before the sweep passes, which is the scripted pair's.

**Verdict** kept the measure; the third out of reach stays a person's call
between the waiting room and the ride.

### 2026-10-01 — The Siegeshell alone: one in twenty

**Changed** With one hunter its anchors are 5 900 (`AnchorAlone`), with two
7 000 as before.

**Why** Tier 5 is built for two and one in twenty alone; at 7 000 a lone
hunter won none of 24 for the Champion and 5 of 144 across the classes,
dying to attrition two anchors in.

**Found** Six of 144 alone (Champion 1, Reaver 4, Elementalist 1). Pairs
unchanged to the hunt.

**Reverted** 5 000 (23 of 144, the Champion's wins in four minutes), 5 600
(13), 6 200 (6, the Champion none).

**Verdict** kept. The floor's tenth threatening and the Reaver pair's 12 of
12 are recorded in the creature's §13, not changed.

### 2026-10-01 — The Mireback pauses; the Gnawers and the Broodmother left

**Changed** The Mireback waits 60 frames between moves (from 40) and has
11 000 health (from 10 000, §1's first guess).

**Why** Threatening was 45 % against 35: a toad that decides every two
thirds of a second leaves only a poke between its long tells. The health
pays for the turn it gives back.

**Found** Threatening 35–41 % for every class; the Champion 18 of 24 in
147 s (from 21 in 120); zero unanswerable; two Champions 12 of 12.

**Reverted** 70 frames and 12 000 (the Champion 12 of 24 in 190 s, the
Blood mage none). The Gnawers' length by health -- 260 and 800, 1000 for the
Big One alone, 200 and 650: five to fourteen seconds bought, and the Blood
mage and the Dual mage lost most of their wins each time. Nothing changed
for the Broodmother: her balanced Champion spends no time on the sacs, so
the pops and the length are the plan's.

**Verdict** kept the Mireback; the Gnawers' length and the Broodmother's pops
recorded in their §13.

### 2026-10-01 — The Veilstalker's stalk is in no window

**Changed** The fight report leaves out of the four windows the frames the
Veilstalker prowls unseen -- its stalk running, or its target out of view --
as it leaves out the frames the Galewing is out of reach.

**Why** Its way in was 6–8 % against 20 and its walk-up 40 against 30. The
walk-up was the stalk, not the recoveries §9 gives it to: an animal nobody
can find is not safe to walk up to.

**Found** The Champion 39 / 18 / 15 / 28 %, the Bulwark 36 / 17 / 17 / 30,
the Reaver 38 / 17 / 14 / 31. Wins unchanged.

**Verdict** kept.

### 2026-10-01 — The Pair's second clause, as the cast counts it

**Changed** The Pair's report: a hit whose cat began off the screen is
answerable if its marker was on the victim's screen for fifteen frames *or*
under where they stood for fifteen, asked of the fighter it hurt.

**Why** Every class in pairs showed one unanswerable in twelve for the
Bulwark and the Blood mage: markers under the hunter's feet from the first
frame, on their screen for 14 and 12 -- a camera pitched at a perched cat.
Every other creature's report, and the contract, count a marker under you.

**Found** Zero, six classes, solo and coop. The cats are unchanged.

**Verdict** kept.

### 2026-10-02 — The Elementalist's clicks hit only what she built

**Changed** Standing left click (Bolt) and right click (Cataclysm) no longer
meet bodies: fighters, creatures and critters are off the beam's list
(`bolt::targets`), so no damage and no interrupt. A solid wall now ends the
line, measured by its centre. Separately, every placement -- pillar, Quake,
and Raise itself -- looks through her stones to the floor
(`aim::grounded_path`): no aiming treats a structure as ground.

**Why** From play. With Cinder spray, the pillar, lit stones and three ways to
raise a stone, the beam's job is setting off what she put on the field, and
in a crowd the poke landed on whoever stood between her and the burning stone.
And a pillar cast past a fresh stone came up on its lid. Raise was first left
seeing stones, to keep stacking; reverted the same day, from the person: a
stone under the crosshair moves a placement faster than anyone can react, the
opponent cannot predict it, and spamming stones to spoil aim was a degenerate
strategy. Stacking a stone on a cap is gone; one aimed at the floor under a
stone erupts beneath it and lifts it.

**Found** The Elementalist's Ridgeback hunt re-pinned, in `sim` and in
`hunt`'s scripted hunter; every other class is bit-identical. Lighting a stone with the pillar now means casting it beside the
stone rather than on top. Her auto no longer touches a gnat or a gnawer, which
the critter tests exempt by name.

**Verdict** kept, unplayed.

### 2026-10-04 — the dash jump launches again

**Changed** A jump out of the dash's carry keeps **all** of the dash's flat speed
(`Dash jump, keeps of the dash speed`, 20% → 100%), bled by the dodge's decay for each frame of
the carry already gone, so the first frame goes furthest. New knob `Dash jump, press kept
before arrival` (6 frames): a space press in the dash's last frames is banked and thrown on
arrival. The dash still stops dead on the shadow, as decided 2026-09-23.

**Why** From play: the dash jump "used to launch the reaver a very long way, and now it's
essentially an ordinary jump, and very awkwardly buffered". It is her timing-based mobility,
and the jump-courses work (docs/design/courses.md) wants it. The fifth came in with 379062e on
2026-09-23 because the dash jump cleared the arena; the arena is not what a course is.

**Measured** (`cargo run --release -p sim --bin envelope`): shadow sent 9 m level, jump on the
carry's first frame: 49.5 m past the shadow, 58.5 m from where she stood, 5.1 m high; one
carry frame lands within half a metre of the best. Was 10.6 m past. Tests:
`reaver::a_jump_inside_the_carry_leaves_with_the_dash`,
`a_jump_pressed_just_before_arrival_is_kept_for_it`, `the_dash_jump_launches_her`.

**What else moved** `hunt`'s scripted Reaver hunt diverges from frame 31 (it dash-jumps
further) and is re-pinned; the sim's Ridgeback pin changed only by the new field in the hash.

**Verdict** kept on the user's word. Open: whether it clears a fight arena too readily again,
and whether shadow range should come down so the dash jump carries her mobility (courses.md).

### 2026-10-04 — a send aimed into the drop stays home

**Changed** The Reaver's send, aimed where no body could stand (on the courses, the drop
between islands), scans back toward her along the floor for up to `Send shadow, forgiveness
back` (3 m, new knob) and lands on the first footing, a body's width in from the lip. Nothing
there: the shadow stays with her, the crosshair flashes red for `Send shadow, refusal shown`
(18 frames, new knob), and the send's repeat lockout is refunded.
`aim::standable` and `aim::footing_toward` are new; only the send uses them.

**Why** From play: "The reaver's shadow diving into the abyss isn't right... a small bit of
forgiveness and then feedback if the shadow can't be placed." Auditory feedback is wanted
eventually; the red crosshair is today's minor visual cue.

**Measured** `reaver::a_send_just_past_the_edge_lands_on_the_edge`,
`a_send_far_into_the_drop_finds_nothing`, `a_refused_send_stays_with_her_and_can_be_tried_again`,
`a_send_off_the_edge_from_a_few_metres_back_lands_on_the_hub`, all on the Reach. Off the
courses nothing changes: every other arena's floor is footing. Both pinned hunts are
re-pinned for the new hashed field only; they play identically.

**Verdict** kept on the user's word, unplayed. Open: whether three metres is the right
forgiveness, and whether the refusal reads at a glance.

### 2026-10-04 — the dash jump is pressed before the halt; free on landing; the eye stops jumping

**Changed**
- The dash jump fires only from a press made in the dash's last six frames, on the frame she
  lands, at the dash's whole speed. The ten-frame window after landing is gone (the carry is
  one frame, the arrival's).
- Arriving ends the dodge: she is actionable the frame she lands. A shift held through the dash
  must come up before it dodges again (`Shadow::shift_spent`).
- The eye's ceiling is sloped at hanging solids' edges (`Arena::ceiling_near`, new knob `Eye,
  ceiling slope away from an edge`, 1 m/m), so passing under an island's edge no longer
  jumps the eye or the aim. The drawn camera's arm still pulls in at once (slower put the
  eye inside rock, `presentation::camera_pulls_in_rather_than_sitting_inside_a_platform`)
  but lets go slowly instead of snapping back out.

**Why** From play: "Sometimes it will pause for a few frames before I launch at near full
speed. It needs to be that the jump input is made before the end of dash halt. I also need the
reaver to regain movement control instantly after a shadow dash." And: "I had a few instances
where the camera jumped on me. That shouldn't happen, it can mess someone's aim up." Every
course island hangs, so every island was a ceiling to the eye, switched on and off by a
footprint test.

**Measured** `reaver::the_dash_jump_launches_her`, `a_jump_pressed_after_landing_is_an_ordinary_jump`,
`she_is_free_the_frame_she_lands`, `a_jump_pressed_just_before_arrival_is_kept_for_it`;
`arena::walking_under_an_island_edge_never_jumps_the_eye` (fails on the old footprint test: a
half-metre step in the Spiral). The scripted Reaver hunt is re-pinned (it plays differently
from frame 31); the Ridgeback pin changed only by the hashed field. The envelope tool's
saved routes were regenerated, since its Reaver lines jumped a frame after landing.

**Verdict** kept on the user's word, unplayed. Watch: the dash losing its punishable tail in
versus.

### 2026-10-05 — the Champion's rising attacks: one rule on the floor, one in the air

**Changed** On the floor and in the first four frames of a jump (`Rising attack, still from
the floor`, new knob), space and a weapon in either order is the rising attack from the
floor: a grounded swing up to six frames into its startup turns into it when jump is pressed
(`Jump after a click still rises`, new knob, its lockout refunded), and a click just after the
jump puts him back on the floor he left. In the air, holding space is the rising attack, once
per trip off the ground (a floor one counts); otherwise the aerial.

**Why** From play: "A tiny gap in when jump vs the attack are pressed is the difference
between a short hop into rising attack that goes over head height, a rising attack from
ground (usually intended), or a regular attack into a buffered rising attack from ground...
it seems to sometimes go into the downward attack before the apex." The user's own two
rules.

**Tried and reverted** A three-frame crouch before every Champion jump, so a click during it
rose from the floor. It broke five movement tests that use him as the standard jumper and
changed every jump he makes; the snap back to the floor does the same job inside the move.

**Measured** `effects::jump_a_few_frames_after_the_click_still_rises_from_the_floor`,
`a_click_just_after_the_jump_rises_from_the_floor_it_left`,
`in_the_air_holding_jump_is_the_rising_attack_once`, `a_rising_attack_from_the_floor_is_that_jumps_one`.
Both Champion hunt pins re-pinned: they play differently. The envelope tool's saved routes
regenerated.

**Verdict** kept on the user's word, unplayed. Watch: a full hop held into an aerial is now
the rising attack, which may surprise anyone used to jump-then-aerial.

### 2026-10-08 — the game has a voice, derived; and a fight can be sent

**Changed**
- **Sound** ([sound.md](sound.md)): a `sound` crate beside `look`, and the
  first sound the game has made. A blow's weight is its impact freeze
  (`Move::hitstop`, blended with damage), its edge is the kit's weapon, its
  material is what it struck and its pitch is that thing's size; a telegraph
  is a rising whoosh exactly as long as the startup, a creature's a growl
  pitched by its head height; footfalls and landings are blows on the floor's
  material; the parry is the one chime; stones rumble up and ring when broken;
  fire crackles, blood is wet, air is a gust. Nothing recorded. Played from the
  cue's place in the arena, heard from the camera; a frame is sounded once
  under rollback. Volume on Page Up / Page Down, kept with the settings.
- **Replays** ([replays.md](replays.md)): the fight so far is always being
  recorded as its start and every frame's inputs; `Y`, the Esc menu or
  `--record` save it; `cargo run -p hunt --bin replay` judges it with the
  creature's own report and a table of what the person threw; `--replay`
  plays it back. `World::seats` is new (unhashed): the simulation seats a
  fresh fight itself, so training's Backspace goes on the wire like online's.

**Why** Every kit, creature and course is marked *unplayed*, and nothing a
person did in the game reached the harness; and three creatures were built
around the game having no sound (bestiary §"The game has no sound"). The two
are one week's answer to the same word.

**Measured** Sound: `crates/sound` tests hold the instruments to their physics
(heavier is louder and longer, bigger rings lower, an edge is brighter than a
club, a shield rings longer than flesh, a telegraph is loudest just before its
cut), the cue tests that a swing is a telegraph then a swing, a jump and a
landing sound like the floor, the Ridgeback growls for its startup, a quiet
frame is silent; `cargo run -p sound --example sheet` is 66 sounds and one
picture, which is what the instruments were tuned against. Three of the five
physics tests failed on the first build: modes written as Qs vanished under
the contact (a resonator at constant peak gain passes almost none of a burst
the narrower it is), so modes are written as ring times, their gain is the
inverse of their width, and hard materials carry little of the low thump.
Replays: a browser-saved tape reproduces bit for bit through the harness
(`scripts/web-smoke.sh`); the scripted pins did not move.

**Verdict** kept, **unheard** -- judged by spectrogram and by test, not by
ear. sound.md §7 is the listening list. Watch: whether a flesh thud reads as a
thud or an arcade, and whether the parry chime stands out in a fight.

### 2026-10-08 — Fissure goes where the crosshair is

**Changed** The crack runs from the held stone **toward the crosshair's spot on the
ground** -- the point a grounded cast would land on -- instead of along the yaw of her
look. The length is still the hold's alone. `aim::racing_path` now takes the scene and
asks `grounded_path` for the spot, out to the stone's distance plus the crack's reach.

**Why** From play: the crack seemed to aim by her yaw, not the crosshair. It did. The yaw
from a stone is parallel to the line from her eye, so from a stone raised off to one side
the crack ran past the reticle by the stone's whole offset.

**Measured** `elementalist_v2::the_crack_runs_toward_the_spot_the_crosshair_is_on`: a look a
sixteenth of a turn to the side and down onto the floor; the crack runs at about 44° where
the yaw is 22.5°, and the test fails on the old line. The other crack tests pass
unchanged: looking level, the spot is straight ahead of the stone.

**Verdict** kept on the user's word, unplayed. Watch: the crosshair resting right beside the
stone makes a short line, so a small mouse movement swings the crack a long way.

### 2026-10-08 — stones that are not boxes, and floors that are not flat

**Changed** ([forms.md](forms.md) §"The third pass") The Elementalist's
stones are drawn as rock columns, pulled in by noise and flat on top, inside
the same box the hit test uses. Four arenas -- the low meadow, the Commons,
the Pan, the Ashwood -- have **relief**: a table of hills and hollows per
arena that the simulation's floor is the sum of, a few tens of centimetres
over several metres. Every ground query starts at it; feet follow it
downhill by one new knob (`StepDown`, 8 cm, the one frame of the steepest
slope) rather than falling off it in a stutter; it is drawn at the
simulation's own heights and shaded by height so a hill reads.

**Why** Asked for: forms less boxy, terrain less regular. Relief is the one
piece of the forms work that is not a drawing -- it moves where feet stand,
where the aiming ray meets the floor, where a creature's fence puts it --
which is why it is a table in `sim` with a test that nothing the fight lays on
the floor sits on a slope.

**Measured** `relief_is_gentle_everywhere` (no more than a tenth of a metre
per half metre, nowhere over 0.7 m) and
`relief_keeps_clear_of_what_stands_on_the_floor` (water level, sites and low
solids on the plain, no hollow under any solid, the meadow's boulders flat).
The first draft of the step-down glue ran everywhere at 36 cm and changed the
pair's fight (`the_two_never_land_within_the_gap_except_the_twin_pounce`
failed); gated to arenas with relief, onto the open floor only, every flat
arena is bit for bit as before. Two places in the Veilstalker's fight and one
in the pair's compared the floor against zero -- a creature on a hill would
have read as perched on a trunk -- and now compare against the relief.

**Verdict** kept, **unplayed**: judged from screenshots. Watch: whether a
hill under a fight reads as a hill or as a lighting error, and whether
anyone notices walking downhill at all, which is the point.

### 2026-10-08 — the hands are on the hit line

**Changed** ([animation.md](animation.md) §"The hands are on the hit line, by
construction") Every swing and thrust in the game -- the Champion's eighteen
moves, the Dual mage's and the Blood mage's sweeps -- has its hands put on the
simulation's own hit volume at bake time (`anim::track`), eased on and off
over five frames either side, each frame solved toward the elbow of the frame
before. The recipes still author the body. `cargo run -p anim --bin audit`
draws the volume over the clip and prints how far the hands are off it.

**Why** Asked for: every animation to match its hit boxes and look good; the
sword swing named as rough. The audit put a number on rough: on the sword's
live frames the nearer hand was 24 cm off the volume's axis and the hands'
line was 44° from it, so the drawn blade was being dragged out of the fists
to sit on the hit test.

**Measured** Every Champion move audits at 0 cm off the axis except the three
flat sweeps and the jab, which the arm cannot quite reach (air spear 11 cm,
rush sweep 9, rush slash 7, spear 4). The motion ceiling held: a grip on a fast
arc is drawn in toward the hub so a hand never travels more than 24 cm a
frame, an elbow under a hand on the line gets the hand's ceiling on those
frames, and the drawn blade may stretch to 2.1 m to reach the volume's end
from a choked grip. Three ways of easing the hands onto the line were tried
and two thrown out: blending arm *angles* swung a forearm half a metre
between frames (a solved arm reaches the same place with its channels a turn
apart), and solving each frame afresh flipped the elbow over mid-line; what
stayed is a blend of hand *positions* with the solver told which elbow it had.

**Verdict** kept, **unplayed**: judged on the audit sheets and in two
screenshots. The hands are right; the bodies under them are the next thing,
and the fast arcs (a hundred degrees in three frames) are a question for the
move table as much as for the clips. Watch: whether a choked grip on the
upcut reads as a sword or a wand.


### 2026-10-08 — the valley: a world to climb, where the game starts

**Changed** ([valley.md](valley.md)) The game starts in Hearth now, not the
proving ground. Five reaches climb from its gate to the Saddle, every
creature's arena is a room off them behind its tier's waystone, and the Ring,
through Hearth's north door, is the one place two players can hurt each other.
New knobs in the Oven: **seam hold** 120 frames (two seconds standing in a
way out before it goes without the other player), **vine speed** 2.5 m/s and
**updraft rise** 8 m/s. Nobody dies in a reach: a death stands you back on
your last cairn with your health back, so a fall costs exactly what the fall
rule says and never ends the walk.

**Why** Asked for: a wider world to explore with a friend, with natural
climbing that forces the treacherous movement, end to end in a few minutes.
The plan was [exploration/0006](exploration/0006_valley.md).

**Tried and changed while building** The Mouth's first traverse jump was
4.6 m out and 2 m up, which the Bulwark's plain jump cannot make (5.2 m on
the level, 4.1 m at two metres up): the second terrace was carried out to
2.6 m from the first ledge at a metre and a half up. The test that checks
every required hop first asked whether a body *lands* on the far ledge,
which fails a short high hop that a person makes by starting closer; it asks
whether the jump is high enough with 30 cm to spare and wide enough at that
height now.

**Measured** Every class makes every hop nobody can go round
(`tests/valley.rs`). Two fighters walking out of Hearth's gate together
arrive in the Mouth together, and the replay's report says so.

**Verdict** kept, **unplayed**: walked by tests, judged from the plan sheet
and screenshots. Watch: whether the two-second hold is long enough not to
fire by brushing a seam and short enough not to be a wait; whether the
climbs, all sized to the Bulwark's jump, are treacherous for anyone else;
and how long a pair who does not know it takes, end to end (the target is
five minutes).

### 2026-10-08 — the sword's wind-up turns thirty degrees again

**Changed** The sword cut's wound-up pose is back to the 30° hip turn it had
before the sword body pass; the drive, cut and follow-through keep their
bigger turns.

**Why** At 40° the hands, which the hand track puts on the hit line, could
only be reached with the arm wrapped over the shoulder: the solver's answer
was a shoulder at 175°, 136° and 107° and an elbow at 150°. The fade from a
guard into that wind-up swung a hand 0.58 m in one frame, over the 0.45 m
the presentation test allows for anything drawn. 36° did the same; 30° solves
to an ordinary arm and moves the hand 0.29 m a frame at most. The test had
been failing since the sword pass, and the sword pass shipped without the
view tests being run, which is how it got through.

Also from the same pass: the test that the drawn weapon goes the way the hit
volume does read every move right hand forward. The hand track holds a cut
from the left left hand forward, so it read the Backcut backwards. It now
measures the blade the game draws (`view::arms::champion_arms`), from the
hands to the volume's far end.

**Verdict** kept, **unplayed**.

### 2026-10-08 — footsteps that are not pans

**Changed** Footfalls, landings, a jump leaving the floor and a creature
going down are a new sound, a step, instead of a blow on the floor
([sound.md](sound.md) §7). A walk's peak fell from about 0.55 to about 0.27.

**Why** Heard by the owner: "walking sounds like pans clattering", and
landing too. The valley made it constant: Hearth is paved in stone and the
reaches are rock, and both were struck as if a floor were a plate hung in
the air, ringing at 330 to 1300 Hz for a fifth of a second.

**Verdict** kept, **unheard** since: judged on the sheet's spectrograms
(no line of tone under any step but wood's short knock) and by
`the_ground_does_not_ring`. Listen to `target/sound-sheet/04-*` and
`05-*` first.

### 2026-10-09 — the valley is one map: walk, do not be sent

**Changed** The valley's places were rooms joined by seams: stand in one
together, or hold it alone for two seconds (`seam_hold`), and the world was
rebuilt in the next place. Now they are laid out on one map
([atlas.md](atlas.md)) and you walk: through the town's gate onto the Mouth,
up the reaches, into a room's notch, and the creature notices you. A room's
hunt starts when anybody walks in and ends, unwon, when nobody on their feet
is left in it. A dark waystone's doorway is a wall. The pair may be apart.
Rooms have six metres of ground and a cliff round their low walls. The Bank's
den moved to a notch in the north wall; the Shrine is over a bridge from the
second spire's top; the Long Valley is reached from Hearth's west gate only.

**Why** The ask: the whole valley, its fights and Hearth as one contiguous
map, built to grow to millions of boxes and to stay right over rollback.

**Verdict** Pending play. Every doorway is walked by `tests/valley.rs` and a
crossing is clean under SyncTest; nobody has felt a hunt start by walking in
rather than arriving on the marks, or judged how the rooms' aprons read.

### 2026-10-09 — the valley is land: a road, foothills, mountains

**Changed** The valley's reaches were rooms of boxes laid end to end:
vertical cliff walls, full-width shelves, right angles everywhere. Now the
ground between places is a height function ([atlas.md](atlas.md) §The land):
a road winding along a valley floor fifty metres wide in the meadows, walkable
foothills off its edges, mountains past them; a river, a tarn; woods of
broadleaf and pine; boulders; rooms in clearings off side paths. Ground
steeper than 0.85 (`terrain_steepest`) is a wall you slide down at 8 m/s
(`terrain_slide`). The climbs left the road and became crags beside it:
ledges 2.2 m apart up one face, a vine down another, a cairn on top.

**Why** Asked for: "it's vertical walls and right angles. Go make it feel
more like a Guild Wars or FF map."

**Verdict** Pending play. Judged on headless screenshots of the Mouth, the
Bank, the Shelves, the Pinewood and the Saddle; every road and room walked by
`tests/valley.rs`. The road needs no jump anywhere now, which drops the
valley's "climb with a friend" thesis to the crags, by choice: whether the
road should keep a hop or two of its own is the first thing to feel.

### 2026-10-09 — the Elementalist on three clicks
**Changed** Her core moved on to the three clicks, from the first playtest (the Champion held
together because his three clicks *are* the class). Left is earth (Raise, Fissure held,
Landfall in the air), middle is fire (the pillar, the Strike held, a new **Fire carpet** in the
air), right is wind (a new **Air ball** on the floor, the Gale in the air). `Q` is the Bolt
(Air bolt off the floor) and `E` is Cataclysm in both rows: the weak and strong push. Space
with a click is a takeoff, on the Champion's window: the new **earth jump**, the new **Fire
fountain**, and the **Updraft** (off `F`, mobility 20 → 100 so its startup keeps her run, and
from the air once a trip). An Updraft that shares space with her own fire is a **Thermal**
(lift 22 m/s against the Updraft's 14, and 12 m/s along a carpet, which it uses up). Cinder
spray kept `F`. Every number on the four new moves is a first guess. See
[kits/elementalist.md](kits/elementalist.md) §"On three clicks" and
[exploration/0008](exploration/0008_elementalist_on_three_clicks.md).
**Tried and changed while building**
- *The earth jump's stone as "slightly slower than her"* (0.85 of her rise, 0.92 of her run):
  measured, the stone rides about 20 cm under her feet the whole way up, so she always lands
  on it — and a held strafe adds only about 1 m/s (air control is Quake's), so strafing never
  missed it; an airdodge wipes her rise and the stone catches her at once. Not a choice. Now:
  the stone keeps 0.4 of her run, and **holding forward in the air keeps it under her**; let
  go or strafe and it drops behind. Stood on, an aloft stone stops travelling, or it slid out
  from under her in a few frames. She lands on it about 27 frames in, at about 3.9 m.
- The earth jump's recovery 6 → 14: at 11 frames all told it was the cheapest move in her kit,
  which made the Air ball's lockout longer than the cheapest alternative (`feel.rs`).
- The Fire carpet's burn moved from the move row (8) to its own knob (`Fire carpet, burn per
  tick`), as the pillar's and the cloud's are: in the row it counted as her softest hit.
- The Air ball's speed follows the size it is *now*, so it slows as it shrinks; with the
  shipped numbers a tapped ball rolls about 5 m and a full one about 37.
- The Ridgeback pin (`tests/ridgeback_pin.rs`) re-pinned for the Elementalist: the same random
  presses throw different moves; so is her scripted Ridgeback hunt (`hunt/tests/pin.rs`),
  whose class layer now presses her Bolt through the button it learns. Her envelope fixtures
  re-recorded for the same reason
  (`envelope -- search --fixtures --class Elementalist`, a new flag). **What the search found
  moved a lot**: with the *shared* blocks alone (the jump, the airdodge, the air clicks, the
  strafe) her best gap across the lab's lanes roughly doubled or tripled -- lane 6 from 10.5 m
  to 41.8 m, lanes 9 and 10 from no landing to 30.2 and 20.6 m -- because the earth jump (onto
  its stone, and off it) and the Updraft are now clicks with space. With the whole kit some
  lanes rose (lane 13 from 41.0 to 55.1 m) and some fell (lane 3 from 45.7 to 28.3 m, lane 8
  from 50.4 to 31.3 m); a search is a lower bound, and the falls may be routes this run did
  not find again rather than reach that is gone. **Her reach on foot is the thing to watch in
  play** (the courses rule: reach paid in execution).
**Verdict** — unplayed. Known from the start: the carpet is hard to use at speed, and from her
own seat it is edge-on and reads as one ball of fire.

### 2026-10-09 — the Blood mage on three clicks
**Changed** Her core moved on to the three clicks, the same treatment as the Elementalist's:
left is *my blood* (a new **Blood nova** held on the floor, the Haemorrhage in the air), middle
is *your blood* (the Grasp held, a new **Nail** in the air), right is the scythe (the Reaping
sweep, a new **Hook** in the air). Space with a click is a takeoff in the shared window: the
new **Blood jet** (held), **Marionette** and **Harvest**. `Q` is the Bloodletter, `E` the
Black spike. Decided with the person combos-first: six combos, then the pieces
([exploration/0009](exploration/0009_blood_mage_on_three_clicks.md)). Three rules changed with
it: **her own pools never heal her**, **a hit on somebody in the air spills under them**, and
**creatures bleed** (the Haemorrhage's bleed ticks on a creature; `CLASS-2`). The nova and the
jet are paid in red health **as she holds**, one point every 6 frames — the first costs in the
game paid over a hold rather than on the press. Every number on the six new moves is a first
guess. See [kits/blood-mage.md](kits/blood-mage.md) §"On three clicks".
**Tried and changed while building**
- *Marionette* at launch 14 / self-lift 12 lifted the victim about 2 m and left her below them,
  too low for the Nail to meet and too short a hang for the Hook: the Hanging did not connect.
  Now launch 22, self-lift 20, hitstun 40, recovery 10, and `tests/blood_mage_clicks.rs` runs
  the Hanging end to end (lift, hook, nail, pin, pool below).
- *Harvest* at hitstun 16 was −17 on hit (a jump of 18 active and 16 recovery frames); now 36,
  so landing it keeps the initiative (`feel.rs`).
- *The Blood jet's wake* hurt fighters only; it now reaches a creature at either end of the line
  and any critter on it (`critters.rs`: a move that touches a fighter touches a gnat).
- *Harvest passes over a 0.6 m gnat* at 1–2 m: she is in the air before the blade comes round.
  Kept, and recorded as a known exception beside the Guillotine
  ([critters.md](critters.md) §7) — a person's call.
- *The pins.* Her Ridgeback pin (`tests/ridgeback_pin.rs`) and scripted hunt
  (`hunt/tests/pin.rs`, whose class layer now asks for her scythe and Grasp by button) re-pinned.
  The Elementalist's both moved again too: `state_checksum` had been leaving her takeoff window
  and held earth click out, and they went in with the Blood mage's new fields. A first attempt
  hashed the held left button for **every** class and moved every pin; it is hashed for hers
  alone. No other class's pin moved.
- *Her envelope fixtures* re-recorded (`envelope -- search --fixtures --class Blood_mage`).
  Mixed: lane 5 rose from 5.3 m to 20.8 m and lane 3 from 4.7 to 14.1 (the Blood jet, the
  Hook), lane 0 fell from 20.9 to 8.0 and lane 2 from 13.1 to 8.8. A search is a lower bound,
  so the falls may be routes this run did not find again.
**Verdict** — unplayed. Known from the start: a pinned body and the jet's wake are not drawn.
The Bloodletter is in no combo and is the candidate to cut.

### 2026-10-09 — the Elementalist after the second playtest
**Changed**, from three replays the person sent, played back frame by frame on the build they
were recorded on:
- **On a stone is on it.** Standing on a stone that was still moving (the earth jump's stone
  coming to its stop) she kept the speed it had carried her at and drifted clear of its top —
  `grounded` flickered 1, 0, 1 — so a left click there was Landfall and slammed her down. A body
  that was standing on a stone and is not leaving it faster than half a jump is now put back on
  its top at its speed (`stones::resolve_body`).
- **A takeoff a frame after leaving a stone leaves from the stone.** Space then left click a
  frame apart, standing on a stone, put her back on the arena's floor *under* the stone (1.8 m
  down, and pushed out of its side) and the earth jump came out of the ground. The window now
  remembers the height of what her feet were last on (`Rise::floor`).
- **The person's find, explained and kept**: look straight down, left click (Raise puts a stone
  exactly under her feet), then space and left click a frame later — an earth jump off a stone,
  so the stone shatters and she gets the ×1.35 jump (22.95 m/s up in the replay against 17.00),
  and it keeps all her run where the plain earth jump costs some. Pinned by
  `the_stone_under_her_feet_and_off_it_at_once_is_the_big_running_jump`.
- **`Q` is the Bolt in the air too.** The Air bolt is unbound — a candidate to cut, or to find
  another button for.
- **Her stones stay at her level when she did not point down** (`aim::grounded_kept`,
  `kept_up`, `kept_along`, and Landfall's `planted_ahead`): `Placed, at most below her` = 2 m.
  Hers only; the Reaver's send keeps its refusal past an edge (2026-10-04).
- **The Air ball** sinks off an edge at 2.5 m/s instead of dropping, still carrying; is steered
  by the sideways share of her walk inside it (×1); and is knocked off a wall or a stone keeping
  0.7 of its size instead of stopping.
**Tried and changed while building**
- *Keeping her stones up for every grounded cast*, in `aim::grounded_path` itself: it turned the
  Reaver's refused send past an island's edge into a send to the lip, undoing a decision from
  play. Now a separate `aim::grounded_kept` for the Elementalist's placements only.
- *The scan back to her level, asked from the floor below*: from the pit's floor an island over
  it is a ceiling, so the scan never found the island. It asks from her own height.
- *The Air ball snapping down any step within half its size*: past a 1.5 m dais it fell most of
  a metre in a frame. It now rolls on a floor only as far down as a slope as steep as one frame
  of its roll, and sinks past that.
- The Ridgeback pins (`tests/ridgeback_pin.rs`, `hunt/tests/pin.rs`) re-pinned for both classes
  that keep `Rise` (the Elementalist and the Blood mage: `Rise::floor` is new hashed state, and
  the stone carry changes her runs); her envelope fixtures re-recorded. Mixed, as a search
  is: some lanes rose (lane 11 from 6.9 to 30.0 m, lane 0 from 6.5 to 17.3), some fell (lane 15
  from 24.0 to 9.4, lane 5 from 20.4 to 10.0) -- a lower bound, so a fall may be a route this
  run did not find again.
**Verdict** — unplayed. To check in play: whether 2 m is the right drop on the valley's sloping
land (a Raise at full range downhill now comes back toward her), and whether the steer is
enough to be felt.

### 2026-10-09 — a fight's edge is land; the town is a town

**Changed** Every fight's edge-of-the-world boxes (the Commons' hedge, the
meadow's and the crossing's thickets, the Long Valley's cliffs) are gone, and
every fight has a **rim** ([arenas.md](arenas.md) §1a): a bank of land too
steep to climb rising straight off the outside of its walls, its foot at the
wall's top, wooded past its crest. Inside the rim nothing moved. The low
walls that a fight puts its back to stay. **A low wall can no longer be hopped
out of**: past it is the bank, and the bank slides you back. The proving
ground's rim is forty metres out, round a meadow. Hearth was rebuilt as a
market town with buildings, props and trees as tables (`sim::arena::hearth`),
the collision made from them. Everything is drawn as what it is
([forms.md](forms.md), the fifth pass).

**Why** Asked for: "fix the town, all the fights, and every jump map in the
same style as the valley, directionally something more like you'd find in
guild wars 2 ... Not just the walls, but the terrain, buildings, and objects
too."

**Verdict** Pending play. Every pinned fight, report and pin passes
unchanged, and `tests/rim.rs` holds that nobody walks or jumps out. Two
things to feel: whether anybody misses hopping a low wall to reset a fight,
and whether a bank behind a wall changes where a ranged class likes to stand
(a level aim along a wall now meets the bank behind it rather than the sky --
the reason the proving ground's rim moved out).

### 2026-10-09 — the Dual mage, every move a spell
**Changed** Her whole kit, from the person's brief: left dark and right light, every move a
spell, `Q` and `E` the dark and light majors, a middle click worth having, and the autos'
pull and push gone. Designed combos first
([exploration/0010](exploration/0010_dual_mage_spells.md)): a **hex** on what she hits —
Umbra from dark, Radiance from light — that the other force sets off (**Shatter**: damage and a
stagger; **Wither**: damage drained back to her and a slow), so alternating hands is the combo
and the climb at once. Left is the hex (Shade bolt, Reel, Nightfall), right the strike (Sunray,
Flare, Dawn), middle twilight (Binary, Phase, Equinox) — powered by her lower bar and goading
both. `Q` Abyss, a well that drags, drains and hexes; `E` Judgement, which now shatters the
Abyss's hexes. Every move now has its own force (`dual::steer`); the carried-force rule and the
two-form Lance are gone. The two bars are unchanged. Every number on the eleven moves and the
reactions is a first guess. See [kits/dual-mage.md](kits/dual-mage.md) §"Every move a spell".
**Tried and changed while building**
- *The Sunray stopped at the skin* of the body it met and missed it (the hit test measures to
  the spine): it now reaches a body's width into what it met.
- *The Flare never found the floor*: `aim::first_along` counts walls and bodies, not open
  ground. `aim::floor_along` asks the floor; and the aerial hang was bleeding the kick away, so
  a Flare that kicks ends the hang.
- *Dawn* at launch 16 lifted a Bulwark under a metre from empty bars; now 26.
- *The Abyss* reused the Sweep's clip at 16/2/22 frames and the baked motion jumped; now
  14/8/18. *Binary* at 40% mobility left her faster than guarding (now 25%); *Phase*'s repeat
  lockout 80% and *Equinox*'s recovery 12, for `feel.rs`'s lockout rule.
- *The hunting bot climbed her to the wings in the air*: off the floor her clicks throw Reel
  and Flare, which goad by a cast's push, and the class layer weighed them as autos. It weighs
  what is thrown now. Its "turned a hand" count is no longer a sign of anything — the plans
  already throw the low side's auto and every spell has its own force — so `hunt/tests/class.rs`
  asks for goads and majors instead.
- *Retuned against the class benchmarks* (`tests/dual_mage.rs`, b1 and b2): alternating on a
  dummy dealt 3.4 health bars in half a round (target 1 to 2.25), so the Shade bolt 22 → 14, the
  Sunray 24 → 16, Shatter 40 → 26, Wither 30 → 20, Reel 20 → 14. One-sided spam with the Abyss
  cost her nothing, because the well's drain healed back the burn: Abyss tick 12 → 10, drain
  40% → 15% (10% rounds to nothing on an 8-point tick), and it lasts 1 s rather than 1.5 s.
- *Effect hits never counted as landed while she was ascended*, so the wings' refund and the
  shorter stagger were dead for nearly the whole kit: every spell that lands now counts.
- Her envelope fixtures re-recorded. Some lanes fell a long way (lane 0 from 10.7 m to 1.9 m,
  lane 1 from 19.1 to 4.4) and some rose (lane 4 from 7.7 to 13.5, lane 7 from 6.5 to 13.6): the
  old autos' eighteen-frame hangs were a movement tool, and Reel and Flare hang 12 and 10. A
  search is a lower bound; **her reach in the air is the thing to watch in play.**
- The Dual mage's pins (`tests/ridgeback_pin.rs`, `hunt/tests/pin.rs`) re-pinned; the hex is
  hashed only while one is on a body, so no other class's pin moved.
**Verdict** — unplayed. Known from the start: her new moves play the six clips she had; clips
of their own are the next step. Open: DUAL-1 to DUAL-4 in 0010.

### 2026-10-09 — the Shadow Reaver on three clicks
**Changed** Her bindings, onto the grid every class has been moving to, from the person's
brief ("do the same"). Designed combos first
([exploration/0011](exploration/0011_shadow_reaver_on_three_clicks.md)): her loop is **send,
mark, cross, cash**, and each new move is a new piece in it. Left is the blade (Slash, **Kite
cut** in the air, **Moonsault** off the floor), middle the execution (**Executioner**, moved
from `E`; **Guillotine drop**; **Gallows**), right the shadow (send / recall; **Swap** in the
air with the shadow waiting; **Hang the shadow** off the floor). `Q` is still the lotus. `E` is
**Deadly mistake** at last — the counter stance her kit has listed without a button since
2026-09-09: struck in it by a fighter, she is behind them and the shadow is left where she stood.
A Kite cut that cashes a tally gives her airdodge back, which is the dash pointed at the shadow.
A shadow hung in the air waits `Hang the shadow, waits for` and then sinks to the floor under
it; one put on the floor never sinks (`Shadow::rest` is `Fx::MAX` there). Every number on the
seven new moves and the eight knobs is a first guess.
**Tried and changed while building**
- *The Kite cut as an upright arc* (reach 1.6, radius 0.5) passed over a knee-high gnat at 3 m
  where it caught a fighter (`critters.rs`), and no longer reached the Broodmother's fore sacs
  from the top of a hop, which the Slash did (`broodmother.rs`): it is the Slash's own volume
  thrown in the air now, and its own thing is the refuel.
- *Gallows* at reach 1.9 / radius 0.7 had the same gnat gap at 3 m, and at knockback 10 moved a
  body 1.45 m for 150 damage (`feel.rs` asks a heavy hit for 1.5): Executioner's 1.7 / 1.1 / 20.
  It drops straight down rather than forward and down as first written: she steers it with air
  control, as Landfall is steered.
- *The Guillotine drop's dive came late*: the dive starts on its first active frame, and eight
  frames of wind-up in the air were most of a short hop. Startup 5.
- *A swap's shadow sank the frame after it was left*: a swapped shadow waits as a hung one does.
- *The shadow's copy* is thrown for every swing with damage; the swap and the stance are swings
  with none and are not copied.
- The Reaver's pins (`tests/ridgeback_pin.rs`, `hunt/tests/pin.rs`) re-pinned; the hang and
  the rest are hashed only when used, so no other class's pin moved. Her envelope fixtures
  re-recorded, and her reach **grew**: lane 0 from 46.8 m to 62.7 m shared (86.2 m with the
  whole kit), most lanes by a third or more. The Hang the shadow and the dash to it is a
  vertical crossing she did not have, and the Kite cut's refuel is a second dash in one
  airtime. A search is a lower bound; **her reach is the thing to watch in play**
  (REAVER-1).
**Verdict** — unplayed. Her new moves play the four clips she had. Open: REAVER-1 to REAVER-4
in 0011.

### 2026-10-10 — the Bulwark on three clicks
**Changed** His bindings, onto the grid, from the person's brief ("do the same"), and with him
no class is on the shared grammar any more (`state::clicked_move` has no fallback arm). Designed
combos first ([exploration/0012](exploration/0012_bulwark_on_three_clicks.md)), and following
0007 §7's recommendations: his air game is about **being thrown**, the shield a springboard, a
sail and a battery. Left is the strike (Bash, **Rebound** in the air, **Battering ram** off the
floor), middle the weight (Slam on the floor and in the air, **Unload** off it), right the guard
(Guard, **Sail** — the guard held in the air caps his fall — and the **Shield step**). Unload
spends the weight on height; the Shield step plants the shield, weight and all, and springs him
off it. `Q` and `E` are as built. Every number on the four new moves and ten knobs is a first
guess.
**Tried and changed while building**
- *Rebound asked only the line* the Flare asks, and a body standing a little below his chest
  was under it: the blow landed and he did not bounce. A Rebound that lands on a body bounces
  now, blocked or not; walls, stones, his planted shield and the floor are still the line's.
- *The Battering ram* lifted him and let go, and his gravity (about 50 m/s²) put him back on
  the floor in seven frames, a metre on: it holds its line through its active frames now, as a
  dash does. Its active 14 and 11 m/s; hitstun 30 so a hit is not minus (`feel.rs`).
- *The Shield step* planted the shield a step ahead and he sprang straight into its side: it
  is planted where he stands, he leaves from its top, and its recovery is 8 so `E` can call it
  home while he is still in the air (the mechanic only answers a free body).
- *Unload* at 4 + 11 m/s from a full shield was 2.1 m against a 0.1 m stomp empty; the full
  share is 22. Lifts were first written for a lighter gravity than his: the Shield step 12 + 6,
  Rebound's lift 10.
- `combat.rs`'s three aerial tests jumped and clicked on the next frame, which is a takeoff on
  every class now: they wait out the window. Rebound is his fast air button for the air shove.
- The Bulwark's pins re-pinned.
**Verdict** — unplayed. His new moves play his three clips. Open: BULWARK-1 to BULWARK-4 in
0012.

### 2026-10-10 — the Elementalist's carpet cancel and a bigger Updraft off the floor
**Changed**, from play:
- **The Fire carpet's recovery can be cut short** into any move she asks for in a window: from
  `Fire carpet, cancel opens into recovery` (0) frames into its 16 frames of recovery, for
  `Fire carpet, cancel open for` (6). Asked for later, the move waits for the rest as before.
  Only into a move that would come out, so a second carpet (locked out) cannot spend it
  (`state::cancel_the_carpet`). Why: the carpet is laid to be used — an Updraft into it is a
  Thermal — but its hang takes most of her rise, and by the end of the recovery she was always
  falling. Space can't be held to stretch the rise before laying it low, either, because space
  with a click is a takeoff. In a measured trip (jump, carpet twelve frames up, then space and
  right click) the Updraft now starts 17 frames sooner and 2.4 m higher.
- **The Updraft from the floor is worth more than a jump.** It used to share the air Updraft's
  14 m/s and reached 2.6 m against a held jump's 5.0 m. From the floor it is now
  `Updraft from the floor, lift` (21.5 m/s, 6.3 m) plus `Updraft from the floor, push along her
  run` (3 m/s, along the walk she is holding; nothing when she holds none, so straight up stays
  straight up). Why: a takeoff spends the trip's, so the Updraft from the floor gives up the jump
  attack she would otherwise have in the air, which costs her far more than pressing space. From
  the air the Updraft is unchanged (its `self_lift`, 14).
Her Ridgeback pin re-pinned and her envelope fixtures re-recorded. Mostly further (lane 3
shared 20.7 → 49.7 m, lane 9 shared 23.5 → 39.5 m); some lanes fell (lane 4 shared 37.8 → 26.4,
lane 7 full 38.6 → 26.4) — a search is a lower bound, so a fall may be a route this run did not
find again.
**Verdict** — unplayed. To check in play: whether six frames is the window wanted ("medium to
tight"), and whether it should open on the carpet's first frame of recovery or a beat later; and
whether 3 m/s is the "slight" push meant.

### 2026-10-10 — the Waterfall: a jump climb on the main road
**Changed** The owner asked for "a tall waterfall jump section on the main
path of the valley and as a standalone jump map", then for "irregular basalt
large hexagons as the terrain theme". Built as one table
(`sim::arena::waterfall`): a basalt cliff 22 m tall at the head of the
Pinewood, where the road now ends at a pool and goes on from the cliff's top,
and the same cliff as the course `--arena waterfall`. New knob
`Waterfall, pushes down at` (Valley), **9 m/s**: a body in the air in the
falling water has its rise capped to that, falling, and its held jump spent.
Every hop is inside the Bulwark's plain running jump; rises are 2.0-2.2 m at
gaps of 2.4-3.0 m on the faces, and 3.5 m level behind the falls.
**Why** The valley's road was walked end to end and the challenge was all off
it, on the crags. The Waterfall puts one stretch of skill on the route
itself without locking anybody out: the Bulwark sets the gaps, the height and
the water set the stakes. The push is so the curtain is not a way up and a
leap behind it that drifts out costs height.
**Tried and reverted** The first version was 26 m, the road dropping 4 m into
a gorge before the pool. The land holds a trodden way's floor up in a disc as
wide as the way round each of its points (`land::Land::sample`'s fill), so a
road that goes *down* keeps the higher point's floor over the start of the
descent and leaves a 1:1 bank across it -- a wall on the way back. Kept the
pool at the road's height and the cliff at 22 m instead.
**Verdict** Unplayed. Questions for a player: is 3.5 m behind the falls too
easy for everyone but the Bulwark, is 9 m/s of push readable, and is the
Bulwark's run of 2.0 m rises at 3 m tight enough to feel like a test and not
a wall.

### 2026-10-10 — the Shadow Reaver, second pass: dashing blades
**Changed** From the owner, after playing the first three-clicks build: "the shadow reaver
feels awkward right now. I want this class to capture a feeling more like MapleStory's Dual
Blade where you're dashing around with spinning blades, sending the shadow out for high
impact, and then closing gaps with strong finishers." Built as
[0013](exploration/0013_shadow_reaver_dual_blades.md): left is finishers (Reave, Plunge,
Gallows), middle neutral blades (Blade ring, Blade spin, Tumble), right the shadow (send,
Whirl, Shadow arc); `E` Executioner; Deadly mistake, Slash, the Kite cut, the Guillotine drop,
the Swap, the Moonsault and Hang the shadow retired. And two mid-build asks: the send pressed
again **moves** the shadow rather than recalling it, and goes **only where she could walk**
(`aim::walk_toward`, replacing the 2026-10-04 forgiveness and its knob).
Numbers, all first guesses: Reave 6/3/14, 70, a 2.5 m step, the sweet spot ×1.5 within 0.6 m
of the disc's middle; Plunge 4/4/18, 130, dive 26 m/s and 4 m/s forward, ring 3.5 m for 20;
Gallows 6/4/32, 170, −19 on block; Blade ring 5/4/14, 55, radius 2.2 m; Blade spin 2/4/9, 30,
radius 3 m, both ±0.5 m thick; Tumble 3/4/12, three blades of 28 fanned 0.04 turns, lift
13 m/s; Whirl reach 4 m, 18 a cut every 12 frames for 70; Shadow arc 5 m ahead and 3.5 m up,
55, hangs 60 frames; dash jump +4 m/s and a 24-frame flip.
**Found in the build**
- The Reave's step at a dash's speed kept its follow-through like every other step: it slid
  her past the sweet spot and, off a platform's edge, launched her at ~20 m/s. It now stops
  where it strikes.
- The Shadow arc thrown on a straight-line ease went up so fast its slash missed every
  standing body; it now goes out first and up after (vertical on the square of progress).
- Three `feel.rs` properties caught first-guess numbers: the Plunge's knockback 8 → 12 (a heavy
  hit has to move somebody 1.5 m), Gallows' hitstun 32 → 36 and the Blade ring's 16 → 18 (a
  landed hit may not leave her behind).
- Seen in a capture: the Whirl's shadow stood with its *feet* on the crosshair's point, so a
  level look hung it four metres up, over everybody. The point is its middle now, as for every
  skillshot. And the two spins cut with nothing on screen to say so: six blades are now drawn
  on the edge of the disc, off the hitbox.
- Inside 2 m the Reave runs through a knee-high gnawer, like the Dual mage's dark auto; the
  gnawer test asks hers at 3 m, and the close answer is the Blade ring. The arc rising past a
  gnat at 5 m is on the critter test's known list, like the lotus.
**Movement** Her envelope fixtures re-recorded. The send no longer crosses anything, but the
lab search still finds gaps of 50–75 m in most lanes (lane 0 m shared 55.5 m, lane +8 m whole kit 76.2 m)
through the Whirl, the forward dodge that follows a flying shadow, and the dash jump. That is
REAVER-5 in 0013 and the owner's call. Her Ridgeback pin re-pinned.
**Verdict** — unplayed.

### 2026-10-12 — the Shadow Reaver, third pass: marks, throws and the shadow's clock
**Changed** From the owner, after the second pass: "Much better, but needs some polish still."
Built as [0014](exploration/0014_shadow_reaver_marks_and_throws.md). Middle click is three
throws (the Shuriken, hers and the shadow's; the Tumble as it was; the Fan, five level blades
and a 16-frame stall); the Plunge aims inside a 45° cone round straight down; Gallows sends the
shadow up first and blinks to it; the Whirl reaches as far as the send (4 → 9 m) and a second
one moves the one set of blades; `space` + right is the Rising whirl. Every send starts a
three-second clock home (180 frames, reset by any send); **the leash is gone**; standing within
1.2 m of a waiting shadow collects it, and collecting — the dash, standing on it, Gallows'
blink — **bursts** (45, a 2.5 m disc, marking). Every shadow blade marks; **only the finishers
cash** (Reave, Plunge, Gallows — not Executioner); the tally is on one clock, a mark resetting
it to 120 frames (was 90), one mark fading when it runs out. The cash is
`1 + 0.25m + 0.07m²` (was `1 + 0.4m`, straight): ×1.32 ×1.78 ×2.38 ×3.12 ×4.00, each
step bigger than the last, as asked. Retired: the Blade ring, the Blade spin, the Shadow arc,
`Shape::Disc` and the hitbox's height band, `Shadow leash`, the arc's knobs, the Plunge's
forward knob, the Tumble's flight knob.
**Found in the build**
- From the floor, Gallows went active on its first frame: the landing hook that starts the
  hit of a move that lands on the floor saw her feet on it before the blink. It waits for the
  blink now.
- Collecting by standing near stole the dash's arrival (the dash stopped 0.23 m short and
  carried nothing). Nearness does not collect while a dash is running.
- A Whirl aimed at the Broodmother's fore sac went through her to the floor behind: the
  crosshair's point is not on bodies, by design (CLAUDE.md, "Bodies are not on that ray"), and
  the whirl took it as the place. It now stops at the first body or creature along the way
  (`aim::first_along`), and the creature test is a column round the whirl's middle.
- The creature cash test used Executioner, which no longer cashes; it is a Plunge now.
- The hunter bot never worked her shadow against the Hornback any more: it sent the shadow
  under the creature she was about to stand beside, so she picked it straight back up, and
  the shadow's three seconds were over before an opening came. It now sends it 2.5 m past the
  work, presses again to keep it out, opens the lotus on it between openings, and cashes with
  the Reave.
**Movement** The lab search finds her going further, not less: lane +3 m whole kit 89.4 m (was
67.4), lane +4 m 43 m (was 16), lane +10 m 52 m (was nothing) — Gallows' blink and the Fan's
stall are new height and air time. Table in 0014. Her envelope fixtures, both pins and every
other class's pins re-recorded (the camera's `clear` is in the checksum).
**Verdict** — unplayed. REAVER-10 to 13 in 0014.

### 2026-10-12 — the camera: a bubble round the eye, off the ground
**Changed** Looking up, the zones shrink the sphere onto the head (the handover). In the air,
that radius is now let back out toward the full sphere as far as keeping the eye a body's
height (`Eye bubble`, 1.8 m) off the floor under the fighter allows — a hard edge — eased in
over the first two metres of room (`Eye bubble, soft edge`). The room is `Player::clear`, the
feet's height off the floor, nought standing, opening at most 0.25 m a frame. In the drawn
camera, the floor clamp and the wall pull-in return in proportion as the eye leaves the head.
**Why** The owner: "I want the camera to pull back to third person" in the air, with the
crosshair fixed and on the character, and "I DO NOT want regressions in how the camera works".
**The no-regression argument**, in `tests/eye_bubble.rs`: standing, the room is nought and the
eye is the zones' exactly; looking level or down, nothing changes (the zones keep the full
sphere there); the tilt is untouched, so the crosshair stays on the head; nothing is solved
(lesson of 2026-09-12); the eye is still the aim, hashed, and the bots ask the same camera; the
eye never comes within the bubble of the floor by being let out.
**Tried** A one-metre soft edge. Where the handover's shrink and the floor's limit arrive in the
same degree (about a metre up, a few degrees above level) the eye moved half again as fast per
degree as the ground's handover at its fastest. Two metres brings that to about a fifth; a
smooth minimum instead of the hard one was worse, and was reverted.
**Not done** It sees the floor, not a wall or ledge behind: that is the drawn camera's pull-in,
as in third person anywhere.
**Verdict** — unplayed.

### 2026-10-12 — a step out of a room's door no longer ends its hunt
**Changed** A hunt held while anybody on their feet was inside the room's footprint, and ended
the frame nobody was; walking back in started a new one. It now holds while anybody is within
`Hunt, held this far outside its room` (15 m) of the room's edge (`valley::open::reframe`,
`atlas::Placed::holds_within`).
**Why** From play: "I keep on accidentally exiting an arena during a fight and the creature's
health and position reset but mine don't." A dodge or a knock through the door was a free
full heal for the creature and none for the hunter.
**How far** The road junctions are 16 to 60 m from their rooms; 15 m is less than all of
them (`no_road_junction_is_inside_a_hunts_margin`), so somebody who walks back to the road
has left the hunt, and the creature is gone as before. 30 m was tried first and held the
Pinewood road inside a hunt.
**Verdict** — unplayed.

### 2026-10-12 — the Blood mage as the blaster
**Changed** Her whole kit, along [exploration/0015](exploration/0015_blood_mage_blaster.md).
The three clicks on the floor are held through **three tiers** (two at 30 frames, three at 60,
sooner by up to ×1.5 with a full bar of grey), each tier paid in red as it is reached (+3%,
+4%); a jump or a dodge out of a hold **stores** the charge in her vessel, let go later by a
fresh press of the same click, and the vessel bleeds 1% of red a second. Left is the
**Transfusion** (a bolt to 20 m: 45, then ×1.7 piercing, then ×2.6 and a 14 m/s throw-back),
middle the **Black spike** (to 22 m: one; three in a triangle; a 3 m field in three waves),
right the sweep tapped (22 → 45) and **Tides** held (a ring 4 / 6 / 8 m). In the air: the
Haemorrhage (18 m), the **Stake** (thrown down; pins anybody in the air, lands in a 2.5 m area)
and **Reaper's chain** (to the crosshair's point, 18 m; yanks a fighter to her, pulls her to
anything else, 5 m along the aim at the sky). Takeoffs: **Blood wings** (an 8 m burst along
the aim, tapped), the **Upheaval** (a geyser at 15 m that launches, and a hop), **Reaper's
leap** (an arc to the crosshair's floor, 10 m, a 2.5 m slam that drinks the stains round it).
`Q` is **Frenzy**, `E` the **Hemoplague** (a 5 m cloud at 22 m for five seconds, 30 a half
second, no stun, all its spill to one stain at its centre). The dodge with a stain under the
crosshair is a 20 m **teleport** that drinks it and arrives in a burst; with none it is the
**Sanguine flow** (`Dodge is a blink` on, 6 m). Cut: the Bloodletter, the Grasp, the Blood
nova (now Tides), the jet, Marionette, the Nail, the Hook and Harvest -- their rows retuned as
the new moves, so no other class's numbers moved.
**The economy.** Every stain is collected: **walking** into it (100% of its essence, but only what her grey can hold -- the stain
keeps the rest, so walking at full health does not throw stains away),
**teleporting** to it (100%), or **hitting through** it (every move drinks 100%, and the blow
adds half the stain's essence to itself). Grey fades at 3 a second (was 12), stains drain at
5 (was 10). Every move deals damage, and every hit on a creature spills by the move's own
damage rather than what its hide let through. The bleed ticks 25 every half second for four
seconds (was 8 every fifth for three); an eruption sets off stains up to 2.5 m past its edge,
so a spike on a trail still runs it.
**Frenzy.** She is planted for three seconds; within 6 m everyone takes 15 every sixth of a
second and starts to bleed; her stains within 15 m rush to her at 12 m/s and explode at the
edge for twice their essence; no stain heals her, grey drains at 60 a second and is gone when
it ends; a teleport to a stain adds a second, to eight in all.
**Why** The owner, after playing the three-click kit: the abilities were awkward and short,
the pools too small to use, the hook did not register, and the best play was "spam Black spike
and hope". A replay of that fight showed it: six of nine click moves thrown once or never, and
80 stains whose median essence was 8 -- placed right, but too small to see before they drained.
The brief: a blaster (Ragnarok Online's mages, Vladimir, the Demon Avenger) with range, charges
and big areas, and movement that buys time for the charges and goes to collect the blood, but
not both at once -- and getting health back much easier, "too strong first".
**Tried** The Stake's area at the move's radius: its in-flight bolt is now the Haemorrhage's
width and its row's radius is the landing. The Upheaval's recovery cut from 18 to 10 and its
hop raised so a Stake can follow it (the *Meteor storm* in 0015) -- at 18 he had fallen before
she could act. A shared "blood burst" row for the teleport's arrival was cut again: as a row it
read as a move to every whole-kit check, and the wings' row says the same thing.
**Re-recorded** Her Ridgeback pin, her scripted hunt's pin, and her envelope fixtures (the
search now finds her crossing 29 m on lane 0, was 23.5) -- the wings and the chain are new
reach. No other class's pin moved: the checksum keeps their layout.
**Not done** Her own clips: the new moves borrow the five she has (`view::play`). The Frenzy
area and the vessel's glow are not drawn yet; the cloud, the spike field and the stains are.
**Verdict** — unplayed. BLAST-4 to BLAST-8 in 0015.

### 2026-10-12 — Frenzy fed itself; the Blood mage sends her blood and zips to it
**Changed** Frenzy's own blows -- its area and the stains it explodes -- spill nothing
(`World::spill` refuses the Frenzy row). **And her traversal**: a dodge with no stain under
the crosshair still slides 6 m as blood, and now also **sends a glob of her blood** to the
crosshair's spot on the floor (`Dodge, sends her blood up to` 20 m), which lands as a stain of
her own blood (`Dodge, sent blood lands as a stain of` 60) -- a door, never a heal, one at a
time. The next dodge with the crosshair on it teleports her there (`Teleport, to a stain
within` 20 → 22 m), from the air too, even once the airdodge is spent: the door is on the
floor and so is she when she arrives.
**Why** From play: "whatever is on Q does way too much damage. The Mireback dies in about
half a second." A blow of Frenzy's on the creature spilled a stain inside her own area, which
exploded for twice itself, spilling twice that -- a loop that took the Mireback's 11 000 in
about twenty frames. Without it a Frenzy beside a creature with nothing on the floor deals
about 90 a second (`frenzy_beside_a_creature_burns_and_does_not_feed_itself`). And: "we want
some kind of core cycle of sending blood -> zipping to the blood so that world traversal
isn't so slow" -- with Reaper's chain "awkward, I can't tell how far it's going to take me or
why". The door is where she will go, on the floor in front of her, before she goes.
**Measured** Send and zip crosses about 55 m in 2.5 s on flat ground against 17.5 m walking
(`send_and_zip_crosses_the_ground_far_faster_than_walking`).
**Not done** Reaper's chain is unchanged; whether it stays, now that the zip carries her, is
the owner's call.
**Verdict** — unplayed.

### 2026-10-12 — the Champion reworked: the braced Rush, the Beat, the Hold, six full charges, momentum, Break and the Clash
**Changed** From the owner, with three replays: the Champion "just has a really linear
playstyle and not a lot of options for outplay", and "the monster fights especially feel
really bad because there's no semblance of a stun/combo game". Designed over three rounds in
[exploration 0015](exploration/0015_champion_momentum_and_the_charge.md); the kit document's
§"The rework" is what was built. In short: Rush 32 m/s for 12 frames, braced (half damage
through the run, the last four frames eat one blow, 150 breaks it), and the shoulder into a
body is the string's first hit; a landed third hit refunds it; the Rush stab carries. A weapon
pressed inside a landed link's freeze is a true link (+20%, +4 frames of freeze). Any link
pressed for and held at the top of its wind-up charges; held 40 frames it is its weapon's full
charge -- Crescent, Shockwave, Comet, and for the third link Thousand Cuts, Meteor and
Heaven-piercer. Momentum on him, fed by landed blows, filling holds faster at a third and two
thirds and making a tap a full charge when full. Against a creature his heavy blows add strain
over their damage (hammer and third links ×2, true links ×1.5, full charges ×3, half of a full
charge's extra into poise), and the Meteor knocks it off its feet. A full charge's,
Earthbreaker's or a Rush's last frames meeting a creature's swing cancel it; between fighters,
the longer freeze wins a meeting of two blows outright.
**Why** The replays, through `hunt --bin replay`: three finishers landed of thirty thrown; the
hammer opened nine times; Earthbreaker never thrown; Rush stab 0 of 17 and the Rush slash 10 of
10; in the air 23 % of the time against the Reaver's 57 % and the Elementalist's 46 %.
**Found in the build**
- **A chain link that landed on a creature never confirmed the chain.** `confirm_chain` was
  called only where a fighter is hit, so every string against a creature paid every recovery
  in full -- the Champion's whole string was slower against an animal than the frame table
  says. It is confirmed where a creature is hit now, and the refund rides on it.
- **The replay's hand tables folded every class into one.** `hunt::replay::Hands` keyed moves by
  slot and named them by the last class played; a tape with a class change was mislabelled
  (the owner's "Elementalist" tape was mostly a Dual mage). One table per class now.
- Holding is a charge, so **linear play is tapping**: a button held down no longer walks the
  string, it charges the opener. A press is spent on the link it threw, so a button held on
  into the next link does not charge it. A dozen tests that held a Champion's button to throw
  a swing press it once or tap it now; the scripted hunter's hands press a held weapon every
  other frame for the same reason.
- A press inside the sword's three-frame freeze was over before the chain would take it: the
  beat's press is held for him until the link comes out.
- The Crescent aimed at the sword's 1.85 m climbed from the chest to a point an arm's length
  off the eye and flew over everybody: a thrown move is aimed at the length it is thrown
  (`state::aimed_reach`).
- Thousand Cuts stopped against the body it was cutting: bodies are not separated while it
  runs. The javelin flew on past the body it pierced and he tore it out of the floor 15 m
  behind them: it stops in the first body it pins.
- Six more move slots widened each fighter's two lockout tables past the snapshot's 4 KiB cap
  (4144 bytes). The full charges keep no lockout -- a hold or a full meter is their price --
  and the tables stop at `moves::LOCKED_SLOTS`.
- `feel.rs` caught three first guesses: the Crescent's swing shoved 0.6 m for 110 (knockback
  4 → 12); the Comet was −1 on hit (hitstun 30 → 40); Heaven-piercer killed a Reaver in two
  (260 → 240). The class has 25 moves.
- The valley's frame test walked the faster Champion to the Bank's far edge, where a world
  framed in the den reads the nearer place first; it shifts two seconds in rather than four.
**Pins** The Champion's Ridgeback pin and both of his scripted-hunt pins; his envelope
fixtures re-recorded. Nobody else's moved.
**Movement** His whole-kit reach in the lab search grew sharply, his shared reach not at
all: lane 0 m 55.8 → 85.3 m, lane +4 m 45.0 → 65.3 m, lane +10 m 28.5 → 44.1 m. A string
advances on the throw, whiffed or not, so in an empty lab two swings and a held third are
Thousand Cuts' 7 m dash or Heaven-piercer's 25 m run after its spear, and the first two held
are the Comet's 8 m. **CHAMP-11 is the owner's**, as REAVER-5 is: whether the full charges
should cross gaps the movement sections were built against, or be held to the ground they
were thrown on.
**Verdict** — unplayed. Every number is a first guess; the six full charges borrow clips
(Backcut, Hammer, Rush stab, Rush slash, Air hammer, Skewer) until they have their own.

### 2026-10-13 — the Champion from play: tap to combo, hold to finish; momentum spent; the Clash everywhere
**Changed** From the owner, having played the rework: the meter-full tap read as "click a lot,
then click some more"; momentum should be a bar that buffs you the fuller it is and a big move
that drains it, chosen; it did not build against the Hornback; the Clash with a Rush did not
work against the Hornback's charge, and should work against every attack without a line per
move; and the finishers should be reachable from any hit -- "tap to combo, hold to finish".
Built as the fourth round of [exploration 0015](exploration/0015_champion_momentum_and_the_charge.md):
- **A link held 12 frames from its press is its weapon's finisher**, at any place in the
  string, and ends it. The part charge, the tiers' faster holds and the meter-full tap are gone.
  Finishers' own startups cut to 2-4 frames (Crescent 3, Shockwave 4, Comet 2, Thousand Cuts 3,
  Meteor 4, Heaven-piercer 4), recoveries kept or lengthened as their price.
- **The Comet goes where the stick is held**, a Rush on the spear.
- **Momentum buffs every hit by its share of 20 %, and every finisher spends all of it**: its
  share of 75 % more damage and size (`Effect::power`), of 40 frames more stagger
  (`stagger_by_the_spend`), and a full meter knocks a fighter down and a creature off its feet.
- **Critters feed momentum and confirm the string** (`trade_with_the_pack`); the Hornback's
  bull is one, and nothing a fighter did to a critter had ever confirmed a Champion's string.
- **The Clash is decided in `apply_hit`**, where every blow lands on a fighter, and settled after
  by who threw it (`World::settle_the_clashes`).
**Found in the build**
- The snapshot was exactly at its 4 KiB cap; momentum's hold timer went to a byte to make room
  for what a finisher spent and who was clashed.
- **Momentum's buff broke the Ridgeback's fight shape** (`hunt/tests/fight.rs`: threatening
  33-35 % against a floor of 35, 17-20 moves a minute against 20) at every value from 10 to
  25 %: a creature's strain is damage taken, so more damage was more flinching. Against a
  creature the buff is now damage that adds no strain (`Monster::take_extra`): it hurts more and
  staggers no more, and what staggers is Break's. The fight passes at 20 %.
- The HUD's lockout readout and the glow both read the hold's old length; both follow the
  new one.
**Pins** The Champion's Ridgeback and scripted-hunt pins and envelope fixtures, again.
**Verdict** — from play, a second time.

### 2026-10-13 — the Champion from play, second pass: aerials in the string, the Repel, holds that are holds
**Asked, from play**
- Holds on the aerials: the sword's Crescent off a jump without losing speed, the hammer held in
  the air to slam back to the floor.
- The spear's first finisher was too strong as a dash on every hold ("you can just keep dashing
  everywhere while dealing damage"): a sweep that repels instead, low damage, utility.
- Aerials and jumping attacks count in the three-hit string, in rhythm -- ground, jump, third --
  and a third hit from the air.
- Clicking fast was read as a hold and spent the meter on a finisher nobody asked for.
- The Rush and the spear's dash went where the stick was, not where the mouse was.
- A third hit held at a full meter drained the meter during its own wind-up.
**Changed**
- **A hold is one press, held.** Let go of a link's button once and it is a tap
  (`find_the_beat` clears `may_hold`). The cause was a second click arriving during the
  wind-up: the hold check only asked whether the button was down at the top, and the hammer's
  wind-up is as long as a hold, so one frame of the next click was a finisher.
  `clicking_fast_never_holds` tries every rhythm of 3 to 8 frames on all three weapons and fails
  without the fix.
- **The meter waits while a hold winds up** (`winding_a_hold`).
- **Aerials and takeoffs are in the string** (`champion::in_string`): each is the next place,
  the chain's clock keeps running in the air, and with two hits behind him an aerial is the
  third -- it ends the string, refunds the Rush and holds to the grand finisher. The place is remembered on the fighter (`Fury::place`), since an aerial has no
  place of its own.
- **Aerials hold** (`champion::holdable`) to their weapon's finisher for that place
  (`champion::finisher`). A finisher begun in the air keeps the jump's speed and does not hang;
  the Shockwave and Meteor are driven down the crosshair inside a cone round straight down
  (`aim::plunge_dir`, `slam_dive` 30 m/s, `slam_cone` 0.1) and wait for the floor
  (`lands_on_the_floor`).
- **The Comet is gone; the Repel** is the spear's first finisher: the pole swung flat a full
  turn round him, 50 damage, 26 knockback, 4/5/20 frames. Its wall-splat and its three knobs went
  with it. A finisher's own swing now reaches further by what it spent, as its effects do
  (`hitbox`).
- **The Rush goes toward the crosshair**: `aim::racing_path` from his feet, flat.
**Found in the build**
- **The paired cats could land two hits inside `StaggerGap`**: each cat's live window was
  forgotten the frame it closed, so the partner could commit a move landing a few frames after a
  hit that had just landed. A window is remembered now until the gap after it has run
  (`species::pair::fight`). The Champion's new random walk in `tests/pair.rs` was the first to
  reach it.
**Tried and reverted**
- **The ground's third links thrown from the air** (Upcut, Earthbreaker, Whirl at two hits
  behind him in the air). The Ridgeback hunts' bots struck its back 187 times and toppled it 7
  across 24 hunts, against 258 and 12 with the aerial as the third: the third links are swings
  at somebody in front of him, and the aerials are what reaches a creature from a jump.
  (`hunt/tests/fight.rs`'s topple test went to none in its six.)
**Pins** The Champion's Ridgeback and scripted-hunt pins and envelope fixtures, again. The
whole kit's widest gap at the lab's lowest lane is 68.1 m without the Comet, from 85.3.
**Verdict** — from play.

### 2026-10-13 — slopes, steps and lips
**Asked, from play** (with a replay: `versus-bulwark-163400f`, build `86d35ac`)
- "Any kind of slope or tiny step has crazy and frustrating effects on movement."
- The Reaver's dash jump on any slope rockets almost straight up.
- Walking, the Champion's Rush, jumping and jump attacks up a slope feel weird.
- Walking into a tiny lip stops the character completely.

**Found on the tape**, replayed on the build that recorded it (`hunt --bin replay --motion`,
new today): at frame 160899 a walk along a rock's top in the Saddle stopped dead against a cap of
snow 0.4 m high on it; from 162670 a walk up the bank under the Shrine flickered off the floor
every other frame, stopped dead at a seam 0.22 m high at its top, and then crept up a tenth of a
metre every fourth frame while sliding sideways.

**Changed** (`arena::resolve_among`, `too_steep_to_climb`; `tests/slopes.rs`)
- **A step is walked up.** A standing body that is not rising, put into the side of a box whose
  top is no more than `StepOver` (0.45 m, new) above its feet, with room to stand on it, is put on
  top. Fighters only: a stone or a critter still stops.
- **A body the floor lifts while it is rising has not landed.** The rocket: a dash jump across a
  hill met the ground rising under it on its first frame, was counted as standing, and the jump
  still held went again on top of it -- 39 m/s up where the flat gives 21. A box's top already had
  this rule (`tests/corner.rs`); the floor had not.
- **The steep-ground wall is the footing.** It was the height one frame's step gained against the
  steepest slope, with 2 cm of slack: noisy, a cliff to any seam, and the slack let a walk up
  ground too steep to stand on, which then slid her back. Now ground with no footing (too steep
  across a metre) may be crossed or come down, never gone up; the part of the step up it is taken
  off and the rest kept, so a walk at a mountainside slants along it. A rise in one step of more
  than `StepOver` over the steepest slope is a ledge.
- **`TerrainSteepest` 0.85 → 1.05.** The slack had made the walkable limit about 1.02 at a walk,
  and the roads were laid against that -- an embankment is a slope of one -- so the old effective
  number is now the stated one, with a little room. Mountains (1.4) and rims (3) are walls as before.
- **Feet follow the ground down by `StepDown` plus the steepest slope over the ground the frame
  covered**: a fixed 8 cm was one frame of a walk down a slope of 0.7, so a Rush, a dodge, or a
  walk down anything steeper came down in hops.
- **A body within a skin of a mountainside slides**, rather than standing on it for having come
  to rest a hair above it.

**Not changed** The land itself still has its seams: a scan finds about 2,400, 1,900 at a room's
edge and 500 in the land (the noise switching off where a rim or an embankment takes over). They
are steps or ledges now rather than walls you cannot see; smoothing them is the land's job, and
would move the ground under every road test.

**Pins** The Champion's and the Reaver's Ridgeback pins, whose random walks reach the arena's rim
-- an arena's rim is land -- at frames 2077 and 1292. The Bulwark's never does, and is unchanged.
The scripted hunt's Bulwark and Elementalist pins (`hunt/tests/pin.rs`) moved for the same reason;
with `StepOver` at nothing they move all the same, so it is the rim and not the step.

**Verdict** — from play.

### 2026-10-13 — the Champion's weapon is one weapon: a liquid that takes three shapes

**Asked** The class was always meant to have one shape-shifting weapon, not three carried at
once. Between moves: a golden, mercurial liquid wound round her arm, none of the three. In the
middle of a move: the shape of the weapon making it, within a few frames. After: that shape for
a few seconds, then a slow change back, so the player can see what it was. No change to play.
**Changed** (`view::arms`, `kits/champion.md` "The weapon you can see")
- **The stowed weapons are gone**: no spear on her back, no hammer at her hip, no scabbard. The
  three shapes are all one gold and differ by silhouette alone; the spear's red tassel is a
  collar.
- **Between moves, a coil**: three turns of gold band, shoulder to wrist, on the drawn arm.
- **Into a shape in `FORM_IN` (5) frames**, or the move's startup if shorter, so the weapon is
  whole on every active frame. **Kept `HOLD` (180) frames** after the move ends, **melted over
  `MELT` (80)**. A change of weapon mid-string runs from the shape that was out.
- **Five animation clocks in the snapshot** (`sim::class::Quicksilver`, in `Mechanic::Forms`):
  ticked in `advance_clocks`, stamped where the form is set, and hashed like every other clock.
  No rule reads them. Packed into four bytes and kept in the Champion's mechanic, because the
  snapshot was at exactly its 4,096-byte cap and a field on `Player` crossed it; the variant
  had room inside the enum, so the `World` did not grow at all.
**Pins** The Champion's Ridgeback and scripted-hunt pins moved, for the checksum only: with the
clocks left out of `state_checksum`, the whole workspace -- every pin and replay -- passed bit
for bit.
**Tried and changed**
- **Drops as long sticks round the coil** (4.5 turns, 26 drops, each 2.1 times its spacing):
  from behind the camera they read as gold thorns. Three turns of 34 shorter drops is a band.
- **In-flight drops keeping their target's flat shape**: a melting spear head threw out
  star-shaped flakes. In flight a drop rounds off and stretches only half again along its path.
- **Gold fully metallic**: with nothing to reflect it drew brown. Half metallic with a little
  light of its own reads as gold on the shadow side as well.
**Verdict** — from screenshots only (`SHOT_FORM`); wants a look in play.

### 2026-10-14 — four fighters, and an effect pool of 128

**Asked** Make the game four-player, and raise the total effect count far above twelve.
**Changed** (`sim::state`, `sim::effects`, `net::meet`, `architecture.md` "Four fighters")
- **`MAX_PLAYERS` 2 to 4.** A fight seats as many as it names; the seats past them are
  parked out of the world. Versus with three or four is last one standing; a hunt takes up to
  four hunters. A blow is tried against every other fighter, so one swing through two bodies
  lands on both.
- **The third and fourth start beside the first two marks**, `SeatFlank` (2 m, new knob,
  "Match") to the side away from the other mark.
- **`MAX_EFFECTS` 12 to 128.** At twelve a full table drops the newest thing cast -- an
  ability that silently does nothing -- and four fighters is four of everything. The hit
  mask is a `u128` and pools drunk from have a mask of their own.
- **The snapshot cap 4 KiB to 20 KiB**: 17,856 bytes, 12 KiB of it the effect pool.
- **Online rooms for two to four** (`players=` in the link): a roster from the lowest id, and
  a line between every pair.
**Pins** Every Ridgeback pin moved, for the snapshot's shape only. Before re-pinning, both
fighters, the creature, the phase and every effect were compared frame by frame with the
code before the change -- six classes, hunted and in versus, 2,400 frames -- and were
identical. The scripted-hunt harness seats as it did (one bot beside a second fighter lying
out of it).
**Found on the way** Several things were two-fighter by construction and would have been
wrong for the third and fourth: a critter's "struck by fighter N's swing" flag was `STRUCK <<
N`, which for fighters three and four overwrote its detour bits; the Galewing's rake and the
Veilstalker's watch looked at fighters one and two only; the Gnawers' treed clock shared a
half-word between fighters one and three; a class change on the wire had one bit of seat.
Each is widened rather than capped. The Mantis's mailbox and habit memory still hold two.
**Not measured** The frame budget's valley-cliffs case was already over its budget before this
change on this machine (0.96 ms against 0.52); four hunters there cost 1.35 ms. Every other
case is inside it.
**Verdict** — four bodies and four-way rooms want playing; nothing here has been played yet.
### 2026-10-12 — the Dual mage's spellbook
**Changed** Her whole kit ([exploration/0015](exploration/0015_dual_mage_spellbook.md)). The
click is what a spell is cast on -- dark on *them* (curses), light on *the ground* (sigils),
twilight on *herself* -- and the row is the verb: fight on foot, move in the air, defend off
the floor. Two litanies of three on the bare clicks, Binary's twin stars, Shadowstep and
Descent in the air, the Veil and Sanctuary off the floor. The hex and its Shatter and Wither
are gone; a curse stacks to five, ticks, and light purges it, each stack worth more than the
last. The Abyss pins and curses rather than drags; Judgement brings down one to five columns;
the majors grow along a steeper curve (0.4x to 1.6x). Ascending bursts in Apotheosis.
**Why** The owner, after playing 0010: "Left and right click are extremely basic attacks, it
doesn't have interesting tools for mobility", read against three replays of one session
(`cargo run -p hunt --bin replay`, which now splits its table by class). The Dual mage threw
about 240 spells in the Hollows and landed 10, every hit 3 to 9 but one; 164 of them were her
air row thrown as movement into nothing (Flare 62/0, Phase 49/0, Reel 53/8), and she burned
for most of it on a one-sided dark bar. The Reaver's Whirl cut 18 a tick for seconds while she
did other things and her Plunge cashed 505; the Elementalist's Cataclysm hit 190 to 238.
**Numbers, first pass and why they moved** On a dummy for half a round, with the benchmarks'
dummy brought from 5 m into sword range (2 m) -- at 5 m the litanies reached nothing:
- The litanies alternating were 2.4 bars against B1's 1 to 2¼: the litanies' blows came down
  (lash and Grasp 16 → 10, Devour 34 → 23, palm and Halo 20 → 12, Smite 42 → 26).
- **The drink paid for the burn.** The dark hand and the Abyss with no light at all cost her
  nothing in half a round: five ticking stacks drained to her in full out-healed the burn's
  cap. The curse now drains a tenth (`curse, drained to her`, appended), the Devour 15%
  rather than half, the Abyss 10% rather than 15. B2's cost is 0.57 bars.
- **The majors in turn were 6.7 bars**, free, because alternating them keeps her level. Frames
  are the price in this game: the Abyss went from 14 frames of startup to 24 and Judgement from
  22 to 32 (both reactable now, and telegraphed by a ring on the floor), their recoveries to 36
  and 44, their lockout to 255% (the column's ceiling -- 400 was tried and clamps), the Abyss's
  curse every half second rather than every third, Judgement 140 → 121. New benchmark B9 holds
  the pair to 3½ bars: 3.35.
- Binary's stars struck every half second for 12 each and roughly doubled anything thrown
  beside them: every three quarters of a second, for 8.
- The purge was 12 × n(1 + 0.2n) and then 8 × n(1 + 0.2n) on the way down; it ended at
  9 × n(1 + 0.3n) -- 112 for five at power one, 157 from full Light -- so the fourth and fifth
  stacks are worth chasing.
- The Smite's launch was 9, which from an empty bar (×0.6) lifted a body a quarter of a metre:
  12.
**Movement** The Shadowstep at nothing first reset her fall and could be thrown every half
second, and the lab search found her crossing 35 to 41 m (she had crossed 21 to 25). A step at
nothing now keeps her falling and is once a trip, as Phase and the airdodge are; a step to a
body refunds it. Her envelope is 21 to 31 m; her fixture lines are re-recorded. Against a
creature the Shadowstep finds the part on the crosshair's line with a thin probe carried along
it -- with a body-sized one it met the Broodmother's flank under the sac it was aimed at, and
the fore pair stopped being a hop for her (`tests/broodmother.rs`).
**Pins** Hers re-pinned, and the Reaver's: her fight did not change, but effects are hashed by
their kind's number and the retired Shade bolt sat before her shadow's blades in the list.
**Not done** Her fifteen moves play her six old clips (DUAL-12).
**Verdict** — unplayed.

### 2026-10-12 — the Dual mage, second pass: the wing autos and the hop
**Changed** The bare left and right clicks are the wing autos again, on the floor and in the
air, in place of the litanies (Umbral lash › Grasping shade › Devour; Radiant palm › Halo ›
Smite) and the air row's Shadowstep and Descent. The wings are much bigger than the 2026-09
ones: reach 3.8 m, inner edge 0.75 → 0.35 of it, tip bubble 0.5 → 1.25 m; 5/6/10
frames, 14 damage. On the last frame, with a direction held, she hops 3 m that way and the hop
is the recovery; each hop lifts 0.3 m plus up to 1.2 m more by her lower bar. The Devour is on
the `F` key and the Smite on the `R` key. Standing, the wing now rises with a look above the
horizon, and against a creature only its tip counts. The auto's recovery is 10 rather than 12
so that alternating wings reaches the second tier inside B4's 16–21 s (it came at 21.2 s on
12). Tried and reverted on the way: shrinking the tip's share of the span to 0.05 so the blade
covers the front (it did not fix the creature case, which was the blade spending the swing on
the first flank, and it took the tip's reward away from distance).
**Why** The owner: "put her old autos back, much larger, so she can actually hit things; tie
her mobility to the autos, like Kalista, so her game is keeping distance". And a meaning per
button that does not change as she is lifted off the floor (exploration/0016).
**Verdict** —

### 2026-10-12 — the Dual mage, second pass, second round: forward wings, spending, long holds
**Changed** The wings are thrown forward: the ring's middle 0.1 of the reach behind her and on
her own line (was 0.1 ahead and 0.3 off the punching side), reach 3.8 → 6 m, arc 0.3 → 0.12
turns, inner edge 0.35 → 0.3, the tip's share of the span 0.25 → 0.1, finishing dead ahead
(was 0.073 turns off). An auto fills 5 → 6. The tiers 50/75 → 33/67; the wings stayed at 95.
The majors spend the whole of their bar (were +20); a spell vents 9 (was +9); a takeoff fills
6 (was +9). Three long holds: Chain lightning, the Disk ray, the Flurry dash, venting 20 each.
The first air hop of an airtime rises 2 m more. Phase and the Equinox leave her moving 9 m/s
along the blink and rising at 6 m/s; the Equinox blinks. Benchmarks restated: B2, B4, B6, B7
and B9 (see `dual-mage.md`).
**Tried and reverted** The wings at 100 on both bars, to make the thirds even to the top:
alternating never ascended, because the calm always has one bar just under while the other
tops out -- `dual-mage.md`'s own reason for 95, met again. An auto filling 7: the climb's
blink came at 5.4 s, which is much more than "a little faster" once the tiers came down too.
The wing's ring 0.25 of the reach behind her with the arc at 0.2: the front had a hole between
one and a half and two and a half metres, where only the tip could reach. The arc at 0.25 with
the ring 0.1 behind: it covered the front, but in a screenshot the blade opened from beside her
and swept round to the front -- the sideways sweep the owner asked to lose -- so the arc came
down to 0.12, which keeps the same reach and opens in front of her.
**Why** The owner, after playing the wing autos: "autos more forward than a sideways sweep";
"bars grow a little faster, thresholds even thirds"; "Q and E spending the bar"; "the spells
vent, just not the whole bar"; the jump auto a second jump; middle click's jump attacks rising
with the blink and keeping momentum; and the battle mage's spells on the long holds.
**Verdict** —

### 2026-10-13 — the Dual mage's autos are a ball; a click is a tap or a hold
**Changed** The wing (a section of a ring swept round her) is gone, whole -- the shape, its
geometry, its sector hit test and its renderer -- and the autos are a ball on a curved flight
(`Shape::Orb`, `moves::orb_at`): from 0.35 m outside and 0.45 m behind the punching shoulder,
bowing out 0.35 m, back in to finish dead ahead of her chest at 6 m, where the last frame is the
sweet spot (1 m, ×1.5). The flight before it stops a step short of the end, so a body exactly a
reach away is met by the sweet spot. A click opens an undecided hold (15 frames): let go and the
tap comes out then; held full and the spell does; nothing of either before. The long holds fill
10 (they vented 20). The Disk ray's disk stands upright facing her facing. Then, at the owner's word
("committed move in a platform fighter frame data, not multiple seconds to charge"), the hold
15 → 10 frames and the wind-ups shorter: Chain lightning 14/2/18 → 8/2/16, the Disk ray
20/6/18 → 10/6/16, the Flurry dash 8 → 5 frames of startup -- from the press to the hit 18, 20
and 15 frames, from 29, 35 and 23.
**Tried and reverted** The ball's flight reaching its end on its second-last frame: a Champion
standing exactly a reach away took the plain hit, 8, and never the sweet spot, 12. Then 0.35 m
out, a 0.35 m bow and a 0.4 m ball: it passed beside a knee-high gnat straight ahead at one to
three metres (a fighter, wider, was caught), so 0.25, 0.25 and 0.6 -- and the plain flight now
stops two steps short of the end, since the fatter ball reached a body at full reach early.
**Why** The owner: "every iteration is building on the same bad implementation. I don't want
them to be a sweep" -- a ball from behind the shoulder, mostly forward, a sweet spot at the end,
a trail; the light disk facing the way she faces; "either / or, never both animations even in
part"; "the mouse spells increase the bar"; and a full hold a commitment, not a charge.
**Verdict** —

### 2026-10-13 — the Dual mage's big holds: a cascade to a disk, and longer, higher spells

From the owner, in two messages. **The Flurry dash** was too narrow and short and read as a
line of beads; it is now her autos cascading forward one into the next -- twice as wide (1.4
m), half again as long (10.5 m), each blow its own stretch and its own hit -- into a disk as
tall across as she is, which stands a moment before she runs to it, faster (50 m/s, from 30),
and breaks it. A jump timed into the run's last frames keeps 0.8 of its speed, after the
Reaver's dash jump, so the flurry is a way across the valley. **Chain lightning and the Disk
ray** start when they did but wind up twice as long (16, 20) and are out three times as long
(6, 18): these are the big spells and the owner wants time to watch them land. The cloud and
the disk hang 6 m up rather than 4.5 -- at 4.5 they sat near the crosshair and hid the bolts
and the beam. Drawn: the cloud is dark smoke some 8 m across with wisps, the bolts black
with a white edge (they read as purple bubbles before), and the sun-disk a flat plate twice
as broad with two rings inside its beads.

### 2026-10-14 — the Dual mage: no calm, a smaller cloud, lightning on creatures

From the owner. **The calm is off**: the bars no longer fall on their own, so the only way down
short of overflowing is to cash out with `Q` or `E`. The hill (the drift apart outside the band,
and the burn) is unchanged. **The cloud and the sun-disk** are a fifth smaller -- the day before
they were a little too big. **Chain lightning never struck the Ridgeback**: the crosshair's
point is the floor behind a body (bodies are not on its ray), metres past a creature that big,
and the first bolt looked for a body within 4 m of that point. It now looks along the bolt's
whole line from the cloud to the point (`aim::chain_next`), which is where the bolt visibly goes.

### 2026-10-14 — the Blood mage's Command is a tap you can make

From the owner: Command was very hard to get on right click. Its wind-up is one frame, and
the click was read as held -- the Carpet -- if it was still down at the end of that frame, so
a tap had to come up within a frame or two. Tap or hold is now decided on the Champion's
window (`Hold, a finisher after`, 12 frames from the press): Command waits at the top of its
one-frame wind-up until the press either comes up (Command) or reaches twelve frames (the
Carpet). The Carpet opens eleven frames later than it did. The Haemorrhage's twelve-frame
startup already covered the window, so the left click is unchanged.

### 2026-10-14 — the Blood mage: essence pools that stand, a floor spike worth throwing, finishers that pay back

From the owner, with a replay of her fights (`13782477-blood-mage-fights.replay`, build 7ce716c,
reproduced bit for bit). **The best play was jumping in circles throwing the Stake**: it came
out in 10 frames to the floor spike's 30, landed in a 2.5 m area to the floor's 1.6 and cost 4%
to the floor's 6%, and every one drank the stains it landed on. The replay agrees: 68 Stakes to
37 floor spikes, 187 jumps in nine minutes, and 52 Carpets against 60 Commands -- the right
click's tap problem from the same day. **Now**: the floor spike winds up in 16 (one past
reaction time; 14 was tried and `the_spike_takes_long_enough_to_be_seen_coming` refused it),
stands 2.2 m wide and costs 5%; the Stake lands in 1.8 m and costs 5%.

**The finishers were a loss** whether they landed or not: they burn all her grey, and grey is
the only health she can drink back, so a full charge gave up health for good for damage two or
three Stakes would match while moving. **What a finisher burns is now owed back**
(`Player::owed`): every point of damage it deals turns a point of that grey back into red
(`finisher_repays`, 100%). Landed, a finisher is a heal as well as the biggest blow she has;
whiffed, it is the loss it was.

**The stains read as bloodstains and were hard to aim at.** The sim already tested them as a
standing column a body's height at most, but they were drawn flat and the spikes only counted
a hit on the disc. Now they are drawn as essence -- the class's colour moved from blood red to
a crimson-violet lit from inside, with a swaying flame of it standing out of each pool to the
column's height -- and a spike aimed through the column goes to the stain
(`aim::column_on_sight`).

Not done, and the open question the owner raised: whether to cut the mobile options or raise
the others. This pass raised the floor and trimmed the Stake's area; the jump itself is
untouched.

### 2026-10-16 — wall slides and wall jumps

**Changed** added both, for every class. Falling against a solid's side slides at ×0.7
gravity and ×0.7 terminal velocity, held to the wall at 1 m/s unless steering away, with no
limit on how far; the slide is footing for the fall rule. Space on a wall (or within 4 frames
of leaving one) sets the rise to 0.6 of a takeoff and pushes 7 m/s off the face. Never twice
running off the same face (within cos 0.9 and 0.75 m); each wall jump in an airtime ×0.7 of
the last.
**Why** from the owner: a Mario-style slide as a partial recovery -- some mobility back and a
way to cancel or reduce fall damage -- and a wall jump worth a little height that does not
reset the jump attack. The owner named the exploit to close: jump off a wall, strafe back with
aerials, jump off it again. The same-wall rule closes that; the falloff was added on top
because an inside corner alternates two walls and the same-wall rule never fires there.
**Verdict** open -- unplayed. Things to feel for: whether ×0.7 reads as a slide at all on a
short wall, whether the stick catches people who only meant to brush past, and whether the
falloff is too stingy for a chimney.

The pinned hunts moved for every class but the Champion (the hunters jump against the
proving ground's walls). The new paths also turned up an older hole in the Pair: the paw held
up between the rake's two hits reported no window, so the partner could commit a hit landing
inside the gap just before the drop. The hold now reports the drop's window
(`pair::fight::live_window`).

**Same day, from the owner:** "never twice running off the same wall" was more than needed.
Now the same wall is offered again once the body is `Wall jump, same wall again once this far
below` (1 m) under where it last jumped off it. Every return to a wall leaves from lower down,
so the back-track loop still runs downhill, and a wall can be used again on the way down. The
falloff stays, for corners.

### 2026-10-16 — ledge grabs, and the stick against a wall

**Changed** added the ledge grab, for every class, and gave the wall slide the same stick.
One rule catches an edge, asked every frame in the air, however the body got there (the
owner's, the same day, after a first pass that also caught every walk-off at a walk and broke
seven stored search lines that step down off a ledge on purpose): the body fully off the edge
(its middle at least its radius out from the rim, and no more than 0.2 m past that), moving
away from the face no faster than 2 m/s, the top between 1.5 m and 2.3 m over the feet (the
shoulder to the arms' reach overhead), and the stick into the wall, along it or let go -- not
away. Not while rising, and only where a body fits hanging. The first pass also asked for a 3 m
drop and room on the top; the owner took both out, to leave room for a wall-shuffle section:
an edge with no room over it is hung from and gone along, and into the wall there does nothing.
The catch settles the body over 8 frames into a hang 1.9 m under the top, facing the wall.
Hanging, the stick is read in three envelopes against the wall -- within 45° of straight in,
within 45° of straight out, and the half of the circle between -- on the stick as it would
walk you, by the camera. Into the wall climbs: 48 frames, unable to act; but a stick held into
the wall through the catch waits 20 frames first, because into the wall is both "catch it" and
"climb it", while one let go and pressed in again climbs at once. Away lets go into a fall at
1.5 m/s off the face, free to act on the next frame. Along goes hand over hand at 1.5 m/s for
as far as the edge holds a body. Nothing hangs. Crouch lets go into a wall slide. A blow lets
go. No ledge is caught for 20 frames after letting go of one.

**What it means at these numbers**: a walk (7 m/s) off an edge is never caught -- it is too
fast away, and by the time the top reaches the shoulders the body is two metres out. What is
caught is a body that drifts off slowly, a jump that falls short against the face, or a fall
past an edge with the stick toward it. `Ledge, caught moving away from it at up to` and
`Ledge, caught within, past the body` are the two knobs that decide how much of a walk-off is
forgiven.

The wall slide now starts only by pushing into the wall (it used to start on any contact) and
ends by pushing away, and neither changes within 8 frames of the last; along the wall the stick
steers it at up to 2 m/s, closing a fifth of the gap a frame. The wall slide's tests were moved
below hand reach of the tower's top, where the ledge now catches them.
**Why** from the owner: the precision jump sections were "super annoying because you can easily
slide off into nothing no matter how slowly you move". The ledge is meant as a forgiving way up
that is plainly not the optimal one, so the climb is slow and the drop is quick. The envelopes
the debounce, the catch rule and the hold-on are the owner's; the crouch into a slide and the
regrab lockout are mine, each for a failure the owner's rules would otherwise have: there was
no way into a slide from a hang, and letting go next to the face would catch the same edge
again.
**Not done** ledges on the valley's land (only a solid's top is a ledge, as only a solid's side
is a wall). Space while hanging does nothing. (The hanging and climbing poses came the same
day: see below.)
**Verdict** open -- unplayed. Things to feel for: whether 48 frames is slow enough to be a
penalty and short enough not to be a punishment; whether 2 m/s and 0.2 m forgive enough of a
walk-off, or too much of a jump that meant to clear; whether 20 frames of hold-on reads as a
hang or as a stall.

### 2026-10-16 — the ledge drawn: hanging, hand over hand, climbing

**Changed** three clips for the ledge (`crates/anim/src/clips/ledge.rs`), chosen by
`view::play` off a new `interp::Hold` -- which grip, how far into it, and how fast along the wall,
read off the two snapshots' positions because a hanging body's velocity is held at zero.
`ledge_hang` (90 frames, a slow sway) puts both wrists on the rim with `reach`, 1.86 m over the
feet and 0.44 m in front, with the hips 24 cm forward and 16 cm down: the simulation holds the
body a collision radius off the face, wider than the drawn body, and hung straight down from
there it hung behind its own hands with its elbows bent out -- hands up, not hanging. The catch's
settle is the hang's cross-fade from the fall. `ledge_shuffle` (16 frames) is hand over hand to
her right, the hands meeting in the middle and parting, a planted hand sliding back at the
shuffle's 1.5 m/s; played backwards it goes left. `ledge_climb` is `Length::LedgeClimb`, as long
as `ledge_climb`, and keyed against the edge where the climb has carried it: a pull-up with the
knees coming up, a press to straight arms with the right knee high, a fold on the lip with the
left leg hanging down the face, and standing into the stance. The climb's end and a let-go now
reset `air_frames`, so neither plays the heavy landing a long hang would otherwise read as.

Two things were tried and changed on the preview sheet: the trailing leg on the lip first
stretched back along a floor that is not there; and the arms went from overhead to the pull-up
by swinging out straight in front, until a key at frame 6 held the hands on the edge on the way.

Re-baking also brought `blood_mechanic` back in step with its move (56 frames to 42): the baked
table on main was stale against the move table.

`SHOT_AT` takes decimals now, and `SHOT_FALL=1` leaves player one in the air there: how the hang
was captured in the game (`SHOT_AT=20,6.55,10.4 SHOT_FALL=1 SHOT_FRAME=40 SHOT_YAW=-1.57`,
`--arena range`).
**Not done** the climb was looked at on the preview sheet only, not in the game: a still capture
cannot hold the stick into the wall. The shuffle's widths are written for 1.5 m/s and the climb's
keys for 48 frames; retuning either knob wants them moved.
**Verdict** open -- unplayed.

### 2026-10-16 — a limb is walked along, not stopped on

**Reported**: "the player just gets stuck on a small lip ... in the trees section, where a
branch forks. The tiny lip halts me completely." Wanted: anything lower than a knee is
stepped up or over without stopping, never jumped.

**Found**: a limb is drawn as a smooth tapering cylinder but stood on as a stair of flat
boards (`valley::trees::solids`), one board per 40 cm of rise -- capped at eight boards a
limb. On a long limb the cap won, and the risers between boards came to 45-65 cm, just over
the 0.45 m step (2026-10-13). A riser nobody can see is a lip that stops you dead. Walking
along every board of the fourteen trees nearest the Wood, both ways, stopped about one walk
in four.

**Changed**: a limb's boards are cut one per 36 cm of rise, rounded up, with the cap raised to
fourteen, so no riser along a limb comes near a step (35 cm and sixteen cleared the same lips
at a busiest tile of 372 boxes; 36 and fourteen hold it at 307, and its cap went from 256 to
320); and `Step, walked up onto` is raised from
0.45 m to 0.5 m, a knee on a 1.8 m body. Stops along limbs fell by a third; what still stops a
walk is the trunk, a buttress root taller than a knee, or a limb so close overhead that there
is no room to stand up on the next board (`tests/wood.rs`,
`a_limb_is_walked_along_without_stopping_on_a_lip`). Before the change it found 150 such
stops on the Great Tree alone. The Great Tree's stair test met one hop that now falls short
and catches the limb's edge; its script now climbs an edge of the limb it was hopping for, and
starts every try with nothing held. The Reaver's pinned hunt moved with the step, and nothing
else did.

**And the window through the trees is wider** (the same day, from the same play: "it's hard
to see what's going on. I don't want visibility to be part of the challenge of the forest").
What stands between the camera and the fighter is cut away six metres across at the
fighter's end, not 2.6, and half that next to the camera rather than a third
(`game::stream`, `paint.wgsl`).

### 2026-10-16 — no vines; climbs by catch and kick, and the gaps go out

**Changed** Vines are gone: the mechanic (`climb_and_ride`'s vine branch),
its knob (`Vine, climbing speed`), every place's table of them, the Great
Wood's lianas and their drawing. What they carried is climbed with the ledge
catch and the wall jump:

- **The Needle**: a stair of blocks up the south face, 4 m apart and
  zig-zagging; a landing every 40 m with a cairn every other; the chimney's
  ledges north and south by turns, 4 m apart; a lip stone in its mouth.
- **The Deep**: each shaft walled; down by a wall slide, up by ledges 4 m
  apart between its north and south walls.
- **The Hanging Stones**: a column of fifty stones 4.2 m apart (from 25 at
  7 m with vines), and a span broken by **four gullies** -- 12 m drops
  between walls 3 m apart, crossed by kicking from wall to wall
  (`sim::arena::gully`, new bench lanes measured it).
- **The broadleaves' roofs**: a hanging root with bracket fungus up it, 4 m
  apart, where each liana hung.

And the spacing rule moved: a required hop was inside the Bulwark's plain
*landing*, and is now inside its plain *catch* (`envelope::widest_caught`).
**Crags** 2.2 m → 3.6 m between ledges, 1 → 1.5 m across. **The Waterfall**
a third wider along the face (behind the falls 3.5 → 4.7 m). **The Stair**
course 2.5–4 → 3.8–5.5 m, **the Causeway** 4–5.5 → 5–6.5 m.

**Why** The owner: "remove all vines in the game. We now have ledge grabs
and wall jumps, and the vines are just awful to get stuck in. I also want you
to make some sections where the intended pathway is to wall jump ... now
that jumps are more forgiving it's worth spacing things out a bit more ...
the bigger the gaps the cooler it's going to feel." Measured off the plain
running jump: a catch is worth about a metre of distance and two of height
(Bulwark level 5.2 landed / 6.0 caught; +3 m none landed / 4.9 caught). In a
gully nobody's plain jump carries 12 m (the Dual mage's ~9 caught) and five
kicks carry everybody; the Bulwark tops out at 12, the rest make 15–18.

**Verdict** Unplayed. Every route above is climbed by every class in the
tests through one stand-in player (`tests/pilot`), which is a lower bound on
a person and says nothing about whether it is fun. Things to watch: a gully
asks you to *hold forward* while touching the wall (the stick into the wall
is a slide, which bleeds the run away) -- if players push into the wall by
instinct, the gully will feel impossible and the slide rule wants a look; the
Needle's stair is 78 catches for the Bulwark; and a dome's ring rim is not
caught from inside its hole (`Terrain::ledge_near` reads a ring's top as
its outer disc), which the lip stone works round rather than fixes.

### 2026-10-18 — the Blood mage's territory: ground, the swim, hearts, thorns and the scythe

**What changed** The owner's new direction for her: controlling territory and building
forward (`docs/design/exploration/0021_blood_mage_territory.md`, after two rounds of
options in conversation). Built in one pass:

- **Ground** (`sim::ground`, `World::ground`): patches of floor that are hers, laid by
  every move of hers where it touches, by her stains while they stand and as they fade,
  and by hearts. Patches within 2 m of each other bridge; a joined patch fades at a third
  of the rate; a lone touch is gone in 2.5 s.
- **Strong and weak**: a move started on her ground hits ×1.3 (never wider); off it, what
  it lays is ×1.5 wider and longer. An aura of essence shows she is on it.
- **The swim** on `shift` on her ground; the teleport to a stain still comes first.
- **Thralls** stronger on her ground (×1.5 bite, ×1.4 run, no drain), keeping to it;
  **Command, the Carpet, the Summon and the Blood golem are cut**.
- **Hearts** on `E`: 3× what she paid, never under 150, a thrall every 4 s for 60 of it,
  two at a time.
- The clicks are **thorns / spikes / scythe**: Thorn lash and Bramble (the Haemorrhage's
  and the Hemoplague's rows), the spikes untouched, the **Sweep** strung to three, the
  **Reap** lunge held, the **Harvest** held to its end; **Thornfall** (the wings' row)
  lands in a ring of thorns.

**Numbers moved to keep `feel.rs` true** -- each was a first guess that a property caught:

- The Reap is the table's slot 0, which `feel.rs` reads as the class's poke: its damage went
  70 → 55 (the Harvest must pay more than twice it), its mobility 30 → 60 (the committed
  move must hinder more than the poke), its hitstun 20 → 24 (no move is minus on hit).
- The Sweep's hitstun 16 → 18 (it was −2 on hit) and its reach 2.4 → 2.6 m: at 2.4 a
  fighter at 3 m was caught by the blade's thickness and a knee-high gnat was not
  (`critters.rs`, `every_move_touches_a_gnat_wherever_it_touches_a_fighter`).
- The Harvest: knockback 8 → 12 m/s (a heavy hit has to move them 1.5 m), hitstun 24 → 32,
  and a 1% cost, because every move of hers costs.
- **A swing's cost lands at the blade's end**, not at her feet: at her feet she walked it
  straight back up, and the Sweep cost nothing (`essence.rs`,
  `every_cost_she_pays_is_a_stain`).

**Moved deliberately**: her pinned hunt (`ridgeback_pin.rs`), the scripted hunter's
(`hunt/tests/pin.rs`) -- the class layer now sweeps in reach and plants a heart -- and her
movement envelope, re-searched (`tests/fixtures/envelope.txt`): the Reap's lunge and the
swim carry her further than the old kit did.

**Verdict** Unplayed. The first things to look at: whether her ground covers too much of
the arena in a long fight (the touch's 2.5 s and the bridge's 2 m are the levers), whether
the swim's 0.6 m is short enough that a fighter has to read it rather than swing at it,
and whether hearts are worth protecting -- the owner's own "not sure yet".

### 2026-10-18 — her territory, from the owner's first look: an earned heart, a heart that reads, ground drawn as one

**What changed**

- **A heart is earned** (`Player::heart_meter`, `Heart, earned by dealing` 400): every point
  of damage she deals -- counted where each hit spills (`World::spill`), with what a cast
  cost her and what a dead thrall had left spilled around it (`World::pool_blood`), and the
  eruptions, which spill nothing, counted where they land -- fills it; `E` plants a heart only
  when it is full, and empties it. A thin bar under the Well, bright when full.
- **A heart is drawn as a heart's shape** -- two lobes over a point and two short vessels --
  in a crimson burning from inside, beating and turning at head height, with a ring of
  essence round it and a faint pillar of light through it. The first one, a knot with a flame
  and roots, read as a bloodstain.
- **Her ground is one surface** (`game::claimed`): the union of every disc, marched on a
  0.3 m grid and draped 6 cm over the floor the simulation stands on. Drawn a disc each,
  every overlap was darker, and a flat disc on a town's flagstones (3 cm proud of the
  floor the simulation knows) or on a slope was partly under them.
- `SHOT_PRESS` (with `DEMO=1`) presses scripted keys for player one, so every move can be
  captured on the frame it is out; `SHOT_BLOOD=ground` stages her ground and a full meter.

**Moved deliberately**: her two pinned hunts again -- her random presses and the scripted
hunter plant fewer hearts now that they are earned.

**Verdict** Unplayed. 400 is about eight Sweeps or four spikes: a heart a fight's opening
exchange, not one every few seconds. Too slow or too fast is the first thing to say.

### 2026-10-18 — the Reaver: Gallows a drive up, a rest after the dash, the dash jump and the Fan cut

**Changed** Four things, from the owner's Reaver thread.

- **Gallows** (space + left click, floor or air) is a drive up, `Gallows,
  drives` 7 m over its wind-up and cut (16 frames, about 26 m/s), at least
  `Gallows, climbs at least` an eighth of a turn (45°) above level: with the
  crosshair level or low it climbs at that angle on the crosshair's bearing,
  pointed higher it goes exactly at the crosshair's point (`aim::rise_dir`,
  which reads `aim::sight` at the drive's length). Gravity is off and the
  arena on for the drive; after it she keeps `Gallows, keeps of the drive
  after it` 30% of its speed. It no longer throws the shadow up, blinks to it,
  bursts or dives; its hang went 12 → 0. The four Gallows knobs were
  repurposed in place (the blink's height, its reach ahead, its hang and the
  dive's speed).
- **The shadow rests after a dash collects it**: `Send, waits after a dash
  collects the shadow`, 60 frames, gates the send, the Whirl and the Rising
  whirl (`Shadow::rest`).
- **The dash jump at three quarters, both ways**: `Dash jump, keeps of the
  dash speed` 100 → 75%, and a new `Dash jump, keeps of the rise` 75% of the
  jump and the flip's hop together (about 21.8 → 16.4 m/s up). That is under
  a plain jump's 17.8; `reaver_clicks::the_dash_jump_flips_and_hops` used to
  insist on more and now pins the share.
- **The Fan wears down**: each Fan's hang is `Fan, hang each one after` 0.5 of
  the one before, on top of the airtime's own `Aerial hang, each one after`,
  and a landing does not reset it -- only `Fan, the run forgotten after` 90
  frames without one does (`shadow::fan_hang`).

**Why** The owner: "After a player dashes and collects the shadow, I need
there to be a 1 second cooldown until they can send the shadow again ... I
also want the shadow dash jump speeds nerfed to 75% of current values across
the board ... The shuriken air stall needs to diminish the more often it's
used consecutively ... And I want his jump left click in the air and on ground
to be a mid length drive upwards and at an angle (if cursor is down or around
neutral) or to where the cursor is pointing precisely (if cursor is pointing
up)". "Across the board" was read as every speed the dash jump has, the rise
included; if the rise should stay above a jump, `Dash jump, keeps of the rise`
back to 100 does it. The Reaver's pinned hunt (`tests/ridgeback_pin.rs`) was
re-pinned for it.

**The movement search moved the other way.** Re-run for the Reaver
(`tests/fixtures/envelope.txt`, her lines only), her best gaps moved
both ways: with the shared tools alone they went up on every lane (lane 0 27
to 39 m, lane 1 34 to 71), and with her whole kit some went down (lane 0 61
to 39, lane 6 89 to 66, the dash jump's cut) and some up (lane 1 42 to 77).
A 7 m drive at 45° forward, once a trip off the floor, is a lot of air
reach. Worth watching on the courses; `Gallows, drives` and `Gallows, climbs
at least` are the knobs.

**Verdict** Unplayed. Gallows' animation is still the old heave, hang and
drop (`anim/src/clips/reaver.rs`), so it will look wrong until it is redrawn
as a rising cut.

### 2026-10-19 — the Blood mage: hearts stand for good, three of them; a longer teleport

From the owner, after the screenshots. **A heart has no time limit**: it used to bleed away as
a stain does (0021 §10 gave the reason: ground nobody could take back, and a frame counter that
would overflow). The owner wants it to stand, so it now goes only when it is beaten down or
replaced. The counter is dealt with instead: every effect's age now stops at the top of its
counter rather than overflowing, and a heart's age is held a whole beat under the top, so its
thralls keep their rhythm and it still counts as the oldest. `Hearts at once` went 2 → 3 (a fourth
replaces the oldest). **The teleport to a stain** (`Teleport, to a stain within`) went 12 → 18 m:
it felt too short. Test: `territory::a_heart_nobody_beats_down_stands_for_good` (half an hour of
frames). That test also showed that a thrall standing on her ground forever would have crashed
the same counter.

### 2026-10-19 — the Blood mage: the spike becomes the finisher of a bleed

From the owner's first play of her territory. **The spike was the whole class.** It hurt and it
healed, and against a Ridgeback the winning play was to stand still and spike one spot: each
spike's hit (and its cost) left a stain there, the next spike on it erupted it for ×1.5, and
every eruption drank its stain back into her health. A loop, zero skill, and it eclipsed the
area-control kit she plays as without it (bleeds, Coagulate, hearts).

What changed, all in `tests/territory.rs`, `blink.rs`, `essence.rs`, `effects.rs`:

- **The spike spills nothing**: not its hits, not its cost. Her healing from it now comes only
  from stains something else laid -- a bleed's ticks, a thrall's death.
- **A spike that lands erupts out of its blow** (`Black spike, a hit erupts for`, ×0.5 of what
  it dealt), sized as a stain of that much would be. The owner: an eruption has to be easy to hit
  now it is a combo finisher, and spike-on-spike to make a stain to erupt was clunky anyway.
- **A bleed (230) is worth more than a spike and its eruption (120)**, as a property
  (`one_bleed_is_worth_more_than_one_spike`).
- **Eruptions spread** over 8 frames (`Black spike, an eruption spreads out over`), lighting
  stains as their edge reaches them; a lit one waits 2 frames (was 3). **Tried and reverted, the
  same hour:** an eruption setting off stains only on touch (`erupt_chain` 2.5 → 0.5 m) broke
  the core combo -- a bleeding body walking lays its stains about 3.5 m apart, and a chain no
  longer crossed the gap (`haemorrhage::a_bleeding_fighter_walking_lays_a_trail_of_pools_a_stride_apart`).
  Back to 2.5 m, but grown into with the eruption (nought past its edge on its first frame,
  2.5 m on its last): at the full reach from the first frame, five stains a stride apart all
  went up inside seven frames, which read as one carpet again. Seen in a capture
  (`SHOT_BLOOD=trail`).
- **A spike sets off any stain its disc touches**, the nearest. Caught in the same capture: a
  spike landed a metre short of the stain it was aimed at, drank it in passing and started no
  chain (`territory::a_spike_a_stride_short_of_a_stain_sets_it_off`).
- **A thrall killed leaves a stain of all it had** (was: what it had less the blow, usually
  nothing, since thralls died before they bit).
- **Her ground ×1.3 → ×1.5**, and now in a bleed's ticks and the eruptions she sets off as well
  as what she throws.
- **A heart holds the ground joined to it**: a patch still ages, but does not run out while a
  heart is joined to it through patches and stains; when the heart goes, what had run out goes
  on the next frame.
- **The Well is cut.** Finishers spend grey alone. Walking through a stain drinks only what her
  grey holds and leaves the rest -- without the Well, eating a stain at full health would have
  thrown away ground and a spike's target.


### 2026-10-19 — the Blood mage: a spreading eruption hit a creature on every frame

From the owner's play, with a replay: "any bleed into middle click on empowered ground chunks the
Ridgeback for a quarter", stronger than before the spike was reworked. **A bug, not a number.**
The creature path keeps a book of which effect struck it only for effects that are "a pass"
(`EffectKind::once_a_pass`), and a Black spike is not one. That cost nothing while an eruption
hit only on its first frame; once eruptions spread over 8 frames and asked what they reached on
every one of them, a Ridgeback took the eruption on each. Measured on a parked Ridgeback (7000
health), a bleed and one spike: **24.8% of its health off her ground, 35.3% on it; after the fix
4.3% and 6.4%.** The replay's own summary showed it too: twelve spikes thrown, forty landed.

The fix: an eruption marks each creature it struck, and meets the small bodies once, at its full
size (`monster::a_spreading_eruption_hits_the_creature_once`, which fails without it: one
eruption, six frames, 1018). **No number was changed**: with each eruption hitting once, a
bleed into a spike is back to what it did before the rework. If it is still too much in play,
the knob is the spike row's damage (100), which every eruption is a share of.

### 2026-10-19 — the Blood mage: an eruption is worth the blood in its stain

From the owner, after the fix above: "still too strong -- like detonating a minefield; the
individual spikes need to be weaker. First, confirm the damage is lower for a small pool." **It
was not.** Measured, a stain of 25, 50, 100, 200 or 400 erupted for 150 every time (the spike's
row of 100 times `erupt_damage` 1.5); only the width grew with it. A bleed tick deals 25 and leaves
a stain of 25, which a spike turned into 150 -- six times what laid it -- and a bleed lays several.

Now the blow is the blood in the stain times `Black spike, a stain erupts for (x its blood)`
(1, the owner's call): measured, 25 → 23, 50 → 48, 100 → 98, 200 → 198, 400 → 398 (a stain drains
a little before the spike reaches it). A bleed and one spike on a parked Ridgeback: **1.3% of its
health off her ground, 2.2% on it** (was 4.3% and 6.4%). The width is unchanged. Test:
`territory::an_eruption_is_worth_the_blood_in_its_stain`; `haemorrhage`'s chain test now weighs
the chain against the same frames without the spike, since a tick's eruption is a tick's worth.

### 2026-10-19 — the Blood mage: a heart's ground looked gone, and could be pushed out

From the owner: "hearts aren't keeping all territory connected to them from fading -- an
important part of the game: a home base you protect by pushing your territory forward." In the
simulation the hold worked: patches joined to a heart stopped at their last frame and stood.
**Two things undid it.** The renderer fades a patch over its last 60 frames, so a held patch at
its last frame was drawn at a sixtieth of its colour -- there, and invisible. And a full table
makes way with the patch with least life left, which a held one always was, so in a busy fight
the home base was the first ground to go.

Now the world keeps which patches are held (`World::ground_held`, a bit a slot, in the
snapshot and its hash): the renderer draws a held patch whole, and a full table makes way only
with a patch nobody holds -- with every patch held, a new one is refused. Test:
`territory::a_full_table_never_pushes_out_what_a_heart_holds`. The Ridgeback and hunt pins moved
for the hash.

### 2026-10-19 — the Blood mage: a long fight stopped making stains

From the owner: "if you keep playing long enough new bloodstains stop spawning." **A cap, and
the wrong thing giving way at it.** She could have 8 stains (`Pools at once`); past that, new
blood was poured into her newest stain, wherever it was -- so once 8 were down, nothing new
appeared where blood was spilled, and the stain that took it grew rather than drained. Walking
through a stain at full health stopped drinking it the same day (the Well was cut), so stains
lasted longer and the 8 filled for good.

Now `Pools at once` is 32 (its knob reaches 64), and past it **her oldest stain makes way**,
bleeding into her ground where it stood as a fading stain does; the new one is where the blood
was spilled (`essence::past_the_cap_her_oldest_stain_makes_way`, which fails on the old rule).

A twenty-minute run of random presses, measuring the tables, found the same shape of trouble
in her ground: 48 patches, full within a minute and full for the rest. **Her ground now holds
128 patches**, and the snapshot's cap went from 21 KiB to 22 KiB for it (the owner's call: none
of it is sent over the network, only inputs are). A heart's hold is a 128-bit mask, and the
per-frame "who touches whom" no longer takes a root.

**The size was not the cause, and 128 filled too.** Looked at, the full table was 127 patches
whose middles sat inside a bigger patch of hers -- ground laid over ground, piled up, and a
heart holding the pile for good. So a patch laid with its middle inside one of hers now grows
that one (to the widest patch) rather than taking a slot, and a patch wholly inside another of
hers is dropped each frame, the one round it keeping the longer life. The same twenty minutes
then used 58 patches at three minutes rather than 128 -- and still filled by six, every patch
held, because a heart holds what is joined to it forever and the run kept joining more. So the
last rule: **with every patch of hers held, the one furthest from any heart of hers makes way**
-- the edge of the held field, never the base -- and new ground still goes down where she
fights (`territory::with_every_patch_held_the_one_furthest_from_her_hearts_makes_way`). A
spark laid where she already has ground merges, so this is rare.

### 2026-10-20 — the camera on top of the Needle

From the owner, with a replay: "camera bugged out once I got to the top of the needle.
Wouldn't zoom out at all when facing a certain direction and when I fell it didn't follow me."
**Two bugs, both an arena-alone assumption meeting the map.** Standing on a ledge just off the
dome, looking out over the town, the arm was pulled into the back of the head: it was tested
against each solid's box, and the dome's rings are round -- the ledge was in the corner of the
top ring's box, which is air. And falling off the dome, the eye stopped at the dome's height
and stayed there for the whole three-hundred-metre fall: the roost's floor is the dome's top,
at zero in its coordinates, and the camera's floor was a plane at zero -- reached through the
Galewing, whose "top under the eye" answered zero with no part of it there. Now the arm reads a
solid's own shape, the floor under the eye is the terrain's, and a creature's back counts only
where it is (`view/tests/needle.rs`, both of which fail on the old code). On an open floor
nothing changes. One thing does elsewhere: a top no higher than the fighter's feet is floor to
the eye now, so looking up from a box or a step the eye rests on it and rides along, where
before it went into it and the arm was pulled in -- what architecture.md's "a surface to rest
on" has always asked for.

### 2026-10-20 — a cairn counts in a fight

Same climb: "checkpoints aren't working at the top of the needle." The cairn by the chimney's
mouth is on the dome's top, which is the roost, and stepping onto the ruins wakes the
Galewing; a cairn counted only in peace, so that one never did, and the fall off the dome
stood the fighter back up on the cairn 240 m up the stair. **Now a cairn is your checkpoint
whatever is going on, and rests you (health back) only out of a fight** -- so it is still
not a place to stand and heal against the bird
(`ranges::the_needles_top_cairn_counts_while_the_roost_is_awake`, which fails on the old rule).

### 2026-10-20 — the wall jump, overhauled

From the owner: "It's really hard to stick to a wall, really hard to get a wall jump, and
even when I do it's really hard to have any momentum forward while jumping, so all the
sections with horizontal wall jumps are barely possible and really frustrating (actually I just
jump over them with class abilities because every real class can just do that). ... More
obvious feedback when you're wall sliding, slower slide speed, easier to get into a slide, and
easier to manipulate or keep forward momentum (meaning momentum non-orthogonal to the wall)
while jumping."
**Changed**, each against one of those:

- *Slower slide.* `Wall slide, gravity` ×0.7 → ×0.35, `Wall slide, terminal velocity` ×0.7 →
  ×0.2 (12.6 m/s → 3.6 m/s). And a fall faster than that is **grabbed** down to it, 0.3 of the
  excess a frame (`Wall slide, grabs of a faster fall, a frame`, new) -- under a third of a full
  fall's speed within twelve frames -- rather than snapped or left at speed.
- *Easier into a slide.* Touching a wall while falling is a slide unless the stick pushes away
  from it: along the wall and let go start one now, where only into it did since the 16th.
- *Easier to get the jump.* The grace after leaving a wall 4 → 8 frames, and a press up to 6
  frames *before* the wall is kept and becomes the wall jump the frame the wall is there (`Wall
  jump, pressed before the wall and kept`, new; a new `Player::wall_press`). A press the air
  spent on the Dual mage's wing beat is not kept.
- *Momentum along the wall.* The slide keeps the run it brought (×0.99 a frame, `Wall slide,
  keeps of its speed along, a frame`, new) where it used to bleed it to the stick's 2 m/s within
  a few frames; the stick along the wall steers up to 5 m/s (was 2) and never brakes a faster
  run. The jump carries the body the way the stick points along the wall at least 6 m/s,
  scaled by the stick's share along the face (`Wall jump, along where the stick points at`,
  new): along a gully with forward held, every kick goes out *and* forward.
- *Feedback*: drawn and heard, in the same change (the slide's pose, dust at the hands and
  feet, a scrape; a kick off the wall).

Unchanged: the rise (0.6 of a takeoff), the push (7 m/s), the same-wall drop (1 m) and the
falloff (×0.7) -- the two ladder rules stand as they were.
**Why the old numbers failed**, as far as reading them goes: a slide at ×0.7 is 12.6 m/s, so
a wall reached at speed is passed in a few frames; the stick had to be *into* the wall, so a
player steering forward along a gully touched it and fell past; and the slide's grip took the
forward speed away, so the kick that followed went straight across. The gully's own doc said
as much ("a slide bleeds the run away -- forward is the stick").
**Tests**: `tests/wall_jump.rs` -- the slide is under 0.35 of a fall but over 2 m/s (it was
"a little slower, no slower than half"), a fast fall is grabbed, along and let go start a
slide and away does not, a slide keeps the run, the jump goes the stick's way, and a press
before the wall is kept.
**Verdict** open -- unplayed. To feel for: whether 3.6 m/s is now a perch in practice (it
never stops, but a tall wall is a long time to think), whether "touching is enough" catches
people brushing past a pillar who did not mean to slide (away is the way off), and whether 6 m/s
along is too much carry out of an inside corner.

### 2026-10-20 — jump sections at the Sky Road's difficulty, and two past it

**Changed** The owner: "There's a section from the needle over to the high meadow that's the
only thing resembling challenging. I want more jump sections to be closer to that difficulty,
and a few that are more difficult still than that. It's an actually fun challenge because
there's variety in the jumps and it forces you to learn class's mobility tools." With the
Bulwark no longer a mover, nothing is sized to its catch any more:

- **The Hanging Stones' column**: fifty identical stones 4.2 m apart round a six-metre square
  → forty hops round a square west of the foot, 41 → 203 m: plain catches 3–5.5 m out at
  +3 to +5 (the Champion's and the Blood mage's catch, landed by the best jumpers), twelve
  precision stones a metre across, a drop, five **high** hops of +9 m and two **long** ones
  of 12–13 m, each with a rest and a cairn in front of it.
- **The span**: four stretches of identical steps and four gullies → twenty-eight hops and three
  gullies: long hops of 14, 17 and 15 m rising 2 to 5, a zig-zag of precision stones, three
  high hops up the mountainside where the land rises a metre for a metre, rests between.
- **The Waterfall** (the main road): tops 3–4 m along the face → 2.3–2.7 m, gaps 1.5–4.7 m →
  2–6.4 m, every one still inside every mover's plain catch with half a metre to spare.
- **New, harder than the Sky Road**: **the Crown**, fourteen hops off the High Plane's floor to
  an island fifty metres over it (15–22 m onto one- and two-metre stones, two of +10, one
  rest); **the High Line**, a shortcut of seven 19–22 m hops across the Sky Road's middle on
  one- and two-metre stones.
- Every route but the Sky Road is a table of hops that says what each asks
  (`heights::Need`): plain, held to every mover's plain catch on paper and jumped by the
  stand-in player, or a tool's, held past every plain jump with its airdodge and inside the
  measured tools' reach (`tests/heights.rs`).

**Why** The Sky Road is fun because no two hops are alike and the long ones need a tool. A
column of fifty identical catches is neither. The tool hops come in two shapes so different
tools answer them: *high* (the Elementalist's stone, the Champion's vault, the Dual mage's
second jump, the Reaver's Gallows, the Blood mage's wings) and *long* (the second jump, the
vault, the Reaver's and the Blood mage's reach). The Waterfall stays plain because it is the
main road. The Needle's stair and the Deep's shafts were left alone: the stair is how
somebody without a tool yet reaches the Sky Road, and a shaft is the way out of a dungeon.

**Verdict** Unplayed. Every difficulty is a guess. `sim::envelope` measures only the Dual
mage's second jump, the Champion's vault and the Elementalist's straight-up stone; the Reaver's
and the Blood mage's tools are taken on the owner's word, so whether *they* make each tool hop
is the first thing to play. Things to watch: the +9 hops ask the Champion's vault for all but
30 cm of its height; the Crown's +10s are past the vault, so by the numbers they are the
Elementalist's and the Dual mage's; the precision
stones are a metre across, which the stand-in player lands but a person on a camera might not.

### 2026-10-20 — the wall slide seen and heard

From the owner: "It's really hard to stick to a wall ... More obvious feedback when you're wall
sliding." Nothing at all was drawn or played for a slide or a wall jump: nothing outside `sim`
read `sliding`, `wall_since` or `wall_jumps`, so a body on a slide looked exactly like one falling
past a wall, and there was no way to tell whether the stick had done anything.

**Changed** no gameplay number; the slide itself is being changed separately (slower, easier to
start). What is new is what shows it:

- **Two clips** (`crates/anim/src/clips/wall.rs`), chosen by `view::play::on_the_wall` off a new
  `interp::OnWall`, only while `sliding` is set -- falling past a wall without the slide gets
  none of it, on purpose. `wall_slide` (12 frames) is the body side-on to the wall and turned a
  little back to it, the near hand flat on the face at the shoulder and the near foot on it, the
  far leg braced and the far arm out; the hand and foot **stick and slip**, riding up the body for
  seven frames as it slides on under them and letting go in two. It loops on the simulation's
  frame and is blended in from its still frame by speed down the wall (full at 4 m/s), so a
  slide held nearly still is a still press. `wall_kick` (14 frames) is indexed by **distance off
  the face** over 1.2 m (`play::KICK_REACH`) and blends into the flight as it runs out. Both cut
  for a wall on her left, mirrored for the right.
- **The drawn body turns** side-on to the wall (`OnWall::turn`), eased by `Crossfade::turn` over
  about a tenth of a second; which way round is the way she is going along the wall, else the
  way she is looking, else one fixed by the wall so it cannot flick. The camera, the aim and the
  facing never turn.
- **Dust** (`game::scrape`) off the hand and the foot, in the face's colour ground pale
  (`look::Palette::dust`), up to 25 motes a second a contact, hanging where it was left as the body
  goes on down; a burst of fourteen off a kick. It first came out in the shade's blue and vanished
  into a shaded face, so it gives off a little of its own colour.
- **Sound** (`sound::cue::wall`): a light slap of the hand on to the face as the slide starts,
  then a `Scrape` grain every few frames -- the face's own band broken into stick-and-slip
  catches, brighter, quicker and louder the faster -- and a hard foot on the face and a short
  swing on a kick. The face's material is the solid there (`Terrain::material_of_face`, a new
  read-only query), rock on the land's own walls.

Captured with `SHOT_AT=20,6.55,7.5 SHOT_FALL=1 SHOT_PRESS=A:600 SHOT_FRAME=24 DEMO=1`, `--arena
range`: the slide pose on the tower's north face with dust off the hand and foot. In that capture
the body was falling at 14.5 m/s on the slide, near full gravity, which is the other change's
business.
**Not done** the kick's dust cannot be seen in a still capture (it lives 0.6 s of real time and the
frozen frame lays no more), and none of it has been played with a stick. The slide's judder full
size (4 m/s) and the scrape's (6 m/s) were picked against today's fall cap; once the slower slide
lands they may want bringing down to it.
**Verdict** open -- unplayed.

### 2026-10-20 — the camera keeps out of large things only

**Changed** The camera used to keep out of every box: the drawn arm pulled in, and the
aimed-from eye was held under anything hanging overhead. Now only a box at least
`Camera held off by a box this thick` (1 m) on its thinnest side and `... this broad` (4 m) on
its middle one does (`Solid::holds_the_camera`) -- walls, crags, terraces, cliffs, and the
town's buildings and props. Platforms, steps, posts, rails, thin slabs and trunks are passed
through and drawn see-through round the line to the fighter, the way the Wood's trees have been
since 2026-10-16 (`game::window`).
**Why** From the owner: the forest's camera felt right, and elsewhere it was still jerky --
stepping on and off blocks threw it around, and in a tight space with something above and below,
small mouse movements zoomed it in and out. Camera-affecting geometry should be convex, large
and smooth. Of the valley's 1,607 drawn boxes, 1,156 are small by this rule.
**Verdict** open -- to be played. Both thresholds are in the Oven (F7) to try.

### 2026-10-20 — the Champion: a press, not a held button; a tempo bar; one, two, three

**Changed**
- **Only a press throws a link.** A weapon button held down throws the one move it was
  pressed for -- held, its finisher -- and nothing after it. It used to run the string by
  itself: held, the sword threw Sword, Crescent, then Sword, Backcut, Upcut, Sword ... for as
  long as the button was down. `Fury::fresh` is the press, kept for `Chain, a press waits for
  its link` (new, 10 frames) after it whether or not the button is still down, and spent by
  the move it throws.
- **A tempo bar** under the momentum bar (`hud::update_tempo`, read off
  `sim::state::tempo`): three pips -- filled when that hit landed, a red edge when it
  missed -- and a timeline per link from where it lands. On it, in order: the Beat (pale
  gold, the sweet spot: pressed there, the next link is a true link, and it comes out at the
  first frame it may), a red stretch where a press is forgotten before the link may come out,
  a dim stretch where it is kept, a half-bright stretch where a different weapon comes out
  at once (the same one is still kept), and the open window until the string dies, cold white
  into the second hit and **gold into the third**. While the third hit or a finisher runs the
  whole bar is gold. **The same day, from a first look**: the pips' numerals went (too small
  to read, and odd), and the same weapon's mark stopped being a white tick inside the bright
  window -- it read as a mark the colours did not line up with. It is the edge between the
  half-bright and the bright stretch now, so every edge on the bar means something and the
  only line is now.
  **And simpler again, the same day**: the bar is one colour -- the colour of the hit the
  next press throws, dull, warmer, vivid for the first, second and third -- the same size as
  the momentum bar, emptying from the left, with two ticks round the Beat and nothing else.
  The pips moved under it beside *Hit:*, each in its hit's colour and empty (the game shows
  through) until that hit lands, so landing one moves the colour from the bar into the pip.
  The lost, kept and swap stretches are gone: the owner's call -- early and late is a lot to
  read off a bar, and the swing and the sound can reward it later.
- **The three hits look different.** The trail of the first is a thin outer band and never
  quite solid; the second's is the weapon's own band; the third's -- and a finisher's -- is a
  thick slab reaching further in, drawn **gold** whatever weapon threw it. A gold flare grows
  at the weapon's head through the third hit's wind-up and burns through its swing
  (`place_third_flare`).

**Why** From play: the hold "ruins the rhythm of the playstyle and doesn't seem to build
towards the third attacks ever", and the third hit "doesn't always feel fair -- I'll count my
attacks but mistime a click and not get the third". Both are the same thing seen from two
sides. A string a held button ran gave nothing to count; and with the string run on the
button being *down*, a tap let go during the last link's recovery -- a perfectly good
press, a few frames early -- was simply never seen, so the count in the player's head and the
count in the game parted silently. A kept press closes the second gap for any press within
ten frames of the frame the link may start; the bar shows the rest -- a press in the red
stretch, a whiff that owed its whole recovery (the pip's red edge), a string that ran out of
window -- so a missed third is something you can see the reason for.

The Ridgeback hunt's pin moved for the Champion (`ridgeback_pin.rs`): its random presses held
buttons, which now throw one move rather than a string. The movement search's Champion lines
were searched again (`envelope --class Champion`): three of the old programs leaned on a held
button and no longer land, and the new search reached further on every one of those lanes;
each lane keeps whichever line crosses further.

**Verdict** open -- to be played. The bar is a training aid; whether a version of it stays is
the open question. Worth watching: whether ten frames of kept press makes clicking early
feel like it "works anyway" so the Beat stops being learned (lower the knob), or whether the
red stretch shows up often enough to feel like a trap (raise it).

### 2026-10-20 — the Champion: the Beat is a rhythm, not a race

**Changed**
- **The sweet spot moved off the impact freeze** to a fixed stretch of the window for the next
  hit: `Beat, falls at` 33 % of the window, `Beat, lasts` 6 frames -- with the window at 26
  frames, frames 5 to 10 after he may act again. The same frames for every weapon.
- **The window counts from the moment he may act again** -- a landed link's earliest cancel
  (the different-weapon one), a whiffed link's end -- rather than from the end of the
  recovery. Before, a landed hammer link left 18 frames of recovery plus the 26, so the
  window was a different length for every weapon; now it is 26 for all of them, and a bar
  of it means the same thing whatever is in his hands. The cost: a landed link's string now
  dies sooner if you wait, by whatever recovery was left after its cancel.
- **Only the gap's first press counts**, judged when it is made: a press before the sweet
  spot spends it (`Fury::early`), so the link it throws -- or the next one if it was lost --
  is ordinary. The press made in the sweet spot is a true link even if its link comes out a
  frame or two later (a repeated weapon may still owe a few frames of recovery).
- **It carries through the third.** The window runs on after the third hit; a press throws
  the next string's first hit, and on the beat that first hit is a true link. The tempo bar
  drains in the first hit's colour there.
- The press held through the freeze for him (`hold_the_beat`) is gone with the freeze beat.

**Why** From play: "is the sweet spot just 'as soon as possible'? I think that's less of a
rhythm challenge and more of a spamming challenge." It was: any press inside the freeze
counted and earlier ones cost nothing, so clicking every four frames found the sword's three
frames three times in four, and the hammer's every time. The owner's rules: the sweet spot
about a third of the way through the timer; one rhythm for the class, counted from when he
may act, not one per weapon -- "a hammer is slower by virtue of the swing being slower"; and
the tempo kept through the third hit into the next first. Measured: pressing two frames into
the sweet spot every gap throws a true link on every hit after the opener for all three
weapons, the next string's first included; mashing every 2 to 5 frames and pressing as soon
as possible throw none (`champion_rework.rs`).

**Verdict** open -- to be played. Watch whether 5 to 10 frames after he may act is a beat a
hand finds, and whether the shorter window for landed links is felt.


### 2026-10-20 — only enough wall is a wall

From play, the day the slide got its pose: "Wall sliding needs to be limited to only places
where there's actually enough wall to slide on. I am getting the slide animation on very thin
platforms where I wouldn't be able to slide at all." Since the overhaul made touching a wall
enough to start a slide, brushing the side of a floating stone or a slab started one.
**Changed**: a face is a wall -- slid on, jumped off, drawn and heard as one -- only where
the solids just behind the body cover at least 1.7 m of its 1.8 m height (`Walls, a face
covers the body at least`), at its middle and 0.4 m either side along the face (`Walls, a
face is at least this wide`, 0.8 m). Stacked boxes on one face count together
(`Terrain::wall_face`). Anything less still stops the body as it always did. Pinned by
`tests/wall_jump.rs` (`a_post_or_a_short_face_is_not_slid_on_or_jumped_off`: the range's
wooden posts and its 1.5 m wall), which fails with both knobs at nought.
**Consequences** to feel for: a slide now ends when the feet are within 1.7 m of a wall's
bottom, a drop that short; the Sky Road's stones (1.2–1.5 m thick) and the courses' islands'
sides are never walls; a slab 2 m thick is a wall for the 0.3 m the body is wholly beside it.
**Verdict** open -- unplayed.
**What it cost the search** (`tests/fixtures/envelope.txt`): four stored lines had been kicking
off or sliding down the lab's ledges where the 3 m slab covered only part of the body; they were
re-searched (`envelope search --class`) and replaced, every other line kept. The Elementalist's
best onto the +8 m ledge fell from 33.4 m to 27.7 m (shared blocks 32.2 to 20.5); the Champion's
two moved by under a metre. One Blood mage line lost 2 cm.


### 2026-10-21 — the Elementalist's pushes cut her recovery

From play: "I think the elementalist's q and e should animation cancel her other abilities, or
at least somehow be able to be cast faster after they come out. It's hard to use q and e right
now because they are effectively two moves of frame data and about 4x longer effective windup."
**Changed**: `Q` (the Bolt) or `E` (Cataclysm) asked for in the recovery of any other move of
hers ends that recovery and comes out at once (`state::cancel_into_a_push`, the carpet's cancel
made general). New knob `Q and E, cut a recovery from` (0 frames into the recovery); the window
runs to the end of the recovery. Not from a push into a push. A pillar into the Bolt now puts
the line out 7 frames after the pillar's recovery starts instead of 31, into Cataclysm 24
instead of 48.
**Why** her pushes only act on what she made, so the push nearly always follows a making move,
and the long wind-up the push has is the part meant to be read -- the recovery in front of it
was just waiting.
**Safety**: the cut never makes a blocked move safe. The Fire pillar (-12 on block) cut at
frame 0 into the Bolt (22 frames start to finish, against the pillar's 24 of recovery) is -10;
everything else is longer (`a_cancelled_recovery_is_still_punishable_on_block`).
**Verdict** open -- unplayed. Watch whether a push straight out of a placement reads to the
opponent at all, and whether the cut wants a few frames' delay (`cut a recovery from`) so the
placing move is seen to finish.
**Re-pinned** the Elementalist's Ridgeback hunt (`tests/ridgeback_pin.rs`): its random inputs
press `Q` and `E` in her recoveries, which now cut them.
**What it cost the search** (`tests/fixtures/envelope.txt`): two of her stored lines (lanes 2
and 8, whole kit) pressed `Q` inside a recovery and timed a kick around the old wait; they
were re-searched (`envelope search --class Elementalist`) and replaced, every other line
kept. Both got longer: 45.6 m to 50.3 m, and 45.8 m to 49.8 m.


### 2026-10-21 — the Fire carpet hangs her into the Updraft

From play: "Right now it's still not possible or at least very difficult to get a fire carpet
into updraft where the two visually connect." Measured: off a held jump, carpet then Updraft
in the carpet's cancel window, the column came up 2 m below where she laid the carpet. Two
causes: the carpet's hang (8 frames) was over before the cancel, and the Updraft, which has no
hang of its own, cut whatever hang was left, so she fell through its 14-frame wind-up.
**Changed**: the carpet's `Aerial hang` 8 to 24 frames; an Updraft thrown inside a hang leaves
it running (`state::arm_aerial`; every other move with no hang still cuts it). Now she has
fallen about 0.1 m when the column rises, and the column runs through the carpet.
Tried: 16, 20, 28. At 16 she still fell about 0.9 m; 28 bought only about a tenth of a metre more than
24.
**Still true**: an Updraft asked for after the cancel window (6 frames) waits out the
carpet's 16-frame recovery, and she has fallen 3.5 m or more by then, about the column's
height. If the cancel window is what is hard to hit, `Fire carpet, cancel open for` is the
knob.
**Verdict** open -- unplayed.
**What it cost the search, and what it bought** (`tests/fixtures/envelope.txt`): nine of her
stored lines were timed round the old 8-frame hang and stopped landing or fell short. They were
re-searched (`envelope search --class Elementalist --budget 4000 --restarts 6`) and replaced,
every other line kept. The new lines lay the carpet three to five times in one jump: with
each hang worth 0.55 of the last, the most the carpet can hang her in one airtime went from
about 18 frames to about 53, and her reach went with it -- lane 1, shared blocks, 43.6 m to
63.2 m; lane 4, whole kit, 45.4 to 69.0; lane 7, 47.6 to 68.0; lane 9, 55.8 to 66.3. Lane 3,
whole kit, came out at 60.9 m against 62.3 stored, within what one search finds and the next
does not. **If that much float is too much for the courses**, the hang could be the carpet's
first in an airtime only, or `Aerial hang, each one after` could be steeper for it.


### 2026-10-21 — each carpet in a jump hangs her less

From play, on the entry above: "subsequent carpets in the same jump need to give diminishing
returns on the hang time so she can't stall forever."
**Changed**: the carpet's hang now falls off by the carpets before it in the same airtime alone
(`Player::carpets`, reset with `air_stalls`), at a new knob `Fire carpet, each hang after`
(0.3): 24, 7, 2, then nothing -- 33 frames in a whole jump of carpets, against about 53 under
the shared falloff (0.55). Counted on its own so that a Gale or a Cinder spray first does not
take the long hang off the carpet the Updraft is for. Every other aerial keeps the shared
falloff, and carpets still count towards it.
**The search** (`tests/fixtures/envelope.txt`): nine of her lines laid three to five carpets a
jump and fell short. Re-searched at `--budget 4000 --restarts 6`; each lane took the better of
the new line and the old one re-claimed at what it now crosses, and lane 3's whole kit takes
its shared line, as the tool does. Against this morning, before the carpet's hang was raised
at all: lane 1 shared 43.6 to 65.8 m, lane 4 whole kit 45.4 to 68.3, lane 7 47.6 to 64.9,
lane 8 45.8 to 60.3, lane 9 55.8 to 61.9; lane 3 whole kit 62.3 to 56.6, lane 9 shared 49.1
to 48.5. She still reaches further than she did: the first carpet's 24 frames are most of
it. If the courses want less, the first hang itself is the knob, at the cost of the Updraft
meeting it.


### 2026-10-21 — the Fire carpet lasts, and sinks

From play: the carpet should "last a lot longer (2-3x) and drift downward over time, eventually
settling on the ground if it started low enough."
**Changed** `Fire carpet, hangs for` 90 → 225 frames (2.5x; the slider's top 240 → 600), and a
new knob, `Fire carpet, sinks at` (0.8 m/s): every frame it hangs, each end comes down by that
much until it is the capsule's radius over the floor under it (`Terrain::floor_below`, so a
stone or a ledge catches an end), and the strip lies between its ends wherever they are
(`World::sink_the_carpet`). Over its life it comes down 3 m, so one laid from a short hop
ends up lying on the ground along the slope it met; one laid from high up is still in the air
when it burns out. Pinned by `tests/elementalist_clicks.rs`
(`the_carpet_lasts_and_sinks_and_one_laid_low_settles_on_the_floor`).
**Consequences** to feel for: an Updraft or a shot aimed at a carpet laid a second ago meets it
up to a metre lower than it was laid; a carpet on the floor is a burning strip to walk round, and
a Thermal off it throws her along the slope it lies on (flat, on a flat floor).
**Verdict** open -- unplayed.


### 2026-10-21 — the Fire pillar off a ledge, and Fissure on a raised floor

From play: "the fire pillar off of an edge has really weird aiming now. I can't seem to aim it
down to the ground below when I'm standing on a raised area", suspected to be the Reaver's
shadow edge rule bleeding into other moves; and "a charged lclick that would end up off of the
current plane doesn't get kicked at all. The stone needs to proceed as far as it can, then fall
off the edge."
**Found** the shadow's rule (`aim::walk_toward`) is the send's alone and nothing else calls it;
`aim.rs` had not changed since 2026-10-19. The pillar was under the Elementalist's own
2026-10-09 rule (`aim::grounded_kept`), which brings a placement aimed past an edge -- out of
range, or at the cliff's face -- back up to her level. Fissure had a separate bug: the run's
wall check went along the floor at exactly the height of the box she stood on, grazed its top,
and read as a wall at no distance, so a crack held on any raised floor never moved.
**Changed** the Fire pillar (tap and Strike) takes the plain `aim::grounded_path`; her stones
keep the rule. Fissure's wall check is asked `Step up` above the floor it runs on. A surge
whose run ends at a lip lets its stone go at `Fissure surge, speed` (a kick, so it hits who it
lands among), and it goes over and falls. Pinned by `tests/elementalist_playtest.rs`
(`a_fire_pillar_aimed_off_the_dais_goes_to_the_floor_below`,
`a_crack_held_toward_an_edge_runs_to_it_and_its_stone_goes_over`, which replaces
`a_crack_held_toward_an_edge_stops_at_it`).
**Consequences** to feel for: the stone let go at the lip travels on as a kicked stone does
(the Bolt's kick range), which on the proving ground's dais lands it about 9 m past the edge --
further than the hold bought; off a course's island it goes into the pit.
**Verdict** open -- unplayed.


### 2026-10-21 — a jump off Fissure's stone; one Strike per press

From play: "let a jump cancel Fissure's recovery on the stone", and the held Fire pillar "has a
really weird double-windup looking animation".
**Changed** (1) Space with her feet on a stone ends Fissure from the frame after the surge is
sent, and the ordinary jump takes off from the stone (`state::jump_off_the_crack`). Finding the
stone under her needed `stones::under_in`'s skin widened by an erupting stone's climb, as it
already was by a moving one's fall: her feet are a frame behind a top that rises 0.1--0.4 m a
frame. Measured: a jump held through leaves at 6.7 m (a jump is 5.0) and is carried ~19 m along
the surge; timed to the climb's last frame, 25.9 m, the structure jump's number.
(2) The double wind-up was the Strike held past its 60-frame charge: the cap throws it, and
with the button still down a fresh pillar began the frame her recovery ended. A click whose
charge the cap released is now spent until it comes up (`Player::spent_clicks`), for every
click of hers. Pinned by `tests/elementalist_qol.rs`
(`a_jump_cuts_fissure_short_on_its_stone_and_is_a_structure_jump`) and
`tests/elementalist_clicks.rs` (`a_strike_held_past_its_charge_is_one_strike_not_two`).
**Found later the same day** (the person's own reading): the held pillar that "doesn't come out
at all" was a *full* Strike, which spends the whole pillar and so drew nothing -- and the
button still held then threw a tapped pillar, the double wind-up above. Not the box: the
simulation struck from every box tried. **Changed**: a Strike leaving less than a burn tick
leaves its pillar for `Strike, a full one flashes for` (14 frames), never long enough to burn
(`a_full_strike_flashes_its_pillar_and_burns_nothing_more`; `elementalist_v2.rs`'s
`the_strike_is_worth_exactly_the_burn_it_takes_off_the_pillar` now allows the flash). For those
frames it is fire like any pillar -- it lights a stone, lights a shot through it, and Cataclysm
could cut it loose -- to feel for.
**Verdict** open -- unplayed.

### 2026-10-21 — the Ridgeback meets the ground: it collides, and it gets up

From play: "In the high plane the two ridgeback fight is really crazy. The ridgebacks clip
into and out of the box they start next to just by walking, their spikes and charge are
super inconsistent with how they interact with it. The collision and AI need to be fixed."
And: "every monster needs a 'get up' and 'get down' animation and move ... the ridgebacks can
get up things lower than their shoulders ... the ridgeback cannot go through other moves while
getting up, so they get a window of opportunity."

**Changed**
- The Ridgeback collides (`FightDecl::collides`, with a senses row for its body radius 1.5 m
  and step 1 m). It is fenced by discs along its length over each one's underside, stands on
  what it steps onto, and walks round a rock between it and a fighter on the floor.
- **Getting up and down** (`sim::climb`, `Doing::Climb`): a ledge over its step and under
  `Gets up onto (x shoulder)` = 1 (4.5 m) is got up in `24 + 12 a metre` frames -- 72 up the
  Sky Meadow's 4 m rock, 42 up the proving ground's 1.5 m platform -- and a drop under
  1.25 shoulders got down in 0.7 of that. Not free, open, nothing out: the window.
- A charge into a solid ends there and plays its recovery. The spray stops at the first
  solid in its lane, and is smothered thrown from against one. A move that cannot reach a
  fighter up a ledge, or whose lane is blocked, is not chosen; a fighter up a ledge is walked
  right up to.
- Placed at the start of a hunt, it stands on the highest top under its legs it could have
  got up: the proving ground's spawn is astride the east platform, and it starts on it.
- The same motion for a morph (`breed::climb`, the Oven's "Morph · Gets up onto" row), drawn
  by the game as it follows you up a step bigger than a quarter of its shoulder.
- `Solid::middle` takes a corner and half the size rather than half of each corner: a round
  solid's middle was a sixty-thousandth off after a change of frame, which the Caverns'
  Ridgebacks, now against its columns, found (`tests/valley.rs`).

**Why** The fight on the plane was a body walking through the scenery it was placed beside.
The climb is the owner's: pursuit up a box, paid for with a window.

**Pins** `tests/ridgeback_pin.rs`, every class: the proving ground's Ridgeback starts on a
platform and gets down, climbs the platforms after the hunters and walks round them. The
proving ground's tests that measured pursuit and dodging through its middle (`hunted.rs`) run
along a lane clear of the platforms now; two that stood it in the middle (`monster.rs`'s bite,
`dual_spells.rs`'s curse) stand it on open floor.

**Verdict** open -- unplayed. To feel for: whether 72 frames up a 4 m rock is a window worth
having and not a tedium; whether 42 up the proving ground's platform makes the platforms a
place to fight from; whether the walk-round reads as an animal or a robot; whether getting down
after a fighter who jumped off is quick enough to be a threat.

### 2026-10-21 — the Mireback, the Broodmother and the Siegeshell meet the ground too

From the owner, after the Ridgeback: "Turn it on for the Mireback, Broodmother and Siegeshell
too. Fix the bug you found. Small creatures I'm much less bothered about, it's fine if they have
easy safe spots for now."

**Changed**
- All three collide and keep their own footing (a senses row each, for a body radius and a
  step: Mireback 2.5 m and 0.5 m, Broodmother 2 m and 1 m, Siegeshell 6 m and 4.5 m), and get
  up what is under their reach: 1.2 m, 3.6 m and 6.5 m (their climb rows, as baked before).
- **A top is footing only where it is broad enough for the body** -- half its radius all round
  the leg. Without it the Siegeshell rode up onto every boulder it stepped over. The Hollows'
  stones are too narrow for the Broodmother to stand on: walls to her, not ledges.
- Where to look for a ledge starts from the furthest-forward part of the body low enough to
  meet one it could get up: the Broodmother's head meets a ledge before her forelegs do.
- The Siegeshell's march and the Broodmother's pull along her line are handed back to the
  ground (`Monster::keep_to_the_ground`); the march gets up what is across it. The Mireback's
  flop arcs from the floor it left to the floor it lands on, not the arena's base height.
- **The rounding bug, everywhere**: every middle of two places is `math::midpoint`, a corner
  and half the span, never half of each end -- thirteen of them, the hanging test, a den's
  middle and the Galewing's, Sandmaw's, Veilstalker's and the roaming doorways' among them.
  `tests/midpoints.rs` checks it moves exactly with a shift and fails on the old spelling.

**Pins** The Ridgeback hunts of the Elementalist and the Reaver moved for the breadth rule; no
other pin moved, and every Mireback, Broodmother and Siegeshell test held.

**Verdict** open -- unplayed. To feel for: whether the Mireback is fenced out of anything it used
to reach; whether the Broodmother finds her way round the Hollows' stones or looks stuck behind
them; whether the Siegeshell's march still reaches its siege line.

### 2026-10-22 — a walk and a run a person would recognise

From the owner: "Fix all of their gaits. Those don't look accurate at all. Read about how to
make a natural walk and run, then go do it."

**What was wrong**, against the gait literature (Perry and Burnfield, *Gait Analysis*; Novacheck,
*The biomechanics of running*): a cycle covered 1.1 m walking and 2.7 m running, so at the speeds
the clips play at the legs went at four and five steps a second -- a person takes about two and a
half walking briskly and three running. The hips were keyed six to ten centimetres low all the way
round, so no standing leg ever straightened (the reason the stride had been kept short: a low hip
runs a leg out of reach). Stance was 53% of a walk (it is 60%). The run leaned fifteen degrees
from the waist and barely kicked its heel.

**Changed** (`anim::clips::locomotion`, `sim::tuning`)
- Strides 1.5 m walking and 3.9 m running (`WALK_STRIDE`, `RUN_STRIDE`).
- **The hips ride on the standing leg** (`Step::hip_height`): at every frame as high as the
  planted foot allows with its knee bent as a real stance bends it -- a walk nearly straight at
  heel-strike, giving fifteen degrees as the weight lands, straight over the foot; a run landing
  at twenty, sinking to forty-five at mid-stance. A foot pushing off holds nothing up. A walk is
  lowest just after the heel lands and highest at mid-stance, about five centimetres between; a
  run is lowest at mid-stance and follows gravity through its flight, about six. Keyed every frame.
- A walk's stance 60% of the cycle, a run's 22%; a foot lands about a third of its contact ahead
  of the hip and leaves further behind; a run rolls onto its toe only past mid-stance, its
  standing foot levelled to the floor, and its swing kicks the heel up behind before the knee
  drives through.
- Upright: a walk leans three degrees, a run seven. The hips sway two centimetres over the
  standing foot. Arms close to the body, about twenty degrees each way walking with soft elbows,
  about forty-five running with elbows near a right angle.

**Pins** Every Ridgeback hunt re-pinned: a fighter's stride phase is in the snapshot and its
length changed. *Corrected the same day:* the phase is not the renderer's alone -- a footfall,
which a creature hears, is made on each of its half-cycles (`noise::listen`), so a fighter now
makes about a third fewer footfalls over the same ground. That is the real cadence of a step,
and what found it was a hearing bug, below.

**Verdict** open. To look for: whether the run reads as a run at fighting distance, and whether
the walk -- seen while speeding up and slowing down -- blends into it without a hitch.

### 2026-10-22 — leaning into the going

The owner, on the new gaits: *they need to lean forward slightly while moving forward, and lean
into their acceleration.*

**What changed** A lean laid over the pose by the renderer (`view::lean`, `animation.md`,
Leaning into the going). Travelling forward at a run carries the whole body four degrees ahead
of its feet, over the clip's own trunk. A change of speed leans by the angle whose tangent is the
acceleration over gravity, the way a body keeps the floor's push from tipping it over: forward
into a start, back into a stop, into a cut. The simulation reaches a run in three frames, which
read literally is a lean past horizontal, so the velocity is eased over 0.18 s and the angle
saturates at 14 degrees forward, 9 back, 9 sideways. A start leans for about a third of a second.
Only a body on its feet doing nothing but moving leans; attacks, dodges and flights keep their own
weight. The lean is from the ankles, with the hips carried forward and both feet held where they
were; where a rear leg at the end of its push cannot follow, the hips sink first and the lean
backs off after.

**Tried** The whole lean in the pelvis: the rear hip ran out of extension at the end of a run's
push and the foot slid ten centimetres. Now a third is the pelvis and the rest the waist.

**Pins** None: the lean is the renderer's, out of the snapshot.

**And a hearing bug the longer stride found** `senses.rs`
(`seeing_nobody_it_takes_its_sample_from_what_it_heard`) failed on the new stride: the first
footfall fell on the frame of a creature's glance and was never heard. A glance comes every
`glance_frames + 1` frames and a frame's noises are made after its senses, so a noise made on a
glance frame is `glance_frames + 1` old at the next one -- and the window was one shorter.
`World::heard_by` now listens over the whole interval. No pinned hunt moved.

**Verdict** open. Judged on a side view of a start, a run and a stop; to look for in play is
whether the lean into a start reads at the camera's usual distance behind the shoulder.

### 2026-10-21 — knockback between fighters grows through a round

The stun thread of 2026-09-13 (`claude/dreamy-hawking-sqnadm`, never merged), reimplemented on
main. Its freeze and input buffer reached main separately on 2026-09-26; the rest is new here.
See [stun.md](stun.md).
**Changed** a blow from one fighter to another now (1) **swells**: knockback and launch are
multiplied by `1 + hurt x (2 + 3 x the blow's share of the bar)` and hitstun by
`1 + hurt x 1`, where `hurt` is the share of the victim's own bar already gone, read after the
blow; (2) **fades through a string**: each hit taken without a turn back keeps 0.3 of the
hitstun swell the last had, never below the table (`Player::taken`); (3) is **divided by the
victim's weight**, blocked pushback included (Bulwark 1.35, Blood mage 1.05, Champion 1, Reaver
0.92, Elementalist 0.85, Dual mage 0.78); (4) leaves a launched fighter their **air control**,
with the flat speed put back afterwards so steering never shortens a launch; (5) **a grab
banks its launch** for the release (`Player::thrown`; no move both grabs and launches yet).
None of it reaches a blow from a creature, a critter or the world: `Hit::by` must be a fighter.
New Oven family *Knockback*, ten knobs.
**Why** from the owner: more and better knockback, for variety in a duel. A round that throws
people further as it goes on is an arc: the middle opens up, and the last blow is seen.
**Measured** (`tests/knockback.rs`): the Champion's hammer carries a fresh Champion 1.1 m, one
at half 2.2 m, one at a fifth 2.8 m; a fresh Bulwark 0.8 m and a fresh Dual mage 1.4 m.
**The branch's numbers were halved** for the knockback swell (+4.5 at death and +5 per blow
share there, +2 and +3 here), because main's heavy hits shove twice what they did when it was
measured. The stun swell, the decay and the weights are the branch's.
**Re-pinned** `tests/ridgeback_pin.rs`: the two new fields are in `state_checksum`. With them out,
every class's hunt reproduced its old pin exactly.
**First tried** steering for every stunned fighter in the air, as the branch had it. It moved
the Galewing's hunt (`it_throws_everything_it_has_from_the_air` never saw a Perch: a hunter
thrown by it steered somewhere else). Narrowed to launches from a fighter, like the rest.
**Verdict** open -- unplayed. Play for: whether the middle of a round throwing people twice as
far reads as the fight heating up or as the rules changing; whether the Champion's strings link
at a quarter bar where they did not; whether the Bulwark's 1.35 makes him feel planted or
merely sluggish to fight.

**Later the same day, from play**: "0 damage knockback doesn't feel like you can use it at
all" -- knockback should start greater (not much greater) and climb more slowly to where it
caps out now. **Changed** the shove's line starts at `Knockback at full health (x)`, 1.5, and
rises straight to the same ceiling at death; the launch still starts at the table, because the
air follow-ups are tuned to its height. **Measured**: the hammer carries a fresh Champion 1.6 m
(was 1.1), one at half 2.4 m (2.2), one at a fifth 2.9 m (2.8); a fresh Bulwark 1.1 m, a fresh
Dual mage 2.0 m. **Verdict** open.


### 2026-10-21 — the Reave's cut reaches back to her

From play: "the reaver's lclick doesn't seem to be consuming stacks against the sparring bot".
**Found** the Reave's dash is a fixed 2.5 m and its disc sits 1.6 m past where the dash ends,
reaching 0.1 m in front of her. Against the bot, which fights close and walks in, a Reave from
close in carried her on to it and the disc landed beyond. Her blade whiffed, the only hit was
the shadow's copy of the swing (12 damage), and a copy marks rather than spends. Against a
target standing still it landed, which is why nothing caught it.
**Changed** the Reave's volume is a flat strip from her body to the disc; everything that tests
a flat volume asks `Hitbox::flat_nearest` (one point for every other disc, so nothing else
moves). The sweet spot is still only the disc's middle.
**Measured** against the Normal bot, Reaves from 1.2 m: 6 cashed and 11 landed only the copy on
a bot in front of her; now 18 cash and none do. Three more land only the copy on a bot that
stepped aside behind her, which is the bot getting out of the way. Pinned by
`crates/hunt/tests/duel.rs` (`the_reave_spends_the_marks_on_the_bot`).
**Verdict** open -- unplayed.

**And the tests it moved** (the owner's calls, the same day). A Judgement from an empty bar
takes 76 of 1000 rather than 80: its strike shoves the victim out of its own field two ticks
sooner. Accepted as the cost of the bigger shove; `b3`'s floor is 7% rather than 8%.
`hunt/tests/duel.rs`'s `every_class_fights` no longer asks the bots to stay inside the proving
ground's walls: they go over them by their own jumps and rushes on main as well (across eight
seeds the Champion mirror spent 13,172 fighter-frames outside on main, 16,435 here; the
Elementalist's 178 and 1,587), and the test's own seed had been a quiet one. "The arena is
quite small, it makes sense they'd end up outside of it."


### 2026-10-21 — a heavy blow holds the creature too

From play: strong hits on a creature did not feel impactful. Since 2026-09-26 a blow between
fighters froze both bodies for its move's `Impact freeze`, while a fighter's blow on a creature
froze nobody, so a hammer and a sword cut landed on an animal with the same lack of weight.
**Changed** a fighter's own blow that lands on a creature (not turned by its guard), from a move
whose impact freeze is at least `Offence → Impact freeze on a creature, a move's at least`
(8 frames), freezes both of them for that freeze (`Monster::frozen`,
`state::freeze_on_the_creature`). About two dozen moves qualify: the hammer and its finishers,
the Bulwark's Slam and Grapple, the Executioner, the Plunge and Gallows, and so on. The owner's
call: both bodies, heavy hits only. Holding only the fighter would cost the hunter frames on
every hit against an animal that paid none, which the 2026-09-13 stun branch measured as making
the hunt unwinnable. Pinned by `tests/monster.rs`
(`a_heavy_blow_freezes_the_creature_with_its_hunter`).
**Verdict** open -- unplayed. Play for: whether a creature stopping mid-swing for a hammer's 9
frames reads as weight or as a hitch, and whether 8 is the right line between heavy and light.


### 2026-10-22 — stones that move, and the long climbs broken up

From the owner: "A lot of the sections are super long, as I requested, but they're repetitive
and don't give enough variety to make them interesting." For the Needle: the stair as it was
for a first section, then a moving platform, floating stones and harder jumps round the tower,
another lift, a harder section, the top, "the user shouldn't traverse but maybe half the
current height of the tower manually" -- and the same for the other long sections. Moving
stones in the challenges themselves (walls rising for a wall-jump climb, a fast stone caught at
an angle that carries you, a jump off a stone timed for its momentum), and sections where the
wall jump is the way: a tall one between two walls, and turn-arounds out of a tunnel.

**Changed**
- **Drifts** (`sim::drift`): boxes that go back and forth between two stops on a fixed clock,
  eased in and out, positioned by the frame number alone -- nothing in the snapshot, so rollback
  is untouched and `World` is no bigger. Raised into the terrain within five tiles of a fighter
  (`World::terrain`, `MAX_RAISED` 16 → 32). A body on one, hanging from it or against its side
  is carried with it before it steps (`World::carry_riders`); a body that lets go has the
  drift's velocity added (`World::let_riders_go`), and a body that comes against a moving wall
  has the wall's rise taken off, or a kick between two rising walls kept their speed once a
  kick. **A wall on its way is a lift**: the same-wall drop and the falloff do not ask about it
  while it moves (`Terrain::moving_face`); at a stop it is a wall like any other. Drawn by
  `game::stream`, one entity each, moved between the last two frames as everything is.
- **The Needle**: the stair to 40 m; a lift to 120; the round (fifteen floating stones round
  the tower, gaps 3--6.5 m, rises 2--5, five pins, a drop, a rest); a lift to 276; the crown of
  the shaft -- the shuttle (run along it, jump at its fastest across 12.5 m), the stack (three
  turn-arounds stacked, 6.5 m each), the ferry (caught sideways at 11 m/s, 62 m to the face);
  the chimney as it was. About 165 m of 353 by hand, where it was all of it.
- **The Hanging Stones**: the column's first turn as it was, a lift, **the riser** (two walls
  rising 24 m together, kicked between), a short top; the span's first stretch as it was, a
  ferry 95 m up the mountainside, two turn-arounds across the slope, a lift, the last stones.
  Eighteen hops by hand on the column where there were forty; the span's three gullies are one.
- **Measured on the bench** (`arena::bench::TURNS`): a turn-around of 6.5 m off a wall 2.5 m
  out is made by every mover and by none without the wall; 7.5 m is past the Champion and the
  Blood mage; the Reaver alone turns back unaided, up to 4.5 m. A flue of two still walls 3 m
  apart takes nobody higher than a jump (Champion 3.6 m, Dual mage 5.3): kicked while still
  rising, `p.vel.y.max(rise)` adds nothing, and the falloff spends the rest.

**Tried and dropped, the same day**
- *Moving walls free of the ladder rules always.* Two drift walls standing still at their
  stop were then an endless ladder: kicking alone climbed them at about 5 m/s. Now only while
  they move.
- *A riser six metres tall.* The best jumpers' hands reach a top six metres up from the stone
  they wait on; at nine they do not. And the stand-in player kicked up to the top and caught it,
  which is a fair way to ride it -- you kicked nine metres to get there -- so it stays.
- *A slot three metres long.* A body meeting a wall at its end has less than the 0.8 m of face a
  wall needs (2026-10-20, "only enough wall is a wall"), so the first touch was no wall; five
  metres.
- *A shuttle out and back in two-thirds of a second.* Nobody could be running across it at its
  fastest; a second and a bit, ten metres.
- *The span's turn-arounds at the mountains' foot, before the ferry.* With the column's top
  they made 67 m by hand with nothing between; and north up the slope their tunnels were in the
  land. After the ferry, and across the slope.

**Verdict** open -- unplayed. Every timing is a guess. To feel for: whether a two-second wait at
a lift is long enough to walk on and short enough not to bore; whether the shuttle's window
(about half a second of jump timing for every mover in the stand-in player) reads as a timing
challenge or a coin flip; whether catching the ferry sideways at eleven metres a second is
exciting or cheap (the Dual mage's window in the stand-in player is the narrowest, a few
frames); whether the riser, rising faster than a slide, makes the rhythm of kicking obvious or
leaves people falling out the bottom without knowing why; and whether 6.5 m turn-arounds look
like the wall is the way, from inside the tunnel. A stale see-through window: a small box is
drawn see-through when the camera's line crosses where it was at its first stop, so the shuttle
and the ferries' windows are only right there (the lifts and the riser move straight up, and
theirs are always right).

### 2026-10-22 — the Great Wood's quick ways up

From the owner: "I think the forest needs some more entertaining and artificially shortened
ways up, and sky road is fine to leave as is." The broadleaves' roofs were reached only by a
hanging root of thirty-odd fungus shelves a catch apart (127--146 m up an Elder, 67--76 m up a
Strangler); a Sentinel above its first shelf only by a tool.

**Changed**
- **A hanging root's fungus stops at a landing 36 m up** (a cairn), 3.1 m apart below it
  where it was 3.9 (`wood::LANDING_UP`). Over an Elder's landing, **an updraft** to four metres
  over the lip (`valley::Vent` has a foot now, so a column can rise from a ledge; the map keeps
  its own, `Atlas::vents`, and `game::stream` draws them). Beside a Strangler's, **a spring**: a
  drift that shoots up and stops nine metres under the lip, so the way on is a jump off it
  while it rises.
- **A hoist** (a lift's pair of cars) up four Sentinels, from the first shelf to one level with
  the highest, searched out round each trunk for a column clear of every tree.
- `Updraft, rising speed` 8 → 16 m/s: at 8 the tallest Elder's was fourteen seconds of floating.
  Nothing else in the valley has an updraft.
- The Hanging Stones' lifts were written at 75 frames a metre where 7.5 was meant: the column's
  took 77 seconds. Now 8 up and 5 down (about seven and a half metres a second up).

**Tried and dropped, the same day**
- *A spring stopping ten metres short, at 8.6 m/s.* Only the Reaver, the Elementalist and the
  Dual mage made it on every Strangler; at nine short and twelve metres a second every mover
  does.
- *Clearing a column of every roof.* It cleared the next Elder's as well, and one updraft rose
  straight under it; now only the tree's own roof, which the column rises beside.
- *A landing 2.2 m across.* Its cairn left no room to climb up from its edge.
- *Shelves four metres apart.* The Champion missed a catch of four off a shelf with no run-up.

**Verdict** open -- unplayed. To feel for: whether the updraft's drift in over the lip reads
(the column is a faint cylinder); whether the spring's timing is legible -- a jump too early
falls short and too late is off a stone already slowing -- and whether a fifth of a second for
the Champion is a skill or a coin flip; whether the hoists make the Sentinels' crowns a place
people go.

### 2026-11-04 — the Blood mage: the world bleeds, slice 1

**Changed** Her clicks, her aerials and her takeoffs
([exploration/0038](exploration/0038_blood_mage_the_world_bleeds.md), slice 1;
[kits/blood-mage.md](kits/blood-mage.md) §"The world bleeds"). Left is the Red Hand -- Rend
tapped and strung to three, Seize held. Middle raises a pool of hers into a spike, and on bare
ground does nothing and costs nothing; the spike launches whoever is over it, her too, and
stands for two seconds as a plant that is solid and lashes. Right is the Sweep tapped (which now
cuts the floor in front of her: a pool) and the Cast held -- the scythe's head on a chain, which
embeds in a fighter (bleed, slow, leash), a creature or the world (a pool), wrenches free and
drags home reaping her stains and plants, or is zipped to on a second press. The air row is the
floor row. Space + click is the Rising rend, the Rising spike (a pool at her feet raised under
her) and the Rising reap (cuts the floor she leaves). Cut: the Thorn lash, the Bramble, the
vines, Thornfall, the Reap and the Harvest, the spike's tiers and the Crimson cascade, the
Stake, the Upheaval, and the teleport to a stain on `shift`. The rows were retuned, not
renumbered; 30 knobs appended to the Blood mage's section.

**Why** The owner (2026-11-03): the left and right clicks felt unimpactful, spiking their feet
was still the best play, and her jump-left-click blinked her along an area spell. 0038's law --
"it is not possible to change without bleeding" -- makes the scythe the thing that sows, the
spike the thing that grows, the scythe again the thing that reaps, and frees her movement from
hurting anybody: there is always floor to cut.

**Numbers, first guesses** The spike's row 100 → 60 (an eruption is still worth its pool); its
rise is the pool's, 8 f for 30 or less, 16 f at a fighter's 110, 20 f from 250. The Cast 28 (not
0038's ~40: it is slot nought, the poke the feel properties read, and the spike's 60 has to be
more than twice it) at 40 m/s to 16 m, held 45 f, a 12 f stagger and a 6 m/s shove on the wrench, home at 20 m/s; the
zip 30 m/s, keeping 75%, a jump in its last 6 f. Rend 25 at 1.6 m in 5 f; Seize 1.8 m, slammed
40 or impaled 50 and the plant's blood. A plant lashes 12 every 30 f within 2 m; reaped, 30 and
its blood in an 8 m cone. The floor a Sweep cuts bleeds 25.

**Design changes the properties record** `feel.rs`'s *every class has a move that carries the
body* measures her zip now, not the blink to a pool. Its *the Blood mage pays for everything*
and *the lockout leaves something faster to do* skip her four rows no button throws
(`moves::blood::thrown`: the reaped thorns, the lash, Seize's two endings), which are what a
thing she made does, never pressed. For slot nought as the poke and slot one as the committed
move, the Cast walks at 40% and Rend at 20%, Seize's row stuns 30 (its endings' own), and the
Rising reap recovers in 12. `effects.rs`'s *the spike takes long enough
to be seen coming* is held at a fighter's pool (16 f): a small pool rises in 8, inside reaction
time, and is a small blow. `essence.rs`: a spike on bare ground costs nothing. `broodmother.rs`'s
slam window: her standing reach is the scythe and the Red Hand, so she reaches the slammed sacs
with the Cast, as the Elementalist does with her shots. `haemorrhage.rs` measures the bleed off
the Cast's bite, the head taken off, and its chain test wants two eruptions where it wanted
three: a bleed tick's small pool rises in 8 frames, before the trail is as long.

**The movement search, re-run for her** (`envelope -- search --fixtures --class Blood_mage`,
the search's Blood mage tools now the Cast at a point and the zip; her fixture lines replaced).
Widest gap off the runway, shared blocks / whole kit, by rise:

| rise | -8 | -4 | -2 | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 8 | 10 | 12 | 16 | 20 | 30 | 45 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| before | 33.7/33.7 | 32.3/34.3 | 33.7/34.4 | 35.9/35.9 | 33.1/33.1 | 36.1/36.9 | 33.0/33.6 | 13.7/15.2 | 12.3/18.9 | 14.0/14.7 | -/- | -/- | -/- | -/- | -/- | -/- | -/- |
| after | 23.9/25.3 | 21.7/21.7 | 19.6/21.8 | 17.4/17.4 | 15.2/30.5 | 17.6/17.9 | 15.6/17.3 | 13.1/49.7 | 11.1/36.5 | 9.0/10.9 | -/36.2 | -/- | -/- | -/11.1 | -/23.6 | -/- | -/- |

The shared blocks lost a third at the low rises: space and a click found Thornfall's burst along
the aim, which is cut. The whole kit gained where the zip reaches a lip -- 50 m at +4, a ledge
at +8, +16 and +20 she never reached -- and her own kit is now most of her reach rather than 5%
of it. A search is a lower bound, and this one is 1,500 runs a cell.

**Tried and dropped, the same day** *The spike's disc at 1.2 m* (was 2.2): a small stain's
eruption no longer reached a fighter walking off it, and the bleed-then-spike chain stopped
catching them. Back to 2.2 -- the problem was that it came up anywhere, not how wide. *The world's
blood drinkable*: a Sweep's cut in the floor and a walk through it refunded every cast's cost
for nothing; the world's blood is a pool to raise and never a heal.

**Verdict** open -- unplayed. To feel for: whether the Cast's 12-frame window plus its own
startup reads as committed or as slow; whether the leash is felt, since it holds against the
other's last position and only stops the one walking away; whether the zip's carry and banked
jump make her a mover worth a course; whether Seize's unblockable grab is the brawler's answer
or a panic button; whether a plant's lash at 2 m is cover or clutter.

## 2026-11-06 — Blood mage: the world bleeds, rebuilt from play

**The owner played slice 1**: "Very little of what you built is anything like what we talked
about." The tether erratic and barely drawn, the zip "a few inches", the jump scythe low,
everything still costing health when 0038 said only growing would, the spike dead off a pool,
plants small and gone in two seconds, the claw invisible and the grab a light tap. Every one of
those was measured in the simulation before it was fixed, by playing her the way a player does --
the second press early, the button held -- and the measurements are in
[kits/blood-mage.md](kits/blood-mage.md) §"From play, 2026-11-06". The short of it: the zip
dropped a press made before the head bit, and the Sweep's step under the hold was the "few
inches"; the head came home along the floor; the Rising reap's lift of 11 m/s peaked at 1.4 m;
every row still had a cost; the eruption that raised a plant drank its own pool, so a bare-ground
spike would have refunded itself; and the Red Hand had no trail because the renderer skipped every
swing of hers to leave the scythe's alone.

**Changed**: the scythe and the Red Hand free, the spike paying what its pool lacks and its plant
holding that as grey that does not fade; the spike anywhere; a queued zip, stopping beside a body
and carrying on past the world; the head home along its chain; the Rising reap at 23 m/s (6.2 m),
the Rising rend at 16 (3.0 m), the spike under her at 21 (7.5 m); plants ×1.3 a stone for 15 s
with thorns drawn; Rend 42/63/119 at 2.6 m with a new clip and claw streaks; Seize lifting them
1.6 m for 18 frames and then bringing them down for 110 (140 onto a plant) with a new clip.
**Tried and changed the same day**: the string's third claw at ×1.8 with Rend at 48 came to 278
over three claws on her ground (48, 72, 158) -- the ground's ×1.5 stacked on it; ×1.5 at 42 is
224. Her own spike's launch at 24 m/s threw her 9 m; 21 is 7.5.

**The movement search, re-run for her** (her fixture lines replaced). Widest gap off the
runway, shared blocks / whole kit, in metres, by rise, against 11-04's:

| rise | -8 | -4 | -2 | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 8 | 10 | 12 | 16 | 20 | 30 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 11-04 | 23.9/25.3 | 21.7/21.8 | 19.7/21.8 | 17.5/17.5 | 15.2/30.5 | 17.6/17.9 | 15.6/17.4 | 13.2/49.7 | 11.2/39.3 | 9.1/10.1 | -/36.3 | -/- | -/- | -/11.1 | -/19.0 | -/- |
| 11-06 | 32.1/34.7 | 28.4/33.1 | 27.0/29.9 | 25.7/33.8 | 24.8/28.0 | 26.3/62.1 | 22.6/50.0 | 21.9/56.1 | 15.0/43.3 | 14.8/14.8 | 18.1/45.3 | 14.7/40.7 | 12.5/33.9 | -/58.2 | -/- | -/18.0 |

The lane numbers in the fixture are these rises in order. The shared blocks gained a third
everywhere -- the Rising rend and Rising reap are real takeoffs now -- and the whole kit reaches
+10 and +12 for the first time. +20 lost its line (19.0 m) and +30 gained one (18.0 m): a search
is a lower bound, and this one did not find the old route again.

**Process**: slice 1 was handed over on green tests the builder wrote from its own code -- the
zip test let go of the button, waited, and pressed again, which nobody playing does -- and with
the play check (D3) set aside on the builder's own call. `cargo run --release -p sim --example
kitcheck` now plays her against every promise and prints the table; D7 in
[delivery.md](delivery.md) is the rule that came out of it.

**Verdict** open -- to be played. To feel for: whether the queued zip ever takes her somewhere
she did not mean to go; whether a free scythe and a free hand make the plant's price the only
decision, as meant; whether Rend's string is too much from a class with a heal.

## 2026-11-07 — Blood mage: round three, the owner's tweaks

"This is better. A few tweaks." The asks, the owner's answers to three questions (the grab onto
the chain; the claw feeds plants; the charge-jump), and what was built are in
[kits/blood-mage.md](kits/blood-mage.md) §"Round three". The promises were written first, as a
card in exploration 0038 and as lines of `kitcheck`, and every one was measured before
handing over.

**Tried and changed the same day.** The charge-jump at ×1.6 lift went 7.6 m up and over a
fighter in its path -- "go further" was the ask, not higher; ×1.1 lift and 22 m/s along is
18 m on and 3.6 m up, and it hits what it meets. The chain first claimed the whole frame while
left was held, which froze the Cast on its first active frame and threw the head again every
frame: it claims the buttons now and never the frame. Found by filming it, not by the tests.
The throw and claw clips first broke the motion ceiling (a hand 0.39 and 0.42 m in a frame):
a smaller turn and a linear ease.

**Verdict** open -- to be played. To feel for: whether the arc makes grabbing a moving fighter
harder than the line did; whether the zip's pull feels mechanical; whether the shrike's 5 m/s
is too easy to trigger off any knockback; the Red claw's 54-frame charge.

**The movement search, re-run for her after round three** (her fixture lines replaced; the
search's zip moved to a tap of left, since right click now calls the head home). Widest gap,
whole kit, in metres, before the physical head -> after:

| rise | -8 | -4 | -2 | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 8 | 10 | 12 | 16 | 20 | 30 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| before | 34.7 | 33.1 | 29.9 | 33.8 | 28.0 | 62.1 | 50.0 | 56.1 | 43.3 | 14.8 | 45.3 | 40.7 | 33.9 | 58.2 | - | 18.0 |
| after | 34.7 | 39.0 | 34.9 | 65.6 | 30.7 | 29.2 | 42.4 | 35.5 | 36.5 | 14.8 | 44.8 | 18.2 | 29.3 | 27.2 | 31.2 | - |

Level and downhill she reaches further; on some climbs (+2, +10, +16) much less. A search is
a lower bound, so some of the drop may be routes it did not find again, but a weighted head
that falls is a real cost on a high lip: **a trade the owner should judge in play** -- the
head's fall (`Cast, the head falls at`, 28 m/s²) is the knob that buys it back.

## 2026-11-08 — Blood mage: a held click is one move, and does not repeat

From play: "Both l and r click, when holding, the short version comes out then the long one.
That's not right, it's one or the other" -- held, Rend and the Sweep wound up and then became
the Red claw and the Cast -- and the click held through a Cast threw it again every forty
frames, the new head replacing the old, which is also what made the zip seem to vanish. The
press now opens a hold that is neither yet, the Dual mage's rule: let go inside
`hold_from` and the tap begins, its wind-up shortened by the frames held; held to it, only the
held move. A held move's button is spent until it comes up (`Garden::held_spent`). Held by
`tests/world_bleeds.rs` (`a_held_click_is_the_held_move_and_never_the_tap_first_nor_again`).

Her movement-search lines re-recorded. Whole kit, by lane, against 11-07's: 34.7/45.6,
39.0/51.4, 34.9/61.2, 65.6/39.1, 30.7/42.1, 29.2/23.5, 42.4/34.6, 35.5/31.9, 36.5/31.8,
14.8/19.8, 44.8/25.0, 18.2/51.0, 29.3/13.2, 27.2/24.1, 31.2/33.2 -- as much search noise as
anything (the search is random and a lower bound), so read nothing into one lane.

## 2026-12-08 — The creature band: what a fighter's damage is worth on a creature

**Why** Blind testers fighting the Brackenmaw (7000 health) called the Dual mage
hopeless: 38 of 7000 a hit. The governed hunter agreed (24 seeds a class,
`cargo test --release -p hunt --test brackenmaw every_mover -- --nocapture`):

| class | won | won fight s | mean a hit | dealt/s | taken/s |
| --- | --- | --- | --- | --- | --- |
| Champion | 92% | 214 | 112 | 32.3 | 2.6 |
| Shadow Reaver | 8% | 211 | 90 | 32.9 | 5.9 |
| Elementalist | 100% | 76 | 58 | 92.3 | 4.4 |
| Blood mage | 21% | 126 | 53 | 18.6 | 9.7 |
| Dual mage | 0% | - | 37 | 1.7 | 4.5 |

The page's target is "wins about two in three, a won fight of two to four
minutes" (`docs/world/creatures/brackenmaw.md`).

**The Dual mage's number was mostly an instrument fault.** Traced frame by
frame: she landed her first autos, both bars climbed to 100/100, and from then
on she stood in reach and threw nothing for the rest of the fight (9 hits in
170 s). With both bars full no auto "keeps her level" (`keeps`), so
`Hands::hands_level` stripped the attack; the Judgement or Abyss `punch` had
asked for instead (it lets the pair through on "both majors affordable") was
stripped by the same function, which only let through a cast that `keeps`. 43
finishers were counted and not one started. Fixed in the hand
(`pair_open`, `crates/hunt/src/class.rs`): the level hand lets the pair
through on the condition `punch` presses it on. Dual mage alone, no other
change: 0% -> 29% won, 1.7 -> 40 dealt/s (Champion's 32). Her autos at 19 a
hit are still a third of the sword's 64; it is the majors (200) that carry her.

**Changed** One mechanism: `tuning::creature_worth(class, damage)`, six Oven
knobs `Creature worth / <class>, damage on a creature (%)` (default 100),
applied where a fighter's damage reaches a *creature*: `Monster::take_blow`
(every blow, bolt, shard, gust; not for a blow with no fighter behind it), the
bleed tick, the curse tick, the purge, and the Elementalist's fire scorch.
Never between fighters (versus does not pass through it: `versus-check`
holds). **Not applied to critters** (nine separate call sites through
`pack::hurt` / `pack::struck`, not touched: a pack's small bodies are as they
were).

**Tried** (Brackenmaw, 24 seeds; Champion 100 throughout; Reaver / Elementalist
/ Blood / Dual):

| try | Reaver | Elementalist | Blood | Dual | read |
| --- | --- | --- | --- | --- | --- |
| 150 / 40 / 150 / 100 | 25% | 29% | 29% | 29% | Elementalist too low (31/s, 214 s); the rest limited by what they take, not by what they deal |
| 150 / 55 / 280 / 130 | 25% | 75% | 79% | 46% | **reverted**: Blood 280 is 109/s -- her bleeds and pools feed on a faster fight, so her share is far from linear (a won fight 40 s) |
| 150 / 55 / 170 / 130 | 25% | 75% | 62% | 46% | |
| 180 / 55 / 140 / 150 | 50% | 75% | 29% | 88% | **reverted**: Reaver 76/s (2.4x) is outside the band; Dual 57/s overshoots |
| **160 / 55 / 160 / 140** | 42% | 75% | 50% | 75% | kept |

**Kept** Champion 100, Reaver 160, Elementalist 55, Blood mage 160, Dual mage
140 (Bulwark 100, not a mover). Against the Brackenmaw, 24 seeds:

| class | won | died | won fight s | mean a hit | dealt/s | taken/s |
| --- | --- | --- | --- | --- | --- | --- |
| Champion | 92% | 2 | 214 | 112 | 32.3 | 2.6 |
| Shadow Reaver | 42% | 14 | 90 | 144 | 65.2 | 7.5 |
| Elementalist | 75% | 6 | 147 | 31 | 46.7 | 4.5 |
| Blood mage | 50% | 12 | 80 | 120 | 38.7 | 9.6 |
| Dual mage | 75% | 6 | 123 | 57 | 54.4 | 7.2 |

Four of five sit in 0.6x-1.6x of the Champion's dealt/s; the Reaver is 2.0x
(65/s) -- taking it to 150 puts her at 52/s and 25% won, so the choice was
between the band and the win rate, and the win rate was taken. Mean a hit is
a per-frame figure (a bleed or a held ability counts every frame it hurts), so
the Elementalist's 31 and the Dual's 57 are not comparable with a sword's.
Win rates are not 2/3 for the Reaver and Blood mage because they are limited by
what they *take* (7.5 and 9.6 a second against 1000 health: 100-130 s to live),
which a damage share only trades against: it is the hunter's hand and the
kits' defence to look at, not this knob. Won fights run 80-215 s: the page's
two to four minutes holds for the Champion and Elementalist only.

**Ridgeback** (12 seeds, the same hand; before = hand fixed, knobs 100;
the lead's original hand lost 12/12 for all three mages, and the Dual mage's
hand fix does not change that there):

| class | before won | after won | before dealt/s | after dealt/s |
| --- | --- | --- | --- | --- |
| Champion | 33% | 33% | 57.1 | 57.1 |
| Shadow Reaver | 50% | 67% | 102.6 | 138.6 |
| Elementalist | 0% | 0% (2 fights unresolved in 10 min) | 9.3 | 8.2 |
| Blood mage | 0% | 50% | 11.7 | 82.2 |
| Dual mage | 0% | 0% | 11.4 | 19.8 |

The Ridgeback is a different shape of fight (a small beast the Champion kills
in 65 s) and the classes' relative strength there is not the Brackenmaw's: the
Elementalist gets worse (the 55% that brings her down to 75% against the
Brackenmaw leaves her with nothing against the Ridgeback), the Dual mage
better and still losing. **A per-class share on every creature is a blunt
tool: it fits one beast and moves the others.** If the band is to hold across
the bestiary the next step is a share per species (a species' own row) or
the kits' damage, not a bigger knob here.

**Verdict** kept, open. The Dual mage's complaint was the hand first and
the damage second; the knobs bring the five movers inside one band on the
Brackenmaw, not onto one win rate.

## 2026-12-12: going up steep ground (answer A: the camera rises, the limit is a band)

The owner, playing `--underfall`: "you can progress part of the way up a steep
slope then just stop, the camera gets all tight up to the character and it's
hard to see, and it just feels off." Reproduced with `cargo run --release -p
view --example slopewalk -- walk underfall X Z` (and `scan`, `probe`, `cost`).

**What the body does.** Straight up land it walks at 7 m/s to the foot of the
slope, climbs 2 to 3 m, and stops dead where the gradient's larger component
reaches `terrain_steepest` (1.05, 46 degrees): the next step is on footing
that is too steep, so `too_steep_to_climb` takes it back and zeroes the
velocity. Standing there it neither slides back nor jitters (the slide only
acts on ground already past the edge, and the body is a hair short of it).
Every mover does the same on foot: the stop is on the land, not in a kit.

**What the camera does.** Looking along the slope is looking up 45 degrees,
which the zones read as the sky: the sphere shrinks onto the head, and the
bubble that lets the eye back out of it measures the floor *under the
fighter* -- nothing, standing. So the eye sits 0.64 to 0.77 m from the
fighter's middle and the body is faded away entirely. The arm's pull-in is
not involved (its fraction stays 1.0): the land is never one of its solids.

**What was built.** Two things, each behind one knob:
- *The camera.* `Eye bubble, floor read this far behind on land` (6 m; 0 is
  off) reads the floor behind and downhill of a fighter on the land, so the
  bubble has room; `Eye bubble, may rise this far instead of coming in`
  (3 m; 0 is off) raises the eye off a close floor rather than shortening
  the arm. At rest on the three slopes the eye is 4.8 to 5.2 m out (4.5 m of rise: 6.3 m, but the fighter is pushed off the bottom of the frame) and the
  fighter fills a third of the frame (it was hidden at 0.77 m).
- *The limit as a band.* `Slope band, width under the steepest` (0.35; 0
  switches the whole band off): slower from 0.70 up, a scramble at 25% of a
  walk from 60% of the band, and `Slope band, slide back past the edge`
  (**shipped at 0**: at 2.5 m/s it moved the Ridgeback pin for the Shadow
  Reaver, and was left for the owner to decide).

## 2026-12-12: going up steep ground, the pick (slope-final)

The lead picked A's camera and band, C's scramble and B's mantle and footing
query, and one more thing: the slope limit is the same in every direction.

**Shipped on.** The camera that rises (A, `EyeBubbleBehind` 6 m, `EyeRise`
3 m); the slope band (A, `SlopeBand` 0.35, slide-back 0); and **one limit in
every direction** (`SlopeRound`, a flag, on). `Terrain::downhill` and
`Terrain::grade` read the slope per axis, so ground whose fall line runs
diagonally was climbable up to about 1.4 times `terrain_steepest` and the way
you faced decided whether you moved. They now compare the gradient's whole
length (`Terrain::steep_by`), and the band reads the same measure (the ground's
gradient where it was the step's rise over run). Measured over the Underfall
and its surroundings on a 2 m grid, 25,749 of 765,000 land points (3.4 % of
the land, 4.4 % of what was walkable, 12 % of the steep ground) were open on
the diagonal only, none steeper than 1.48. No test and no versus pin moves
(`scripts/versus-check.sh` PASS); the one test that did, `mantle.rs`, picked a
lip by a footing read that changed, and now takes the first lip a straight
walk is carried over. Off, the flag is the per-axis reading as it was.

**Shipped off.** The scramble (C, `TerrainScramble` 0, `TerrainScrambleSlow`
30 %): ground to a slope of 2.0 is climbed at a pace that falls with the
steepness; the rim of a place fought on alone is held at the old limit. It
leads on from the band: with the band on the scramble starts from the
band's scramble pace (25 % of a walk) rather than from a whole walk, and never
ends faster than it, so the edge of the walkable ground is one taper into the
scramble, not a wall at 1.05. The mantle (B, `MantleHeight` 0, reach 2.5 m):
up to 2 m in one frame, needs a feel pass. `Terrain::footing_at` says Walk,
Mantle or Wall for the Look lead; it reads the same limit the walk does
(wall above `terrain_hold` when the scramble is on, the whole-length
measure when the flag is on).

**Scramble on, what fails** (nothing else): `stations::a_station_is_jumped_to_not_walked_to`
(Ashwood is walked up from the foot of its way), `underfall::a_fighter_starts_on_the_lip_and_walks_it`
(the Lip is walked off its back), `underfall_catch::every_fall_off_the_way_down_is_free`
(5 falls of 10 m: the Lip's edge from (89.8, 19.8) is now walked back up
and over), `valley::a_mountainside_is_a_wall` (88 m jumped up a mountainside).
The world needs the Lip's back and the map's mountains held by real walls or
steeper land (rims) before it is on; this is the owner's decision.

## 2026-12-15: the scramble and the mantle are taken out; a rise is capped

The owner: "Slow climb like with vines is not an option ... Climbing means
jumping and dashing." Out entirely, not off: `TerrainScramble`,
`TerrainScrambleSlow`, `terrain_hold`, `scramble_speed`, the scramble branch of
`too_steep_to_climb`, `Terrain::holds`, `MantleHeight`, `MantleReach`,
`Terrain::mantle_ahead`, `tests/mantle.rs` and `SHOT_SCRAMBLE`. Kept: the
camera's rise, the band (`SlopeBand`), `SlopeRound`, and `Terrain::footing_at`,
now `Walk` or `Wall` against the live limit. The rim is held as it was
(`tests/rim.rs` as before the slope work).

**The camera's rise is held to a share of the eye's distance** (`EyeRiseShare`,
0.15). A rise drops the fighter down the screen by rise over distance, so at
3 m the head sat a fifth up and the feet off the bottom on steep ground. At
0.15 the head is about a third up and the body is in the frame
(`docs/world/pictures/slope_look_*`); 0.25 and 0.2 were tried and left the
boots on the edge. The eye is `eye_under` for the drawing and the aim alike, so
the aim moves with it by construction.

## 2026-12-17: a chase has an end

Two blind walks had the Brackenmaw on a Novice for about four minutes, re-finding
them at two to six metres after every escape. It saw through walls (its
perception filter was "awake") and it only calmed when nobody was within 120 m.
One rule now (`sim::pursuit`, the same for the Brackenmaw and every bred
creature): out past the leash from home, a chase that has run its stamina with
no blow landed, or the quarry out of its senses for its memory, and it gives up
and cannot begin another for a cool-down. Brackenmaw defaults: leash 120 m,
stamina 2400 f, memory 480 f, cool-down 3600 f, sight 90 m, feel 4 m. Bred:
60 m, 1800 f, 150 f, 1800 f. A stamina of 600 f was not tried; 2400 f is long
enough to be frightening and short enough to end before a second take.
Tried and not done: the clock refreshed by seeing the quarry (a fighter who
stays in view would never be let go). The leash is from home, not from where the
chase began, so the rule keeps no position (nothing to shift, six bytes a
creature).

## 2026-12-18: a level look hits what is in front of the swing

22 of 40 blind replies looked below -50 degrees to fight a gnawer. The cause is
the boom camera: at 1-2.5 m its ray passes through a knee-high body only at about
-57 to -75 degrees, and from level to -45 it goes over the back, so `stands_at`
said "a fighter" and the swing flew over the gnawer (`play/tests/close_aim.rs`).
A standing swing now stoops to `aim::swing_stands`: the body the crosshair names
if it is in the swing's reach, else the nearest body in reach along the facing
within `SwingBand` (0.6 m past its half-width), fighters included. Only fighters
standing: unchanged. Considered, not built: a camera-ray-by-angle pick (ray code
beside the ability, and it picks the wrong body when two are close).

## 2026-12-20: water has a depth, and over a head it is swum (`sim::water`)

The owner: "This isn't a game about swimming... It is very clearly unfinished to
simply walk into the water with no resistance, and keep walking along the bed
with normal land traversal movement." Four of four blind walkers crossed the
Underfall's lake by its bed (`docs/world/playtests/round9`). The smallest honest
water, from one question, `Terrain::water_depth_at(x, z)` (the land's water
level minus its height; none on dry ground and in a fight arena, which holds no
depth):

- **To the knee (0.45 m): land speed.** Marsh edges and the 0.7 m shallows
  (knee deep, ankle at their rims) are as they were.
- **Knee to waist: slowed, eased in.** Full pace at the knee, 0.6 of a walk at
  the waist (0.9 m), then down to the swim's pace at 1.6 m. A wader at 0.7-0.8 m
  walks at about 0.8 of land speed.
- **Over its head (1.6 m): it swims.** No state: derived from where it is
  (`water::afloat`). The feet hang 1.3 m under the surface, the head above;
  the body comes to that line at 5 m/s from the bed or from a fall (a fall into
  deep water is soft: never footed, so the fall rule never meets it, and
  `water::buoy` restarts the fall at the surface). It moves at 0.3 of a walk
  (2.1 m/s), no sprint (there is none). **It cannot attack, dodge, guard, use an
  ability or jump**: a swimmer's step (`state::swim_the_water`) returns before
  any of them is read, so no click or key does anything. A move already under
  way when the water closes over it runs out; the body is held at the surface
  through it. **Climbing out**: onto ground within 0.8 m over the surface at the
  edge (a bank, a stone), lifted in one step, looked for a body's width ahead; the
  shallows need no lift (the bed rises into the wading depth and it walks out).
- **Creatures on foot** refuse a step into water over 1.6 m, unless it is
  no deeper than where they stand (`valley::roam::ground_step`, the one rule of
  their roam and steering), so what is in water can always walk out. Bred
  creatures keep their own medium rules (`breed::place`); water creatures are
  not this change.
- **The rig's goto does not path along a bed**: the reach grid will not step into
  deep water (and says "deep water (N m, over a head: it is swum, not walked,
  and goto does not swim)" when that is what shuts the goal), and the planner's
  straight run and landing tops stop at it, unless the body is already in it.

Knobs, group Water: `WaterKnee` 0.45, `WaterWaist` 0.9, `WaterWaistSlow` 0.6,
`WaterSwimFrom` 1.6, `WaterSwimSpeed` 0.3, `WaterFloat` 1.3, `WaterBuoy` 5,
`WaterClimbOut` 0.8, `WaterClimbReach` 0.2, `WaterRoamDeep` 1.6.

Tried and left: swimming with a dead stop in the stick's absence (a drift
would be a second velocity to snapshot); a jump out of deep water (none: the
climb at an edge is the way out, and a swimmer cannot hop the bank); `grounded`
held true while afloat (the land's step-down snapped a non-free body to the bed
and the buoy lifted it again each frame: a jitter; a swimmer is never
`grounded`, so the drawn body takes the airborne pose until the Look lead gives
it a swim, which wants `water::afloat` and the terrain, not the snapshot alone).

Pictures (the fighter's own camera, `--underfall --novice`, `SHOT_YAW=1.57`;
`SHOT_NOWATER=1` is the build before): `docs/world/pictures/water_wade_*`
((0, 330), 0.8 m: the same still before and after, since wading is a slowing)
and `water_swim_*` ((0, 420), the lake's 2.9 m channel: before, the whole body
standing on the bed under the surface; after, head and shoulders out at the
surface). Cost: the Underfall Lip step is about 21 microseconds a frame and a
swimmer in the lake about 20, alternating base and this tree five runs each,
and the same within the machine's noise (`tests/water_cost.rs`, ignored); the
budget's worst frame 130-210 microseconds either way.

Look, 2026-12-20: a body over its head in water is now drawn swimming (`view::play::swim`, from
`PlayerView::afloat`, which asks `sim::water::afloat` of the terrain), so the airborne pose noted above
is gone; and a tile of water whose surface is not level is drawn at the simulation's surface
(`land::sloped_water`), so the wading line on a body is where the step holds it.

## 2026-12-21: a swimmer gets out wherever a wader could step (`water::hoist`)

Round 10 and 12 left four faults against the water, written down in
`docs/world/water10/README.md` "For the Engine lead". All four reproduced
first (`tests/water_exits.rs`; each failed on the base).

- **A stone with its top under the surface was a wall, and one that flares was
  not found.** The old rule lifted her *before* the move, to a probe a body's
  width and 0.2 m ahead of where she *would be*, and `buoy` then put her back
  at the float line because her middle was not yet over the stone. Now she
  moves and is resolved as before, and **if the resolve says a wall stopped
  her** (the arena's `wall`) she is hoisted from where she *is stopped*:
  `water::hoist` asks the ground at eight points out along the way she
  pushed (and, failing that, along the way into the face that stopped her), to
  a body's width and `WaterClimbReach` (0.2) past her middle. The first top
  over her feet and within `WaterClimbOut` of the surface is where her feet
  *and her middle* go, standing; a face higher than that on the way is a wall
  and nothing past it is looked at. Tops no more than a step over her feet
  count now (a swimmer's step has no stepping up, so the band from the float
  line to 0.5 over it was a wall: the box at x -39.4..-35.4 with its top at
  -1.19). The flared boulders' tops were 5 cm beyond the old probe; the new
  one is measured from the waist that stopped her, so no number was nudged.
- **The band between a wader and a swimmer.** At 1.38 m over its bed a body is
  wading (a swim is from 1.6) and walks the bed; against the cap of a stone
  0.69 over the surface it is 2.07 m under the top, past a step, and no part
  of the water rules got it out: five of forty pockets round the first pillar
  at map (4..8, 558..559) held a body for ever. `step_aloft`'s resolve now
  asks the same of a body past its waist (`water::wading` over `WaterWaist`) that a wall stopped (past its knees first: the bot walking to the brackenmaw was hoisted onto stones in 0.9 m of shallows and stopped; `intents`):
  `water::climb_out`, the same hoist.
- **The waterfall does not hold.** The Underfall's table has no sheet of
  falling water (`arena::waterfall::sheets` is the Pinewood's and the climb's);
  what a walker "swam on under the fall" against is the cliff, a face 190 m
  high between z 586 and 598, which is a wall. A grid of swimmers on 2 m over
  x -16..18, z 560..612, in eight directions, found none that cannot swim off
  (the only places with fewer than five free ways are beside stones). Pinned
  by a test, nothing changed.
- **A ledge hold with no way up lets go** (`state::hang_on`). Into the wall
  for `LedgeNowhere` (30) frames, with no room on top (`room_on_top`) and
  **open sky over where she would stand** (`Terrain::roofed` finds
  nothing within a body's height of her head: since 2026-12-23 the cavern's lid is no roof), she lets go as pressing away does. A shelf under a roof is a hang
  meant to be gone along, and keeps it. No new state: the hang's own `clock`
  (nothing else reads it there) counts the frames pressed in and is cleared by
  any other stick. Tried and not kept: refusing the catch (a fall past a
  strip a hand wide is a new fall in the same place, and the lip-catch tests
  look at who is caught), and letting go after any frames pressed in (it
  takes a roofed shelf off the people who hung there on purpose).
  `LedgeNowhere` 0 is the old behaviour.

What the sweeps said (`tests/water_exits.rs`): every stone of the lake with a
top between the float under the surface and the climb over it (128 stones, 261
approaches from three rings and eight sides): **before 60 failed, on 3 stones**
(-37.4,574.6; -20.6,573.9; 14.3,494.2); after, none, for every mover. A faller
dropped from 6 m on the 40 places round the first pillar's flared foot, walking
the way out: **before 5 stayed in the water** (every mover), after none. Bodies
that are *inside* a pocket's crevice (the slot between the pillar's south flare
and the rock beside it, (6.95, 559.4)) are not trapped: they walk out east.

Knobs: `LedgeNowhere` 30 frames (group Ledge). Nothing in the snapshot changed.

## 2026-12-22: a creature is in the same water a fighter is (`water::column`)

**Changed** what a bred creature is told of water: from one depth (3 m)
wherever the floor is water, to the land's own surface over its bed or a stone
in it, as a swimmer is told. A swimmer's feet go between bed and surface
(`water::held`), and one of both land and water changes gait at the edge.
**Why** in the Underfall's shallows (0.72 to 0.85 m) the four kinds that swim
walked on the air, about 0.7 m over the surface.
**Verdict** kept on the measures (no frames over the surface for the big, 15 of
3600 for the small swarm); not yet seen in the game or met by a walker. Whether
water should stop a shot is not decided: `docs/world/water-bodies/README.md`.

## 2026-12-22: a land creature wades by its height

**Changed** `breed_wade_share`, new, 0.6: a bred land body steps into water no
deeper than that share of its height.
**Why** every bred land kind walked the bed of the lake at any depth, the
small ones wholly under it.
**Verdict** kept on the measures (none past its share over 60 kinds and both
places; hunters still close across the shallows); 0.6 not yet judged by eye.
The knee-deep lake at the homes now stops every kind under about 1.2 m, which
a walker may find too safe a shore.

## 2026-12-22: a swimmer who fights, to try (`water_fight`, off)

**Changed** Nothing as built. New knob `water_fight` (Water, off): a swimmer
throws what her class throws in the air, and dodges a burst of `water_dodge`
(0.6) of its length, held on the surface's line; no guard, no jump, no move
that drives her up or waits for a floor. Speeds as they were (wade 0.6, swim
0.3).
**Why** the owner: "Water realism less important than fun water fights. A bit
of slowness but don't make it painful."
**Verdict** to try. Bots against the lake's creatures over a head: off, the
Brackenmaw fight is a stalemate and two of three bred kinds cannot be touched;
on, won, but at 0.3 twice as long as dry; at swim 0.55 and wade 0.75 about the
dry time, which is what is recommended
(`docs/world/water-bodies/fighting-in-water.md`). Not yet played by a person.
The Reaver's and the Elementalist's left click give nothing in the water.

## 2026-12-22: water fights are on (swim 0.55, waist 0.75)

**Changed** `water_fight` on; `water_swim_speed` 0.3 -> 0.55; `water_waist_slow`
0.6 -> 0.75. Over deep water the Reaver's left click is Reave, its step at the
swim's pace, and the Elementalist's is the Air bolt, where their own wanted a
floor.
**Why** the owner: "Yes, turn it on with swimming at 55% and wading at 75%".
**Verdict** kept on bot measures, not yet played. Against the three bred kinds
that swim, a kill over a head takes 17 s against 16 s on dry ground (170 of 180
won on both); against the Brackenmaw put on the lake bed, 28 of 60 won over a head
against 31 dry, 60 s against 40 s a kill
(`docs/world/water-bodies/fighting-in-water.md`). No loophole found in what a
swimmer can throw. **The Brackenmaw cannot follow into water over 1.6 m**, so a
fighter with reach kills it from there for nothing: the Creature lead's.
Watch: whether 3.9 m/s reads as water.

## 2026-12-22: animals dive, and come up

**Changed** a swimming creature dives by what it is about
(`docs/world/water-bodies/README.md`): `breed_swim_hold` 0.5 to 0.7 of the
real column (the 3 m cap is gone, its knob now `breed_dive_cover`, 0.2 m);
new `breed_dive_hurt` 0.5, `breed_up_every` 360 frames, `breed_up_for` 90.
Its legs stop when its step is refused.
**Why** the owner: "Animals can dive", and water fights should be fun more
than real: a little slow, never painful.
**Verdict** kept on the measures (never more than 3.4 s out of reach of the
bank while hunting somebody there, 4.4 s hurt or fleeing; every windup held at
one depth); not yet seen or fought. A hunter of a swimmer stays at the
swimmer's depth and cannot be touched from the shore meanwhile.

## 2026-12-22 — a shot through water

**Changed** four knobs, new, "Water": `water_shot_pace` 0.75, `water_shot_least`
0.6, `water_shot_fade` 10 m, `water_fire_share` 0.5. A shot under water travels
at the pace; a line delivered at once spends its reach as much faster; damage
fades evenly to the least over 10 m of water along its path, with no hard stop;
a strike from above fades by the water over what it hits; fire over water deeper
than the knee burns at half.
**Why** the owner: "water realism less important than fun water fights. A bit of
slowness but don't make it painful" and "fire on water burns less, not 0". The
proposal it replaces (40% speed, gone at 2 m) would have made a shot at
something in plain sight do nothing.
**Verdict** kept on the measures (`tests/water_shots.rs`); not played. Of
crosshair aims that end on something in the Underfall's lake with water on the
line, 15% (9 m reach), 25% (16 m) and 17% (25 m) fall short by 1, 2 and 3 m on
average: the far quarter of a move's range, wholly under water, is out of
reach. If that reads as a miss in play, raise the pace toward 0.85 before
touching anything else.

## The Brackenmaw swims after a fighter

**Changed** its draught (0.7 of its shoulder height, 1.2 m) and its pace afloat
(0.75), both new knobs of its own.
**Why** swimmers can attack now, and it stopped at 1.6 m of water, so reach
killed it from there for nothing. The owner: animals can dive; nowhere is
perfectly safe; a bit of slowness, not painful.
**Verdict** kept on the measures (no fighter holds still past the line and
takes its health for free; dry ground unchanged); not seen or fought. In play
its 120 m leash keeps it out of any water that deep unless its chase is
cooling.

## 2026-12-22: water ends at its bank (`valley::land`)

**Changed** a way's water reaches past its half-width, up its own bank while
that is under the surface, and into the cuts that run down into it.
**Why** ground was drawn under water and called dry: a creature stood
submerged on it, and in the deep pool the water ended as a wall metres high.
**Verdict** open, not played. About 22,000 m2 more of the Underfall wades or
swims; the shallows now begin where they are seen to.

## 2026-12-23: a shot in water is late, not short (`water_shot_reach`)

**Changed** a fighter's shot under water keeps all its reach (new knob, 1). It
still flies at 0.75 of its speed and fades to 0.6 over 10 m. A creature's
throw is out for its move's own frames, so a slower one is still a shorter one.
**Why** water took reach as it took time, and a caster at range lost half her
good throws to it: 3 m short in the middle case, 8 at the worst, with nothing
on the screen to say why (`waterfight --range`). The owner: "a bit of slowness
but don't make it painful." Raising the pace to 0.85, tried first, left three
in ten short.
**Measured** of 800 fights at range: short 51% to 0.1%, throws that hurt 36%
to 77%, fights won inside two minutes 264 to 471. The bot does not step closer
after a miss, so the first figure of each is the bad end.
**Verdict** open, not played by a person. To have it back: the knob at 0.

## 2026-12-23: a swimmer hits what the crosshair is on

**Changed** a swing in the water is level like a standing one and meets the
body in reach at its middle; a shot at a body in the water goes to the body,
not to the bed behind it (`aim::swing_afloat`, `aim::skillshot_path`).
**Why** a blind Dual mage's attacks at a crawler 2.3 m off did nothing. The
Blood mage's and Champion's close swings at the lake's low swimmers did nothing
either, though the same swings on land did 42 to 60.
**Measured** those swings and shots now land as on dry ground. A body dived
two metres is still out of a sword's reach.
**Verdict** open, not played by a person.

## 2026-12-23: the Brackenmaw's pounce lands where it is aimed, all down the Underfall

**Changed** a creature's aim point is read as the place nearest it, instead of
stopping at 327 m from the middle of the map (`Monster::aim_at`).
**Why** past there the pounce and its mark on the floor lay behind the
creature. The deep of the lake is past there, so nobody swimming had ever been
pounced on. Found by drawing the floor marks for the blind testers.
**Measured** a fighter who swims away and stays in the deep went from losing 3
to 6% of her health in three minutes to dying ten times in ten. On ground
nearer than 327 m nothing changes.
**Verdict** a fault mended, and water is much more dangerous for it; whether
that is wanted is the owner's (`docs/world/water-bodies/keeping-it-off.md`).

## 2026-12-23: the Brackenmaw over water, provisional

**Changed** afloat it moves at 0.55 of its pace (0.75), waits 12 s between
pounces (6) and winds one up for 75 frames (30): three knobs of its own. Its
pounce lands at the height it stands at, not at nought.
**Why** with its pounce mended, deep water killed everybody who swam in it.
The owner: "a bit of slowness but don't make it painful."
**Measured** swimming away and dodging: 2 lost of 100 (70 of 100 at 0.75).
Standing and trading: 52 of 100, three movers of five. Dry land unchanged.
**Verdict** open; set from a bot's table, for the owner to overrule. Nobody has
played it.

## 2026-12-23: two holds a person could not get out of

**Changed** (1) Where a stone and the rock would hold a body between them, the
stone gives way (`stones::resolve_against`). (2) Hanging from an edge that goes
no further along, a stick anywhere but off the wall climbs (`LedgeEndLean`), in
the world; a stage fought on alone is as it was.
**Why** an Elementalist was held fast by her own stone in a corner of the
mountain, and a blind tester hung for four seconds holding forward, 48 degrees
off square.
**Measured** the five corners where a stone held her before the Shelf filled
them: none. Of 284 leans off square on the builder's hill, 92 went nowhere: none.
**Verdict** open, not played by a person.

## 2026-12-15 -- Reaver: a full tally holds, the Plunge staggers, `E` is the Sentence

From the owner's thread (0039): the Reaver is a setup assassin and the marks alone do not carry
a class. Built, unplayed, in [0040](exploration/0040_reaver_setups_and_cash_ins.md):

- **A full tally holds four seconds and goes all at once** (`Marks, a full tally holds for`,
  240): "the stacks feel like they are always slipping away right before I cash in". The
  partial tally still fades a mark every 120. Seen as a crown, bright pips and a flicker.
  `reaver_setups.rs`.
- **The Plunge staggers** (30; +14 on a body caught mid-swing). First attempt, kept for the
  record: the stagger was set on the hit and *was not there* a frame later -- the Plunge's own
  ring lands a few frames after the blade and put hitstun over it. A stagger is now not
  shortened by a hitstun landing in it (`apply_hit`): **global**, and the one change here a
  playtest of other classes should look at (REAVER-23).
- **`E` is the Sentence**: the Executioner's frames and animation, 185 -> 120 damage, laying
  a four-second death mark whose pool is what the body loses meanwhile and whose echo is 40% of
  it plus two marks. First thought was a quick 9-frame cut; the clip is baked to the move's length
  (`anim` rejects a mismatch), so the slow cut stays and the Sentence is a read rather than a
  poke. Reverted before it was run.
- **Gallows** pays 70% of the cash-in's bonus and leaves half the marks.
- **Tried and rejected:** a parked shadow, a hanging cut, a fuse, an execution and the arrival
  cashing -- not built (0040 says why and in what order).

## 2026-12-16 -- Reaver: the promise card, played, and what it found

The owner, after 12b9c2a: "The reaver changes need a battery of tests. Every time I play one of these
they are very broken until I dictate fixes." The build had been handed over on tests its own builder
wrote from staged states (`delivery.md` D7). The card is
[0040](exploration/0040_reaver_setups_and_cash_ins.md)'s "The promise card"; it is played by
`cargo run --release -p sim --example reavercheck` (R2-R5, R7, R8, R10, R13), by
`cargo test --release -p hunt --test reaver_battery` (R1, R9, R11, R12, R15) and
`crates/net/tests/ggrs_synctest.rs` (R14), and filmed (R6, R16) in
[gallery/reaver/battery/](gallery/README.md). Every line is played through `Input`; no field is set.

What it found, and what was done:

- **R3, the one the owner named: a finisher's contact was after the hold ran out.** A Reave takes
  six frames to land and a Plunge as long as the fall, so a tally pressed on frame 233 of 240 was
  spent on four marks, or none, by the time the blade arrived: 7 of 240 presses on a full hold
  slipped, 12 of 200 for the Plunge, and a short tally pressed the frame before a fade slipped
  every time. **Nothing fades on a body a Reaver is in the middle of a finisher on**
  (`shadow::is_cashing`; the clock stands still from the press to the end of the active frames). A
  whiffed finisher costs the clock nothing but its own length.
- **R2, off by one.** "Holds 240" showed five for 239 frames, the mark landing and the clock
  ticking on the same frame. The full tally's clock is set one over (`shadow::clock_for`).
- **R7, a Channel is a wind-up.** The Plunge's +14 on a body "caught mid-attack" asked for a
  Startup or an Active and not a Channel, so the Dual mage's and the Champion's held clicks -- a
  press is a Channel first -- were staggered 31, not 44 (6 of 123 caught dives). Included.
- **R12, `Q` did not land (12-68% on the five movers).** With the shadow at her heel the lotus
  was a ring round her own feet. **It is thrown now**: `Q` flings the shadow to the crosshair's
  spot (the send's own reach and refusal) and the blades ride it there; with the shadow out it is
  what it was (`aim::lotus_path`). 55-78% against the same bot, aimed. Tried first and not
  needed: a bigger radius.
- **R15, Gallows never landed on anybody in fifteen bouts.** Bodies are not on the sight ray, so a
  Gallows aimed at a jumper went to the sky behind him and a whole drive's length past. **With
  the crosshair on a fighter within the drive, above the climb's angle, it ends on him**
  (`aim::rise_to`, 7 m or the distance to his middle, 2.3 m at least); the drive **leads him** -- the
  middle of where he will be as the cut lands, at his speed and falling (`rise_to` takes the
  move's frames) -- and the sparring bot throws it at somebody in the air with the crosshair on
  where he is now (`mechanics.rs`): 7 of 12 throws land on a jumper where 2 of 8 did with the lead
  put into where it aimed instead. Tried: lead of 0, 6, 12, 24 and 32
  frames with the old geometry -- no cash in fifteen bouts at any of them; the geometry was the
  fault, not the lead.
- **R11, the echo is capped** (`Sentence, the echo is at most this share of his full bar`, 15%):
  an uncapped echo off a 560-damage window was 223, 22% of a Champion's bar. R10's 40% holds below
  the cap (128 of 321). **`E` is 80, not 120**: with the cap and the bot's better kit the mean
  window was 46-47%, over the line. **The whole of "Sentence + her best 4 s <= 45%" does not hold** and is left
  MISSED, with the numbers, in `reaver_battery.rs`: the mean window is 41%, the worst 95%, and the
  excess is her own cash-ins at five marks (a Reave at x4 is 280, a sweet spot 420), not the
  Sentence's 80 + <= 150. Bringing the worst window under 45% is a change to what a full tally is
  worth, which is the owner's to call.
- **R13, Gallows carries** holds (70% paid, half left, a Reave within 112 frames cashes the rest) --
  but it throws him eleven metres, so the Reave is a walk of nearly the whole fade. Not changed;
  for play (REAVER-24 in 0040).
- **Not changed and noted:** with a jumper under the crosshair Gallows still cannot hit a standing
  body (it climbs at 45 degrees and cuts over him); that is its design, and is why it is anti-air.

Pictures, from the Reaver's own camera: the victim *is* in them -- he is a small dark figure
against the Anvil's box, which is the same blue as he is, with the pips drawn over the wall behind
his head (the staged 12b9c2a pictures put him six metres off in front of that box). Faults, by
picture, in the gallery README.

The sparring bot's Reaver changed with it, deliberately (`crates/hunt/src/duel/mechanics.rs`): `Gallows` on
somebody who has left the floor with marks on him, and `Q` thrown from the heel (65% of the time
it would have sent the shadow) -- both pinned hunts of hers (`pin.rs`, `ridgeback_pin.rs`) moved,
and only hers.

## 2026-12-16 -- Reaver: the art pass (A1-A12)

Every pip, the crown and the Sentence's rings moved out of `main.rs` into `game/src/marks.rs`, with the
colours and curves in `look::marks`. Tried and changed on the way, from the pictures: the first pips were
too big and blown to white by the tonemapper (halved, and the HDR colours brought down); the break's
streaks were petals the size of the victim (stretch halved); the Plunge's dome hid the victim (shrunk
to a fifth of the area); the reel's trunk, first thrown back 77 degrees, laid him flat on his back and
through the wall (halved); the first reel's signs were the wrong way round and bent him forward; the
cash-in's ball covered the victim (shrunk by a third, but still the biggest thing on screen);
the hold's ring closed by 42%, which could not be seen (now 50% linear, and the pulse gated by how
near the end it is). Not done: the lotus's art (A10), the hit-stop scaling (gameplay), a tidier 4 m
framing. Snapshot: `echo_share`, `cashed`, `cashed_for`, `plunged`, `plunged_for`, hashed only while
one is live. A capture bug found: a frame asked for on a loaded machine was sometimes not the frame
taken; `SHOT_LOG=1` prints `SHOT_LOG at f<N>` when the stop is reached.

## 2026-12-16 -- Reaver: the art pass, second round (A10, A13, A14)

No number moved. The white wash was three things at once: every burst colour past one (`FLASH`
2.4/1.5/3.0, dimmed *up* with `1 + fade`), drawn *additively* onto a pale floor, then tonemapped; and a
sphere three metres across over the victim. Tried and changed, from the pictures: rings and streaks round
him in `CRIMSON`/`VIOLET` kept under one (additive: a crimson on the sand came out salmon, so the bursts
are now solid colour); the first streaks were the steel-dark `blades::shard` and read black, now a plain
cone; the first rings were as wide as the screen at an echo's size (6 m) and as thick as a road (a finer
torus, a third the reach); the first pip red `[0.85, 0.015, 0.07]` was still hot pink on the screen
because a linear 0.07 is 74 of 255 once shown, so the greens and blues went down to a few thousandths.
The lotus: a path alone did not join the blades; the spokes and the floor ring did (and are a busy wheel:
the spokes 0.06 m thick were thinned to 0.035, the ring to a twentieth of its width). The blades are
drawn at 0.8 m, not the 1.0 m first tried, to claim less than what cuts. **Reverted:** nothing was moved
in the simulation but `Effect::home` for a thrown lotus. **Found:** screenshots taken three at a time on
this machine sometimes draw her and the shadow as a flat pale silhouette; the same frame alone, three
times, never does. Film one at a time. The generic hit flash (`impact.rs`) lost its white heart too
(`[1.6, 1.0, 2.6]` to the burst violet) and still reads pink where it is added over sand.

## 2026-12-17 -- Reaver: the art pass, third round (A15-A17)

No number moved, and nothing in the simulation. The owner on the second round: "Make it not ugly." The
wheel, spokes, stripe and floor ring were a targeting diagram and the stars were nearly twice what cuts;
all four are deleted (`marks.rs` lost `What::Throw`, `Mat::Path`/`Spoke`, `throws_of`, `lay_throw` and two
materials), and the blades are drawn at 0.44 m. A thrown lotus is one cluster while the shadow flies
(drawn at 0.12 of its reach first, 0.16 after the first look, so the twelve read as blades and not a
single smear; the difference is slight) and opens as it lands; each blade's trail alternates violet and crimson. Tried and changed: the
trail first three frames back in flight, which on a bundle crossing the field away from her was a curtain
of vertical streaks; now two in flight, three open. Left: the stars read pale (steel), and at 15 m a
hanging lotus is specks -- the price of not enlarging it. The mark pip at range is a large magenta disc in
the 15 m pictures; not this round.

## 2026-12-23: an edge is a hold because it is an edge

**Changed** what can be caught (`Terrain::ledge_near`). Room for the hanging
body beside the rock is not asked any more. Where the rock comes out under the
rim she hangs out from it, up to a metre (`LedgeLean`), and if even that is not
clear she hangs against it. Where a round stone goes in under its rim she takes
the rim from up to 0.8 m inside it (`LedgeUnder`). A body pressed against a turned
slab counts as beside it: rounding left it a hair inside, and that alone refused
the hold. Climbing steps up on to a second rock a hand higher. Letting go starts
clear of the rock.

**Still refused**: a seam between two tops within a step of each other; a rim with
somewhere to stand less than a hang below it (a step down); where the rock is in
the way or the rim overhangs, a top with no room to stand on. A sheer edge with no
room over it is still hung from and gone along, as asked for on 2026-10-16.

**Why** the owner, playing the climb: "every single ledge on the way up the
waterfall has no edge grab ... that's not a condition that constitutes a ledge
that can be grabbed. A ledge can be grabbed because it's a ledge." The fix they
remembered is 6063edac (2026-10-16): it took out room on the *top* and the least
drop, and kept "a hanging body fits beside it". Nothing had been lost since; that
half was never taken out.

**Measured** a body dropped past every rim of the climb from sixteen sides, holding
forward (`tests/every_edge.rs`; 1964 rims, 1948 without the pillar's top, which
the lookout stands on). Before: 1128 caught, 974 climbed. After: 1642 caught and
1634 climbed for the Champion and the Novice; 306 land on a stone beside it; 8 have a boulder standing on
them; none falls past. 134 hang out from the rock and 1 against it.
The owner's replay (build 945483d) has seven plain failures: three by the rounding,
four held 22 to 42 cm off by a boulder's flare. Played on from the owner's own place, speed and
presses, all seven hold. Three more, falling with the top 2.6 to 2.9 m over the feet or
pressing away, still do not.

**Elsewhere** every edge in the game is this rule's. One footing of the Shelf's
mountain is 1.2 m taller, or an Elementalist on her raised stone would have
reached it from the rest shelf. A bot steered at the Pinewood's cliff now blunders
up the jump course's own ledges; its test asks about ways that are not the course.

**Not done** the drawn arms reach a sheer face; held out from one they stop short
of the rim by up to a metre (Look's).

**Verdict** open; asked for from play, not yet played.

## 2026-12-23: a swing splashes too

**Changed** a fighter's swing that meets the water marks a splash where it does,
once a swing, the same splash and sound a shot makes (`World::splashes`). It is
the blade that has to meet it, half the thickness a blow is given to land in. The
Champion's slash ends by his ankle, so in knee-deep water it splashes; aimed up,
it does not.
**Why** the owner: "A projectile into water makes a splash but a melee hit
doesn't. Feel unnatural. I like the splash, make melee hits splash too."
**Not done** creatures' blows; a heavier blow's splash is no bigger, as a shot's
is not.
**Verdict** open, not yet played.

## 2026-12-24: pack animals fall over when killed

**Changed** a killed Lakestilt goes over from as it stood, slowly and then all at
once, a grown one in about half a second to half its height and a young one a
little sooner; at the end of its time it sinks into the ground instead of being
gone between two frames. Every other pack animal rolls on to its side over the
same time. The fall runs on the corpse's own clock (`critter::died`), so it costs
no bytes. One the Brackenmaw has fed on and left does not get up and fall again
(`critter::leave_lying`).
**Why** the owner: "animals dying right now just means they freeze then go
brownish. They need to have a dying animation." The bred animals and the big
hand-made ones had theirs on 2026-12-23; these still lay down in one frame.
**Not done** past the hand-over to the far shape a Lakestilt changes from standing
to lying in one frame, half way over. Not looked at in the game's own picture.
**Verdict** open, not yet played.

## 2026-12-24: the run on the Shelf, and the first grazer lets you be

**Changed** on the Shelf's plain a hunter rushes two grazers in turn, every 80
seconds, whether or not a player is near enough for them to be awake: one asleep
is drawn at the walk it would be doing, so nothing shows when it wakes. The one it
cannot catch is U26, because U25 is slower than the hunter and its escape would be a
lie; U25 is the one the hunter gains on. A carcass is never taken away in sight.
The first animal met at the climb-out (U15) no longer goes at a walker: it stands,
or walks its ring, until it is struck, and then fights back. Its fear gene is
`Fight` and what a kind eats is nothing its mind is told. The one on the basin's
floor still attacks, and so do the other feeders with that gene.
**Why** the crossing was still called empty; walkers were rushed, unprovoked, by
the first animal they met.
**Tried and dropped** waking the run's animals from 90 m, ahead of the Shelf's
others: it took places from nearer animals. Making every feeder mild: two of them
are the plain's own hunters, and eleven or so more live elsewhere.
**Not done** the grazers have no grazing pose and nothing is ever caught.
**Verdict** open, not yet played.

## 2026-12-24: a wanderer's legs keep going

**Changed** an animal walking its ring on the Shelf keeps to the point it follows at
that point's own pace, about a metre behind. It used to catch the point up, stop,
and set off again from its first step, up to every other frame: four of the nine did.
**Why** a blind walk's log. The same three walks still call the plain's southern
half empty; the run is at the north end.
**Verdict** open, not yet played.

## 2026-12-24: animals go round rock

**Changed** bred creatures keep out of rock by their whole length, and go round
what they meet: the first open way off the one they want, keeping to the side they
took for a few seconds, with water they will not wade counted as closed. With only
water in the way they go along the shore while that brings them nearer. One wedged
between a stone and deep water turns where it stands, brushing the stone, rather than
stand there. A crawler by a wall now goes up it, and may drop on you.
**Why** the owner: "Some animals will still walk into / through parts of the terrain
or big stone outcroppings."
**Tried and reverted** letting a nose sink a quarter of its reach into a bank (more in
the land, no fewer stops); springing a clinger clear of its wall in one frame (a
1.7 m jump on screen).
**Not done** a swarm's members still cross rock in a rush; row 25 sinks into one
bank; legs still go through stones (1.7% of frames, 8.9%
before; row 26 lay with a foot in one for half of its time until its sleeping place
was made to clear its legs too).
**Verdict** open, not yet played.

## 2026-12-24: a quarrel on the Shelf's empty stretch

**Changed** the southern hunter (U23) and the great walker (U31) leave their rings and
share a scene on the way to the lid hole, every 80 seconds: the small one drives
the giant 110 m north, the giant wheels round and drives it back.
**Why** a blind walk with the run in it still called this stretch empty. Down its
middle, from 20 moments of the round, every walker sees it and 18 have three seconds
of it unbroken; 11 have both animals within 50 m for two seconds.
**Tried** not carrying the run south: its hunter would be gone from the north end for
two minutes a time.
**Not done** at 80 m the small one is a speck. The ways from the climb-out and the
mountain's foot each lost the animal beside them. Neither minds a walker they pass.
**Verdict** open, not yet played.

## 2026-12-24: bodies with flesh

**Changed** three bred kinds (7, 17 and 24) have thighs thicker than their shins,
haunches, a chest deeper than their hips, a narrowing neck and a muzzle. What is drawn is
what is hit, so row 7 is met by a swing from its side half a metre further out; the
Champion beats it in 9.2 seconds, from 10.9. No reach or damage of theirs moved.
**Why** the owner: "all still just glue blocks". The skin can only lie on the boxes, and
those were tubes.
**Tried** the same recipe on all 33: they came to look alike, 19 of them under the floor
that holds two kinds apart.
**Verdict** open, not yet played.

## 2026-12-24: two herds on the Shelf that mind you

**Changed** two of the cavern's kinds have a second home on the plain, two dozen to a herd,
each a whole animal 1.8 m long, leaping when they scatter: U08
on the way from the climb-out, U05 at the mountain's foot. Run through one and its members
move aside, three metres to either hand, and close up behind you. Strike it and those
round you burst away; it stays apart three quarters of a second and comes together over
a second and a half. A blow on a scattered herd is worth a third of one on a herd that is
together, so it takes a Champion some eight seconds of chasing. It never fights.
**Why** six blind walks calling the plain empty with two scenes in it that ignore the
walker. A first herd drew two of two walkers off their way, and one killed it in six
blows.
**Tried first** the swarms as the cavern draws them, 57 to a herd and a member one small box:
three more walks, and nobody saw a herd in it.
**Tried and dropped** a hunter that kept alongside at forty metres: nobody named it, and
once it had fought it stood on top of the walker. Letting the burst follow the
walker: whoever he walked over was thrown to the other side.
**Verdict** open.

## 2026-12-24: fifteen more bodies with flesh

**Changed** bred kinds 0, 3, 6, 8, 9, 10, 11, 15, 16, 20, 21, 23, 26, 30 and 32 have the
taper too. A splayed leg's haunch is no deeper than it is long, a trunk broader than it is
long is a dome and not a stair, a head carried high looks ahead, a shell or a sail
stands clear of the fuller back.
**Why** the owner: "all still just glue blocks".
**What moved in a fight** (scripted, 16 to 40 starts): 32 is easier for the Blood mage (11.5 to
7.9 s) and hurts the Dual mage more (79 to 145); 21 hurts the Reaver less (188 to 67); 20
hurts the Champion more (8 to 29). None was lost, before or after.
**Held back** 25: the Blood mage won 26 of 40 against it, then 15. **Little changed** 10 and 30;
on 0 and 8, swarms, it does not show.
**Verdict** open, not yet played.

### 2026-12-24 — climbing out of the water is a move, and the swim's stroke and camera
**Changed** A swimmer (or a wader past the waist) pressed against a bank she can reach was put
on its top in one frame. She is now carried there: straight up from where she was stopped, then
forward over the top, facing the bank (`state::Grip::Out`, in the ledge's own state, so no new
bytes in the snapshot). How long is by how far her feet come up: 8 frames for a top level with the
surface (`WaterOutQuick`), about 14 at 0.3 m over it, 26 at the highest she can climb, 0.8 m
(`WaterOutSlow`), and less than 8 on to a stone still under the surface. **What she can do in it:
nothing.** It is under half a second at its longest. A blow knocks her off, back into the water,
as one does off a ledge. It starts only with her hands free: a dodge that meets a bank ends in the
water and the climb follows it.
One stroke of both arms now carries her 4 m (`WaterStroke`), where it was a run's stride and went
round about 1.7 times a second: at the swim's 3.85 m/s that is a stroke a second.
The camera counts a swimmer as standing on the ground. It was counting her height over the bed of
the lake, so she slid up and down the picture as the bed shelved.
**Why** The owner: "you just appear on the land. Needs to be one", and that the swimmer left the
frame. Their rule for water holds: "a bit of slowness but don't make it painful".
**Verdict** open; not played. The climb out is drawn with the ledge's climb until it has its own.

### 2026-12-24 — a standing swing meets a short creature, and a creature's blow splashes
**Changed** A swing thrown standing already dipped to meet something shorter than a fighter, but
only looked for it in a fight with a pack in it, so it went over the Underfall's own small
creatures. It looks for them too now (`Scene::has_small_bodies`). A long creature was also taken to
be as tall as it is long (`size_of`), so one lying low was not stooped to. Every plain click of
the four classes that swing, against every one of the 38 kinds shorter than a fighter, from 0.8 to
1.6 m, looking level and looking at it: 715 of 912 landed, now 894. The Dual mage could not touch 20
of them and now misses one, taller than her chest, from inside its legs.
A creature's blow that meets the water splashes, as a fighter's does; a wide one as a body
diving in. Not the moves of the few species that test their own hits, none of which is by water.
**Why** Reported by the Shelf (the flitter) and by Creature (the Dual mage dealt nothing to a
half-metre animal in 15 of 40 fights); and the owner: "a projectile into water makes a splash but a
melee hit doesn't".
**Verdict** open; not played. Small animals will die sooner: the hunts want measuring again.

### 2026-12-24 — the Reave keeps its near part when it dips
**Changed** The Reaver's cut is a strip from her body to its far end. Dipping to a short animal made
it the far end alone, so close up it passed over and only her shadow's copy landed, 8 for 70. Since
the entry above had every swing dip to the bred kinds, that was every small animal. The strip stays.
**Why** Creature's hunts: 528 wins to 452, 14.6 s to 37.5. With the strip kept, their same run gave
528 wins and 14.6 s again.
**Verdict** a mend. Every standing swing of every class is now tested at arm's length, dipped.

### 2026-12-24 — the plain's herds stand loose, and a blow must reach one of them
**Changed** The two herds of the Shelf's plain stood on an even disc 10 m round and read as a
clump. Each animal is now nudged off its even place, all but a few keep within about 11 m of the
middle, and one in five stands off at 17 m, a straggler (`herd::strung`; "Herds" in the Oven: how
loose, how close the most keep, one in how many). No two stand nearer than 1.6 m. A blow is now
tested against the animals themselves, where it was against a disc that covered the ground between
them, so a swing into a gap misses.
**Why** A herd is known at a distance by its ragged edge. The disc would have been struck in empty
grass once it was this wide.
**Verdict** open; not played. A Champion chasing the nearest kills one in about 7 s.

### 2026-12-24 — a pod's glide, built and not laid
**Changed** The Underfall lead's proposal (`docs/world/trunks23/README.md`, part 3), as a state in the
simulation (`sim::glide`): jump into a pod and it carries you toward your look, along the floor only, at
14 m/s forward and 4 down, turning 60 degrees a second and drawing up over a quarter of a second or so;
a jump lets go and keeps the speed; ground, water, a wall, falling water or a blow ends it; the landing is free;
it grows back in ten seconds. No moves while holding. Six knobs, family `Glide`.
**Why** The owner's third point on the trunks: "offer no way to move quickly once scaled".
**Not on the map** (`glide::LAID`): the limbs they hang from are not built and nothing draws one.
**Verdict** open; nobody has flown it.

### 2026-12-24 — the swimmer's camera looks up
**Changed** A swimmer's eye keeps its whole distance at every look and is never lower than 0.6 m over
the water (`EyeOverWater`); it is raised where it would have gone under. Going in and out of the water
the change is eased over half a second. In the air over a lake the eye is kept out of the water too.
The Underfall's falls open round the line to the fighter as the camera comes within 24 m of them.
**Why** The change this morning, counting a swimmer as on the ground, brought the eye into the head
at any look upward, and he was not drawn. Before that it went up to 2.9 m under the lake.
Beside the great fall, half the screen was one flat pale sheet: the fall, two metres off.
**Verdict** open; not played. Looking up steeply the swimmer is off the bottom of the picture.

## 2026-12-24: a steep bank that ends at a rock no longer holds you

**What happened.** Ground too steep to stand on slides a body down it and
gives no jump. Where such a bank runs down into the face of a rock, the slide
put a Champion into the rock and the rock put them back, 13 cm to and fro, for
good: never on their feet, so no jump, and no other key moved them. A sweep of
every steep place at two or three metres found 34 more in the valley and 1,585
points in the Underfall, long runs of them at the feet of its walls.

**What changed.** A slide that comes straight back is footing
(`arena::slides_nowhere`): if a rock or an opposite bank would leave the body
less than half a step from where it was, it stands there and can jump. A gutter
that falls away still carries a body down it, and the foot of an open cliff
still slides one off, so no steep bank is a ladder. No new number to tune.

**Tried first.** Two banks facing each other, which is what it looked like and
was not: the old ground's own frames showed a rock. Looking four moves on
rather than one: found nothing more. What is left is two gaps narrower than a
body on the Underfall's rim, 134 and 158 m up, where nobody can be.

Held by `crates/sim/tests/creases.rs`, which fails on the rule before it.

### 2026-12-24 — falls into water, and falls in the Underfall (merged by the coordinator; the owner may overrule)
**Changed** Landing in water 0.3 m deep or more leaves a quarter of a fall to pay, and less the deeper,
down to nothing at 1.6 m, where a body swims and it was free already. Shallower than 0.3 m it comes in evenly
from dry ground. And no one fall in the Underfall takes more than a third of a whole bar. Knobs: `Fall, into
water ...`, `... from this deep`, `... never more than`. The rule itself (nine metres free, then 25 a metre) stands,
and dry falls everywhere else cost what they did.
**Why** The owner's run of the 23rd, played back on its own build: falls were 2,351 of the damage. Two drops of
36.7 m into 0.75 m of water took 693 and 694 of 1,000, a third of 27.7 m 468; both deaths followed one. The first
fight began at a third of a bar. A hand's depth more and each had been free.
**With it** the same three cost 115, 111 and 77; the 246 on to dry stone at (-9, 5, 554) stays.
**Verdict** the owner's to give.

### 2026-12-24 — the pods hung
**Changed** The two pods hang off the great trunk's limbs (`glide::LAID`), each 2 m out from the limb's end and 6.4 m over it, so a held
jump toward one takes it and running off the end does not.
**Why** The owner's third point on the trunks: "offer no way to move quickly once scaled".
**Verdict** open; flown by scripted hands only.

### 2026-12-24 — a wall no longer ends a glide
**Changed** A wall no longer takes the hands off a pod, and a glide is never raised by what it scrapes: a body held into a wall keeps
sinking at the glide's 4 m/s until the ground, the water or falling water, with no limit on frames. A jump and a blow still let go.
(Engine agreed to both lines.)
**Why** Flown at the trunk, the pod met it half way down and dropped the body some 30 m: 399 to 707 of 1000. With only the wall's line
out, two slopes that lean together (the shaft and its north-west swell) carried a held body up between them and kept it there.
**Verdict** open; flown by scripted hands only.

## 2026-12-24: the climb out of the water is a haul, and a jump leaves it

**What changed.** 24 frames on to a bank level with the water (was 8), 40 on to
the highest there is, 0.8 m over it (was 26); less for a stone still under the
surface (21 at a hand's depth). **A jump leaves it from half-way**
(`WaterOutJump`, 50 %): space pressed at any frame of the climb is kept, and at
half-way it is an ordinary jump at a walk the way the stick points. Under a
rock that leans out over her it waits until she is over the lip. A blow still
knocks her off. `WaterOutQuick`, `WaterOutSlow`.

**Why.** Eight frames were not read as a haul (the look lead asked for 30 and 50 to
60); the owner wants nothing slow and nothing that holds a body, so shorter
than asked and with a way out of it.

**What it does to a fight at the edge.** The scripted hunter's shore hunts are the
same to the health point (34, 30, 30, 38, 28 of 40): it never swims. So it was
read apart (`crates/hunt/tests/out_of_the_water.rs`): treading water by a boulder
with the Brackenmaw 5 or 9 m behind and attacking, then out at any moment of
it. Struck off the climb, of 40, a Champion: 2 and 11 before, 5 and 17 now, 4 and
11 jumping. Health lost in the second and a half from the start: 22, then 27 or
28. Every class is within a few of that.

**Verdict** open; not played by a hand.

## 2026-12-24: a slide goes at its pace, and a jump leaves it

**What happened.** Ground too steep to stand on slid a body at about a sixth of
the pace it was set to: 13 cm along the flat, which left it over the ground, to
fall from rest for five or six frames till it met it again. 82 m of the
Underfall's outer bank took 37 seconds, with no jump all the way, and by the
fall rule all of it was one fall, charged at the bottom.

**What changed.** On the map, a fighter's slide is along the ground, feet on it, at
`SlidePace`, 4.5 m/s (8 was the number, about 1.3 what it did): the same bank takes
21 seconds. Off its end she goes on down as fast as she was going. **Space jumps
off it** once she has slid a sixth of a second (`SlideJump`): the wall jump's own
kick, away down the bank, and only from a metre (`wall_jump_drop`) under the last
kick off anything, so no bank is climbed by it (`tests/slides.rs`: every mover,
mashing, stick into the bank, ends lower, and is never on it for more than 14
frames between jumps). It costs nothing at the bottom, as a slide down a wall
does not; on the climb it still counts as a fall to the light. Steeper than 3 in
1 (`TerrainCliff`) is a cliff: she falls down it as before, and pays. Creatures,
stones, gliders and arenas fought on alone slide as they did.

**Tried first.** The same for everything that moves: it changed herds, hunts and a
pinned fight. A jump from the first frame of a slide: it kicked a walker back off
every short bank he hopped at.

**What it does to a way.** A steep ridge hopped at is no longer crept up. One test's
walk went over the ridge at (-298, 120) that way; it goes round its end now.

**Verdict** open; not played by a hand.

## 2026-12-24: with their back to steep land the camera comes in

**What happened.** The drawn eye rode over the land nine metres behind however high
it was: twenty metres over a fighter sliding down a bank, a hundred over one
under the valley's cliffs, with the fighter off the picture's lower edge. Found
by filming a slide; it was so for anybody standing there.

**What changed.** On the map, land behind that is steeper than can be walked up is a
wall to the camera (`view::camera::room_under_steep`): the arm comes in, the more
the further the land is over the steepest walk, eased both ways over a tenth of
a second or so. Close under a cliff or sliding with the look down the bank, that
is all the way: the eye is at the head, the body is taken away as it is with
one's back to any wall, and now a weapon at rest with it (a blow is still
drawn). Hillsides that can be walked keep the camera they had, and so do arenas
fought on alone. Held by `view/tests/back_to_a_bank.rs`: at most 15 m over the
feet anywhere (it was 102), and no move over a metre in a frame through a slide
and a whole turn on it (0.67).

**What is given up.** Looking out from a steep bank, one does not see oneself. There
is no place behind and level that is not inside the hill.

**Verdict** open; not played by a hand.

## 2026-12-26 — Broken ground: the crown's doors eased

**Changed** `HeaveCrownDrop` 0.85 to 0.35, `HeaveDoorSteepen` 0.9 to 0.2,
`HeaveDoorTilt` 0.55 to 0.1, `HeaveDoorLift` 0.9 m to 0.2 m, from the numbers of
exploration 0046's prototype.

**Why** On those numbers a plate that dropped into the crown stood beside one
stood on edge: steps of 7 m, where the design says about 3 and the shortest full
held jump is 3.9. In `tests/heave.rs` the movers jumping the ridge stuck in the
crack in about one crossing in eight. Now the highest step is 3.0 m and none
stick.

**Verdict** open; not played by a hand, and not yet drawn.

## 2026-12-26 — Broken ground: a plate throws its rider

**Changed** new knobs `HeaveThrowBrake` 15 m/s2, `HeaveThrowShare` 2,
`HeaveThrowMost` 10 m/s.

**Why** A plate's rise brakes at 35 m/s2 at most and gravity is 42, so nothing
leaves it of itself: a share of one of its speed lifts nobody. Thrown on the
frame its braking passes the knob, with twice its speed, the hop is up to 1.06 m
over the floor from a 4 m bow (78 of 117 spots throw; a plate lifted under 1.7 m
never does). Without the cap a tall spot threw 2 m and more, from the same
arithmetic.

**Verdict** open; not played by a hand.

## 2026-12-26 — Broken ground: a plate's edge is a ledge

**Changed** `Terrain::ledge_near` finds the edges of plates, by a box's rules and
the same knobs. No new knob.

**Why** A plate standing on edge was a wall with no way up but the jump. A hold
goes with its plate and is let go of when the edge is no longer one: on moving
ground most holds end that way (25 of 28 tried). A hop off a plate beside a
taller one can end with the taller one's rim in the hands, as any hop there
would.

## 2026-12-26: the Dual mage's bars fill on the generated animals

**What happened.** Hitting one of the generated animals (the thirty-three of the
floor, and the quarry's tail) filled neither of her bars and readied no hold. So
in all those fights she never had a storm, a lance or a major: she had strikes. An
omission, not a decision: the two places a hit lands on these animals paid out her
springs and nothing else.

**What changed.** Both now call what a hit on a fighter or a creature calls
(`landed_by_the_mage`): the swing (`trade_with_the_bred`) and a burst of hers. No
number moved. Her curse still does not take on these animals.

**Measured**, all thirty-three (`docs/world/creatures/notes/dual/bars.md`):

| player | won before | won after | seconds a win | health taken |
|---|---|---|---|---|
| plan | 325 of 330 | 323 | 33 to 15 | 48 to 61 |
| regular | 633 of 660 | 645 | 26 to 17 | 166 to 122 |
| beginner | 355 of 660 | 426 | 66 to 52 | 400 to 402 |
| regular, never dodges | 622 of 660 | 649 | 27 to 18 | 183 to 131 |

Against the quarry's tail alone she still wins none; in a crew of five her share of
the damage is 6% as it was (regular), 4% to 7% (plan).

**The scripted player stalled first.** With both bars full and no major in reach it
threw nothing, waiting on the wings, which no longer come, and most fights with four
of the animals (0, 9, 13, 25) never ended. It strikes with the lower hand now.

**Verdict** open; not played by a hand.

## 2026-12-26: the quarry's tail runs, and is bigger for a bigger crew

**The run.** An iron fast in a socket and nothing holding it: it tears loose, and
drags the cart. 21 m/s fresh and 6 spent (`QuarryRuns`, `QuarryRunsSpent`). What
tires it is taut lines and its own pace; slack gives a little back; once gone its
wind never returns. With two irons it is spent in about 19 s, the cart at 17 m/s
early and 8 later, and it goes under 4 s after. Held taut throughout it would be
14 s with two lines and 25 with one. Lines cut, it stops and fights.
With one iron the open cart is hardly towed: with Systems, who mean one to be a
real but worse way.

**The crew.** A crew of five regular players had won every time in 23 s with nobody
down. For each hunter after the first it now has its whole health and plate worth
again (`QuarryMore` 1) and looms and rests shorter (`QuarryHastes` 0.3). Forty hunts
each, regular: won, seconds, down.

| crew | before | more 0.5 | more 1 | more 1.5 | kept: 1 and hastes 0.3 |
|---|---|---|---|---|---|
| 1 | 11, 68 s | | | | the same |
| 2 | 29, 50 s, 0.1 | 26, 62 s | 20, 63 s | 17, 69 s | 17, 65 s, 0.2 |
| 3 | 40, 40 s, 0.1 | 38, 57 s | 32, 68 s | 27, 69 s | 32, 68 s, 0.6 |
| 5 | 40, 23 s, 0.0 | 40, 41 s | 40, 53 s | 39, 64 s | 40, 50 s, 0.4 |

**Not right yet.** Five still always win, with fewer down than the one or two aimed
at; two are worse off than one was meant to make them; five beginners went from 3 of
40 to none. More health lengthens it and does not make it dangerous.

**Verdict** open; not played by a hand.

## 2026-12-26: the quarry's tail rolls on a crew

**The fault.** Five regular players always won, with 0.4 down. More health only
made the fight longer. Two were worse off than before the growth (17 of 40, 29
before). Asked first: does a crew that never dodges ("heedless") lose? It did at
one, two and three (0, 0 and 1 of 40) but **won 11 of 40 at five**.

**The roll.** Lying after a slam, with a crew of three or more and two of them
within 6 m of it, after 150 frames it gathers for 75 frames (its length comes up
off the ground and draws a little the other way), rolls to the side with more of
them (0.2 of a turn, 30 frames) and comes back up. Stepped off on the side it
leaves, dodged, or jumped near its end. One and two hunters never see it. No new
byte: it is two more values of what it is doing.

**Two are light.** A second hunter now adds 0.7 of its health (`QuarrySecond`),
each one after 1 as before. It hastes by 0.6 a hunter, up from 0.3.

Forty hunts each: won, seconds (all hunts), down at the end of a win.

| crew | player | before | after |
|---|---|---|---|
| 1 | beginner | 0, 38 s | the same |
| 1 | normal | 11, 68 s | the same |
| 1 | heedless | 0, 28 s | the same |
| 2 | beginner | 0, 48 s | 0, 48 s |
| 2 | normal | 17, 81 s, 0.3 | 26, 77 s, 0.4 |
| 2 | heedless | 0, 35 s | 0, 34 s |
| 3 | beginner | 0, 55 s | 0, 44 s |
| 3 | normal | 35, 72 s, 0.7 | 20, 74 s, 0.9 |
| 3 | heedless | 1, 39 s | 0, 33 s |
| 5 | beginner | 0, 60 s | 0, 46 s |
| 5 | normal | 40, 49 s, 0.4 | 35, 61 s, 1.9 |
| 5 | heedless | 11, 40 s | 1, 37 s |

For three and five regular players the roll is 45 to 50 per cent of what hurts
them, the sweep 30 to 33, the slam's body 14 to 22.

**Tried and dropped.**
- Rolling after 50 frames of lying: the crew lost two thirds of its time to cut
  it, and three regulars won 9 of 40 with the roll doing no harm at all.
- Rolling after 50 frames with 160 damage: three and five regulars won 1 and 0.
- The roll for two: regulars won 15 to 20 of 40, and heedless two still won 3.
- A second hunter adding 0.4 instead: regulars better (two 28, three 24, five
  36 of 40), but a heedless two and three each won one. Not kept: a heedless
  crew losing comes first. It is one knob if that is the wrong order.
- Longer lying down (200 frames) for everyone: heedless five won 14 of 40.
- Less health for each hunter after the second (`QuarryMore` 0.7): no beginner
  wins, and heedless five won 5.
- Not tried: a second blow straight after the first, and harder blows for a
  crew.

**Not right.** Beginners at five still win none: they die in about 46 s with a
third of its health gone, and did so before the roll too. A heedless five still
wins one hunt in 40. Three regulars win half, under the 60 per cent wanted; two
win 26, not the 29 they had before the growth. Five are at 88, near the top.

**Changed after: the second hunter adds 0.4.** A hundred hunts each, won, at 0.7 and
at 0.4: two regulars 62 and 69, three 52 and 58, five about 88 and 89; heedless
crews 2 and 3 at two, 0 and 1 at three, 2 at five. The one lucky hunt in a hundred
is a fair price for three regulars winning more than half.

**On broken ground** (`quarryfight --crew 5 --line`; the scripted hunter now stands
while it passes under him). Forty each, flat and on the line: one regular 11 and 12;
five regulars 36 and 40; five heedless **1 and 8**. The ground is not a shelter:
measured as seven slams landed, it had settled, and everybody's feet were within
0.3 m of the root's level. What else differs is where they start: on the line they
stand to both sides of it and it breaks out 13 m off, on the flat they walk up
together from 14 to 36 m. That is the likely cause; it has not been tried.

**In pictures** (`docs/world/creatures/quarry/roll_film.mp4`, `roll_sheet.jpg`): it
reads as lifting, hanging over them and slapping down across, not as rolling: no
plate turns about its length. The lift is plain from the side; from under it the end
is over the top of the screen, and its shadow on the grass is what warns.

**Verdict** open; not played by a hand. No sound.

## 2026-12-26: the quarry's tail lies on the ridge

**What happened.** Its poses were laid from its root's level, the ground as it was
before it broke. Where the broken ground stays up (two to four metres on the crown
of a ridge, away from a line's crossings) a slam put its last fifteen metres under
the earth, with nothing to cut; and its shake, one level disc, missed anybody whose
piece of ground had been left half a metre higher.

**What changed.** The ground under its middle and its end is asked for each frame and
followed at up to 11 m/s (`QuarryClimbs`), and its curve is laid over the two. It
never goes down into a hole but bridges it. The shake is felt at the feet of whoever
is on the ground within its reach. On level ground nothing moved: a lone hunter's
fight there is the same to the bit. No new byte.

**Verdict** open; not seen in a picture yet, nor played by a hand.

## 2026-12-26: a crew that never dodges, started spread out

**Asked.** Five who never dodge won more on the line than on the flat: the ground, or
where they start? `quarryfight --swapped` starts them on either as on the other. Of
60, a roll of 140: flat in one row **1**, flat in two files close by **12**, on the
line as it was **20**, on the line in one row **8**. Mostly where they start, and the
ground a little.

**What changed.** A roll deals 30 more for each hunter after the third
(`QuarryRollMore`): 140 for three, 200 for five.

**Tried, forty hunts each, started spread on the flat** (five regular, five heedless,
three regular; before: 33, 12, 19): a roll of 200 for all 27, 0, **9**; a sweep of 180
28, 4, 11; a quarter more health a hunter 32, 8, 16; rolling after 110 frames 20, 0, 8.

**On real broken ground** (0046's table) thirty is hard on five regulars: 15 of 60,
against 23 with fifteen and 30 with nothing. But with fifteen a crew that never
dodges wins 4 of 60 in two of the four scenes, and with nothing 8. Kept at thirty:
that they do not win comes first.

Those are of a scripted player who knew nothing of a ridge. Taught it (0046), five
regulars win **29** of 60 there with thirty, and five who never dodge 0, or 4 begun
in one row.

**Verdict** open; not played by a hand.

**The cart on broken ground** (2026-12-26, `CartRides`, `CartTips`, `HeaveSlot*`). It went through the plates at the
height the land had had. First tried as ordinary ground: a plate's edge is over `CartStep`, so it stuck at the first
one, and in the slot itself it stuck on the bend, its nose pulled into the side. Now nothing of a plate stops it, and
it lies on what is there no quicker than 6 m/s up or down and 0.9 of slope a second: it pitches and rolls, and never
jumps. Nobody has ridden it by hand.

## 2026-12-26: the quarry's roll is seen as a roll

**The fault.** It lifted, hung and slapped down across. No plate turned about
the tail's length, so nobody saw a roll.

**What it does now.** Its plates turn about its length (`twist`, a function of
the move and its frame; no new byte). While it gathers they wind 0.35 of a turn
away from the side it will go, most at the end, and tremble; going across they
unwind to half a turn, the belly up; coming back up they finish the turn. It
gathers lower: its middle is lifted less, and heaves to the old height in the
last 10 frames. Warning, damage, side, reach and every striking frame are as
they were. The twist moves no piece, so it strikes nothing differently.

**Hunts**, 60 each, won by the scripted crew, before and after.

| crew | ground | regular | heedless | beginner | knows the plan |
|---|---|---|---|---|---|
| 5 | flat | 42, 47 | 0, 2 | 0, 0 | 60, 60 |
| 5 | line | 29, 28 | 0, 4 | 0, 0 | 60, 60 |
| 3 | flat | 35, 38 | 1, 4 | 0, 0 | 60, 60 |
| 3 | line | 26, 28 | 1, 1 | 0, 0 | 60, 60 |

All within 6 of 60. A heedless crew wins a little more often than before. One
hunter's fight is the same to the bit.

**Tried and dropped.** Gathering low all the way, with the low pose also the
start of the swing: five regulars on the flat fell from 42 to 31, since the low
tail struck in frames 3 to 10 where the high one had passed over.

**In pictures** (`roll_film.mp4`, `roll_sheet.jpg`; a fighter
standing on the side it goes to, then the side; no Elementalist, whose fire
stood in front of it before). With the second skin's pale belly the gathering reads plainly:
the back turns away, the belly comes round to face whoever it will land on, and
it lifts clear of the ground with daylight under it. The pose was left as it was.
The scene is laid for the camera (the tail put down and four stood at it); the
roll itself is the game's.

**Verdict** open; not played by a hand.

## 2026-12-26: the quarry's tail has a skin

**The fault.** Flat dark plum boxes over dark brown. A first skin over that
(soft rounded plates, pinkish, with pale stripes along them) read as padded
satin cushions and not as armour.

**What it is now.** Old horn. Each back and flank plate is a slab cut in flat
facets with their own flat normals: a keel, bevelled edges, a V trailing edge
standing over the plate behind, chipped in two places that differ piece to
piece. The keel, the growth line and the rubbed edges are only a shade off the
plate: shape and light carry them. One colour (`look::hide::QUARRY`, a dark
umber) gives three lightnesses: back darkest, flank middle, belly pale in two
broad quiet bands. Earth is packed between the plates and up the lower parts
near the root. Matt: no sheen. **On a plate, pale means cracked**: a cracked one
is split wide across and down its sides, dark between broad pale lips, its far
half dropped and its edge badly chipped; a look test keeps every flat of a whole
plate well darker than a lip. A socket is raw red with a torn dark rim. All in
the meshes made at startup, in the material type it had. Nothing in the
simulation changed.

**Tried and dropped.**
- Soft rounded boxes with smooth shading: cushions. The sheen and the fine
  stripes along the plates were what made it satin.
- Plates of pale stone: rock, not an animal, and the belly no paler than the back.
- A redder named colour: too near the raw socket.
- A crocodile's squared plate with the same facets: close, but at 20 m one
  plate ran into the next. The pointed, pangolin's one was kept.
- A brighter worn line the whole length of a flank plate: read as piping.
- Pale worn lines on whole plates, with a narrow crack and thin pale scratches
  over it: at 20 m a cracked plate took a second look, as whole ones had pale
  lines too. The worn lines are now quiet and the scratches are gone.

**Not right yet.** On screen the sun decides more than the paint does: a sunlit
back reads lighter than a flank in shade, and a tail wholly in shade is very
dark, its back and flank hardly told apart. `skin_broken_ground.jpg` was taken
before the pale lines were quieted. The earth on the tail is faint; it is the clods
round the root that show. Judged in the High Plane's light only, not in the
dark of the Underfall.

**Verdict** open; not played by a hand.

## 2026-12-26 — The quarry's tail: the end of its line

With an iron still fast, the tail reached the end of its line and ran on the
spot until its wind was gone, some ten seconds (seen by Engine in the ride down
the trial line). Now it pulls up over the last of the line (`QuarryStops`, as
when its lines are cut) and stands and fights there with the iron still in it;
with its wind already gone it goes under. It does not tear loose again with less
line left than it needs to pull up in from a full run (13 m). Held by
`an_iron_in_it_at_the_end_of_its_line_it_stands_and_fights`.
Not done: what an iron is worth to a crew once it has pulled up there; its wind
does not tire while it stands.

## 2026-12-26 — The quarry's tail: its sound

**Changed** The tail was heard only when struck or dying. Each warning is now
heard for exactly as long as it lasts, the roll, the slam and the sweep each in
its own character (first third: centroid about 470, 1100 and 4900 Hz), a
roll's crossing and the
landings tumble, the run ploughs for as long as it runs, and a plate cracking
and coming off are heard (`sound.md`, `cue::quarry_tail`).
**Why** A roll gathering behind a player was silent, so it was a hit from
nowhere.
**Tried and dropped** One rising creak for all three, told apart only by
length: a player learns which it was when it is over, and the three want
different answers. A roll's gathering mostly under 250 Hz: the thuds of a
fight sit there. The ride's plough was left as it was: its root is 50 to 84 m
from the riders, and in the mix it is still louder than everything else in two
tenths of a second out of three.
**Verdict** open: not heard by anybody. Judged by spectrograms and levels
only. A one-shot cannot be cancelled, so a warning cut short (the tail torn
loose out of a roll or a slam) still sounds to its end. In a mix of a roll over
three fighters the file passes full scale, mostly from the three blows landing
on one frame, which did so before.

## 2026-12-26 — The first small hunt: one animal, one attack

**Changed** a new kind with the cavern teacher's body, alone on the South Bank:
its flash and nothing else (58 frames of warning, 120 of 1000, both as the
teacher's), 2.5 times the teacher's health, 420 frames standing spent after
each flash, and whole again once nobody stands within 35 m of its mark.

**Why** the first hunt after the courses should take a beginner about a minute
and should not be lost. With the flash alone and no rest after it, the flashes
follow each other almost without a pause, and at 1x, 2x and 4x health the
scripted beginner did not win nine in ten as every class. The rest
is what bought that; the warning was not moved.

**Tried and left** twice the health, a guess for a player holding one button
(the lesson changed the same day: the player has the whole class). 1x health
with no rest: Champion 17, Reaver 11 of 24. The animal at a stand-in mark of
(110, -45), which is 17 m up the valley wall: no fighter could walk to it.

**Verdict** open. Only scripts have fought it. The thing to watch in a person
is whether seven seconds of a dull, still animal reads as their chance or as a
broken game.

## 2026-12-26 — Marks are a small fixed number, and the true link says "!"
**Changed** A spent mark adds 14 and the fifth 42 to the finisher (it was a multiple of the hit, x4 full), and the true link 1.2x to 1.3x, shown "!"; one running total, the player's own, at the top. The owner: "Go with 14, truly small. More than double damage is material, plus the eventual utility of powering abilities makes it quite strong still."
The owner chose small fixed marks (14, the fifth 42) so as not to "over-incentivize going for the most damaging finisher every time"; the marks' worth is to come from powering abilities. The feel property that a full cash-in is the biggest hit in the game is removed.

## 2026-12-27 — A five is reachable in 10 of 12 bouts, not every one
**Changed** `reaver_battery` R1 asked a five in every one of twelve 60 s bouts against each mover; it asks it in at least 10 of 12, and at least one five in all, per mover. Marks are real damage since 0f6b66a6 (14 each, the fifth 42), so a round can end with four on him.
**Found** Bout twelve against the Champion: three rounds, the bot wins each; he died at frame 1,340 with at most four marks (220 health left at the third, 180 at the fourth), and again near 3,300 with three. On the line the same seed had a five in its second round. 11 of 12 bouts and 35 fives in all still have one. The bot and the owner's numbers are unchanged.
**Ruling** The coordinator's, pending the owner.

## 2026-12-27 — Looking up on the ground no longer shuts the camera onto the head
**Changed** Standing, looking up used to shrink the camera onto the fighter's head from the horizon to ten degrees (the arm 9.3 m level, 1.1 m at 0.15 rad, 0.9 m from 0.2 rad on open ground, the body faded out). Now the arm comes in only as far as keeps the eye off the floor under it: `camera::room` is the centre's height over the floor less `Eye bubble, kept off the floor standing` (new knob, 0.3 m, growing to `Eye bubble` (1.8 m) as the feet leave the floor), where it used to be capped at the feet's height off the floor, which is nothing standing. Where the eye would be in the land or a solid it is brought back along the arm toward the eye the zones had (`camera::kept_out`). Looking level or down nothing is let out and nothing moves. The owner: "The camera angle is supposed to have been reworked so that it doesn't pull in at 0 degrees but as the camera itself gets close to the floor ... it is still possible to look up."
**Numbers** (`cargo run --release -p view --example camera_looking_up`, open ground): arm 8.9 m at +0.05 rad, 8.4 at +0.10, 7.8 at +0.15, 7.6 at +0.20, 7.5 at +0.30, 3.4 at +0.50 (floor-limited), the eye 0.5 to 1.2 m up. On the Underfall's land (`camera_up_the_land`, median arm at +0.15 / +0.30 rad): level 1.1 -> 7.8 / 0.9 -> 7.5, facing up a slope 4.0 -> 8.4 / 2.3 -> 8.0, facing down a slope (land rising behind) 1.1 -> 3.3 / 0.9 -> 3.1; the drawn eye in the land at +0.10 facing down a slope 22 of 64 -> 1 of 64.
**Moved** The aimed eye moves for every upward look on the ground, so a skillshot or a blink aimed with the look slightly up lands elsewhere: 18 of the movement search's best lines were found again (`tests/fixtures/envelope.txt`; a few lanes now reach a few centimetres more, none shorter that a replay needs). Pictures: `docs/world/pictures/camera_looking_up_*.jpg`.
**Not done** His head sits on the crosshair at +0.15 to +0.3 rad (the body is dimmed 0.4 to 0.6, not gone); `Eye bubble, rise at most this share of the eye's distance` was left as it was. A wall behind a fighter still holds the drawn arm in as before.
**Tried and reverted** Bringing the whole arm back from the head for every look (not just what was let out) put a six-metre jump in the eye when sliding down a bank and turning (`back_to_a_bank`).
## 2026-12-26 — The quarry's tail: its sound

**Changed** The tail was heard only when struck or dying. Each warning is now
heard for exactly as long as it lasts, the roll, the slam and the sweep each in
its own character (first third: centroid about 470, 1100 and 4900 Hz), a
roll's crossing and the
landings tumble, the run ploughs for as long as it runs, and a plate cracking
and coming off are heard (`sound.md`, `cue::quarry_tail`).
**Why** A roll gathering behind a player was silent, so it was a hit from
nowhere.
**Tried and dropped** One rising creak for all three, told apart only by
length: a player learns which it was when it is over, and the three want
different answers. A roll's gathering mostly under 250 Hz: the thuds of a
fight sit there. The ride's plough was left as it was: its root is 50 to 84 m
from the riders, and in the mix it is still louder than everything else in two
tenths of a second out of three.
**Verdict** open: not heard by anybody. Judged by spectrograms and levels
only. A one-shot cannot be cancelled, so a warning cut short (the tail torn
loose out of a roll or a slam) still sounds to its end. In a mix of a roll over
three fighters the file passes full scale, mostly from the three blows landing
on one frame, which did so before.

## Heavy hits and the first fall

### 2026-12-31 — Give both fighters a decision after contact

**Changed** Heavy hits can put a fighter into flight, then prone. An
eligible defender can right themselves in flight, jump or roll from the
ground, or wait through the stand. Armour reduces the response. See
[the impact rules](stun.md) for the scaling and limits.

**Why** A standing flinch made a charge and a light swipe look too similar.
A fall should give the attacker a reason to close and the defender time
to read the follow-up.

**Checks** Replayed each of the six seeded 2,400-frame Ridgeback hunts on
the old and revised simulation. The old build reproduced all six original
pins. State checksums matched frame by frame until the first airborne
knockdown in each hunt. The first differing world frames were Champion
1408, Bulwark 968, Shadow Reaver 548, Blood Mage 418, Dual Mage 485 and
Elementalist 279. Updated all six expected hashes for the changed reactions.

**Verdict** Open. A Hammer follow-up reaches a waiting defender 51 frames
after the first blow and misses a lateral recovery roll. Check whether a
player can read that opportunity at speed and whether the attacker has
time to choose a different pursuit.

### 2027-01-02 — A fighter just off a fall cannot be floored again until back on their feet

**Changed** `Fall::wary`: when a fall ends (recovery, or the stun simply running out in the air) the fighter is wary until the first frame they are grounded and free. A blow in that time wounds and flinches, launch bounded as for a fall, but cannot floor them again. The plainest rule for the repeat launch; nothing hidden: the fighter is visibly free and moving.

**Why** `crates/sim/tests/recovery_decisions.rs` (Champion hammer on each mover, health full and half, defender answers wait, jump, roll, air-jump, follow-up thrown at every second frame): contact at frame 25, first blow freeze 14. Air recovery opens at +23 to +30. At half health (and full health for Reaver, Dual mage, Elementalist) the fall outlasts its stun and there is no prone: the defender is free in the air about +54 to +59 and lands about +76, and the second hammer lands at +70. Before the rule that hammer floored a free, airborne fighter again (wait: first knockdown at s=48 for the half-health Champion). After it the same blow wounds, and the first knockdown on a waiter comes once they have stood on their feet for a few frames. At full health the Champion and Blood mage reach prone: wait, jump and three of four rolls avoid a knockdown from the earliest hammer; only roll-toward walks into it.

**Limits, stated** For the other classes and for half health, the only answer that avoids a second knockdown from the earliest hammer is the air recovery (press jump in the 40-frame window from +23 to about +70); landing later is what makes the blow miss. That is one answer, not a menu. Judge in the film whether it reads.

**Verdict** Open until the film. No versus pin moved (`ridgeback_pin` holds); the wary bit enters the hash only while set.

### 2027-01-02 — Blind review of the first film: the fall reads, the window does not

**Film** `target/film/knockdown/` (not committed): the Harrowgate charge on a Champion waiting and rolling, and a Champion hammer on a second Champion in the proving ground. A reviewer with no design or code read the sheets and key frames.

**Verdict** (a) Fails for the player in the hunt: in the wait clip the animal's head and shadow hide the fallen body from about frame 1328 for about 50 frames, and nothing shows whether the fallen fighter can act yet. The roll clip and the fighter-versus-fighter clip read as a fall and a recovery. (b) Fails: no picture tells the fallen player when they may roll, jump or wait. Mending: the camera must keep the floored fighter and the animal in frame, and the body must show when the window opens, without words. Re-film after.

### 2027-01-02 — A fallen fighter stays in frame and shows when the window opens

**Changed** While floored the camera opens its arm by 60% and lifts the eye 1.0 m, eased (`crates/view/src/camera.rs`, renderer-local like `clear`); a pale ring flashes round the body when the recovery window opens and breathes round it while open, in the air and prone, for any fighter (`crates/view/src/cue.rs` pure, `crates/game/src/recovery_cue.rs` draws; state from `Player::recovery_open_for`, nothing new in the snapshot). No words.

**Film** `target/film/knockdown2/` (not committed): the same charge, wait answer. Landed and window-open frames show the fighter with the ring, the animal in frame. **Still hidden** for about 10 frames of flight (1312 to 1324) behind the animal's frill; a taller eye did not help. The airborne cue is covered by a unit test only (this hit's strength is 16 or more, so its air window never opens). The ring first shows about 6 frames after the window opens in the film; it may need to be brighter. The animal is not given this cue; its opening is its own recovery (`spent_cue`).

**Verdict** Open until the gate and a second blind read.

### 2027-01-02 — Review fixes: `wary` hashed, the camera's way back quick, the ring follows the body

**Changed** From the independent review: (1) `wary` is now in the state hash (a fighter just off a fall who has not stood would have hashed like one who had, so two peers could disagree on whether the next blow floors them with no checksum mismatch). **All six Ridgeback pins moved for this and only this**: no behaviour changed; the hash of every frame after a fighter's first fall has one more term. (2) The camera's ease-out after a fall is about five ticks, not fifteen (`FLOORED_OUT` 0.12 to 0.4), so the drawn eye is off the aimed-from eye for a few frames at most. (3) The ring writes its world transform, so it does not trail a thrown body by a frame. **Not changed, recorded**: a launch that is compressed and applied for a blow that lands during a longer stagger cannot happen (`Fall::from_hit` refuses a staggered fighter); a grab clears wary (arguably right); the rings show for every seat, an opponent's open window too (the same body language both ways); the visibility flag of the rings can still lag one frame.

### 2027-01-02 — Gate fixes: plunge, scripted walks, the hunter after a fall

**Changed** (1) The Reaver's Plunge is taken as wary, so its stagger is never replaced by a knockdown (stagger 44 and 38 became the table's own; rule in [stun.md](stun.md)). (2) Five scripted walks that pass at the base line now answer a fall (roam x2, underfall_stops, underfall_water, galewing: the walker is kept on its feet, with a comment); nothing in the rules changed for them. (3) The Ridgeback plan no longer fires its counted-beat exit dodge in the reaction delay after standing up from a knockdown (`hunt hand`: 9 early presses against 8.7 became within the allowance; it was a latched decision, not a reaction). (4) **Pins moved, with reasons**: the seven scripted Ridgeback hunts in `crates/hunt/tests/pin.rs` (the wary bit is hashed and the plan changed, as in 3) and the six in `crates/sim/tests/ridgeback_pin.rs` (the wary bit only).

**Known effect, not changed this week** The Galewing: a floored player gives the bird far fewer chances to use its moves (Talon 593 to 193 in the script; it perched on 1 of 29 seeds). **For the Fights lead**: the crossing's throwers 4, 7 and 23 are larger than a fighter and floor every class ([by kind](../context/creatures/knockdown-by-kind.md)); size recoveries against the fall.

### 2027-01-02 — Frame cost of the branch, measured against the line on one machine

Release, back to back: sim worst frame 138,964 ns on the branch against 138,706 ns at `74ab9e9` (budget 347,222 ns; +0.2%); sim allocates nothing; view frame work passes its 2,083,333 ns budget and allocates nothing (the test prints no figure); worst net rollback 1.08 to 1.68 ms on the branch against 0.84 to 1.35 ms at base over four runs each (budget 4,166,666 ns; noisy, medians both about 1.2 to 1.3 ms, every run under 40% of budget). Ring timing: one frame after the window opens.

### 2027-01-02 — Second blind read: the ring is not mistaken for the lane mark, but it does not say "go"

**Film** `target/film/knockdown3` frames 1304 to 1392 (stills in `docs/world/first-hour/first-hunt/knockdown/`). **Read** by a reviewer told nothing: the ring is a status indicator on the fighter (about 60% sure), clearly different from the orange lane strip, but it reads as "down, timer running": they would wait for it to fade, and could not tell when control returns. The body is small and dark in the animal's shadow, hidden at 1316 and 1324, partly overlapped by the horn at 1354 and 1362; the animal's next attack is not hinted after the hit; the fighter seems to "teleport" along the animal's side between 1380 and 1392 (the camera moves with the rise).

**Verdict** (a) and (b) **not met for the hunt**. Candidate mends (not built): a cue that reads as ready, a lit outline so the body is not lost in shadow, the animal's own opening hint (the Fights lead's).

### 2027-01-02 — Ready from the body, a lit rim, a steadier look; where the throw lands

**Changed** (coordinator's rulings) Prone with the window open now draws a *gathering* pose (palm planted, a foot under the hips, head up; the rise starts from it); the ring is one steady ring that snaps on at the open frame and stays until it closes (the fading flash and the breathing are gone, they read as a timer); the fallen fighter's skin carries a pale rim while thrown, down or rising (`skin.wgsl`, `still::Detail::rim`), brighter while the window is open, off when free, for any seat; the camera opens its arm by 0.6 along the line of sight and no longer lifts, so the drawn eye stays on the crosshair ray (tested within 0.15 m at four pitches) and eases out over about a third of a second without lurching.

**Where a throw puts a Champion** (`crates/hunt/examples/first_hunt_throw.rs`, 8 angles, 1 to 9 m, no input): the **Charge** throws 4.1 m along the blow but the animal keeps running along the same line, so 86% land under or against its body, and the fall ends (frame 79) with the animal still in the same charge about 57 frames from done; **Stomp** throws 2.8 m straight away (20% under), and 13 of 15 already have the animal in a new Charge start; **RearSlam** throws 3.9 m away (6% under), the animal about 13 frames from done. At fall end the fighter is inside the reach of some damaging move in every case. The Charge's throw puts the fighter in its path: for the Fights lead (the fall, the recovery and the next warning have to be sized together).

**Reading** Findable from landing to rising in the film; still hidden in flight (the head is between the camera and the body). Third blind read below.

### 2027-01-02 — Third blind read (film v4): findable is not the same as readable

**Read** by a reviewer told nothing: the lit rim made the fighter look like "a flat, washed-out, grey-blue, glassy shape that looks like a different model", taken for "invulnerable or ghosted"; the ring "you are here, recovering" or a shield, about 40% sure, and their response would be to press a defensive input and be ready (roughly right, by luck); they could not find the fighter at 1316 and 1324 (hidden in flight) and found it hard in 1340 to 1369 (small, grey-blue, blends with grass and shadow); nothing told them when the window ends except the fighter turning solid and upright; the camera jump between 1324 and 1340 (the look swings round on landing) is large; the animal gives no hint after the hit (the Fights lead's item).

**Verdict** (a) and (b) still **not met** for the hunt. The rim lifts the whole body too far (it reads as a status effect and loses the tunic colours): it should be a thin edge only, with the body's own colours kept. Open: the ring's meaning is guessed at 40%; the flight frames; the landing camera swing.

### 2027-01-02 — The Charge throws the fighter aside (first hunt's animal only); the Recruit; the tail

**Changed** A bred Charge or Rush of the **first hunt's animal (kind 65) only** throws a struck fighter mostly sideways to the side they were struck on, with `BredLaneForward` (30%) of the forward push (`state/bred.rs::aside_of_lane`, `breed/world.rs::run_of`; no new `Live` field). Limited to kind 65 because applied to every bred Charge or Rush it threw the scripted Novice into the Underfall's lake by the deep-pool ambusher (`underfall_water`, `underfall_land`): a throw does not know where the ground is. The general rule (toward ground; whether a throw into water or off a ledge is wanted) is the Underfall threat lead's, with the owner's ledge fight.

**Measured** (Charge, 29 floored placements, Champion and Recruit identical): ends under or against the body 86% to 3%; fall end to body edge median 0.3 m to 4.4 m (min 3.1); edge distance when its recovery starts median 4.3 m (min 2.4): out of every melee reach (1.25 to 2.5 m). Fall times unchanged (76 to 80 frames, no input). **The Recruit** (weight 1.0, no armour) is floored by the same blows as the Champion with identical times: Charge strength 11, RearSlam 10, Stomp 4; Bite, TailSweep, BackKick, SpikeSpray do not. **The opening fight's tail floors nobody** (0 of 12 per class): its blows carry 1.5 m/s with 18 frames of stun, 27 against 240 needed. No pin moved. Not yet run on the final source: the full gate.

### 2027-01-02 — Fourth blind read (film v6, the Charge throws aside): findable, recognised as down, not yet "you may act"

**Film** `target/film/knockdown6` (stills `hunt_v6_*` in `docs/world/first-hour/first-hunt/knockdown/`): contact 1304, in flight the fighter is out of the lane beside the animal, landing 1337, window 1350 to 1369 with the fighter 5 to 6 m off its flank in the open, free 1384.

**Read** by a reviewer told nothing: the fighter is never missing (hard to pick out at 1316, 1324, 1336: small, far right, the camera moving); between 1350 and 1368 they read it as "knocked down or recovering" (about 55% sure), the ring as "invulnerable/recovering or cannot act yet" (a guess), and would **wait or back off**; free at 1394 is clear (upright, ring gone); they saw an **opening for the player** at the animal's flank and tail from about 1394 (from its pose only, no marker); odd: a camera that lurches low at 1316 to 1324 and follows the animal, a pose hard to read for three frames (a knot of limbs), the bar's tan loss draining with no cause on screen, the ring thin and low in contrast on pale grass, a pink creature beside the animal's head.

**Verdict** (a) partly: the fallen body is found and read as down, and an opening is seen. (b) **not met**: nothing says "now you may act"; the ring reads as a status, and the reader would wait. Candidates not built: a cue that reads as go (for example the ring closing onto the body), a higher-contrast ring, the bar's loss not draining after the blow, the look held steadier through the flight.

### 2027-01-02 — The closing ring (film v7) and the bar: one more read, as ruled

**Changed** The ring closes onto the body across the window (1.4 m at the open frame to 0.45 m on the last, a cyan band on a dark edge; opaque, because the additive glow washed out on the grass); the health bar's tan slice holds 8 frames then drains in 12 (it held 36 and drained for seconds): **this also changes creature bars**, the same `bars.rs`. The camera's low swing at 1316 to 1324 is the arm-length march pulling the eye in and low when the charging animal crosses the line to the thrown fighter: intended, not mended.

**Read** by a reviewer told nothing: the ring is read as a countdown ("something ends when it reaches the fighter"), about 50% sure of the meaning and 30% of the timing; they would **press at the end, when it is nearly gone**, not while it shrinks, because the fighter looks stuck; the ring's vanishing is a fairly clear "can act again"; findable in every frame; odd: nothing marks the hit itself (no flash or HUD reaction before the ring), so the state change looks cause-less, and the ring partly covers the feet.

**Verdict** (b) improved, not settled: the closing ring is a timer the reader understands, but not that acting is allowed from the first frame. Written as ruled; no further round. Not built: a hit marker in the frames before the window.

### 2027-01-02 — The size rule: an animal shorter than a fighter cannot floor one

**Changed** `Hit::floors` (true everywhere but a bred creature's blow whose height by `world::size_of` is under a fighter's, 1.80 m): `Fall::from_hit` honours it. The blow still wounds, flinches and freezes as before, and the knock it gives is bounded like a fall's (an unbounded 63 m/s shove from the 0.6 m roller would otherwise fling a fighter across the map). No Oven number. Route kinds: 4, 7, 23 (the crossing's throwers) and 65 (the first quarry) keep their falls; 22 (the roller), 5 (the lake swarm) and the tiny kinds 0, 1, 2, 11 cannot floor; 17 has no floor move. `crates/sim/tests/size_rule.rs` forces the blows on a grid (with the check off the mite does floor). Critters and Monsters untouched. **No pin moved.**

**Gate note, the size rule** `water_bodies::the_kinds_of_the_world_stay_in_their_water` failed for kind 5 at frame 1131 ("under"): not a swarm or size-rule defect. In a rush the record keeps the move's START position while the posed body moves and sinks to the bed it is over; the test compared y with the column at the stored start. With the fighters no longer floored the rush's timing shifted so it was sampled mid-rush over deeper bed. The test now uses `world::stands` (where the game itself says the body is). No behaviour changed.

### 2027-01-02 — Small animals are thrown (simulation half)

**Changed** A fighter's melee blow throws a bred animal shorter than a fighter when impulse x hitstun clears ITS threshold (`ImpactThreshold` x weight, weight = height over 1.80 m, floored at the new knob `BredThrownWeightMin` 0.25): `act` 4 in the existing `Live` fields (phase and strength in `index`, frames in `act_a`, bearing in `act_b`, flat velocity in `roll`, vertical velocity in `wall`; no new bytes), stepped by `Live::tumble()` alone (no brain, no body), Air then Floor then Rise on the fighter's knobs, no landing damage, over an edge it lands on the floor below, in water it lands on the bed and recovers, never re-thrown until standing, `tend` never rests or swaps it, `flinch` refuses it. Excluded in this cut: tall animals, the quarry and the first hunt's kinds 65 to 68, swarms, herds, wall and roof hangers while hung, the dead and the asleep. **No pin moved** (no fight throws a small kind). Tests: `thrown_animals.rs` (11, incl. rollback from mid-Air, Floor and Rise and a cold-versus-warm thread), a net synctest through a throw.

**Which Recruit blows clear the small kinds** (blow score = impulse x hitstun / 30 in m/s against the kind's threshold): bare hands score 1.40 and throw nothing (least threshold 2.00); bare hands in the air 2.00 (the tiny floored-weight kinds 1, 9, 10, 11, 12, 16, 27); the spear 3.60 (up to kinds 13 and 17, 22, 21, 18: thresholds 2.05 to 3.48); the air spear 2.33; the maul 8.67 (every small kind up to 30). So a Recruit with a spear does throw small animals; the throw is not only an after-advancement pleasure. Raise `BredThrownWeightMin` or the weapons' rows if it should not.

**Settled the same day (coordinator): a knockdown is the answer to a heavy blow.** New knob `BredThrownToughness` 2.2 (weight of every kind above the floor times 2.2): no ordinary blow (spear 3.60, Reave 3.20, air variants, every first click) throws a fighting kind (18, 21, 22, 13, 17, 6, 20, 30; thresholds 4.51 to 13.45); the maul, hammer, Skewer, Black spike and Fire pillar throw 17 and 22; the vermin (threshold 2.00) are unchanged. Reave (3.20) is heavy in the ruling but lighter than the spear thrust (3.60), so it throws vermin only. Tried: 2.0 (Rising rend 4.20 throws kind 18), 2.25 (Black spike 7.80 no longer throws 17). Table: `docs/context/creatures/thrown-blows.md`.

**Not yet** The view pose (the body reads `Live::tumble()`), the ledge fall for a charging animal, the film.

### 2027-01-02 — The thrown animal's pose and film; the rock's film

**Drawn** (`view/src/wild.rs::thrown`, a pure function of `Live::tumble()`): in the air it pitches by its vertical speed with a capped tumble, eased level over its own height off the floor; on the floor the death's `lay_down` without the fade or sink (alive, eyes open); in the rise the lay-down run back to exactly standing; in water it floats on its side. Tests `view/tests/thrown.rs` (steps under 0.25 m a frame, 0.12 m at phase edges; standing within 2 mm at the end of the rise). A dev flag `--bred-hunt KIND [--standoff M]` was added to the game for the film.

**Film** kind 17, Champion hammer, from the fighter's camera: `docs/world/first-hour/first-hunt/knockdown/thrown_kind17_hammer_crops.jpg`. **My reading:** it reads as a throw (struck, tips nose-down, lies, stands, no pop); the lying pose is poor: on its side the skinned body is a thin spiky sliver because the skin planes are edge-on (the death pose shows the same; a partial roll, not a full 90 degrees, would show a face). Known, not mended. **The rock** (first animal, Champion `counter`): contact, slash arc and ring visible; the body's rock is too small at contact-sheet scale to judge: **not confirmed to read** (13 minutes to the first captured frame; the earlier 'no frames' was slowness, not a hang). The worker also saw the Recruit's spear not throw kinds 17 and 21 in a walked fight: that is the heavy-blows-only rule (spear 3.60 against thresholds 7.67 and 5.53).

### 2027-01-02 — A bred animal falls off a ledge; a land animal in deep water is swept away

**Changed** (for the Underfall threat lead's ledge fight and the owner's "a well timed dodge near the edge is a way to beat the fight") A bred body whose floor drops more than `StepUp` (2 m) under its posed root becomes a thrown animal in the Air phase carrying its own velocity (capped at the kind's run speed), any size, and lands as a thrown animal does (no damage; lies, rises). A LAND body that falls into water deeper than its draught is swept out of the fight: gone, not dead (no kill, no reward, no carcass, no death animation): the record is freed and `Pool::swept` (a bit per kind, in the pool's padding, Pool stays 1008 B) keeps it from waking until no fighter is near its home, then it wakes at home afresh. Excluded: swarms, herds, the first hunt's kinds, clingers and swimmers. **Behaviour change on the real map:** a land body walking off a bank over 2 m into deep lake water used to be stopped at the edge (`keep_to_water`); it now falls and is swept. `water_bodies::a_land_body_wades_no_deeper...` allows a fall for kind 57 at a shore with a bank over 2 m. Tests: `ledge_fall.rs` on a synthetic 10 m box with a 15 m drop into 3 m of water (kind 23 dodged at the lip goes over, y never rises, gone, wakes again after the fighter leaves and returns), controls for flat, a 0.5 m step and exactly StepUp, rollback mid-fall, a net synctest with a hand-made falling record. No pin moved; no per-placement flag was needed. The lookout shelf's real geometry is the threat lead's to send.

**Correction** `StepUp` is **0.75 m** as baked (`tuned.rs`), not 2 m as the ledge entry above and the messages to the threat lead and coordinator said: any drop of more than 0.75 m under the posed root makes a bred body fall, so the real-map change at banks is wider than "over 2 m". The full gate passed with it. `drop_m` in `run_ledge` is the top's height over the water's surface. Kind 20 never charges in the synthetic setup (it stays idle: not investigated).

### 2027-01-02 — The far-shore regression, and what counts as swept

**Cause** (reproduced at `cc1738e` against `3aeab10` with the Fights lead's `bredfight --kind 23 --by beginner|normal --novice --repeats 8`, Recruit armed): a committed Rush overshooting a dodging fighter ended 12 m on over a 1.9 m bank; the ledge fall made it a thrown animal, it slid into water 0.55 m deep and was swept (the old threshold was `water::draught`, capped at the 0.45 m wading knee); never credited and never woken (the swept bit clears only when no fighter is near its home), so 7 of 8 beginner runs stalled. **Rulings applied** (the coordinator): the lunge fall stays; a land body is swept only when it lands deeper than it can stand in, `min(its height, 1.6 m)` (`water_swim_from`; kind 23 at 2.17 m is swept at 1.6 m, a 0.6 m animal at 0.6 m), shallower it lands, lies, rises and wades back; an ordinary walk stops at the edge exactly as before the fall (only a committed lunge, a throw or a shove carries a body over: `Actor::lunging`, `may_fall`); a sweep with a fighter standing within `bred_far` is **credited** (`Pool::beaten`: the slain bit, no carcass; a kill gives nothing else in the simulation); with nobody near it is swept uncredited and wakes afresh after `BredSweptReturn` (600 frames) at most. `water_bodies` is restored to its original assertion for walking (one earlier edit kept: `world::stands`).

**Far-shore rows at this source** normal 8/8 won; beginner 4 won and 4 unresolved **by the harness, not the fight**: a credited sweep frees the record so `alive()` never saw it die; with `killed` set when the kind's slain bit is set (`crates/hunt/src/bred.rs`, applied now) beginner is 8/8 (four won by damage as before; four beaten by the fall at frames 2177, 1041, 1107 and 1966). **So the far shore's fight is now won by a dodged Rush over the bank in half the beginner seeds**: whether that is wanted is the Fights lead's and the coordinator's call.

### 2027-01-02 — The lying pose tilted (50 degrees, not 90); the first animal's rock finally drawn, and bigger

**Lying** `view::wild::lay_down` (death and thrown): the trunk rolls on to its side no further than `LIES_AT` (50 degrees), the largest tilt at which no part of the trunk ends higher than it stood; a trunk too square for any tilt goes the whole quarter turn as before, then flat. It shows the flank and back instead of an edge: fewer spikes, more body. Tried 65 degrees (barely different) and 40 (thickest, but reads as crouching). Honest reading: better, not transformed; in tall grass a lying animal is still mostly legs and ears. Film: `target/film/lying/montage_k17_before_after.png` (top of each pair before). The thrown pose still returns to standing within 2 mm (`tests/thrown.rs`).

**The rock was never drawn on the first hunt's animal** (kind 65): `hitfx::body_of` returned `None` for a kind with no generator coat (`look::brood::coats()`), so no blow ever rocked it (the earlier "too small to judge" film was this). Mended (no coat means not a light one). With the ordinary recoil the blow now shows as a pale flash and a small shove, barely a lean (`target/film/rock3/strip_ordinary.png`). Then made bigger for its opening only: `view::hits::{OPEN_SCALE 2, OPEN_TURN 15 degrees, OPEN_ROCK 22 frames, OPEN_SHOVE 3}` plus a sideways lean about the blow's own line (the ordinary turn is about the camera-horizontal axis when the camera is behind the striker, so it only foreshortens). Reads as the animal being knocked back and over at play size (`strip_bigger.png`, `rock_bigger.mp4`).

### 2027-01-02 — A lunge that connected stops at the lip

**Changed** (the coordinator, from the Underfall lead's ledge shelf: a Rush drove its full length whether it met anyone or not, so the dodge decided nothing) A committed lunge goes over an edge only if it hit nobody: `carried = may_fall && lunging && !connected`, with `connected` read from `Live.struck` (already in the snapshot; no new bytes). A lunge that HAS hit a fighter stops at the lip: `Actor::stop_at_the_lip` looks one frame ahead, and if the next posed root has floor more than `StepUp` below, sets the move clock to the end of the active beat (it enters its recovery there) and stores the surge reached as a negative `distance` in the record (`strike::aimed` caps the surge at it; no other move uses a negative distance); the body freezes where it was, never past the lip, never teleporting to the lower floor; the drawn body follows through `drive()`, no view change. Flat ground is unchanged (the check never fires). **Known edge:** a lunge that first connects on the very frame its root goes over still falls. **Far-shore rows** (Recruit armed): normal 8/8 all by damage; beginner 8/8, seven by damage and ONE fall win (seed 4, dealt 30), the baseline being four. Tests: a standing fighter (the animal stops at the lip, is hurt, not swept), a dodging one (goes over, beaten), flat ground (runs past 10 m uncut), rollback through the stop. No pin moved.

### 2027-01-02 — Frame cost of the line's head against 997ffd1, measured on one machine

Release, back to back, a quiet machine, head `1e8cbcb35` (the line with the branch through `72a6b70` merged) against `997ffd1`. **Sim worst frame (thread CPU):** 144,825 ns (Elementalist, valley cliffs) against 112,511 ns (Blood mage, same place), budget 347,222 ns; the sim budget's own yardstick moved from 97% to 124% between the two runs (the machine was slower when the head ran), and scaled by it the worst frame is about 116k against 115k: **the same**. **Worst rollback burst** (`net` budget, four runs each, alternating): head 1.057, 0.861, 1.026, 1.064 ms (median about 1.04 ms); base 1.118, 1.076, 1.078, 0.855 ms (median about 1.08 ms); about a quarter of the 4.17 ms budget; the spread inside one line is about 25%, so differences under that mean nothing. **View frame work** (a temporary println on each side): 33,657 and 33,382 ns against 26,562 and 26,417 ns (Elementalist, Underfall; two runs each within 1%): **about 26% more on a base of 26 microseconds, about 1.6% of the 2.08 ms budget**: real and tiny (the lit rim, the ring cue, the thrown and lying poses, the rock). Allocation tests: the sim frame and the view path allocate nothing, on both. Since `997ffd1` the three crates took 66 files and about +5,000 lines, chiefly `breed/world.rs` (thrown animals, the ledge fall).
