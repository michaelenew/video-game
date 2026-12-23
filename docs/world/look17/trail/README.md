**Not in the game (the lead, 2026-12-23).** The code is `trail17.patch`, kept here until it is finished; the pictures are on the local branch look17/trail, except `bank6.jpg`. Left to do: writing a mark must not allocate; blades thinner and wider spread; patches less angular; read past 10 m in grass; pictures on mud, rock and a step; the crossing between places tested.

# The wounded hunter's trail, drawn

`sim::underfall::trail::marks` gives up to 32 marks; `crates/view/src/thread.rs`
shapes each (a wet patch in a soaked margin with drops behind it, or a furrow
between two thrown banks with clods, and in grass the blades it went through),
`crates/look/src/thread.rs` colours it and `crates/game/src/thread.rs` lays it
on the drawn land. One paint material, 32 meshes made once. Nothing in the
simulation changed.

**Which pictures are real.** `bank6`, `real12`, `real3` and `slope` show marks
the simulation itself laid: a headless run with the hunter hurt below its
line, its 12 marks read off `trail::marks` and fed back through `SHOT_TRAIL`
(so the hunter is not at the end of them in the picture; the one in `slope`
is unhurt, elsewhere). `all32` is laid by hand with `SHOT_TRAIL`, walked over
ground the hunter does not take.

```
-10.40,115.50,215.2,b;-14.20,116.90,168.8,d;-18.10,115.90,196.9,b;-22.00,114.60,196.9,d;-25.80,113.40,196.9,b;-29.40,111.50,218.0,d;-32.50,108.80,225.0,b;-35.40,105.80,226.4,d;-37.70,102.40,241.9,b;-39.60,98.80,241.9,d;-41.30,95.10,253.1,b;-42.30,91.20,254.5,d
```

| picture | what it shows | what is still wrong in it |
|---|---|---|
| `real12.jpg` | from the shallows: blood and a stirred streak on the water, the trail going up the bank | the near patch is a flat, angular shape lying on the water; past the second mark on the bank it is a few dark pixels |
| `bank6.jpg` | in the grass, marks at about 3, 6, 10 and 14 m as red and straw tufts | the furthest two are faint; the patch at the feet is angular and its blades are a spiky clump; blood and furrow tufts differ by colour more than by shape |
| `real3.jpg` | further up the bank, looking to the den | the ground patch is wholly hidden by the grass, only blades show; straw tufts read weakly against the grass past 6 m |
| `slope.jpg` | from the bank down across the water, marks to about 30 m | on the water the furrow is only a dark dash; nothing ripples or diffuses, the patches look laid on the surface |
| `all32.jpg` | all 32 marks, the oldest (faint) at the near end | the near faint mark reads as a brown stone; marks under the rocks and the log are hidden; the far ones merge with the flowers and saplings |

Not pictured: **bare mud or rock** close up (the patch, the banks, the drops
and the furrow as modelled are only seen on water and under grass), and a
step. In one discarded picture from under the land the blades of a blood mark
stood as a solid clump of spikes; they want to be thinner and wider spread.

**Cost** (CPU, the system alone, release, temporary timers since removed):
no marks about 2.5 us a frame; 12 marks unchanged about 6 us; 32 about 9 us;
the frame that first writes 32 meshes 1.4 ms (12: 0.5 to 0.8 ms). In play one
mark is new every 4 m the hunter walks. The GPU cost was not measured; it is
at most 32 draws of about 240 triangles.
