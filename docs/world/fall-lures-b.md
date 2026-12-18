# Fall lures, set B (ideator B)

Problem read from the text channel. The fall is in view from the Lip (fall-view picture 1: 60% of the frame's height, 550 m off), yet no blind walker named it in round 6 (two of two) or round 3 (four of four). The reply never says it. `obs` lists only what the walker has seen as a body or a loot line, `snd:` drops anything past 60 m (`crates/play/src/observe.rs`, `sounds()`), `sign` lines stop at 60 m, and `wall:` reads only 12 m. Nothing in the words gives the fall a name, a distance, or a sound.

Where the text lives: `observe.rs` (`observe`, `sounds`, `ground_text`, `signs_text`) and `scene_text` in `lib.rs`. Those are the rig/systems lead's files. Our side is the cue table (`crates/sim/src/underfall/lures.rs`), the terrain, the sound crate (`crates/sound/src/cue.rs`) and the creatures.

## The eight

**B1. The roar that grows.** Text: `snd: fall d540 L12 | roar`, growing to `d120` and then `d20 ... (loud)` as it nears. Pull: a sound is the one thing a walker follows blind, and a rising one says "this way". Build: one new cue in `crates/sound/src/cue.rs` (a continuous low hiss of falling water, level by distance); lift the 60 m cut in `sounds()` for that one name. Ground: sound crate (ours) and `observe.rs` (lead's). Cost: about 3 hours. Proof: the walker's first `goto` heading within 30 frames of the first `snd: fall` line, and its report naming "the sound" or "the water".

**B2. The fall has a name in the view.** Text, once per look that sees it: `landmark: the great fall d550 R4, water from the lid to the pool`. Pull: a named thing is a goal; "the great fall" is what a walker types. Build: one line in `observe.rs`, fed from a fixed point `(7,569)` and a height. Ground: lead's file, our point. Cost: 1 hour. **Confound warning:** this is the only one that names the fall before arrival, so it must run alone as its own arm; any other lure in the same walk makes the name's effect unreadable.

**B3. The current in the lake.** Text while standing in the water: `current: toward R175, strong` (the lake drains to the fall's foot). Pull: a walker who is pushed somewhere takes it as a route, and the lake is where round 6 walkers went first. Build: a flow vector over the lake (a `drift`-like region in `sim::drift`, ours), and one `current` line in `observe.rs`. Cost: 4 hours. Proof: the walker is carried, then walks against or with it toward the foot.

**B4. Stones that chain to the foot.** Text: a run of `sign stone d40 L8 @x,z` lines, each seen from the last, the chain ending in the fall's debris heaps (fall-view picture 2). Pull: a walkway of points of interest chains a walker from one to the next. Build: eight to ten boxes at the existing debris positions, plus the existing `sign` format with a new kind. Ground: level data (ours), kind table in `observe.rs`. Cost: 3 hours. Confound: same chain shape as round 1's cut cairn road (A4 in `lures.md`), so read that verdict first.

**B5. The dead ends said aloud.** Text where the walls close: `wall: f9 l12 r3 | dead end ahead`, and the sides of the cave read the same. The fall is the only open direction the walker is told about, which is the negation of a lure. Pull: a walker at a wall is told "dead end", so it turns. Build: one branch in `ground_text` when all on-screen directions are walls. Ground: `observe.rs` (lead's). Cost: 1 hour. **Cheapest and safest to run with B2 or B4**: it changes no geometry and no other text.

**B6. Mist that moves at the foot.** Text: `mist d540 R3, drifting toward you`. Pull: a moving thing is a body, and bodies are listed; the foot is where the mist sits, so the walker's goal is named by where the motion is. Build: the mist already exists as a particle effect; a listed moving point needs an invisible drift at the foot and one `obs` entry. Ground: our drift/vent work (`sim::drift`). Cost: 4 hours. Risk: the view cap may drop it at 540 m; test the cap first.

**B7. The crag's steps face the fall.** The golden shrine (round 6's crag, the ziggurat) draws walkers because it looks like a building. Text on it: `shrine d210 L30: steps face the falling water`. Pull: the thing a walker already wants points to the fall. Build: rotate the crag's stair toward `(7,569)` (level data, ours) and one descriptor line. Cost: 2 hours. Confound: it changes the crag's own pull, which two round 6 and round 3 walkers already chose, so it is a comparison arm, not an addition.

**B8. A creature drinking at the foot.** Text: `c17 Lakestilt d520 R2 doing: drinking at the fall's foot`. Pull: a creature doing a thing in a named place sends a walker to watch it, and the existing `doing` field already prints it. Build: one waypoint in the herd's behaviour (ours, `crates/sim/src/breed`), nothing in the text layer. Cost: 6 hours (behaviour and a test that the herd still goes to the lake). Confound: it moves the herd, which the round 6 walkers already fought.

## Which go together

- Cheap pair, no confound with each other: **B5 with B4** (text plus level data).
- **B2 alone.** It is the only one that names the fall, so it is the control for "did the name pull them".
- B1 and B6 both show distance changes; run them apart so a roar is not read as a mist.
- B3 and B8 both put something on the lake; run them apart.
- B7 is a comparison, not an addition: do not stack it on the crag's current pull.

## How a blind walk shows it worked

For each arm, from a `start underfall_walk <class>` or `start underfall <class>`: the first reply that carries the lure (its frame), the first `goto` or `approach` toward `(7,569)`, and the walker's report naming the fall or the water, with its reason. Pass: a walker heads for the foot within 2000 frames of the lure's first line and names why. Fail: the lure line appears and the walker goes elsewhere, which is the round 6 result. Use `rig/walk-report.py --marker '^lure seen: '`, reading the side log only, never the reply.

Ask first: is the view cap in `observe.rs` above 550 m? If not, B1, B2 and B6 need it raised, and that is the one change that touches all three.
