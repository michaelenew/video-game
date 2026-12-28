# The front door: a landing screen, a menu you can go back in, and a smaller HUD

**The plan of 2026-12-23. The front screen is built** ([built/](built/README.md), `crates/game/src/front.rs`); "today" below means 2026-12-23. The look and the flow are the owner's. The owner's words are in
[`world-engagement.md`](../../design/plans/world-engagement.md), "2026-12-23 (later): the front door". What exists today, in pictures:
[`today/`](today/README.md); every way in, from the code: [`today/ways-in.md`](today/ways-in.md).

**The short of it**

- Today there is no front door. The game opens in the middle of a fight, and everything else is a letter key or one long Esc window that mixes playing,
  settings and developer's tools.
- The new menu needs almost no new machinery. A browser link, a command line and a multiplayer room **already start a
  game through one function** from one set of settings (`start_world`, `platform::Options`). A menu button can fill in those same settings. So
  it works on the desk and on the page alike, and every screen can also be a link.
- The HUD's trouble is less what is missing than what is there: a first-time player sees two unlabelled bars, a score of 0 and a developer's readout, and
  not what their own buttons do.

## 1 · What a person meets today

| | Today | Why it fails somebody new |
| --- | --- | --- |
| Opening the game | an empty street in the valley's town, as a Champion ([picture](today/first.jpg)); no title, no choice | nothing says what the game is or what else there is; the one line on screen is "Nobody fights here" |
| The Esc window | playing, settings, replays, tutorials, places, stages and the dummy in two scrolling columns ([picture](today/menu.jpg)) | much of its text is dark grey on black; it covers the fighter; some of it is meant for us ("cargo run -p hunt ...") |
| Hunts | `H` hunts the Ridgeback, `Shift+H` steps to the next creature, one at a time, in a fixed order | to reach the eighth creature you load the seven before it; the list of creatures beside the Esc window is **words, not buttons**, and prints as "Ridgeback trophies - tempers 0" |
| Versus | `N` and `Shift+N` step through, or a wall of buttons in the Esc window | the same, and nothing says what the three kinds are. The class pick names only the class you have, in letters that cover your fighter ([picture](today/versus_pick.jpg)) |
| The valley | `V` | one accidental key and your fight is gone |
| The Underfall as the recruit | **only by a flag** (`--underfall --novice`), or a query string | the hour the owner wants people to play cannot be reached from inside the game. Once there, the Esc window lights **"The valley"** as where you are, and does not list the Underfall ([picture](today/underfall_menu.jpg)) |
| Going back | does not exist | every trip is one way. `Backspace` restarts at once, with no question |
| Dev mode | `F10` or `--dev` | hidden. And **`F7` (the tuning panel) and `F9` (the animation editor) open for any player, without it** |
| The page | the game in a frame under "Arena -- prototype" ([picture](today/page_before_click.jpg)) | it says "a few megabytes" and the game is about 52 MB before compression; it says six classes and offers five; the controls are a very long list below the fold |
| The list of controls (`--help`, and under the page) | | it calls the Underfall "a bare stub place with a lip and a few boxes" |

**Keys that end what you are doing without asking:** `H`, `Shift+H`, `N`, `Shift+N`, `V`, `T`, `Backspace`. All of them work for everybody, all the time, next to
the keys you fight with.

**A clash that is coming:** `1` to `7` set what the training dummy does. The owner's abilities are to sit on `1`, `2`, `3`
(exploration 0041, on `main`), and the rock at the top of the climb already uses `1`-`5`. The dummy's keys should go into the menu first.

## 2 · The proposed flow

Seven screens. `Esc` or a **Back** button always goes up one, and the last one up is the landing screen.

```
LANDING                          behind it: the Underfall, live, the camera drifting, no HUD
 |- PLAY                          -> the Underfall as the recruit (one press; the default)
 |     "Continue" instead, if there is one to go back to
 |- HUNTS                         -> a list: each creature, a line about it, trophies -> pick a class -> go
 |- VERSUS                        -> 1 what kind (duel / hill / five points)  2 which stage  3 against whom -> go
 |- WITH A FRIEND                 -> make a room or paste a link; then PLAY, HUNTS or VERSUS, inside the room
 |- MORE                          -> The valley / Learn a class (the halls) / Jump courses / The Warden's keep / Replays
 |- SETTINGS                      -> mouse, view, sound, input delay, keys; Dev mode (a switch)
 '- QUIT                          (desk only)

IN A GAME, Esc                    the game stops (alone; with a friend it carries on, and the menu says so)
 |- Back to it
 |- Start this again              asks first
 |- Change class / Dummy          only where that means something
 |- Settings
 '- Leave to the front            asks first
```

