# 0046: Ground that breaks

2026-12-26. A design before code, asked for by the owner: a burrowing thing pushes plates of earth up, throws earth that lands and can be stood on, topples trees, and leaves the ground changed, in a fight that could be played. The pictures and timings here are from a throwaway prototype, since removed. **Step 1 of the order below is built** (`sim::heave`, held by `crates/sim/tests/heave.rs` and `heave_carry.rs`; try it with `World::heave_range`). Three things differ from the prototype: the tilt is measured outward from the line on both sides (it was mirrored on one); the ground breaks one 6 m step behind the head, replaying that step's pace; and the crown's doors are gentler, because the prototype's numbers left steps of 7 m at the crown that no mover could jump (now 3.0 m at most).

**The plates of step 4 are drawn** (`view::heave`, `game::heave`; try it with `--heave` or `?heave`): tops at the simulation's own heights, earth down the sides, the land cut under them. **Clods and trees (step 3) are built and drawn** (`sim::heave::scenery`, `game::earth`, held by `heave_clods.rs` and `heave_trees.rs`): three clods to a step, the great ones stood on; 25 trees by the trial line, which ride their plates or go over and lie as logs in three lengths. **Dust is drawn** (`view::dust`, `game::heavedust`): a low bank behind the head, thicker at the crown, a burst where the tail breaks out, puffs where great clods and trunks land; a function of the record and the frame, never over the fighter. **The quarry's tail gives way to the eye** (`view::through`): a piece on the line to the fighter or about the eye is drawn see-through. Not yet: hiding ground cover on moved plates (the High Plane has none). Nobody can hurt anybody on the trial range, the High Plane being peaceful.

## The idea

**The ground is already cracked, everywhere, in a pattern fixed to the map. The burrower only decides which cracks open.** So the world remembers one thing, the burrower's **path**. Every plate, its tilt, every thrown clod and every fallen tree is worked out from the path, the frame number and the place on the map, as a lift's position is worked out from the frame number today (`sim::drift`). Nothing is simulated piece by piece, so nothing can drift apart between two machines.

![As it passes: four moments, one place](0046_img/passing.png)

*From five metres up, at 10, 35, 80 and 400 frames after the head goes by. Brown boxes are thrown clods. Drawn by the prototype, not the game.*

## 1. What is remembered

