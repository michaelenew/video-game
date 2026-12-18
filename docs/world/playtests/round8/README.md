# Round 8 -- the rig after its four fixes (2026-12-18)

Two blind walks, `start underfall novice`, slot 1, one at a time. Both audits passed (system prompt not checkable, as always); both played the 10:00 minimum; neither died.

| | Haiku (`novice-haiku.md`) | Sonnet (`novice-sonnet.md`) |
| --- | --- | --- |
| farthest from start | 527 m | 586 m |
| kills (`you killed`) | 9 lines | 12 lines |
| `landmarks:` lines received | 95 | 48 |
| replies looking below -50 deg | 22 | 40 |
| lowest hp | 50 | 386 |

What the fixes did, as the walks show it:
- **landmarks** reach testers now; both used them (Haiku wanted the "lid hole" and waterfall by name; Sonnet walked to the waterfall).
- **fight words**: kills, hp after each hit and the attacker were read and used by both; neither asked what hit it.
- **camera to the floor**: still the first complaint of both. It is the aim model's (`aim::stands_at`/`stoop` need the camera ray through a short body; nothing between 0 and -45 deg at 1-2.5 m), with the engine lead.
- **goto**: one far goal, Sonnet's `goto -100 620`, was judged walkable, walked 90 s and ended `stuck: no nearer the goal (best 40 m off)` without the "from here" words -- the coarse grid is still too generous there. Rig's, open.

Wants both share, the rig's to weigh next: walk to a landmark by name (bearing and distance only now); fewer `new creature` wakes breaking a goto (both used `wake -new`); `take` choosing which of two near items; armour wear shown before it breaks. Not the rig's: no healing but salves; herd behaviour after its leader dies.
