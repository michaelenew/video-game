# The wounded hunter's trail, drawn

`sim::underfall::trail::marks` gives up to 32 marks. `crates/view/src/thread.rs`
works each out (patch or furrow, blades, ground, vertices, which mesh, what to
write this frame), `crates/look/src/thread.rs` colours it, `crates/game/src/thread.rs`
puts it on screen, and the ground cover's vertex stage (`cover.wgsl`) lays the
grass down round each mark. Nothing in the simulation changed.

**No mat.** Nothing of another green is drawn: the pressed grass, laid out
from the middle and paler, is its own mat, and on mud or rock there is none.

**The browser.** The press sits inside `Paint`'s one uniform (544 bytes more a
painted material), not in a buffer of its own. `web-smoke.sh` passed (rooms and
menu skipped, `WEB_ROOM=0`), and the Underfall loaded with its grass and no
console error.

**Allocation.** Writing a mark, ageing it and pressing the grass allocate
nothing in our code (`crates/view/tests/thread.rs` counts, over marks appearing,
ageing, the ring turning and all 32 at once; the last take eight frames, four a
frame). Not counted there: the few lines of `game::thread` that copy into the
mesh, and `land::ground_at` (read, not tested). The engine beneath does
allocate: Bevy clones a written mesh to the render world and uploads it again,
and a changed press re-prepares the cover's material. Both happen when a mark
is laid (every 4 m the hunter walks), not every frame.

**The crossing.** `a_change_of_frame_leaves_every_drawn_mark_where_it_was_on_the_map`
moves a world from the Bank's frame to the Hillside's: nothing is written again
and every mark stays put on the map. No picture: the Underfall, where the only
trail is, is one place.

**Which pictures are real.** `bank6` and `real12` show marks the simulation
laid (a headless run with the hunter hurt, fed back through `SHOT_TRAIL`):

```
-10.40,115.50,215.2,b;-14.20,116.90,168.8,d;-18.10,115.90,196.9,b;-22.00,114.60,196.9,d;-25.80,113.40,196.9,b;-29.40,111.50,218.0,d;-32.50,108.80,225.0,b;-35.40,105.80,226.4,d;-37.70,102.40,241.9,b;-39.60,98.80,241.9,d;-41.30,95.10,253.1,b;-42.30,91.20,254.5,d
```

All the others are laid by hand, some where the hunter never goes.

| picture | what it shows | what is still wrong in it |
|---|---|---|
| `bank6` | grass, marks at about 3, 6, 10 and 14 m, the grass laid over at each | only the nearest laid patch is clear; past 6 m a mark is a few dark red pixels, weaker than the earlier version with a mat drawn under it |
| `grass14` | marks at 14 and 18 m | findable only if looked for: a red speck, the laid grass hardly shows |
| `real12` | from the shallows, up the bank | wisps read as scattered flecks; the soaked edge of the first bank mark meets the water as a hard outline |
| `mud3`, `mud8` | the shore, close and farther | at `mud8` range the marks are small dark spots; the furrow's banks show only close |
| `rock8` | the third terrace's top at about 3 and 8 m | low ferns hide much of each mark; the top is mossy, not bare rock: no bare-rock picture |
| `step3` | the terrace's front edge, a 9 m drop | only the mark on top is seen. There is no low step on open ground here; the draping is held by a test, not a picture |
| `all32` | all 32 marks | hard to follow where they cross the grass far off; marks under rocks and logs are hidden |
| `web_under` | the browser build (WebGL2), the same view as `bank6` | as `bank6`; taken before the laid grass was made paler |
| `wf_*`, `pw_*` | Waterfall and Pinewood, before (the line without this) and after | see below |

**Other arenas.** Waterfall, pixels differing by over 4%: before to after 4252,
before to before 6942, the second before to after 9438 (all in the falling
water, the fighter's idle pose and the small creatures; the still ground is
identical; more than the one noise figure). Pinewood: before to after 1785
and 3829, before to before 3390.

**GPU** (from the mesh layout, not profiled): each mark is one draw of 272
triangles a pass (depth and colour; no shadow). 0 marks: no draws. 12: 12 draws,
3264 triangles. 32: 32 draws, 8704. The grass also loops over the marks at each
near-cover vertex inside the box round the trail; that cost is **not measured**.

**CPU** (the system, timed before the allocation rework and not again): about
2.5 us a frame with no marks, 6 us with 12, 9 us with 32.
