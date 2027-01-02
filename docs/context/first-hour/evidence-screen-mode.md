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
Something to answer is: a floor mark, a windup of another creature, or the quarry's pose *drawn*, *loosed* or *sagging*, on the first frame it is on the screen. A reply comes back no sooner than 15 frames after the last one, standing still.
A dodge, attack or jump begun sooner still happens, and leaves `REACTION early press frame= key= after= of= limit=` on the side channel, so in the run log; `score` counts them, and `rig/walk-report.py` prints an *Early presses* line.
The same test as the scripted hunter's audit (`hunt::hand::too_soon`), without its excuses. The log also keeps a state line with the health the reply no longer prints.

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
| SpikeSpray | its tail lifts high over its back and quills stand up along it | its tail comes down and quills fly out from it | tail yes; quills are `view::spoor`'s `Bristle` and `Flight` traces, read not seen |

After any of them: *its head sinks and its frill goes down* (`world::spent_cue`, half down) and *its head comes up and its frill stands up again* (the head back near its height, or the cue over sooner). Also *it flinches* (`Live::stun`),
*it stands level on its four feet, head up* (a windup cut short), and, once after a move, *it walks away from you, head up* (the ground it covers against where you stand; it never steps backwards in this build, `Act::Go` only goes forward).
**Could not be read headless:** the baked grown skin's own deformation, the hit recoil (`view::hits::recoil`) and the effects. The joints are the sim's; whether the *picture* reads is still open.

## What still leaks (say so in any report)
- `t=` stays a frame number, because the tester's prompt and the rig ask for frames: a tester can subtract. Distances and bearings in metres and degrees stay, standing in for the picture.
- `step 60 wake; raw a+dodge 6` on one line answers anything at a perfect 15 frames without reading it. A press planned blind is logged, not stopped.
- Each sentence is a clean label: it reads better than a silhouette does, and two moves are never confused. It tests whether the *idea* of a warning works, not whether the picture does.
- Other creatures only *wind up* and *strike*; their poses are not written. The one line of advice after a fall (`world::downed_by`), which the game does show, is not told by `play` in any mode.
