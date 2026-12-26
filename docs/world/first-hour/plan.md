# From the top of the waterfall to the second click: the plan

Systems, 2026-12-26, for the owner's words in [direction.md](direction.md). **A plan; nothing of it is built.** Times are what we aim at, and are
guesses until somebody plays it. "Today" was read in the code at 3c43d743.

**In short: about ten minutes, eight short steps, one new thing in each.** Most of the parts exist. What is missing is a class that has only one of
its clicks, five people to choose between, a lesson that says one thing at a time, and a hunt small enough for one click.

## What the player goes through

| | At | What happens | The one new thing | Lasts |
| --- | --- | --- | --- | --- |
| 1 | 0:00 | Over the edge of the hole into daylight. The camp is in view; the captain calls you over | people | 40 s |
| 2 | 0:40 | The captain's few lines (script.md, scene 4). Five hunters at their work; walk up to one, one line each | what a class is | 90 s |
| 3 | 2:10 | Confirm once. You are that class, with **one click**. "Good. We move before dark." The screen goes dark; two words say time has passed | your weapon | 15 s |
| 4 | 2:25 | You stand in the town's square, the gate open ahead. Seven seconds on, in a yard beside the road, is the hunter you chose, with a post to hit | that click, tapped: land it three times | 20 s |
| 5 | 2:45 | The same click, the one other thing it does best (held, or in the air) | the same click, a second way: land it once | 30 s |
| 6 | 3:15 | The post swings, slowly, and you can see it coming | dodge it, then hit it: twice | 40 s |
| 7 | 4:00 | "There's one small one over the river. It's yours." You can see it from the yard; six seconds' walk | hunting something alone | 3 to 4 min |
| 8 | 7:45 | It falls. Your hunter walks up: "Now you're ready for this." **The second click**, there on the spot. Land it once, then one click after the other | the second click | 60 s |

At 9 minutes the lesson is over and the valley is open. The third click, the keys and the ability are for later hunts.

**Rules.** One line on the screen at a time: what to do, and the button. A step is done when you do it, and the next line comes at once. No list and no
score. Nothing is locked: walk past the yard and the hunt is there, whatever step you were on. Knocked out, you wake at the gate and the animal is
waiting; nothing before it is repeated.

## Which click first, which second (a proposal: feel is the owner's)

The first must be able to win a fight alone. The second should do what the first cannot.

| Class | First | Second | Why | To be measured first |
| --- | --- | --- | --- | --- |
| Champion | left, **sword** | right, **spear** | close and quick, then reach. The script says "you'd start with the sword" | nothing doubtful |
| Shadow Reaver | left, **Reave**, a dashing cut | middle, **thrown blades** | in and out, then from afar. The shadow (right) is the hard idea, so it is last | nothing doubtful |
| Elementalist | middle, **fire pillar** | left, **raise a stone** | a stone alone may not win a fight, and fire does. But stones are who they are | can stones alone win? If so, stone first |
| Blood mage | left, **Rend**, a quick rake | middle, **black spike** | a quick blow, then a blow from the ground | nothing doubtful |
| Dual mage | left, **dark** | right, **light** | one hand, then the other | does one hand alone overfill its bar and hurt them? |

One click means all of that button, tapped, held or in the air. Move, jump, crouch and dodge are always there. The other two clicks, `Q`, `E`, `F`,
`R` and the ability do nothing, and their tiles are not drawn.

## What there is today, and what is missing

| Piece | Today | Missing |
| --- | --- | --- |
| The recruit | wakes in the pit with one click; the menu's PLAY starts there | -- |
| Taking a class | works: a rock at the top of the climb, keys 1 to 5, `X` (`World::stepped_up`). Gives the **whole** class | five people in place of the rock and the list; one click |
| Some of a class's buttons | the recruit's buttons are already sifted in the simulation (`Carry::press`) | the same sieve for a class |
| Going to the town | the word exists and keeps kit and companion (`Destination::Valley`) | it is another map: it must be loaded behind the dark screen, without a freeze |
| A teacher | five class halls: 10 or 11 rooms, 23 to 37 tasks each, with a post and a check for every move | one line at a time; three steps, not thirty. The checks and the swinging post are reused |
| The town | Hearth, whole; nobody lives in it | a yard, and a hunter standing in it |
| A small hunt | nothing small: the nearest is a pack of six and a Big One | one small animal for one click |
| A win keeps what you have | mended: a won hunt keeps the kit | the win must give the click |

**Where it is kept, and the bytes: none new.** A fighter's six-byte kit has three bits (the recruit's salves) that mean nothing once a class is taken. They
become "which clicks you have". They are in the saved state and in its check sum already, and two machines agree. Which step of the lesson you are on is kept beside
the game, as the halls' tally is. A class taken any other way (the menu, versus, the halls) is whole, as now, so no recorded fight moves.

