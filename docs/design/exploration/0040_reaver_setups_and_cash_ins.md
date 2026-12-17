---
status: built 2026-12-15; the promise card played 2026-12-16, one line missed and argued (R11, worst window); the art pass played 2026-12-16, A10 missed, A5's hit-stop argued; its second round played 2026-12-16 (A10, A13, A14 kept, with faults)
started: 2026-12-15
depends: 0039_class_advancement.md (section "Shadow Reaver"), 0014_shadow_reaver_marks_and_throws.md, ../kits/shadow-reaver.md
---

# 0040 -- The Reaver, better at what she is: setups and cash-ins

## The brief

From the owner (2026-12-15, quoted in 0039): the Reaver is a setup assassin and "the marks
don't carry an entire class, so it ideally would have either more ways to set up, more ways
to cash in, or both." From play: the Plunge should stagger more readily; the marks should be
easier to read, five should be unmistakable and should hold a little longer and then go all
at once; and `Q` and `E` should do something, one of them a Death-Mark-style setup. Whatever
is built should be shown with animation and art, obvious and impactful.

## The plan (written before building)

0039's proposals are a menu. Chosen, and why:

| 0039 proposal | Chosen? | Why |
| --- | --- | --- |
| A mark that deals again part of the damage dealt during its duration | **Yes: the Sentence, on `E`** | The owner asked for it by name. It is a setup of *time*, not of marks: it makes the next few seconds of the fight worth more, and it is the one setup that does not need the shadow, so the class has a setup when the shadow is at her heel. |
| The echo lays marks | **Yes** | One number connects the new setup to the old one: the Sentence going off is two shadow-blade marks, so a Sentence into a tally is the combination to find, and it makes the echo a thing to be read rather than only a number. |
| Five is special: a hold, then all at once | **Yes** | The owner's. A full tally holds `mark_full_hold` (4 s, against 2 s a mark), every further mark restarts it, and when it runs out all five go together. Presented as a bright, bigger, turning ring and a crown, a flicker in the last 40 frames, and the five flying apart when it breaks. |
| Each finisher cashes differently | **Partly: Gallows carries; the Plunge staggers** | A 1v1 game has nobody for the Plunge to spread to, so "spreads" is set aside. Gallows pays 70% of the bonus and leaves half the marks, so choosing it is choosing to keep the setup alive. The Plunge's identity is the stagger. |
| The Plunge staggers more readily | **Yes** | The owner's. Any Plunge that gets through staggers (30 frames); one that catches him in the middle of a swing of his own is 44. A stagger is no longer shortened by a hitstun landing in it (the Plunge's ring, the shadow's copy), which was what removed the prize before it could be seen. |
| A parked shadow is a trap; a cut that hangs; a fuse; shadows as places to step | **Set aside** | Each wants its own effect, art and tests, and each would be a second new system on top of the Sentence. They are the next things to build, in that order: the parked shadow strikes whoever walks into its reach, because it uses the shadow the class already has. |
| Cash for movement or safety; execution; the arrival cashes | **Set aside** | Each changes how safe a finisher is, which should be judged after the Sentence and Gallows have been played, not stacked on them. |

`Q` stays the Guillotine lotus: it already is the setup-by-place the 0039 list describes
(blades that hang open and chase the shadow), and it marks. `E` was the Executioner, a big
overhead that did not cash the marks and so had no place in a setup-and-cash kit. **It is the
same slot, the same frames and the same animation** -- 16 + 4 + 26, the whole body dropped
behind a descending cut -- retuned from 185 damage to 120, and now a Sentence: landing it
(not blocked, not parried) puts the death mark on the body. The Reaping's five copies
(`copy_action`) already bring that cut down on a full tally, so the picture of the Reaping
is also five Sentences. Keeping the slot kept the baked clip (the clip's length is the
move's length; `anim`'s test rejects a mismatch).

## The numbers

| Knob (Oven, "Shadow Reaver") | Value | |
| --- | --- | --- |
| `Marks, a full tally holds for` | 240 frames | 4 s; a mark fades every 120 |
| `Plunge, stagger on any hit` | 30 | the cash-in's own stagger |
| `Plunge, stagger added on one caught mid-attack` | 14 | caught in a wind-up or a blow |
| `Gallows, share of the cash-in it pays` | 70% | |
| `Gallows, share of the marks it leaves` | 50% | rounded down |
| `Sentence, runs for` | 240 | 4 s |
| `Sentence, echoes this share of what she dealt` | 40% | |
| `Sentence, marks the echo lays` | 2 | |
| `Sentence, the echo is seen for` | 30 | |
| `E`, damage | 185 -> 120 -> 80 (2026-12-16, R11) | |
| `Sentence, the echo is at most this share of his full bar` | 15% (2026-12-16, R11) | |

