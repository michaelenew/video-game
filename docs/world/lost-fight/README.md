# Losing a fight: what happens today, and three other ways

**A proposal, 2026-12-23: the owner chooses.** Their words: "I also don't really like the 'the brackenmaw stands' outro to a lost fight."

## Today

Played in `play` on 2026-12-23 (a recruit with a spear, killed twice by the Brackenmaw), and read in `World::advance` and `hud.rs`.

| | In the Underfall | In a hunt of its own (an arena) |
| --- | --- | --- |
| The moment | you fall; "the Brackenmaw stands" across the screen; nothing answers for **2.5 seconds** | the same, with that creature's name |
| Where you are next | on the wake ledge, wherever you died: up to 550 m back | on your mark; the round starts again |
| Your health | full | full |
| What you carry | **all of it**, as worn as it was: a spear with 5 blows left still has 5 | the same |
| The creature | **keeps its wounds**: at 1443 of 7000 when it killed us, and still at 1443 three minutes later, lying in its den | fresh |
| What anybody says | nothing | nothing |

So in the Underfall a death costs the walk back and nothing else, and the creature never recovers. **Anybody patient can kill the Brackenmaw by dying at it.** One of
today's walkers was told nothing at all about why they were suddenly on the ledge ("It cost little: I woke whole at the start").

Winning is as flat: "the hunt is over", or in the Underfall, minutes later, nothing the player can connect to the kill.

## Taken out now

Only the words "the ... stands". The pause and everything after it are as they were until one of these is chosen.

## Three ways to do it

All three replace the words with a short fade to dark on the killing blow, and none has a "you died" card.

### A · The ledge, and somebody who noticed

You wake where you first woke, beside the senior hunter, who says one line: *"Still breathing. So is it. Up."* You keep everything. The creature keeps its wounds
but **mends slowly while nobody is fighting it**, so that coming back soon is worth something and coming back forever is not.

- **For:** it is a recruit's story, told by the one person there is. Nearest to today, and gentlest.
- **Against:** a dying man who is still there after your sixth death stops being one. (He could say less each time, and then nothing.) The walk back grows as you get further.
- **Cost:** small. The lines panel exists. The mending is a knob and a rule for the Creature lead.

### B · Your things are where you fell

You wake on the ledge with bare hands. Your weapon, armour and salves lie where you died, under the same beam of light as the wreck's.

- **For:** a death matters, and it sends you back to the very place it happened, wiser. It is the best-known answer to this (Dark Souls does it).
- **Against:** a beginner who dies with a poor weapon comes back with a worse one, to the same animal, which may be standing on it. In a first hour that is how people stop. It
  also takes away the clicks, if clicks come with weapons ([the clicks plan](../intro-clicks/README.md)): **the lesson would be lost with the spear.**
- **Cost:** small to medium. The floor already holds eight pieces of gear, but a dropped piece forgets how worn it was; remembering is bytes in the snapshot, and Engine's to agree.

### C · The last safe place

You wake at the last landmark you reached (a cairn, a knoll, the foot of the climb), not at the start. You keep everything.

- **For:** it respects the walk, which is what walkers complained of most today ("the walk back was the dull stretch"). It suits the climb, where a fall now can mean starting again.
- **Against:** it says nothing about who you are. It wants the places marked, so that reaching one feels like something.
- **Cost:** small to medium. The valley already remembers the last cairn each person touched, and the Underfall's waking already asks it; the Underfall has no cairns to touch. Placing them is the Underfall lead's.

### What I would do

**A's voice at C's places**: wake at the last landmark, keep everything, the creature mends slowly; and the hunter's line only when that landmark is the ledge. B is the better *game* for somebody
who already likes this one, and could come with the second hour.

**For hunts from the menu**, whichever is chosen: no story, just *Again / Another class / Back to the list*, which is the [front door's](../front-door/README.md).

## Not known

- How often a real beginner dies in the first hour, and to what. Machine walkers died once in seven walks today.
- Whether 2.5 seconds is long or short once the words are gone. It is a knob (`RoundOverFrames`).
- Whether the creature mending would read as fair. Nobody would see it happen, except on the new health bars.