| Thing | Where | Bytes |
| --- | --- | --- |
| A live burrower's path: start, frame, and for every 6 m a heading and a speed-and-size | the `World` snapshot | about 144 for 64 points (384 m) |
| A scripted path (the intro's trail and long body) | a table in the code; how far the animal has come along it is the animal's; the ground keeps when each of the last 16 steps was passed, since it may stop | about 16 |
| Plates, tilts, clods, trees, the hole | worked out | 0 |
| Which plate a spot is on, and how it stands to the path | outside the snapshot, a memory that can only save time | 0 |

With the pool of lairs (216) and the hunters' cart (128) promised, this leaves about 230 bytes under the cap. Out of the hash when there is no path, so no recorded match moves. The path is kept in map coordinates, so a change of place moves nothing.

## 2. What decides where it breaks

First principle: **a slab that is bent cracks when the bend is more than it can take, and the bend across a slab grows with its length.** So where the ground bends gently big slabs survive, and where it bends sharply only small ones do.

1. The burrower raises a **bow** in the ground: a height and a width, a smooth hump across the path.
2. The map is covered by an uneven pattern of plates at four sizes: 2.5, 5, 11 and 24 m. Each small plate belongs to one bigger one.
3. At each spot the **biggest plate the bow bends by no more than it can take** is the plate. One number, the bend a soil allows, is the knob: turf high, dry clay low.
4. Each plate then moves as one stiff piece: lifted and tilted as the bow is under its middle, plus a small knock of its own. The crown opens like a pair of doors.
5. After the pass it sinks to about 6 tenths of its height and stays. Dug earth takes up more room than packed earth, so a ridge is what would be left.

![One rule, three sizes of thing](0046_img/widths.png)

*The same rule for a tail dragged (1.2 m high), the tail swimming (4 m) and the long body (11 m high, 76 m wide). The plates grow with it: nobody chose that.*

**Thrown earth** leaves the crown as it opens, three clods every 6 m, on an arc fixed as it leaves. Where it lands is worked out at that moment, on the ground as it will be then; it lies on that plate and goes where the plate goes.

**Later steering never changes ground already up.** A plate is settled when the head draws level with it, and a piece waits for the whole plate it belongs to. The first prototype got this wrong (614 of 144,000 spots changed, by up to 0.7 m). Now it is 0 of 432,000, and 0 of 34,920 clods, over 180 paths that turn hard, at all three widths. **It costs the burrower one thing: each 6 m is decided as it begins**, under half a second at 14 m/s.

## 3. How a body and a ray meet it

- **A plate is ground, not a box.** `Terrain`'s height question answers land plus lift, so feet, shots, the camera, creatures and the cart all meet the same plate and none needs a rule of its own.
- **Two of `Terrain`'s questions must learn plates.** *How steep is it here* must be asked of the plate you stand on: measured across a crack, a step reads as a cliff and slides you off a plate's lip. *Is there an edge to grab* only knows boxes today; a plate's edge must be one too.
- **Rising under you** carries you up. When it stops faster than a set speed you leave it, thrown up. It never kills.
- **A clod in the air** is a moving ball that strikes like a shot. **Landed**, the big ones are boxes, raised near fighters as drifts are, at most 12 of the 32 there is room for.
- **Trees** are the place's numbered table. On a plate that stays nearly level a tree rides up with it; on one tilted past a limit it goes over the way the plate leans, and is a log to stand on. No bytes: it follows from the plate.

## 4. How it stays

- **Scripted ground** (the intro, the ridge under the Underfall): the same rule with a late frame. The climber gets the same plates and logs as the fight left, from the table.
- **A live fight's ground** stays as long as its path does: through the fight, and after, until a new burrower starts with nobody within 150 m. Leaving the map forgets it. Keeping it for good is 144 bytes a scar in what a player carries; I would not, yet.
- **The collapse** is the same plates over the new hole: each tips toward the middle and falls, middle first, and once down is not there. The rock under them, a named range of boxes, goes out of `Terrain` at the same frame. The bowl is a second land on the pit's own map, so the cart falls from one to the other with no change of place.
- **Ways across** (Underfall's table of points, about every 60 m): they belong to the settling. While the ground is up the line is unbroken; as it slumps, the plates within 8 m of a crossing sink until no step is over 0.5 m. Elsewhere no step over about 3 m.

## 5. What it costs

One question, timed here on this machine; a rollback burst is 12 frames.

| Where | Worked out | With plates remembered |
| --- | --- | --- |
| On broken ground | 423 ns | **76 ns** |
| Within 60 m | 506 ns | 249 ns |
| Far from any | 17 ns | 16 ns |
| One clod | 629 ns | 182 ns |

A real fight in the Underfall asks the ground 32 times in a middling frame and 102 in the worst (counted: three classes against the Brackenmaw, 1,800 frames each).

| | Added a frame | Added a burst | Allowed |
| --- | --- | --- | --- |
| Today's worst fight, on broken ground | 8 us | 0.1 ms | 347 us; 4.17 ms |
| The same, nothing remembered | 43 us | 0.5 ms | |
| The intro's eight fighters, cart and clods: a guess of 400 questions and 60 clods | 41 us | 0.5 ms | |

These are the questions times their cost, not a run of the game. The worst frame today is 117 to 190 us, so there is room.

## 6. What the renderer needs

- For each plate, once, when it settles: its outline, its number and its depth. Then a height and a tilt each frame. A mesh is made once and moved.
- The land's own mesh cut where plates have left it. After about four seconds nothing moves, so the piece becomes part of the still ground.
- Sides of earth and roots, darker than the grass; how long ago each crack opened, for dust and falling crumbs; the clods' places; each tree's lean.
- 300 m of the 4 m bow is roughly 500 plates (area over area, a guess), of which one or two dozen are moving at once.

## 7. The choices

| | For | Against |
| --- | --- | --- |
| **A. Worked out from the path** (my pick) | 144 bytes; two machines cannot disagree; the past stays for free; one rule for the tail, the body and the collapse | A plate cannot be pushed, broken again or shoved by a blow |
| B. Every piece a body with its own physics | Anything can be pushed | About 28 bytes a piece: 500 plates is 14,000 bytes against 736 free; a pile must be solved again 12 times in a rollback |
| C. A grid of heights that is dug | Any shape of damage, any number of times | 300 by 30 m at half a metre is 36,000 heights; looks like soft sand, not plates |
| D. A, and up to eight pieces kept by hand | A clod kicked or carried, a plate split by a big blow | About 16 bytes each |

**Start with A and leave the door to D**, once a real move wants to break a plate.

Other work this leans on, and where it stops: games and films usually cut a thing into pieces ahead of time, and Müller, Chentanez and Kim ([2013](https://matthias-research.github.io/pages/publications/fractureSG2013.pdf)) lay a pattern where the blow lands instead. Both then hand the pieces to a physics solver. The step we skip is that solver, which our snapshot cannot hold.

**Unsure of**

- **Standing on it.** Plates tilted 25 degrees with steps between them may be miserable to fight on. Only playing it will say; the tilt and knock are knobs.
- **Pockets.** Tilted plates can make a hole nobody can climb out of. The flood tests that check the pit must run on broken ground too.
- **A path that crosses itself.** The first pass wins. A second pass over the same ground lifts nothing there.
- **Its speed.** A plate stays on the back under it if one place takes longer than about root(6 x height / 26) seconds to rise: 1 s for 4 m, 1.9 s for 15 m. Quicker, it is thrown and a furrow is left. So the front of a rising body may run fast as long as each place comes up slowly.
- **Creatures' feet** on steps of a metre or more have not been tried.

## The order, if agreed

1. The rule in `sim`, with `Terrain` answering it, on flat ground: walked, jumped and shot over by every mover.
2. Slope on a plate, edges to grab, being thrown. *Edges, the throw and what else stands on a plate are built (`Terrain::ledge_near`, `heave::thrown`, `heave::ride`). A plate brakes at 35 m/s2 at most under a 42 m/s2 gravity, so nothing leaves it of itself: the hop is a share above one of its speed, capped.*
3. Clods and trees.
4. Drawn plates (with Look).
5. The bowl's trail, then the collapse into the pit.
6. The live burrower's path, with Creature.

## Built: steps 1 and 2, and drawn (2026-12-26)

![In the game, from the fighter's camera](0046_img/in_the_game.jpg)

`0046_img/step1-and-2.mp4`, 30 seconds: it rises under him; he walks and jumps over it; two bots fight a round on it. Try it with `--heave` (`?heave` on the page).

- 28 bytes in the snapshot. 3 to 5 us a frame with two fighters on it, 4 to 10 with all that rides.
- Every mover crosses the ridge anywhere in 6 to 7 s by jumping, none stuck in 126 tries each; at a crossing the highest step is under 0.2 m, elsewhere 3 m.
- Edges can be grabbed. A plate that stops throws its rider 0.7 to 1.1 m at most, unhurt.
- Thrown earth, trees and dust came next, below.

**The camera and a slab** (2026-12-26): the shared eye rises over a plate between it and the fighter and, where that is not enough, comes in ([`aiming.md`](../aiming.md), "The eye behind broken ground"). Over the settled line the fighter is hidden in 1.9% of views (it was 3.2%), and with the slabs rising or being walked over in 2.7% of frames (it was 5.0%).

## Step 3, and the tail that does it (2026-12-26)

`0046_img/tail.mp4`, 18 seconds from the fighter's own camera, played by a bot: the quarry's tail comes along the line, throws earth and topples pines, lifts the ground under him, breaks out beside him and fights. `--heave --quarry`.

- **The tail leads.** The ground's head is the tail's root; it stops when that stops. It passes under somebody and comes up 13 m on, so the fight is on the ground it broke (Creature's rule).
- **A hole where it comes up**, 12 m across, 3.5 m deep, bare earth, a low rim; every mover walks out of it in 2.5 s. At most five on a line. Twelve bytes.
- **Thrown earth**: 72 clods on 200 m, 40 of them solid, none on a crossing. A flying one does 25 of 1000, once, with nothing kept in the snapshot to say so.
- **Trees**: 25 by the trial line; 14 go over in three quarters of a second and lie as logs, 2 ride up on their plates, 8 never move. A falling trunk does 80.
- **Cost**, two fighters, earth and trees and plates: 41 to 60 us a frame of the 347, against 12 to 24 with no line.
- **As a fight, a first measure that does not count.** Creature's bots found the broken ground a little easier than the flat, and found why: everybody's feet were within 0.3 m of the tail's level by its first slam. The trial's fighters stood by a crossing, which settles flat on purpose, and the tail came up on it. They stand at 82 m now, clear of any; measured again below.
- **Dust**: a low bank behind the head, thicker at the crown, a burst where the tail breaks out, puffs where great clods and trunks land. It is worked out from the record and the frame, so nothing is kept for it, and it never stands over the fighter. 40 to 50 us a picture to work out, 110 to 190 to put in the mesh (worst 450); nothing with no line.
- **The tail gives way to the eye**: a piece of it between the camera and the fighter, or about the camera, is drawn see-through in its own colours, its cracks a step plainer. The camera is not moved, because aiming starts from it. Where it filled the screen with black it can now be fought through.
- **The tail lies over a ridge** rather than through it, and its slam shakes whoever stands on raised ground (Creature).
- **A slot where it is dragged**, below.
- **Not yet**: the collapse into the pit; pines that give way to the eye as the tail does; a replay of the scene.

## The slot, and the cart in it (2026-12-26)

`0046_img/ride.mp4`, 10 seconds from the deck: the tail with two irons fast in it runs along the line, throwing earth and trees, and tows the cart with five lashed to it down the trench it leaves. `--heave --quarry --ride`.

- **While the tail is out and moving, its hole is dragged after it**: 8 m wide, 2.25 m deep, bare earth. The record keeps where each hole was dragged to, 12 bytes for five. There is no clock in it: the slot comes up to the ground over the 9 m behind the root, so it is dug as the root goes and ends in a ramp wherever it is left. Every mover walks out of it anywhere, any way, in 2.5 s, without a jump.
- **The cart lies on broken ground.** It used to slide through it at the old height. A plate's edge does not stop it; it comes up at 6 m/s at most and tips at a limited rate, so it pitches and rolls and does not jump. In the slot the plates are gone, so the slot is its road; on the bend it cuts the corner over the plates.
- **Drawing it**: a stretch of ground remembers what was dug at each of its corners and asks again only where the digging is. The stretch being dug costs 2 ms to write again, others that move 0.6 to 1.2 as before.
- **Not yet**: looking across the slot from the deck, the bank behind squeezes the camera in close; the slot goes through the crossings as through anything else, 2.25 m deep.

## The fight on it, measured (2026-12-26, Creature)

`quarryfight`, scripted players. The simulation is 85f20dcf's; the player on the broken side knows ridges (below). Flat: the High Plane. Broken: `World::quarry_on_the_line`, clear of the crossings. Won, mean seconds of all fights, mean down in a win.

| crew | player | flat | broken |
|---|---|---|---|
| 5 | beginner | 0 of 60, 42 s, 0.0 | 0 of 60, 51 s, 0.0 |
| 5 | regular | 42 of 60, 61 s, 2.2 | 29 of 60, 72 s, 2.4 |
| 5 | as well as it can | 60 of 60, 43 s, 0.2 | 60 of 60, 58 s, 0.3 |
| 5 | never dodges | 0 of 60, 33 s, 0.0 | 0 of 60, 45 s, 0.0 |
| 3 | beginner | 0 of 60, 44 s, 0.0 | 0 of 60, 54 s, 0.0 |
| 3 | regular | 35 of 60, 69 s, 0.9 | 26 of 60, 78 s, 1.0 |
| 3 | as well as it can | 60 of 60, 55 s, 0.0 | 60 of 60, 68 s, 0.1 |
| 3 | never dodges | 1 of 60, 32 s, 2.0 | 1 of 60, 44 s, 1.0 |
| 2 | beginner | 0 of 60, 47 s, 0.0 | 0 of 60, 55 s, 0.0 |
| 2 | regular | 43 of 60, 70 s, 0.4 | 29 of 60, 77 s, 0.1 |
| 2 | as well as it can | 58 of 60, 67 s, 0.0 | 59 of 60, 70 s, 0.0 |
| 2 | never dodges | 2 of 60, 34 s, 1.0 | 2 of 60, 44 s, 0.5 |

Alone: won of 40, mean seconds, health taken.

| class | player | flat | broken |
|---|---|---|---|
| Champion | beginner | 0, 39 s, 1000 | 0, 46 s, 1000 |
| Champion | regular | 7, 71 s, 957 | 5, 84 s, 980 |
| Champion | as well as it can | 40, 60 s, 0 | 40, 69 s, 25 |
| Champion | never dodges | 0, 30 s, 1000 | 0, 37 s, 1000 |
| Shadow Reaver | beginner | 0, 28 s, 750 | 0, 36 s, 750 |
| Shadow Reaver | regular | 10, 61 s, 704 | 5, 68 s, 736 |
| Shadow Reaver | as well as it can | 40, 97 s, 0 | 40, 106 s, 25 |
| Shadow Reaver | never dodges | 0, 22 s, 750 | 0, 30 s, 750 |
| Elementalist | beginner | 0, 40 s, 1000 | 0, 48 s, 1000 |
| Elementalist | regular | 29, 57 s, 743 | 29, 60 s, 772 |
| Elementalist | as well as it can | 40, 61 s, 0 | 40, 66 s, 25 |
| Elementalist | never dodges | 0, 30 s, 1000 | 0, 37 s, 1000 |
| Blood mage | beginner | 0, 41 s, 1000 | 0, 45 s, 1000 |
| Blood mage | regular | 0, 66 s, 1000 | 0, 70 s, 1000 |
| Blood mage | as well as it can | 7, 161 s, 606 | 24, 134 s, 643 |
| Blood mage | never dodges | 0, 30 s, 1000 | 0, 37 s, 1000 |
| Dual mage | beginner | 0, 43 s, 1000 | 0, 47 s, 1000 |
| Dual mage | regular | 0, 88 s, 1000 | 0, 83 s, 1000 |
| Dual mage | as well as it can | 0, 180 s, 0 | 0, 180 s, 290 |
| Dual mage | never dodges | 0, 30 s, 1000 | 0, 37 s, 1000 |

**What it says.** Broken ground is harder for a regular player: five win 29 of 60 there and 42 on the flat, three 26 and 35, two 29 and 43; it takes some ten seconds longer. One who plays as well as the plan can wins as before; the Blood mage's plan wins more. A crew that never dodges wins none at five here (4 of 60 begun in one row), one and two at three and two. Beginners win none anywhere.

**The scripted player had to be taught it.** At first it won 15, 21 and 27. On the flat it was held up in 2 per cent of the frames it walked, on the ridge in 23. Now it holds a jump at a step it cannot walk up, and goes round if that fails, but not with a blow on its way (that alone had its best play struck by slams it had been clear of); and it judges a blow by where it would come down on the ground he stands on as well as by where the tail is over now. Without that last it wins 15 and 18 at five and three. On the flat nothing of its play moved at five.

**What the roll adds for a big crew** (`QuarryRollMore`, for each hunter after the third; 30 is what is in the game). It touches only crews of four and five. Five, won of 60, regular / never dodging:

| it adds | a roll deals five | flat, in a row | flat, spread | ridge, spread | ridge, in a row |
|---|---|---|---|---|---|
| 0 | 140 | 54 / 1 | 50 / 12 | 43 / 8 | 42 / 16 |
| 15 | 170 | 49 / 1 | 46 / 4 | 35 / 0 | 33 / 12 |
| 30 | 200 | 42 / 0 | 40 / 0 | 29 / 0 | 22 / 4 |

**Thrown earth and trees** are 1 to 2 per cent of what hurts a crew of five, about 9 per cent for the Shadow Reaver alone. (An earlier count of 2 to 4 per cent took the slam's shake, which is 50, for two clods.)

**Where they start** matters: see the feel log, "a crew that never dodges, started spread out".