Three rules make it a menu you can go back in:

1. **One screen, one question.** Never two columns of everything.
2. **Nothing takes you out of a game but the menu**, and that asks first. The letter keys that do it now go away, except in dev mode, where they stay for us.
3. **You come back to where you were.** Leave a hunt and you are on the hunts list, on that creature.

### What each costs

Sized against two jobs just done: **S** is about the first-class panel at the top of the climb (one small screen and its keys);
**M** is about the clicks trial flag (some 700 lines over ten files). Sizes are judged from reading the code, not from trying it.

| Piece | Size | What it reuses | What is new |
| --- | --- | --- | --- |
| **A. One way to open anything** | **M**, first | `start_world`, `platform::Options`, `online::begin_again` | "Is this the recruit's game?" is asked of the *command line* in several places (`novice::wanted`, `tended::wanted`, the opening look). It must be asked of the *session*, or a menu cannot choose it. Everything else waits on this. |
| **B. Landing, and the Back rule** | **M** | the Esc window's toolkit (`egui`: mouse, scrolling and text boxes already work, on the page too) | a stack of screens; a look of its own; the Underfall running behind, without a HUD |
| **C. Hunts list** | **S** | `species::shown` for the creatures, `trophies.rs` for what you have beaten and which tempers are open, `Travel::hunt` | a line about each creature; a picture of each is a further job, for the Look lead |
| **D. Versus screens** | **S** | `sim::versus::STAGES` with their themes, the bot's five levels, the class pick already in a duel | splitting one wall of buttons into three questions |
| **E. In-game Esc menu** | **S** | most of `menu.rs`, sorted; `Travel::RESTART` | stopping the game when alone; "are you sure" |
| **F. More** | **S** | `tutorial::menu`, `world`, `fast_travel`, `picker::next_course` | moving them |
| **G. Settings, with dev mode as a switch** | **S** | `settings.rs`, `toggle_dev_mode` | `F7` and `F9` go behind it; mouse and view as sliders (they are keys only today). **A dev world is made at the start** (`World::dev`), so the switch turns on the tools at once, and the item panel only from the next game |
| **H. With a friend** | **S** now | `online::create`, `join`, `leave` | the same thing on its own screen; see section 5 |

**Order:** A, B and PLAY in one go (that alone is a front door), then E, C, D, then the rest.

**The page.** All settings come through `platform.rs`, so nothing in the menu may ask which one it is on. Three differences to respect: a page has no
Quit; Esc on a page only lets go of the mouse, which the game already reads as Esc; and sound cannot start before the first click, so **the landing's first
click must be the one that starts it**. The page around the game has its own title and help text, written for a prototype. Those need the same rewrite.

**Risk:** the valley and the versus stages are loaded ahead of time so that the first trip does not freeze (`sim::lazy`). With a menu there is a natural place
to do that, while the landing is up, but it has to be measured on the page, where it is slowest.

## 3 · The HUD

### What walkers said

**Read with care.** Blind walkers play a text and picture version, not the game's screen. So a quote shows what a newcomer *needs to know*; whether today's HUD already
says it is a second question, answered from the pictures.

| They said | Where | Does today's HUD answer it? |
| --- | --- | --- |
| "Did not know which button was the Rush." "Pressed buttons and could not tell what any of them did." | Shelf, Champion; the lake, Champion | **No.** No button is named anywhere but in the class halls and the help page |
| "I could not tell what my new spells had done"; nothing lists which button raises a stone | the hill; the clicks trial | **No** |
| "What would put me off is fighting as a Novice, where I could not tell what my swings were doing" | Shelf, Novice | **Partly**: hits flash and sound, but a small animal shows no health |
| "I couldn't tell whether the brackenmaw was dead or had just left my view" | early walks | **For the Brackenmaw, yes while it hunts you**: one bar across the screen. The herd and the thirty or so smaller animals have none, and nothing marks a death |
| "I did not understand ... how the meters worked until after it had cost me" | the lake, Dual mage | **No.** Two bars with no words |
| "be told what class I got when I won" | the clicks trial | that one is a fault, and is reported |
| "I did not know which figure was me" (two walks) | the lake, casters | **Mostly yes** in the game, whose camera sits behind you. It is the rig's small pictures. Not a HUD job |

### What is on the recruit's first screen now