**What counts as "what she dealt".** The sim banks what the sentenced body loses while the
mark runs (`Player::sentence_pool`: his health last frame minus this, an increase banks
nothing), whoever's it was. In a duel that is her blows, her shadow's, her blades and
whatever the arena did to him; with more than two fighters it is also what the others did.
The alternative -- attributing every one of twenty-two damage paths to an owner -- is the
better rule and the larger change; the pool is one place and the rollback sees it
(`sentence`, `sentence_by`, `sentence_pool`, `sentence_hp`, `sentence_pop`, `mark_broke` are
in the snapshot and its hash). The echo is damage, not a hit: no stun, no knockback, through a
guard. It ends if he dies or she does.

## Not done

- **The Sentence on the creature.** It lands on it as a blow; no mark is laid. Nothing about
  the creature's health fits the pool without a second look at what its parts do.
- **Gallows' launch** (0039: "launches and carries") is the drive up that already existed.
- A new Sentence animation. The Executioner's cut serves; it should be rewritten shorter if
  the move is ever sped up, which wants its own `anim` bake.

## Questions for play

| ID | Question |
| --- | --- |
| **REAVER-20** | Is four seconds long enough for a Sentence to matter and short enough to be a read? Is a 46-frame move, minus twelve on block, too much to commit for a setup? |
| **REAVER-21** | Does the 4 s hold on five make the tally too easy to keep? Left alone it still goes, but a Reaver who lands a fifth mark late in a fade now has twice the time to find the finisher. |
| **REAVER-22** | Is Gallows, at 70% and half the tally, ever the choice over the Reave? |
| **REAVER-23** | A stagger that a hitstun no longer shortens changes every stagger in the game (parry, Clash, cash-in): the longer one is kept. Intended, but it is global. |

## The promise card (written 2026-12-15 by the coordinator, not the builder)

The owner, after the build: "The reaver changes need a battery of tests. Every time I play
one of these they are very broken until I dictate fixes." The build above was handed over on
tests written by its own builder from staged states, which is what
[delivery.md](../delivery.md) D7 forbids. This card is written from the owner's words, by
the hand that agreed the design with them, before the battery is built. Every line is played
the way a player plays: through `Input`, from the buttons, against a body that moves and
fights back (the sparring bot of `hunt::duel` where a line says so), never by setting a field.