**Saving.** Nothing of the story is saved today: close the game at minute nine and you start in the pit. I would save three things (class, clicks,
hunt won) and have PLAY put you back in the town. It is the last step below, and I think it is needed before anybody outside is sent a link.

## The places (Underfall)

Measured today; pictures in `places/today_*.jpg`. Everybody walks 7 m a second, the recruit and every class alike, so one time holds for both.

| | Place | Today | To build | Walked |
| --- | --- | --- | --- | --- |
| 1 | **The camp** by the climb-out (`bowl::CAMP`) | bare grass, 33 m off, behind a boulder and beside a tall pine | see below | 5 s |
| 2 | **Where you appear** | Hearth's square, looking down the street at the open gate. It serves as it is | nothing | -- |
| 3 | **The yard** | meadow, just outside that gate, beside the road | a low fence 14 by 14 m, open to the road; the post's mark, the hunter's, yours; a rack, a bench, straw | 44 m, 7 s |
| 4 | **The hunt** | the South Bank, a level strip 110 by 40 m over a shallow river, seen from the yard; six gnawers and a Big One roam it and come at you 12 s from the square | the animal's mark and yours; the gnawers absent; a proper footbridge (today a pink slab) | about 40 m, 6 s |

**The way is one line:** street, gate, yard, bridge, hunt. Nobody walks back. The three legs are 13 s of walking in all.

**The camp, as you come over the edge.** The climb-out faces away from it, so three things pull you: a line of rope with coloured rags from the lip to the
fire, smoke, and the captain standing at the near end, facing you. Then a half circle, 12 m across, round the fire: five hunters 4 to 6 m apart, each
beside the thing that tells them apart, all turned to the captain's mark.

| | Beside them |
| --- | --- |
| Champion | a rack: sword, hammer, spear, as tall as they are |
| Shadow Reaver | a half-packed pack, and a shadow on the ground that does not match |
| Elementalist | three stones pulled up out of the turf in a row, one scorched |
| Blood mage | a table with a red basin and bandages |
| Dual mage | an open book on a crate, a white lamp on one side and a black one on the other |

Behind them the worn road runs to the east saddle, with the towers beyond it. Rope crates carry the crowned seal and no town's name.

**What stands in the way.** The boulder and the pine at the climb-out hide the camp from the first step; the camp moves or they do, whichever the first
picture says. The valley was drawn long before the bowl: coming from one to the other, its hills and water look plain. That is for Look to judge; the first
hour needs only the gate, the yard and the South Bank brought up.

**Order and cost, one worker each, two at once.** (a) The camp, blocked out with stand-ins so that Systems' marks are real, then dressed. (b) The bowl's edge
(a rule of the place, Engine's design: past the ridges you are set back inside), then the yard and the hunt's ground. Nothing in the snapshot for either.
Each is offered with pictures from the player's camera and walked by every mover.

## What I need

**From Underfall:** (1) the camp by the climb-out (`CAMP` is already marked, 33 m from it): a captain's spot and five spots, 4 m or more apart, each seen from
the captain's; (2) the yard in Hearth: a flat 12 m by 12 m near a gate, a spot for the hunter, the post and you; (3) the small hunt's ground, at most
150 m from that gate: open, flat, about 30 m across; and where you wake if you fall.

**From Creature:** which animal. One, alone. Waist to chest high; one attack, seen coming for at least half a second; a careful beginner wins with any one of the five first clicks in two to
three minutes; three mistakes do not kill. My first thought is one gnawer grown larger, or one of the bred animals that already walks well.

**From Look:** six people who look like what they do; the hunters can stand in the classes' own bodies at once.

**From the owner, when there is something to play:** the click order above; and whether the town is Hearth or Harrowgate (the map says one, the script the other).
Two older notes say no class's tools are ever locked (`opening.md` section 3, `level-design.md` L6); the newer words here replace them for this hour, and I will say so there.

## Build order, two workers at most

| | What | Proof |
| --- | --- | --- |
| 1 | A class with one click, then two, in the simulation; the scripted hunter plays all five with one click against a small animal | a table: won or lost, and how long |
| 2 | The word that takes a class at the camp goes on to the town | no freeze: the load timed on the desk and in the page |
| 3 | The choice: walk up, one line, confirm. Stand-in people | blind walkers find it and choose |
| 4 | The three lesson steps in the yard | each step's time, by walker |
| 5 | The hunt, and the second click given on the kill | from the lip to the second click without help; the whole clock |
| 6 | Saving | close, open, still there |

1 and 3 can start now and need nobody. Each step is offered when it works. Then people, not walkers: whether it feels gradual is a thing only they can say.
