# The first hunt: a planned outline (2026-12-27)

For the owner to read and correct. **A plan; nothing is built.** Where I am choosing something you did not say, it is marked **(my choice)**: strike it.

## 1. The hunt, as the player lives it

You have your class and have perhaps broken some targets in the yard, or walked past them. A hunter of your own class stands where the camp's road starts west, and says one line: "There's one over the saddle. It's yours." Nothing forces it; the road is simply there. You walk up a gentle rise, the camp and the great wall shrinking behind you. At the top the country opens, and in a meadow below, small and still, lies a squat plated animal. Far past it a long scar of heaved earth runs over the hills: something much bigger has passed under here. You go down, wake the animal, and fight it with everything your class has: it gives a clear warning, flashes, and then stands spent for a few seconds, which is your opening. Three or four rounds of that and it dies. The hunter, who has watched from the saddle, comes down, cuts a plate from the carcass, cuts a notch in your token, and says: "That's a kill. The country's yours. Bring back what you find." Then they walk back to camp. Nobody tells you where to go. The scar is in front of you.

*Leaning on:* "a low level recruit in immediate danger with a chain of command" (the chain of command is the captain's and the hunter's; it ends here, by design); "the mainline path needs to be blindingly obvious" (one road, one animal, in sight the whole way); "For now I think we build a compelling game where your objective is to hunt monsters"; "the guild is a 'come as you please' endeavor".

## 2. Beats

| | Where | What the player does | Time |
|---|---|---|---|
| 1 | Camp, west end of the road | Your hunter says the line. You may ignore it | 5 s |
| 2 | The road up to the saddle | Walk. The camp, wall and smoke fall behind; the road is the only worn thing | 25 s |
| 3 | The saddle | The country opens: the animal in the meadow, the scar beyond. The hunter stops here, watching | 10 s |
| 4 | Down into the meadow | Walk to it. It lies still until you are within about 8 m or hit it | 10 s |
| 5 | The meadow | First flash: its warning, its ring on the ground, a dodge. Then it stands spent: hit it | 20 s |
| 6 | The meadow | Two or three more rounds of warning, flash, spent. Whole class in use | 30-60 s |
| 7 | The meadow | It falls. Its plate lies loose. The hunter walks down | 15 s |
| 8 | The kill | Plate cut, token notched, the line. The hunter leaves. You are free | 15 s |

About three minutes door to door, a minute of it fighting. "Missions are fast" (direction.md, 2026-12-26).

## 3. The quarry

**One animal: the squat plated flasher** (the cavern's teacher, row 30), alone. It lies still, wakes when you come near, walks at you, and has one attack: a flash with a 58-frame (about one second) warning that three hits do not kill. After each flash it stands spent for seven seconds. It is not hunted to death by being chased; it is **read**: you learn "it flashes, then it is open", which is the lesson every later quarry repeats. It has 2.5 times the teacher's health so a whole class does not end it in two blows.

**Why this one.** It is already built and measured for a whole class (parked attempt, below); it has the rhythm of the later hunts in a small box; it cannot hurt a beginner badly (health lost by class: 5 to 700 of 1000).

**Harpoon, line and cart: not yet (my choice).** The cart and its irons are for a quarry that runs and is dragged, "inspired by whaling expeditions". A small animal that stands in a meadow has nothing to drag. Putting an iron in it would teach a second skill in the first three minutes. Instead the cart stands, unused, at the camp's edge with its skids and its engine under canvas, so the player has seen it before they need it. The scar beyond the meadow is the promise: what the cart is for.

## 4. Where, and how you get there

**The meadow just past the west saddle of the hunters' camp under Harrowgate's wall.** `harrow/README.md` says "the saddle is kept for it" and the road already runs over it (`harrow/land.rs`). From the top of the waterfall: the relief camp, the class choice, then the town's square and gate is skipped (the owner's "you just appear there"): you arrive in the camp by the road. The hunter's line is at the road's start; the walk is about 45 m up, 60 m down, 10 to 15 s at 7 m/s plus the rise. **Not in Hearth or the valley** ("not hearth, and not the valley").

## 5. Who speaks

- **Your hunter** (the one of your class, from the yard): "There's one over the saddle. It's yours."
- **After the kill, same hunter:** "That's a kill. The country's yours. Bring back what you find."
- Nobody else, and nothing in between. No marker, no list, no next hunt named. (The captain's earlier "first notch... entered at Harrowgate" is the same notch, cut here.)

## 6. What the player gets, and the licence

**The moment:** the frame the animal's last health goes (`first_hunt_won()` in the parked attempt), and then the hunter's cut and line a few seconds after.
**The line:** "That's a kill. The country's yours. Bring back what you find."
**What the player holds:** a plate from a real kill, and a guild token with a notch cut in it: proof in hand that a hunter has been made. **What they know:** that they can beat a thing that fights back, with their class. **What they see:** the scar of heaved earth running into the hills, and the country past the meadow; there is nothing to go back for. "I think the draw of collection is armor and weapons ... They can also help you earn your way up the hunter's guild": the plate and notch are the first of that, with no shop or list put in front of it.

## 7. What exists, what is new

| Piece | State | Size |
|---|---|---|
| The camp, wall, yard, the road over the saddle (`sim::harrow`) | exists, block-out | none |
| The flasher's body, its flash, its rest, its win check, its measured fights | parked on `claude/world-creatures` (a patch, tests in `tests/first_hunt.rs`) | small to re-land at the new place; **measure again** with the whole class |
| The meadow past the saddle, flat, walked by every mover | new | small to medium |
| The spent look (pose, dull gland, short sound) | unfinished on the parked branch, never seen in the game | medium |
| The hunter who watches, comes down, speaks twice | figures exist in the camp plan; the two beats are new | small |
| A plate and a notch on the token | new; a line of text and a held item, not a system | small (medium if real inventory) |
| The scar in view past the meadow | `underfall/cart_trail.rs` has the underfall's; a short stretch here is new | medium (mostly look) |
| The cart parked at the camp | exists behind `--cart` | small |

## Parked attempt (`claude/world-creatures`, `first-hunt.md`)

**Keep:** one animal alone; the flasher's body and its single warned flash; 2.5x health; rest after each flash (without it no health suits a beginner); lies still until near; walks home and mends when left, so you never fail; the fights across all five classes (they take 13 s Elementalist to 72 s Dual mage, so the Dual mage is the slow one and the Elementalist is nearly instant: tune both). **Drop:** its site (Hearth's South Bank, the valley gate, sending the gnawers and the herd away), the one-button candidates and `tools/one-click.patch.txt`, the valley start flag. Its figures were from before Systems' change to the Champion and Reaver: measure again.

## 8. Open questions

1. **Quarry:** the plated flasher (my choice), or something that burrows even if small? *Flasher / burrower*
2. **The hunter:** watches from the saddle and comes down, or the player is alone? *Watches / alone*
3. **Harpoon:** none in the first hunt, cart parked and unused (my choice), or one iron? *None / iron*
4. **What you carry off:** a notch and a plate, or a notch only? *Both / notch*
5. **The line:** does "The country's yours. Bring back what you find." say what you meant? *Yes / no*