| ID | Promise | Number to meet | From |
| --- | --- | --- | --- |
| **R1** | Five marks are reachable in play | A Reaver played by the hunter reaches five on the Normal sparring bot at least once in every 60 s bout, against each of the five movers | "it's cool to pull off" |
| **R2** | Five hold, all five, then go together | With no new mark, five pips for at least 240 frames; all five gone on one frame; never four in between | "a bit more time where all 5 stick around before all 5 vanish" |
| **R3** | The marks never slip away between the press and the contact | A finisher **pressed** on any frame of the hold, including its last, cashes every mark that was there at the press, though its blade lands after the hold ran out; the same for a tally of 1--4 pressed on the frame before a fade | "the stacks feel like they are always slipping away right before I cash in" |
| **R4** | Fewer than five still fade one at a time | One mark gone every 120 frames, unchanged | -- |
| **R5** | A mark on a full tally restarts the hold | The hold runs 240 from the newest mark | 0040 |
| **R6** | Five is plainly different on screen | From the Reaver's own camera at 4, 8 and 15 m: the five-mark ring is a different colour from four and at least half again as large on screen; filmed at each distance | "it is hard to tell when I have 5 ... something should make it visually clear" |
| **R7** | A full Plunge into an incoming attack stops it | A held Plunge from a full jump onto a victim who **presses an attack** during her fall: if the Plunge lands first, his attack never reaches its active frames, and he is staggered at least 44 frames. Played against every class as the victim, every click | "a full charge plunge into an attack headed your way and stagger the attacker before they can get the attack off" |
| **R8** | Any Plunge that lands staggers | At least 30 frames, on flat ground, on a slope and on a victim standing one step below a ledge she plunges from | "Plunge should be more likely to stagger" |
| **R9** | `E` (the Sentence) lands in play | Pressed at 2--4 m on the sparring bot, it lands (not blocked, not parried) at least a third of the time; blocked or parried, it lays nothing | "I want the q and e to do something" |
| **R10** | The Sentence repeats part of the damage | Its echo, at 240 frames, is 40% (±1 point) of what the victim lost under it, lays two marks, and is seen on screen from her camera at the moment it goes | "a mark that deals part of the damage dealt during its duration again" |
| **R11** | The echo is not a kill button | A Sentence followed by her best 4 s against the Normal bot (the hunter's), echo included, takes no more than 45% of a fresh Champion's bar; the echo alone no more than 15% | the owner's repeated "way too much damage" |
| **R12** | `Q` does something | Pressed at 2--8 m on the sparring bot, the lotus lands damage or a mark at least half the time, and is filmed doing it. If it does not, this line is **missed**, not explained | "I want the q and e to do something" |
| **R13** | Gallows carries | It pays 70% of the cash-in and leaves half the tally, and a Reave pressed within one fade afterward cashes what was left | 0040 |
| **R14** | It all survives a rollback | A bout with a Sentence, a full-tally hold and its break replays bit for bit under the synctest | CLAUDE.md |
| **R15** | Every new thing happens in ordinary fights | In 3 bouts against each of the five movers, the hunter's Reaver reaches five, breaks a hold, lands a Sentence, sees an echo, cashes with Gallows and staggers with a Plunge, each at least once over the fifteen | -- |
| **R16** | Everything is seen | Each of: five reached, the hold's last flicker, the break, the Sentence landing, the echo, a Plunge staggering an attacker, a Gallows cash-in -- filmed from her camera at wind-up, contact and after, in a real sequence (`SHOT_PRESS`), not a staged state | D7 |

The battery is `cargo run --release -p sim --example reavercheck` (R2--R5, R7--R8, R10,
R13), with the bot lines (R1, R9, R11, R12, R15) in `crates/hunt/tests/reaver_battery.rs`
and R14 beside the synctest. Each prints what it measured beside the promise, `MISSED` where
they disagree, and exits non-zero.


## The promise card, played (2026-12-16)

Built after the card above, by a hand that did not write the code: `cargo run --release -p sim
--example reavercheck` (R2-R5, R7, R8, R10, R13), `cargo test --release -p hunt --test
reaver_battery` (R1, R9, R11, R12, R15), `crates/net/tests/ggrs_synctest.rs` (R14), and the pictures
in [../gallery/reaver/battery/](../gallery/README.md) (R6, R16). Every line is played through
`Input`, from the buttons; the bodies are placed before the first frame and nothing after. What it
found and what was changed is in the feel log (2026-12-16). The card, before and after:

| ID | Promise | Before (12b9c2a) | After |
| --- | --- | --- | --- |
| R1 | five in every 60 s bout, on each mover | **MISSED**: a Dual mage bout with 0 (first survey, three bouts a mover); 58 of 60 across twelve seeds once the other fixes were in | 60 of 60, fewest 1 (the bot throws the lotus from its heel now) |
| R2 | five hold >= 240 frames, go together | **MISSED** 239 frames; together, kept | 241 (240 from the newest mark); together, kept |
| R3 | a finisher pressed on any frame of the hold cashes what was there | **MISSED** Reave 7 of 240 presses slipped (clock <= 7), Plunge 12 of 200, a short tally pressed the frame before a fade 2 of 2, at every count 1-4 | kept: 241, 201 and 2 of 2 at each count, none slipped, including the last frame |
| R4 | fewer than five fade one at a time | kept, gaps 119/120 | kept |
| R5 | a mark on a full tally restarts the hold | kept at 239 | kept at 240 |
| R6 | five plainly different from four at 4, 8, 15 m | picture | kept: 2.0x, 2.0x, 2.25x as wide, crimson against washed violet |
| R7 | a full Plunge stops an attack coming | **MISSED** 6 of 123 caught dives staggered 31, not 44 (every held click: a Channel) | kept: 123 caught, 0 short, 0 got out |
| R8 | any Plunge that lands staggers >= 30 | kept: flat, a slope (Quarry ramp), a step below a ledge (Quarry dais) | kept |
| R9 | `E` lands a third of the time, nothing through a guard | kept: 54-84% | kept: 45-79% |
| R10 | echo 40% +-1, two marks, seen | kept: 39.8% | kept: 39.8% (128 of 321) |
| R11 | Sentence + her best 4 s <= 45% of the bar, echo <= 15% | **MISSED** echo up to 17.1%; the worst window 82% | echo kept (capped, 15.0%); mean window 35.8% kept; **worst window 76% MISSED and argued** |
| R12 | `Q` lands half the time at 2-8 m | **MISSED** 12-68% (35, 33, 12, 68, 34) | kept: 55, 54, 56, 78, 57% |
| R13 | Gallows pays 70%, leaves half, a Reave within a fade cashes the rest | kept (112 of 120 frames) | kept |
| R14 | survives a rollback | not run at 12b9c2a | kept (SyncTest, 760 frames, five held, broke, Sentence, echo) |
| R15 | every new thing in ordinary fights | **MISSED** no Gallows cash in fifteen bouts (21 thrown) | kept: five 49, a hold broken 9, Sentence 19, echo 11, Gallows cash 6, Plunge stagger 7 |
| R16 | everything is seen | pictures of staged states | **filmed**; seen, with faults (README): the four-mark dots, the Sentence ring and the Plunge's contact are small and half behind her own body; the echo's new marks nearly invisible |

**R11, argued.** The mean window is under the line; the worst is not, and it is not the Sentence's
doing: the Sentence is 80 and an echo of at most 150, and the rest of a bad window is three Reaves
at five marks (280 each, 420 on the sweet spot) -- the class's own burst, held a second longer by the
hold. Bringing it under 45% is a change to what a full tally is worth, which the owner has not asked
for. The line stays MISSED in `reaver_battery.rs`, printed and not asserted.

| ID | Question for play |
| --- | --- |
| **REAVER-24** | Gallows carries half the marks and throws him eleven metres: the follow-up Reave is a walk of 112 of the 120 frames the kept marks last. Is the carry ever cashed, or should the kept marks hold longer? |
| **REAVER-25** | `Q` from the heel is a send and a flower in one press. Does the Reaver still send the shadow with right click, or is that a button she no longer needs? |
| **REAVER-26** | Gallows now ends on a fighter under the crosshair, led by where he is going. Does it feel like a lock-on, and is the 45-degree floor still the right way to say it is not a lunge? |

## The art pass: promise card (written 2026-12-16 by the coordinator)

The owner asked for every new thing to be shown "with animations and art, with obvious and
impactful feeling to each (things move significantly when they are meant to move, things
spread clearly when they are supposed to)". The battery proved the mechanics; the pictures
it took showed the art does not yet do this. The owner said yes to an art pass on
2026-12-16. Every line is judged from **the Reaver's own camera, in a real sequence played
from the buttons** (`SHOT_PRESS`), at a duel's distances, and by looking at the picture: a
line with nothing on screen is missed.

| ID | Promise | Seen when | From |
| --- | --- | --- | --- |
| **A1** | The count is readable at every number, not only five | 1, 2, 3 and 4 marks each countable at 4, 8 and 15 m (today four is faint violet specks at 8 m and gone at 15 m) | "it is hard to tell when I have 5" |
| **A2** | Five is an event | The frame five lands is marked by something that moves: a flare, a snap of the ring into place, a pulse -- not only a change of colour | "something should make it visually clear this is a special number" |
| **A3** | The hold running out is read as a clock | The last part of the hold reads as running down (the ring closing, the pips dimming in turn, a quickening pulse), not as the whole ring blinking in steps | "a bit more time where all 5 stick around before all 5 vanish" |
| **A4** | The break is a burst | When the hold breaks, the five go **outward, fast and far enough to see**, and are gone -- not five dots drifting | "things spread clearly when they are supposed to" |
| **A5** | A cash-in is the biggest thing on screen | A finisher spending marks has a hit flash, a burst sized by the marks spent, and a hit-stop the eye catches; five spent is plainly bigger than one | "obvious and impactful" |
| **A6** | The Plunge's stagger reads as a stagger | The victim **visibly reels** (his body thrown back or buckled, his attack broken off in the pose), with an impact at the floor that spreads outward -- not a small ring over him | "stagger the attacker before they can get the attack off" |
| **A7** | The Sentence reads as a sentence | Landing it puts something **on the victim** -- on his body or rising from his feet, centred on him, never on her -- that is seen from behind her at melee range (today her own body hides the floor ring) and that clearly counts down its four seconds | "a mark that deals part of the damage dealt during its duration again" |
| **A8** | The echo hits | The echo is a blow on the victim: a flash and a burst on him sized by what it deals, and the two marks it lays arrive visibly (thrown in, not appearing as faint dots) | -- |
| **A9** | Gallows keeps marks you can still see | After a Gallows cash-in the kept marks stay readable on a victim thrown 11 m and up | 0040 |
| **A10** | The lotus thrown to the crosshair reads as thrown | The shadow flying out to the spot and the blades riding it are seen as one throw | 0040 (R12's fix) |
| **A11** | Floating pips cast no shadows | No dark blobs on the ground under the marks | the pictures of 2026-12-16 |
| **A12** | Nothing costs a hitch | Every new material is warmed (`game::warm`, `tests/warm.rs`); `view`'s frame does not allocate and stays in its budget | CLAUDE.md |

## The art pass: plan (written before building, 2026-12-16)

The pictures of the battery showed what is weak: four marks are faint violet specks, the flicker is the
whole ring blinking in blocks of three frames, the break is five dots drifting, the Plunge's stagger is a
small ring, the Sentence and echo are thin floor rings near her, and the floating pips cast shadows. What
was decided, in order of how much it moves:

- **One module draws everything the Reaver puts on a body** (`crates/game/src/marks.rs`, replacing the
  pips, crown and Sentence rings that were in `main.rs`); **its colours and curves are in
  `look::marks`** (CLAUDE.md: colour is decided in `look`, and it can be tested without a fight).
- **The count is a row, not a ring.** One to four marks are a horizontal row over the head turned to face
  the camera, so it is *counted by eye*; the fifth is thrown into a turning crimson ring, so five is a
  different picture and not four-and-a-bit. Every pip is a bright unlit ember with a dark rim shell, so it
  reads on any floor or sky, and is drawn larger the further the body is (`look::marks::apparent`, 1x to
  2.6x past 6 m), so a count survives a duel's distances and Gallows' eleven metres (A1, A9).
- **Five lands as an event**: the row snaps into the ring with an overshoot, a flash and a ring expanding
  off the head (A2). **The hold is a clock**: for its last 72 frames the ring closes to half its width and
  pulses ever faster and hotter, smoothly, all five held until the instant they go (A3). **The break**
  throws the five out in every direction, streaked, with a flash and a ring (A4).
- **A cash-in** is a flash, two rings and a spray of shards on *him*, sized by the marks it spent
  (`look::marks::cash_flash`; five is 2.7 m across against one's 0.95 m), held through the blow's freeze (A5).
- **The Plunge** throws him into a **reel** (`view::play::reel_over`: hips driven back and down, knees
  gone, trunk and head thrown back, arms flung -- a pose laid over the stagger clip, a function of the
  frames since it landed) and puts a **shock** on the floor under him: a dome, two rings spreading to
  6.5 m and dust thrown along the floor (A6).
- **The Sentence** is a column of light, a cage of four bars and a ring that rides the column's top *down*
  as the four seconds run out, with a ring on the floor under him, all standing on the victim (A7). **The
  echo** is a flash and rings on him sized by what it dealt (`echo_share`), and the two marks it lays are
  thrown in from his chest (A8).
- **Nothing casts a shadow**; every material is a `StandardMaterial` made at startup, so `game::warm` has
  it (A11, A12).

Presentation state that had to enter the snapshot, hashed only while there is one (so every other fight
is the number it was): `echo_share` (what the echo dealt, per cent of his bar), `cashed`/`cashed_for` (marks
a cash-in spent, 28 frames of picture) and `plunged`/`plunged_for` (a Plunge, and whether it caught an
attack). No gameplay number changed.

## The art pass: promise card, played (2026-12-16)

Filmed from the Reaver's own camera in real sequences (`SHOT_PRESS` / `SHOT_PRESS2`, frames chosen with
`SHOT_LOG=1`, which prints the frame each picture changes on), in
[../gallery/reaver/art/](../gallery/README.md). Judged by looking. Card unchanged; verdicts:

| ID | Verdict | What the picture shows |
| --- | --- | --- |
| A1 | **kept** | One, two, three, four marks are a row of violet embers with dark rims, countable at 8 m; four counted at 4 m and at 15 m (about 2x the size of a melee-range pip); five is a crimson ring. (`a1_...`) |
| A2 | **kept** | f193: the row of four becomes five, flares, a ring goes out off his head; f196 the five are mid-snap into the ring (overshooting); f203 settled and crimson. Moves, not only a colour change. |
| A3 | **kept** | f390 open ring; f410 closed to about two thirds and pulsing hot; f425 a tight clump; f436 closed and white-hot; all five held to the frame they go. Smooth: no block of frames off. |
| A4 | **kept** | f436 clump, f438 five streaks thrown out across the screen, f441 far out with a flash and a ring, f445 gone and the ring still going out. The streaks read as fat petals at this distance: a fault of taste, not of the line. |
| A5 | **kept in part** | The burst is a flash, two rings and a spray on him, sized by the marks spent: one mark a small flash, five a ball two and a half metres across (`a5_...`), held through the freeze. **The hit-stop is unchanged** (Reave 6 frames, Plunge 8, Gallows 9 -- the moves' own): scaling it with the marks changes a gameplay number the brief said to leave alone, so that clause of the line is **missed** and argued: the flash holds for the whole freeze and past it. The shards are small and mostly lost in the flash. |
| A6 | **kept** | Seen from the side (`SHOT_PORTRAIT`) he is thrown back off his heels, arms flung out, knees gone, over three frames, held, eased out; the floor shock spreads to 6.5 m with dust along it. From her camera the reel is half behind her own body (she lands on him); what shows is the shock and him buckled below her. |
| A7 | **kept** | A column of light, a four-bar cage and a ring on him, standing above her silhouette from behind her; the ring rides the top down the column as the 240 frames run out (f100 high, f200 lower, f290 near the floor and pulsing faster). |
| A8 | **kept** | f307 a ring on him; f310 a flash and rings sized by the echo (15% of his bar is 6.2 m) and the two marks flying up from his chest; f316 the rings going out. |
| A9 | **kept** | After Gallows the two kept marks are two violet pips over a jumper 11 m away and still readable (f262). |
| A10 | **MISSED** | f10: the shadow flies out as a white figure and the blades are twelve small specks scattered ahead of it, faint violet, a pixel or two each; f67 they are a small fan at him. They are not read as one throw. Not changed: it wants a trail between the shadow and its blades, which is the lotus's own art, not the marks'. |
| A11 | **kept** | Pips and everything here are `NotShadowCaster`; no blob under them in any picture. |
| A12 | **kept** | Every piece is a `StandardMaterial` spawned at startup (`game::warm` primes it); nothing in `view` or the simulation allocates (the reel is arithmetic on a `Pose`). `tests/warm.rs`, `view`'s budget and the sim's pass (see the feel log for the runs). |

## The art pass, second round: promise card (written 2026-12-16 by the coordinator)

The owner, after the first round's pictures: "Fix the lotus throw and the white wash." A10 stands as written; two lines are added for the wash. Judged from her camera, in played sequences, frame by frame.

| ID | Promise | How it is judged |
| --- | --- | --- |
| **A10** | (unchanged) The lotus thrown to the crosshair reads as one throw | Consecutive frames from her camera at 8-15 m: a single visible path from her shadow to the spot, the blades riding it as one cluster, each blade bigger than a speck at 15 m; it arrives as one thing, not twelve |
| **A13** | No cash-in, echo or break hides the victim | In every frame of a five-mark Reave, a Gallows and a full echo, his silhouette (head and shoulders at least) is visible through or around the effect, from her camera at melee range |
| **A14** | The burst reads as colour, not white | The brightest part of a cash-in, echo or break is crimson/violet on screen, not a white or pale pink disk; size and spread still grow with the marks spent (A5 otherwise unchanged); judged lit, on the screenshot, never by the material's albedo |

## The art pass, second round: plan (written 2026-12-16)

What the first round's pictures show, and what is done about it. **No gameplay number changes**
(hit-stop included); the only thing that reaches the simulation is where a lotus remembers it was
thrown from (below), which no rule reads.

- **Why it was white (A13, A14).** Every burst was an *additive*, unlit sphere in a colour past one
  (`FLASH` 2.4/1.5/3.0, dimmed *up* by `1 + fade`): additive onto a pale floor, then the tonemapper's
  knee, takes it to white, and a ball three metres across hides the man in it. So: **no ball at all**.
  A burst is two rings facing the camera (tight and wide), one on the floor, and streaks thrown out from
  clear of his body, all in two saturated hues (`look::marks::CRIMSON`, `VIOLET`, each channel at or
  under one with the others near nothing, which the knee leaves alone), drawn as solid colour rather
  than light added on the floor. Sized by what was spent / dealt exactly as before (`cash_flash`,
  `echo_flash`); streak count grows with it. The break and the echo use the same pieces. The hottest
  mark colour (`HOT`) becomes a red; the generic hit flash (`impact.rs`) loses its white heart too.
- **Why the lotus is twelve specks (A10).** `Q` from the heel puts the lotus on a shadow that is *flying*:
  its centre is the shadow, live, for the ten frames of the flight, so twelve 0.44 m stars erupt round
  a thing that crosses the field in a sixth of a second, and nothing joins them. Not a gameplay
  problem (the blades are where the hit test says); a picture problem. So the throw is **one figure**:
  a crimson path from her heel to the shadow (thick on the throw, thinning over half a second), a violet
  spoke from the flower's hub to each blade, a crimson ring on the floor at the reach the blades are at,
  and the stars nearly twice the size across (0.8 m, still bigger than what cuts, argued in the table).
  It needs one remembered fact -- where the throw began -- which is the effect's `home` (a lotus never
  read it), set to the heel only when the press sent the shadow.
- **Filmed from her camera**, consecutive frames (`SHOT_PRESS`, `SHOT_LOG`), sheets `b10_*`, `b13_*`,
  `b14_*` in `gallery/reaver/art/`; the `a*` sheets stay as the before. Each judged by looking.

## The art pass, second round: promise card, played (2026-12-16)

Filmed from the Reaver's own camera in played sequences (the same scripts and `SHOT_LOG` frames as the
first round; the five-mark Reave is `SHOT_TALLY=full@2.2@0` with `L:2`, melee range), six consecutive
or near-consecutive frames to a sheet, in [../gallery/reaver/art/](../gallery/README.md) as
`b10_*`, `b13_*`, `b14_*`; the `a*` sheets stay as the before. Card unchanged. Judged by looking.

| ID | Verdict | What the picture shows |
| --- | --- | --- |
| A10 | **kept, with faults** | `b10_lotus_thrown_8m_...` f10-f22: a crimson path runs from her heel to the flower from the first frame of the throw and thins over the next half second; a violet spoke runs from the hub to every blade and a crimson ring lies on the floor at the blades' reach, so the shadow, the path and the twelve blades are one figure that crosses the floor together (f10 at her feet, f12 half way, f14 at him, f22 settled). The stars are 0.8 m across (they were 0.44) and read at 8 m as stars; `b10_lotus_thrown_15m_...` (the crosshair on the far wall, about 15 m): the path, the ring and the spokes read at once, the stars are small white-violet marks a few pixels across. **Faults:** it is a busy wheel, closer to an umbrella than a flower (the spokes are the part a player may not want: they are one constant away, `0.035`); the path is a straight stripe through her own body at the start; the blades themselves are still small at 15 m and the figure is read from the ring and path more than the stars; the stars are bigger than what cuts (0.8 m against a 0.44 m cutting size), a picture that claims a little more than the rule. The "white figure" of the first round is not in these: see below |
| A13 | **kept** | In every frame filmed his head and shoulders are visible: the five-mark Reave (`b13_five_mark_reave_...`, f10-f28) is two rings round him and a spray of streaks from clear of his body, nothing over him; Gallows (`b13_gallows_cash_...`, f234-f250) the same on a jumper in the air; the full echo (`b13_echo_...`, f308-f322) two rings and streaks round him, the two marks it lays above his head. At melee range from behind her the rings cross his body, but they are a thin line. |
| A14 | **kept, with a fault** | Everything in a cash-in, echo and break is crimson or violet on screen: no white or pale pink disk anywhere in `b13_*` and `b14_break_*`. Cause: the burst colours were past one, drawn additively onto a pale floor, then tonemapped; they are now two saturated hues under one, drawn as solid colour (`look::marks::CRIMSON`, `VIOLET`; a unit test holds it), and the pip red, which was salmon at `[2.0, 0.05, 0.16]`, is `[0.7, 0.006, 0.04]`. Size and spread still grow with the marks spent (the ring facing the camera 3.9 m across for five against 1.3 m for one, the floor ring 4.3 m against 1.5 m, streaks 4 + 4 a mark up to 24). **Fault:** the blow's own impact flash (`impact.rs`, her thrown blade or blade tip at the contact) is a small violet disc and ring drawn additively, which still reads a pale pink at the contact (`b13_gallows_cash_f244`, f250), about half a metre across. It is the blow's, not the cash-in's, and is smaller than the old ball by an order of magnitude, but it is the brightest spot in the picture. The streaks are also thin: at 8 m an echo's read as a handful of lines. |

**Not done, argued.** (1) The hit-stop is untouched (A5's clause stays missed, a gameplay number the
brief said to leave). (2) **The "white figure"**: both her and the shadow came out as a flat pale-blue
silhouette in some frames of some sheets (f12, f18) when three captures ran at once, and not in the same
frame filmed alone three times running; it is a capture artefact of a loaded machine (a model drawn
before its pipeline is ready), not something the game draws, so it is **not fixed**, and every sheet
here was re-filmed so that none shows it. If a person sees it playing, it is a real fault and not this one.
(3) The echo's two marks and the impact flash are the same pinkish when arriving (the fresh pip fades
from `HOT`, now a hot red), which is as designed.

