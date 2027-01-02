# A tester who gets the screen and the speakers, and fights by hand (`play --sight screen`)

Scope: the `play` text game's replies about a fight, one animal first: the first hunt's quarry (bred kind 65, `start harrowgate <class>`).
Built 2027-01-02 from [the sizing](evidence-screen-only.md); **no blind walk has used it yet**. Rig words, never a HUD template.
Run: `play --sight screen`, or `PLAY_SIGHT=screen` in a slot. It sets the picture and scene words as `both` does. Code `crates/play/src/screen.rs` (words, hands, log),
`src/pose.rs` (the quarry's poses); tests `crates/play/tests/screen_sight.rs`. Every other mode's replies are unchanged.

## What the game's screen carries (checked in code 2027-01-02)
- A blow you deal: its number over the body struck, and a running total from the second hit (`view::hits`, `Hits::run`; the mode prints that same total).
- A blow you take: **no number over your own body** (`view/src/hits.rs`, "Your own body has no number"). Your health is a bar fill (`game/src/vitals.rs` `health`, no text in it).
- A creature's health: a bar fill and a pale slice (`view::bars`, `game/src/bars.rs`), thin and dim while it is unhurt and not after you, full size when it is. For a creature that can be knocked down a thin second line; the mode leaves that out.
- The quarry's charge lane: **violet, filling brighter violet, red as it runs** (`game/src/spoor.rs` `Batch::lane`; `game/src/beast.rs` skips kind 65 in the ordinary amber markers). `crates/eye/src/marks.rs` drew it **amber**, so testers' pictures
  and reports up to this date say amber. In this mode the eye draws the game's violet (`eye::Options::game_lane`, off elsewhere) and the words say violet.

## In a fight
For ten seconds after the last of: a creature on the screen within 40 m (`view::bars::RANGE`) wearing the game's fighting bar (`Creature::hunting` or `fighting`), or a blow landing either way. Over at once if that creature falls or you do.
Then every bot is refused (`error screen_only: ...`): `do`, `fight`, `go`, `climb`, `hop`, `get away`, `watch`. A walk under way when one begins stops and says so.
Refused at any time: `fight`, `do attack|auto|dodge|circle|retreat`, `get away`, `fork`, `knob`.

## The reaction limit (`hunt::REACTION`, 15 frames)
**The reply waits, not the body.** It comes back no sooner than 15 frames after the last new thing to answer was first on the screen (a floor mark, another creature's windup, the quarry's pose *drawn*, *loosed* or *sagging*). Direction keys the last `raw` held stay down until then;
buttons do not. A new phase inside the wait starts it again, as a person who has only just seen it could not answer it either: a tester who wants to swing into the opening without having read it has to plan the swing blind, on the same line, and that is logged.

**Which press answers what** (`Session::screen_press`), each threat once by a button and once by the feet:
- A *blow coming* is one threat a move, dated by its **first** sign on the screen (the lane, else the windup's pose, else the strike if that was first seen). A dodge or a jump answers the latest that no button has answered. The phases after it are not new threats.
- An *opening* (*sagging*) is what an attack answers. A swing during a windup is judged against nothing.
- A direction key answers the latest lane not yet stepped out of (a key that goes down with a dodge is the dodge's). One already held when the lane showed is no answer.

Nothing is stopped. The side channel, so the run log, gets `REACTION early press frame= key= after= of= limit=` for an answer begun sooner than 15 frames after its threat showed, and `REACTION chained answer frame= key= after= of=` for one begun in the same command line its threat first showed in
(`step 60 wake; raw a+dodge 6`): the tester had not read it. One press can leave both. `score` counts them and `rig/walk-report.py` prints *Early presses* and *Chained answers*.
Known misses: with two creatures winding up at once the later is taken for the one answered; a windup shown by a creature other than the quarry has no opening to judge a swing by. The log also keeps a state line with the health the reply no longer prints.

## The quarry's poses
Read off `sim::breed::world::boxes`, the joints the game hangs the grown skin on (`view/src/bred.rs`) and the eye draws. **A sentence waits until the body shows it** (`pose.rs` `shows`: the height or reach of head, feet, shoulders, tail against the same animal standing), a few frames after the move begins. Once a phase, never the move's name or what follows.

| Move (`strike.rs` `motion`) | Windup, as drawn | Strike | Sure? |
| --- | --- | --- | --- |
| Charge | it drops its head low and a forefoot rakes the ground | it runs straight ahead, head low | yes |
| Stomp | it lifts one forefoot high, its head up and turned aside | the lifted forefoot comes down | yes |
| Bite | it draws its head up and back over its shoulders, haunches sinking | its head comes forward and down | jaws are not mentioned: `c.jaw` opens them in the drive, not checked in a picture |
| BackKick | it leans forward onto its forefeet, shoulders dipping, its head turned aside | both hind feet go out behind it, off the ground | the hind feet lift in the windup's second half; not said, one sentence a phase |
| RearSlam | it rears its head and forequarters up, both forefeet off the ground | it drops forward, both forefeet coming down | the descent starts nine frames before the strike (`drive_at`), the sentence after it |
| TailSweep | it twists at the hips and its tail curls up and out to one side | its body spins and its tail swings across behind it, low | yes |
| Shake | it sinks low over all four feet, head and tail drawn to one side | it springs up and its head and tail whip round to the other side | the drawn skin may jiggle more than the joints do |
| SpikeSpray | its tail lifts high over its back and quills stand up along it | quills fly out from it | said on the first frame `view::spoor` draws them (`Sign::Flight`, tested); the tail comes down over the same frames |

After any of them: *its head sinks and its frill goes down* (`world::spent_cue`, half down) and *its head comes up and its frill stands up again* (the head back near its height, or the cue over sooner). Also *it flinches* (`Live::stun`: **the eye's picture shows nothing for it**; the game's skin recoils, `view::hits::recoil`),
*it stands level on its four feet, head up* (a windup cut short), and, once after a move, *it walks away from you, head up* (**only the way it goes is measured**, the ground it covers against where you stand; "head up" is its ordinary walk's carriage, not measured; it never steps backwards in this build, `Act::Go` only goes forward).
**Could not be read headless:** the baked grown skin's own deformation, the hit recoil (`view::hits::recoil`) and the effects. The joints are the sim's; whether the *picture* reads is still open.

## What still leaks (say so in any report)
- `t=` stays a frame number, because the tester's prompt and the rig ask for frames: a tester can subtract. Distances and bearings in metres and degrees stay, standing in for the picture.
- `step 60 wake; raw a+dodge 6` on one line still answers anything at a perfect 15 frames. It is logged as chained, not stopped: read the count before reading the fight.
- Each sentence is a clean label: it reads better than a silhouette does, and two moves are never confused. It tests whether the *idea* of a warning works, not whether the picture does.
- Other creatures only *wind up* and *strike*; their poses are not written. The one line of advice after a fall (`world::downed_by`), which the game does show, is not told by `play` in any mode.
- A walk's "on the way" lines (any `raw` with a direction key for eight seconds) use the same pose words; a state this mode has no words for is dropped, there and in `obs` (`screen.rs` `state_words`).

## Independent review (2027-01-02) and limits to state in every report
Reviewed by a second worker on `735b275`: accepted with fixes, no blockers. Verified: the scrub has no leaks across full quarry fights (champion, reaver; brackenmaw and galewing topples read "down on its side"), bots are refused in a fight, default modes unchanged (0 differing lines, 144 pictures identical), the reaction constant is `hunt::REACTION`.
**Limits a report must carry:**
1. **Evading on foot is logged only for the Charge lane.** `step 60 wake; raw s 30` logs nothing against Stomp, Bite or TailSweep, and `raw crouch 30` is never logged. Find such chains by searching the run log for `wake;`.
2. **The reply hold still costs:** buttons stay blocked until 15 frames after the sag shows. Bite and BackKick: a first press at f50, recovery ends f64, so 14 of 34 frames are left; Stomp 34 of 54. Taps landed inside every opening tried for champion, reaver and dualmage, but on Bite and BackKick only 1 to 6 frames before recovery ends. **A missed punish on Bite or BackKick is not evidence that the opening reads badly.** Elementalist and bloodmage punish timing is unchecked.
3. Possible over-flagging when a combo is already running as a sag appears (not reproduced); with two creatures winding up the later one is taken as the answered one.
4. Other creatures still say "winding up" and "striking"; `look at b65` still gives exact aim; a creature that has given up the chase can still count as a fight because its bar stays up; `t=` is still a frame number; obs distances stay in metres; clean sentences are easier to tell apart than silhouettes, so this tests the warning's idea, not the picture.
5. How to run: `python3 rig/walks.py ready --screen <scenario> [class class class]` writes a marker file beside each slot pin (`<N>.screen` in the rig slot-start folder); `rig/play-mcp.py` then starts the game with `--sight screen` at the next `start`.
