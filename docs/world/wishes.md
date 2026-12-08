# Wishes

Newest first. Who, where (tape and frame if there is one), the wish, and the lead's answer: now, later, or no and why.

## 2026-12-08 -- Underfall blind walk 3, dense layout (playtests/2026-12-08_underfall_blind_3.md)
- Elementalist, Reaver: a goal / "what winning looks like" -- no (plan §2d: no text); third walk running that every tester asks. Underfall and creature leads: the place and the herd have to make a purpose felt (danger, a hunt to watch).
- Elementalist: "could not tell whether they were prey, scenery or enemies" -- creature lead (the herd only runs; nothing hunts it yet).
- Elementalist, Reaver: "approach keep going through new sightings" / "wake defaults did not spam new in a crowd" -- rig: now (a crowd's arrivals wake once).
- Elementalist: "have do attack tell me whether it hit or missed"; Reaver: score "1 of 21 Reaves landed" while health fell -- rig: now (the landed count is wrong for herd fights).
- Reaver f342: herd listed at 650-690 m after a fall -- rig: now, investigate (a far group, or a tier read gone wrong).
- Reaver: "pick a move by name inside do (do executioner c0)" -- rig: now.
- Reaver: "a short summary of what happened during a long run" -- rig: now (kills, damage dealt and taken on the woke line).
- Reaver: "see where the herd is going (a heading)" -- rig: later; a moving body's heading in obs is what eyes give.
- Elementalist: "learn how aiming works" / "help said what Air ball is for" -- rig: later; `kit` could say each move's kind of aim (aim.rs's six).
- Elementalist: "obs show the LEADER's role" -- creature lead.
- Reaver: "the game said whether a fall was coming before goto took it" -- rig: later.

## 2026-12-08 -- Underfall blind walk 2 (playtests/2026-12-08_underfall_blind_2.md)
- Champion f0: "Know the goal" -- no (no text or marker, plan §2d); Underfall lead: the Lip must make the goal felt. Two testers in two walks asked.
- Champion: "See the herd without walking 330 m" / Dual mage: "the start put me nearer the herd" -- Underfall lead's call; the walk was "boring" to both (~3000 frames of `goto`).
- Champion: "Tell which of my hits landed" (score: 0 of 13 Sword landed while health fell) -- rig: now, check the score's "landed" for herd fights.
- Champion: "the creatures reacted to me" -- creature lead (the herd only ran).
- Dual mage f5077: "Know whether a target died or only left view" -- rig: now, partly: a kill seen or heard is an event; a body that leaves view says "lost sight of".
- Dual mage: "Use the buttons myself instead of only `do attack`" -- rig: later; raw keys exist, `kit` and help should make casting a named move obvious.
- Dual mage: "See the 39 Storm throws land" -- rig: now, with the score check above.
- Dual mage f600: "I woke up in mid-air with no idea how I got there" -- rig: now, an approach that steps off a ledge says so.

## 2026-12-08 -- Underfall blind walk 1 (void as level evidence: two testers shared one game; see playtests/2026-12-08_underfall_blind_1.md)
- A: "know why I seem to fall or bounce back when I walk forward" -- rig: now (fall/respawn event line).
- A: "see a map or a compass pointing at the enemies" -- later; the level must show the way (Underfall lead); a compass would tell what the screen does not.
- A: "have the look stay level after approach" -- rig: now (approach should not leave the look on a target far below).
- A, B: "know what hit me for -25 while nothing was visible" / "see what hit me" -- rig: now (a hit names its kind as a sound would, and its bearing).
- A: "the start gave a one-line goal" -- no: the plan's rule is no text, no marker (§2d); the place must give the goal.
- A: "the first reply said how far the fight is, and how to get there" -- no, same reason; Underfall lead to judge whether the Lip shows the way.
- B: "be told when the game resets me after a fall" -- rig: now, as A's first.
- B: "get a hint about the route past the drop" / "obs said ... whether the path ahead is a bridge or a gap" -- rig: now, partly: the ground line should read ledges and gaps ahead the way eyes would; and a path-taking `goto` for the reflexes.
- Gnawers smoke test (fresh session, 2026-12-07): "a kill message (c6 LEADER down)", "a weapon choice in `do attack`", "a note when an attack misses or is cancelled", "replies that show who got hit" -- rig: later.

