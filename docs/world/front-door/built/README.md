# The front door as built (2026-12-24)

Steps 1 to 3 of [the plan](../README.md), on its stated assumptions. All pictures are the desk build at 1280x760 on the software renderer, driven by mouse and keys, but where said.

| Picture | What it is | What is still wrong |
| --- | --- | --- |
| [landing](landing.jpg) | what the game opens on, over the live Underfall | "Arena" is a stand-in: the game's name is the owner's. The camera does not drift, as the plan said it would |
| [hunts](hunts.jpg) | any creature, temper and class | one line a creature would say more than a list of names; no pictures of them |
| [hunt-started](hunt-started.jpg) | the Hornback, picked and started by two clicks, with the smaller HUD | the two meters at the left have no words |
| [versus](versus.jpg) | any stage and class, against a bot | the match then asks for a class again (its own twelve-second pick) |
| [more](more.jpg) | the valley, each class's hall, and the old window with everything else | the old window keeps its old looks |
| [stopped](stopped.jpg) | Esc in a game; the game stands still and the HUD is put away | nothing I can see |
| [leave](leave.jpg) | asked before a game is thrown away | taken before its small print was put right |

**How it hangs together.** `crate::open` (`crates/game/src/main.rs`) opens any game from the settings a command line or a link is made of, from inside any other. `crates/game/src/front.rs` is the screens: a stack,
so Back and Esc are the same one step. A run started with any setting at all goes straight to what it asks for, as before; `--front` (`?front`) opens on the screens.
