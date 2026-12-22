# Blind walk 1 of the Underfall -- VOID as evidence of the level

2026-12-08. Two `blind-playtester` subagents, prompts exactly `start underfall champion` and
`start underfall dualmage`, run in parallel from a fresh session. Audits: both passed (only the play tool).

**Void:** both shared one play server, so one game: the second `start` replaced the first (tester A
played the dual mage), and each tester's commands moved the other's body. The resets "back to the
start" and some confusion are that. Fixed by one server per tester slot (rig). Kept for what it says
about the tool. Neither came within 258 m of the herd (start ~330 m).

What holds regardless: `do approach` does not take a body down ledges; nothing told them what hit
them (-25, a swing heard behind at 16-19 m); the eye picture did not show where to go.

## Tester A (asked for champion), verbatim

(as received from the run session)

> 1. What I did, in order -- frame 0: First `help` replied "game is still being built, send again in a minute". I retried and got the help text. `start underfall champion` put me at -3,22 as a dual mage with 1000 hp. Eight creatures were listed about 330 m ahead: a LEADER and lakestilts. ... frame 821: `do approach c0 10s` ran 600 frames. I ended in the air at y111.6 with the view pitched to -33 and "view: nothing". The `eye` image showed a flat tan floor, a blue capsule (me, I assume) and pale cliffs. ... frame 1905: ... It woke on a hit of -25 (hp 975) from something I couldn't see. ... frame 3255: `do auto c0` gave the error "auto needs a creature with a hunter plan -- a hall has none". ... `score` said 4 falls, 66% airborne, 0 jumps, 100 damage taken. ... frame 4205: `raw w 900` ended 295 m from the enemies and hit again twice (-25 each).
> 2. Arrival: I expected a fight arena. At frame 0 I got a text list of 8 creatures 330 m away and no picture until I asked for `eye`. First fight: no fight. First death: did not die. `score` showed 4 falls and my position kept resetting.
> 3. Frames 821 to 4205: walking forward and `approach` did not close the distance. ... I never learned what the hits of -25 came from. ... `view: nothing` and the `eye` image gave me almost no sense of where I was.
> 4. I wish I could ... know why I seem to fall or bounce back (4 falls) when I walk forward; see a map or a compass pointing at the enemies; have the look stay level (it kept going back to -31 or -33 pitch after `approach`); know what hit me for -25 while nothing was visible.
> 5. It would be cool if ... the start gave a one-line goal (for example "reach the leader" or "survive"); the first reply said how far the fight is, and how to get there, since 330 m takes minutes.
> 6. Would I go on? Not yet. After about 4200 frames I had not fought anything or understood the terrain. I'd go on if there were a clear way to reach the enemies.
> 7. The game never asked a question at a pause.

## Tester B (dualmage), verbatim

> 1. frame 0: ... I was a dual mage with hp1000 at (-3,22). Eight creatures (a LEADER and "lakestilt") were listed about 330m ahead. ... frame 221: `do approach c0 10s`. I took a hit of -25 (hp975) from something unseen. The view said "nothing". frame 1001: `watch 3s`. Frame counter jumped from 221 to 1001. My hp was back to 1000 and my position was back near the start ... frame 1975: `raw w 60`. I was in the air at y54.9 ... The snd line said "drop-f8". ... frame 3195: `raw w 200`. I was back at the start, hp1000 ... frame 3285: Tried dodge forward and jump forward. Nothing changed. `eye` showed a pale blue corridor with a tan ledge on the left. frame 4345: Fired lmb, then rmb, then walked forward. ... Sounds of swings and windups at d16-19 came from behind me (L180). frame 4375: Turned around. I saw nothing, and the wall/drop line said "drop-f79".
> 2. Arrival: I expected a fight with the group of 8-10 enemies. The game started me on a ledge with the enemies 330m away. First sight: the enemies appeared in the obs list only. They were never on screen, and the picture showed a pale corridor. First fight: did not happen. First death: did not die. Falling seems to send me back to the start with hp restored. I am not sure that is what happened.
> 3. I was unsure what was hitting me for -25 when "view: nothing". ... I kept ending up airborne over a drop and being sent back to the start. I could not tell how to cross or avoid it. ... The frame counter jumps (221 to 1001, 1162 to 1975) were confusing. ... Swings and windups from behind me at d16-19, with nothing visible when I turned.
> 4. I wish I could ... see what hit me; be told when the game resets me after a fall; get a hint about the route past the drop.
> 5. It would be cool if ... the obs said what kind of ground I am standing on and how to get to the enemies. For example, it could show whether the path ahead is a bridge or a gap.
> 6. Would I go on? Only a little. The spells and the 330m approach look interesting. But I spent my whole session falling off the same edge and never got to use a spell on an enemy.
> 7. The game asked no questions at pauses.