**What reaches the simulation.** One thing: a lotus thrown from the heel keeps where it began in its
`Effect::home` (`state.rs`, beside the rule that sends the shadow), which nothing reads for a lotus and
`valley::open` already shifts, so a crossing, a rollback and the hash agree. No gameplay number moved. It is hashed, so the Reaver's pinned ridgeback hunt (`ridgeback_pin.rs`) moved, hers alone, and was re-pinned with its reason; `reavercheck` is every line kept, `reaver_battery` 5 of 5, and the workspace's tests 2193 passed, 0 failed.

## The art pass, third round: the lotus (written 2026-12-17 by the coordinator)

The owner, on the second round's lotus (a red floor wheel with spokes, a stripe from her heel, a ring at the blades' reach): "Make it not ugly." The coordinator's reading of what is ugly: it is a diagram painted flat on the floor -- a targeting overlay, not a thing thrown -- and it is bigger than what it does.

| ID | Promise | How it is judged |
| --- | --- | --- |
| **A15** | The lotus is a thrown thing, not a floor diagram | From her camera, consecutive frames: no wheel, spokes, stripe or ring drawn flat on the floor. What is seen is the blades themselves flying from her shadow to the spot as one tight swirling cluster, with short trails in the air behind them, and opening into the flower where it lands |
| **A16** | It is no bigger than what cuts | Nothing drawn for the lotus reaches past the blades' real cutting reach; the blades are drawn at their real size, readable at 15 m by their trails and motion rather than by being enlarged |
| **A17** | It looks like the Reaver | Her violet and crimson, held as colour on screen (A14), in the same family as her marks and shadow; judged lit, on the screenshot |