From the first frame ([picture](today/README.md)): a chip with the class's name; a health bar; **a 0** (rounds won, in a place with no rounds); two empty bars and three pips
marked "Hit:" (the Champion's momentum and rhythm, which the recruit has not been taught and cannot use yet); the kit in words; and a three-line readout at the bottom
left, hard to read over most floors ([in the town](today/first.jpg)), "Novice / free / bare hands", which its own source file calls a developer's instrument.

### The smallest HUD that fixes the first hour

**Take away** (dev mode keeps all of it): the 0; the momentum and rhythm bars until somebody has a class that uses them; the three-line readout; the kit sentence.

**Add four things:**

```
                         (creature's bar, over the creature: being built)


                       "Then the waterfall. It's the only way out."        1  what somebody says to you
                                  [X] take the spear                       2  what you could do right here

  HEALTH ============--------        [L sword] [M  ---  ] [R spear]        3  what each button is
  salves o o                          quick,close          long,narrow
```

1. **Words said to you**: one line, low in the middle. The Underfall lead's worker has built it for the dying hunter's orders; it becomes the one place anything speaks.
2. **What you can do here**: one line, only when there is something: take, feed, become. Today these hints share a sentence with the kit.
3. **Your buttons, drawn as buttons**: one tile a click with the weapon's picture and two words. **An empty tile is simply empty.** A new click arriving in its tile *is* the lesson of
   the [clicks plan](../intro-clicks/README.md). The tile dims while the move is not ready. Later, `Q`, `E`, `1`, `2` and `3` are more tiles of the same kind.
4. **The creature's health over the creature**, every creature (being built), and a mark when it dies. It answers "is it hurt" and "is it dead" together, and
   needs no name plate.

**For the Dual mage** (not in the first hour): each bar on the side of the button that fills it, with one word when it is full. That is worth its own look; it is not in this step.

| Piece | Size | Reuses |
| --- | --- | --- |
| Take away | **S** | visibility only; `hud.rs` already hides rows by class |
| The words line | being built | Underfall's panel, reviewed today |
| What you can do here | **S** | the notes in `novice.rs` and `tended.rs`, said in one place |
| Button tiles | **M** | the move table names each move; **a picture for each weapon is new art** (letters will do to try it) |
| Health over the creature | being built | every creature, always, by the owner's order of the same evening |

**How it would be tried:** the same blind walkers cannot judge it, since they do not see this HUD. It is a thing for people, and the owner's brother is the first.

## 4 · What to build first, if the owner agrees

After Engine's merge of `main` (it touches `main.rs`, and so does A):

1. **A, B, and PLAY**: the game opens on a title, and one press starts the recruit in the Underfall.
2. **Take away, the words line, and the button tiles in letters.** (Health over every creature is ahead of all of this: the owner asked for it the same evening, and it is being built.)
3. **E**: Esc stops the game, and Back works.
4. Hunts, then versus, then the rest.

Steps 1 to 3 are what somebody's brother needs. The rest is for people who come back.

## 5 · What the menu needs from rooms (Engine's question)

Only this, whatever the design turns out to be:

- a list of who is in the room, and each one's class, that can change while the screen is up;
- "may I leave now?" always answered yes, and what happens to the others when I do;
- what an arriving friend sees: the fight in progress, or a wait;
- whether the room, or each person, chooses the next hunt.

Until then, the screen shows today's rooms as they are, sizes and all.

## 6 · The owner's to decide

1. **Does PLAY always start the hour over, or does it remember?** Nothing is saved about the Underfall today. "Continue" can only mean *this sitting* unless that is built.
2. **Which class for hunts and versus**, for somebody who has only been the recruit: all five open, or the ones reached? This plan assumes all open.
3. **The game's name.** The landing needs one; the window and the page both say "Arena -- prototype".
4. **May the letter keys go** (outside dev mode), all seven at once?
5. **Stop the game on Esc** when alone? Today the world carries on behind the menu.

## 7 · Not known

- Whether the Underfall running behind the landing is affordable on a page: it is the heaviest place there is. A still picture is the fallback.
- Whether `egui` can be made to look like this game rather than like a tool. If not, the landing is drawn with the engine's own interface, and B grows.
- How long 52 MB takes a person to download, and what they see meanwhile. Not measured on a real connection.
- How much of the versus flow people want at all; nobody but us has used it.
- The sizes are from reading. The last two jobs came in near their guesses; that is all the basis there is.

## 5 · Later: characters (the owner, 2026-12-24)

> "The game will become that you build your character then fight with that character. People will have multiple characters though. Fast class switching remains a dev feature for now"

- **True today:** a class is chosen as a game is opened and kept to its end. Changing it in play is dev mode's, but for the halls, a match's pick and a room of friends. Versus against the bot does not offer a new class between rounds, and that stands.
- **Not to be built yet:** one day the landing screen lists a person's characters, and Play is played with the one they pick. Until then, whatever is added to the landing should leave room for that list, and "which class" should stay a choice made before a game, not in it.
