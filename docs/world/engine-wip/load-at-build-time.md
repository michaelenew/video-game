# Moving the Underfall's building from game start to game build

*Engine lead, 2026-12-27. One page, for the owner to decide on. No code was written for this.*

**The question.** You asked for the Underfall to load in "a second or two". Today the game builds its world when it starts: the ground's heights, the plants, the bark on the trees, the animals' bodies and so on. The alternative is to build all of that once, when we build the game, and ship the result as files the game just reads.

**Why it might not be enough, and why a real graphics card's time comes first.**
On the machine I have, with no graphics card, the page takes 66 s to show the Underfall. About 50 s of that is the browser drawing in software, and 16 s is our own processor work. A real card should shrink the 50 s a lot, but I cannot measure by how much. So the 16 s is what this page is about. Everything below is measured on the page I have, except where marked *estimate*.

## What our 16 s is, and what could ship as data

| Piece | Seconds (measured) | Could it ship as data? | Weight it adds to the download *(estimate unless marked)* |
|---|---|---|---|
| Land heights and ground pieces | about 1.3 | Yes: the ground is a pure function of the map | A few MB *(not measured)* |
| Plants | about 1.2 | Yes. Laid out already; 31,529 plants at 32 bytes each | 1.0 MB *(measured)*, plus the two plant-density grids about 1.9 MB *(measured)* |
| Bark, trunks and rock forms | about 0.6 | Yes: meshes | 1 to 3 MB *(not measured)* |
| The cave ceiling and the geology | about 0.3 | Yes | Under 1 MB *(not measured)* |
| Growing the animals' bodies | about 1.7 | Yes: a body is a mesh per kind | 0.1 to 0.3 MB per kind, about a dozen kinds *(not measured)* |
| River lip, hole edges | 1.1 left after the lip mend, to be re-measured | Small mends are enough; not data | none |
| Drawing programs prepared | 1.9 | **No.** The graphics card compiles them. The only cure is fewer of them | none |
| Textures squeezed | 1.4 | Possible, but the files grow several times over; **not worth it** | 10 MB or more |
| Engine start, models read, noise tables | about 2.6 | **No** (engine); noise tables are small | none |

So **about 5 to 6 s of the 16 s can ship as data**, and the other 10 s is the engine, the graphics card's own compiling and small items. Even doing all of it, our share stays at about 10 s on this machine.

## The order that gets the most seconds first

1. **Small mends, no new files:** the river lip (done: 3 s to 9 ms per 1,280 asks on the desktop), the hole edges, and fewer drawing programs. About 1 to 3 s, no download cost.
2. **Animals' bodies as data:** about 1.7 s for a few MB. The one most likely to be worth it.
3. **Plants as data:** about 1.2 s for about 3 MB.
4. **Ground heights and pieces:** about 1.3 s, the largest download and the largest rewrite.
5. **Bark, forms, geology:** about 0.9 s together. Least worth it.

## What I do not know

- **How far a real card is from "a second or two".** Without that number the whole question may be about 5 s of our work in a total of 10 s.
- **The weight of each data file.** The table's weights are estimates until a file is made.
- **What this costs a player on a slow connection.** More files mean a longer download before anything draws. Page downloads are 13 MB compressed today.

## What I recommend

Do step 1 now, because it is cheap and costs no download. Wait for a real card's number before steps 2 to 5. If the real card shows 5 s or less, steps 2 and 3 are likely all that is needed. If it shows 15 s or more, the target of 1 to 2 s needs more than this page's list can give, and I would want to talk about what you would accept seeing in a first picture (a lower-detail ground that fills in) before building anything.