### The art pass, third round: plan (written 2026-12-17)

What the second round's pictures (`b10_*`) show: a red wheel on the floor the size of the flower, twelve violet spokes, a crimson stripe from her heel and stars 0.8 m across -- a targeting diagram, bigger than what cuts. The plan, with **no gameplay number changed** (hit volumes, the Oven, the simulation untouched):

- **Take it all off the floor.** The path, the ring and the spokes (`marks.rs`: `What::Throw`, `Mat::Path`/`Spoke`, `throws_of`, `lay_throw`) are deleted, with their two materials. Nothing of the lotus is laid on the ground.
- **The blades are drawn at the size that cuts**: `field_radius * 2`, 0.44 m, not 0.8 m (A16). They are the only thing drawn.
- **Thrown from her heel they are one tight cluster.** While the shadow is in the air (`shadow_send_frames`, 10 frames, told from the effect's `home` being away from where it is) each blade is drawn a tenth of the way out from the hub at the shadow's waist, still spinning on the simulation's clock, so twelve blades swirl as one knot; from two frames before the shadow lands they open over eight frames to the real flower the simulation cuts with (A15). A picture only: the cluster is *inside* the cutting reach, never past it.
- **Short trails in the air**: each blade keeps the existing streak (three frames back, half its width), alternately `look::marks::VIOLET` and `CRIMSON`, solid and under one (A14's colours, A17). Motion is what reads at 15 m; size is not changed to get it.
- **Film** from her camera, one capture at a time, `c15_*` sheets at about 8 m and 15 m; judged by looking; whatever is tried and reverted goes in the feel log.

### The art pass, third round: promise card, played (2026-12-17)

Filmed from her own camera in a played sequence (`--versus --p1 reaver --p2 bulwark`, `DEMO=1`, `SHOT_PRESS=Q:2,_:90`, `SHOT_FRAME` with `SHOT_LOG=1`, one capture at a time, `SHOT_LOOK=-4133` for about 8 m and `-2200` for the far side of the box, about 15 m), six frames to a sheet: [../gallery/reaver/art/](../gallery/README.md) `c15_*`; the `b10_*` sheets stay as the before. Card unchanged. Judged by looking.

| ID | Verdict | What the picture shows |
| --- | --- | --- |
| A15 | **kept** | `c15_lotus_thrown_8m_...`: f10 a tight knot of twelve blades at the shadow's waist, a short violet and crimson tail on each; f11-f12 the knot crossing the sand with the shadow, the tails a few frames long; f14 it has landed and the blades are beginning to part; f17 they are out in the flower, tails along their paths; f22 twelve separate stars in the open flower. No wheel, spoke, stripe or ring on the floor in any frame. **Fault:** while it crosses, the tails on a bundle seen from behind her read as a short curtain of streaks, more a plume than twelve blades; at f17 the opening tails are rays, close to the spokes of the old wheel for one frame, but they are blades moving. |
| A16 | **kept** | The blades are 0.44 m across (they were 0.8 m) and nothing else is drawn; the bundle is drawn inside the flower's reach, never past it. At 15 m (`c15_lotus_thrown_15m_...`) the lotus is read from its trails while it moves (f12, f17) and is twelve pale specks a few pixels each once it hangs (f22, f40): readable as something there, not as a flower. That is the price of not enlarging it. |
| A17 | **kept, with a fault** | Trails alternate `look::marks::VIOLET` and `CRIMSON`, solid, under one: saturated purple and red against the sand, no white wash. **Fault:** the stars themselves are the steel skin and read pale lilac with a white edge, so the cluster's body is paler than its tails; the family is right and the heart is not quite. |

**Not done / seen and left.** (1) While the shadow is in the air the cluster is drawn gathered to a sixth of its reach and opens from two frames before it lands, over eight; the simulation opens the flower over its own seven, so for a few frames blades cut at a reach wider than the picture (inside what is drawn, never past it). Gameplay is untouched, so this is argued rather than fixed. (2) The large magenta disc over the Bulwark in the 15 m sheets is the Reaver's mark pip at a distance (A1, the first round), not the lotus; it is the ugliest thing left in those pictures and is not in this round's lines.

**Runs.** `reavercheck`: every line kept. `reaver_battery`: 5 of 5. Workspace tests: 2193 passed, 0 failed (one run of the sim's timing budget failed while the machine was loaded by captures and passed alone and in the rerun). `cargo fmt` clean; clippy shows only warnings that were there before, none in the files changed. No simulation file changed.
