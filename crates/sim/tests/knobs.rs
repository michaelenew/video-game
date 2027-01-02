//! Every magnitude in the simulation must be reachable from the Oven.
//!
//! The Oven only helps with numbers it can see. A feel number written straight
//! into the code is invisible to it *and* invisible to the bake, so it cannot be
//! tuned in the running game and it cannot be committed from there either —
//! which means the one place the number can be changed is a recompile, and the
//! whole point of the harness is that changing it should not need one.
//!
//! Worse, it can silently disagree with the knob that is supposed to control it.
//! This test was written after finding exactly that: `arena.rs` collided against
//! a hardcoded body radius while the hit test used the Oven's, so tuning the
//! body made fighters a different size to attacks than to walls.
//!
//! The rule: in the simulation, a `Fx` built from a literal, or a `const` of a
//! numeric type, is a tuning value. It belongs in the Oven, or it belongs in
//! `EXEMPT` below with a sentence saying why it is not tuning.

use std::path::Path;

/// Files that *are* the number machinery, or that carry no magnitudes.
///
/// `input.rs` is the wire format -- bit positions and an angle unit, nothing
/// with a size. `curve.rs`, `fixed.rs` and `math.rs` are arithmetic: the `3` in
/// a cubic Bézier is the definition of a cubic Bézier, and tuning it would not
/// change how anything feels, it would stop the curve being a curve.
const NOT_GAMEPLAY: &[&str] = &[
    "tuning.rs",
    "oven.rs",
    "tuned.rs",
    "fixed.rs",
    "math.rs",
    "curve.rs",
    "input.rs",
];

/// **Level data**: files that say where things are and what the ground is
/// shaped like, the way an arena's table of boxes does -- the valley's land
/// (how wide a floor, how steep a mountainside, how loud the noise on it) and
/// its layout (where a crag stands, how far apart the trees). They are judged
/// by looking at them, on the plan sheet (`cargo run -p look --example
/// atlas`) and in the game, not by how a fight feels; the numbers that are
/// about feel -- how steep a body walks, how fast it slides -- are in the
/// Oven. A fight's rim (how steep its bank, how far its noise grows) and the
/// town's tables (how far apart the merlons, how high the wall) are the same
/// kind of thing. So is the Waterfall's table: a cliff's height and where
/// its ledges are, put down in the valley and as a course. And the Great
/// Wood's: where each giant stands, how it tapers, how far apart its
/// branches climb -- a staircase sized against the jump envelope and judged
/// by `tests/wood.rs` jumping it, as the crags are; and the Spire's, a
/// tower's height and where its stones jut (`tests/spire.rs`); the Deep's,
/// a pit's depth and its warrens' levels (`tests/deep.rs`); and where the
/// ranges are and how far their creatures let you come (`tests/ranges.rs`);
/// and the Sleeper's body (`dragon.rs`), a dragon's shape laid on the
/// mountains and judged by looking at it from the road and the High Plane;
/// and how the Wood's trees grow -- the shape of a kind of tree, how far its
/// tiers are apart and how thick a limb is to be stood on (`tests/wood.rs`);
/// and a gully's, how far apart its walls and how long its drop, sized
/// against the wall jump on the bench and judged by `tests/heights.rs`
/// kicking across them.
const LEVEL_DATA: &[&str] = &[
    // **The intro's scene** (`scene.rs`, `docs/world/intro/script.md`): where
    // each hunter marches and stands, and how long a cue may wait. It drives
    // inputs and tunes nothing; judged by `tests/scene.rs`.
    "scene.rs",
    // **The Underfall's jump course up the fall** (`underfall/course.rs`,
    // `docs/world/course8/README.md`): where each stone stands, how far a
    // gap is, how high a bobbing one travels -- the plan's knobs in level
    // units, sized against the real jumps measured by
    // `tests/underfall_reach.rs` and walked by `tests/underfall_course.rs`.
    "course.rs",
    // **The challenge courses** (`targetcourses.rs`): where each target
    // stands, how big, what breaks it and in which wave -- level data, run by
    // `tests/targets.rs` and `hunt`'s players.
    "targetcourses.rs",
    // The yard they are run in is an arena table like any other.
    "yard.rs",
    // **The dev stand's table** (`breed/stand.rs`, `scripts/stand-line-up.sh`): eighteen
    // genomes the generator bred, written by `breedcheck truescale picks` as data -- genes
    // of bodies, not tuning numbers; every one of them is judged by looking at its picture.
    "stand.rs",
    // **The one-minute climb** (`underfall/seam.rs`): where its rests and
    // slabs stand, how big and how high, in centimetres of the map -- level
    // data, walked by `tests/underfall_seam.rs`. Its feel numbers are knobs.
    "seam.rs",
    // **The lookout's shelf** (`underfall/shelf.rs`, 2027-01-02): where the
    // first rest's back wall stands, where the animal sleeps and the lane it
    // charges along, in centimetres of the map -- level data, held by
    // `tests/underfall_ledge.rs`. The Rush and the fall are the creature's.
    "shelf.rs",
    // **The pass breaker as the pit's clock** (`underfall/clock.rs`): when the
    // three passes come (frames of the Recruit's time in the pit), how far
    // ahead of it and how wide each runs, when the hunt may return and how far
    // off -- level data, judged by `tests/underfall_pass_breaker.rs`. The
    // speeds and the damage are the quarry's own knobs.
    "clock.rs",
    // Where the caravan's wreck lies in the Underfall, and the metres a
    // blow is counted within: level data, walked to by `play`.
    "wreck.rs",
    // **The top of the climb** (`underfall/summit.rs`, round 14): where the
    // spur, the rim rocks and the mountain stand on the lid --
    // level data in map centimetres, judged by `tests/underfall_summit.rs`.
    "summit.rs",
    // **The one giant trunk a player sees** (`underfall/root.rs`): its swells,
    // roots and boughs, map centimetres read by the drawing too, judged by
    // `tests/underfall_root.rs` and `tests/underfall_trunks.rs`.
    "root.rs",
    // **The Shelf's top** (`src/shelf/`, `docs/world/shelf-r2/`): where the
    // mountain and its stair, the ridge, the mat, the peg and the worn way lie on the lid, in map centimetres; level data sized to a
    // Novice's jump and not a feel number; judged by `tests/shelf.rs`.
    "kit.rs",
    "peak.rs",
    "tumble.rs",
    "mat.rs",
    "peg.rs",
    "way.rs",
    // **The Shelf's open ground** (`src/shelf/open/`, `docs/world/shelf-r4/`):
    // throwaway lures, each where it lies on the lid, its shape in map
    // centimetres, and the animals' homes with the ring each walks; level
    // data, judged by `tests/shelf.rs` and by the blind walks.
    "bones.rs",
    "fauna.rs",
    "grow.rs",
    "hole.rs",
    "marks.rs",
    "nest.rs",
    // The run (`open/run.rs`): the scores of its two scenes, times and
    // points on the lid; judged by `tests/shelf_run.rs`.
    "run.rs",
    "seep.rs",
    "thicket.rs",
    // **Creature data, crossbred** (`src/breed/`): the eleven creatures as
    // genomes are species tables in another notation, judged the way the
    // species tables are -- by `tests/breed.rs` rebuilding the cast from
    // them -- and what each body plan wants of the rest is the shape of an
    // animal, not a feel; how a body stands (`posture.rs`: where limbs hang
    // on the flank, how far a limb leans, how straight a pillar stands) the
    // same. The rates a lineage moves at (`cross::Rates`, the
    // rearing's growth per meal) are the one part that is tuning, and they
    // become Oven knobs with the first egg in the game; until then the
    // generations in `tests/breed.rs` are what they are judged by.
    "archetypes.rs",
    // **The limits of the minds** (`mind.rs`, generator Pass B): the widest
    // a swarm spreads, the largest body that is drawn many times, the
    // shortest and longest leash a guard keeps -- what a gene may say, as
    // `MAX_TRUNK` is what a trunk may, judged by `tests/breed.rs` building
    // every extreme of them within the caps. How a mind *behaves* is the
    // Oven's, every distance and share of it.
    "mind.rs",
    // **What an organ may be** (`organ.rs`, `build/organs.rs`, generator
    // Pass C): the dimmest a glow burns, and the least a slab, a spray, a
    // blink or a burst reaches -- the shape of an animal's cast, judged by
    // `tests/breed.rs` building every extreme of it within the caps. How far
    // it reaches in its own lengths, and everything it does to the light,
    // is the Oven's (`breed_conjure_*`, `breed_drink*`, `breed_lure_*`).
    "organ.rs",
    "organs.rs",
    "build.rs",
    "cross.rs",
    "plan.rs",
    "posture.rs",
    "rear.rs",
    // How a body moves (`drive.rs`, `locomotion.rs`, `strike.rs`,
    // `verdict.rs`): gait thresholds, stride laws and duty factors are
    // measured off animals (Alexander, Hildebrand), not felt; how a move
    // bends a body is its shape; the bestiary contract its judge measures
    // against is `HUMAN_REACTION_FRAMES`, already a tuning constant.
    "drive.rs",
    // **A trunk** (`build/trunk.rs`, generator A1): the body of a chain of
    // leg-bearing segments is creature data like `build.rs`'s -- how many
    // spacings a leg is long, how far out a foot stands -- an animal's
    // shape judged by `tests/breed.rs` building every length of it within
    // the bone budget and walking it.
    // **The generator** (`habitat.rs`, `search.rs`, `shape.rs`, `bred.rs`, and the
    // `generate` bin, `docs/world/creatures/generator/first-proof.md`): a
    // place's eight numbers, the score's weights and thresholds, the
    // search's rounds and rates, and the baked table of genomes are
    // creature and place data of an offline tool, judged by
    // `tests/generate.rs` and by looking at the contact sheets. Nothing
    // in a fight reads them; the baked table is only read back to be drawn.
    "habitat.rs",
    "search.rs",
    // `shape.rs` (round 2): the weights of the body-shape distance and the
    // proportions of the slab, judged by `tests/generate.rs` and the sheets.
    "shape.rs",
    "bred.rs",
    // The first hunt's quarry's genome (`first_hunt.rs`): a creature's genes as the
    // generator drew them (seed 33:5), data like a baked row, judged by looking.
    "first_hunt.rs",
    // The surface search and its baked table (`docs/world/creatures/generator/surface.md`):
    // the threat's weights and floor are constants of an offline search like
    // `habitat.rs`'s, judged by `tests/surface.rs` and by looking.
    "surface.rs",
    "bred_surface.rs",
    // **The ecology run** (`ecology*.rs`, the `ecology` bin,
    // `docs/world/creatures/generator/ecology.md`): the food web's rules, the
    // population model's rates and the baked placement are creature and place
    // data of an offline tool, judged by `tests/ecology.rs` and by the report.
    // Nothing in a frame reads them but `homes`, which reads the baked homes.
    "ecology.rs",
    "ecology_place.rs",
    "ecology_bake.rs",
    "ecology_baked.rs",
    "generate.rs",
    "trunk.rs",
    "locomotion.rs",
    "strike.rs",
    "verdict.rs",
    "land.rs",
    "dragon.rs",
    // The bowl over the pit (`underfall/bowl.rs`, `docs/world/bowl30/`): its
    // land, lines, groves and rocks in map centimetres, level data judged by
    // `tests/bowl.rs` and by looking.
    "bowl.rs",
    "layout.rs",
    // The Underfall's rent: one outline of points, level data like its
    // layout, judged by `tests/rent.rs`.
    "rent.rs",
    // The Underfall's roof and the table of crystals on it (`roof.rs`: where
    // the near roof, the rent's infill and the back wall stand, in metres;
    // `crystals.rs`: the cell, patch and clearance of a rule that places
    // clusters on the ceiling -- level data of a place and not a feel
    // number; judged by `tests/roof.rs`).
    "roof.rs",
    // The way up beside the great fall (`spray.rs`): where a crag, its
    // ledges and a field of stones stand, and the rule that places them --
    // level data, walked by `tests/fall_way.rs`.
    "spray.rs",
    "crystals.rs",
    // The Underfall's Lip edge (`lip.rs`: one outline of points the
    // collision is tiled to, judged by `tests/lip.rs`) and its shore's
    // cover (`cover.rs`: one table of boulders, leaning slabs, reeds and
    // logs, judged by `tests/shore.rs` seeing the herd and the fallen body
    // from each named spot).
    "lip.rs",
    "cover.rs",
    // The Underfall's way down (`ledge.rs`: one outline a rock, the
    // collision tiled to it, judged by `tests/underfall_rocks.rs`).
    "ledge.rs",
    // The skyline walls over it (`crag.rs`: one outline each, the collision
    // tiled to it within a tolerance in centimetres, level data and not a
    // feel number; judged by `tests/underfall_crag.rs`).
    "crag.rs",
    // **The hunters' camp's edge and wall** (`edge.rs`, `harrow/wall.rs`):
    // how far over a landing point its footing is looked for, and where the
    // city's wall stands, how thick, how deep its gate is set and how near
    // its face the edge runs -- level data in centimetres, judged by
    // `tests/harrow.rs` and `tests/bowl_edge.rs`.
    "edge.rs",
    "wall.rs",
    // The yard's fence (`harrow/fence.rs`): where it runs, its height and its
    // posts -- level data, as the yard is.
    "fence.rs",
    // What grows and lies on the Underfall's ground (`growth.rs`: habitat
    // rules, hashes, sizes and clearances in centimetres, level data of a
    // place and not a feel number; judged by `tests/growth.rs`).
    "growth.rs",
    // The Underfall's tree columns (`columns.rs`: which trees, how far apart
    // the branches, sized to a Novice's jump; judged by `tests/underfall_columns.rs`).
    "columns.rs",
    // The Underfall's stops (`stops.rs`: where the sign stands go, the
    // cluster rule and its reach, in centimetres; level data of a place and
    // not a feel number; judged by `tests/underfall_stops.rs`).
    "stops.rs",
    // The wreck on the Underfall's plain (`wreck.rs`: where the hulk stands,
    // how high its steps are and where its pieces lie, level data sized to a
    // Novice's jump and not a feel number; judged by `tests/wreck.rs`).
    "wreck.rs",
    // The cart's trail (`underfall/cart_trail.rs`: where its pieces stand, in
    // centimetres, and what each is sized to; level data sized to a Novice's
    // sight and not a feel number; judged by `tests/underfall_trail.rs`).
    "cart_trail.rs",
    // What stands on the Underfall's crossing besides land (`underfall/crossing.rs`,
    // round 9: the floating islands' reach and bob, the overhangs' headroom;
    // level data sized to a Novice's jump and not a feel number; judged by
    // `tests/underfall_land.rs`).
    "crossing.rs",
    // The way back up to the wreck from the plain (`underfall/scramble.rs`,
    // round 10): where each boulder stands and how high, sized to a Novice's
    // tier (rise 3.0 m, run 4.5 m) and not a feel number; judged by
    // `tests/underfall_scramble.rs`.
    "scramble.rs",
    // The dying hunter's orders on the wake ledge (`underfall/orders.rs`):
    // where they lie, when each line is said and how far off it is heard;
    // level data and reading time, not a feel number; judged by
    // `tests/underfall_orders.rs`.
    "orders.rs",
    // The roof's geology (`underfall/geology.rs`): where its cracks, folds,
    // roots and great crystals are; level data, drawn only, judged from
    // pictures and by its own tests.
    "geology.rs",
    "rim.rs",
    "hearth.rs",
    "waterfall.rs",
    "wood.rs",
    "spire.rs",
    "deep.rs",
    "ranges.rs",
    // Where a sleeping range's herd wanders (`valley::sight`): how long a
    // leg, how far from the middle its points are drawn -- where a creature
    // stands while nobody is near, judged by looking at it from the road.
    "sight.rs",
    "heights.rs",
    // Where the stations stand and the routes of stones to and from them,
    // sized against the jump envelope and judged by `tests/stations.rs`.
    "stations.rs",
    "trees.rs",
    "gully.rs",
    // The tutorial halls (`arena/hall.rs`): how long a room, how wide the
    // hall, how tall a doorway's posts, where the dummy stands -- a building
    // walked through, judged by `tests/tutorial.rs` doing every room's task.
    "hall.rs",
    // The opening's blockout (`arena/warden.rs`, `docs/design/opening.md`):
    // how deep the shaft and the well are -- a place to be looked at, its
    // sizes first guesses to be judged by eye and then by walking it.
    "warden.rs",
    // **The fight-space yardsticks** (`fightspace.rs`, its module and its
    // bin; `docs/design/fight-spaces.md`): how much room a top needs to be
    // a level, a level as a jump and a half, the core as two fifths of a
    // reach -- the rules a place is *measured* by, judged by
    // `tests/fight_space.rs` and by looking. Nothing in a fight reads them.
    "fightspace.rs",
    // The King of the Hill maps (`arena/hills/`): where a bench, a giant's
    // top or a lift stands, and how a map is stretched to bigger and
    // biggest (`sizes.rs`) -- level data judged by `tests/versus.rs`
    // walking every way on every size, and by `tests/fight_space.rs`.
    "quarry.rs",
    "glacier.rs",
    "delta.rs",
    "gorge.rs",
    "henge.rs",
    "sizes.rs",
    // **The cart's shape** (`cart_shape.rs`): how long its deck is, where its
    // mast, engines and skids are -- Look's sizes, drawn as well as stood on,
    // level data as a wreck's is. How it moves is the Oven's (`Cart*`).
    "cart_shape.rs",
];

/// Magnitudes that are deliberately not knobs. The reason is the point: an
/// entry without one is just a way to silence the test.
const EXEMPT: &[(&str, &str)] = &[
    (
        "const LANE_STEP_M: i32 = 2",
        "How far apart, metres, the lake beast asks the water along the lane it would swim straight down (breed::beast::clear_to): a cost of the question, not a feel; the lane is asked at points rounded to the metre so the land's memory answers them again the next frame.",
    ),
    (
        "const FAR_STEP_M: i32 = 4",
        "How far apart, metres, the lake beast asks the water along a lane past NEAR_M (breed::beast::clear_to): the cost of the question, not a feel.",
    ),
    (
        "const NEAR_M: i32 = 32",
        "Where the lake beast's lane points thin out to FAR_STEP_M (breed::beast::clear_to): the cost of the question, not a feel.",
    ),
    (
        "const SIDE_SIGHT_M: i32 = 40",
        "How far the lanes beside the middle one are asked for what stands in them (breed::beast::clear_to): the cost of the question; a lane open at the middle's own height is open beyond a body's length for any swimmer.",
    ),
    (
        "const LANE_LATTICE_RAW: i32 = 1 << 16",
        "The whole metre the lake beast's lane points are rounded to (breed::beast::clear_to): the lattice that lets the land's memory answer them again, not a feel.",
    ),
    (
        "const DIRECT_M: i32 = 160",
        "How far the lake beast is swum straight at a swimmer before it goes round by its loop (breed::beast::detour): routing through the lake's piers and pillars, level data like the loop's own waypoints; how fast it swims is BeastPace.",
    ),
    (
        "let half = Fx::from_int(3)",
        "Half the lake beast's width, for asking whether a line of water is clear for a body (breed::beast::clear_to): its body's shape, not a feel value.",
    ),
    (
        "let (mut done, stretch) = (Fx::ZERO, Fx::from_int(80))",
        "The stretch, metres, in which the lake beast's clear-water question is asked so that a shoal is not stepped over (breed::beast::clear_to): a sampling step, not a feel value.",
    ),
    (
        "t.leash = Fx::from_int(30_000)",
        "'No leash' for the lake beast's pursuit (breed::brain::pursue): further than the map is wide, the owner's 'tracking you any time you are in deep water'; not a tunable distance.",
    ),
    (
        "g.sliders.size = Fx::from_raw(38110)",
        "The lake beast's body: kind 15's generated genome with its size slider set so it is 5.5 m long (build::length_m), the owner's 'big and nasty in the water' (2027-01-02). A look, data like a baked row, judged by seeing it; what it does is the Oven's BeastPace, BeastCruise and BeastBite.",
    ),
    (
        "const WHOLE: i32 = 0x1f",
        "The scale of the first quarry's remembered health, in 31sts (the five bits of Lean::base). A storage format, not a feel value; FirstQuickAfter is the knob.",
    ),
    (
        "const DISCONTINUITY: Fx = Fx::from_int(4)",
        "The contact rig rejects a four-metre relocation in one tick before sweeping a limb. This continuity check prevents false collisions across a teleport. The posed parts determine reach.",
    ),
    (
        "const WITNESS_PROBE_Y: Fx = Fx::from_int(12)",
        "Harrowgate terrain query starts above the road at the witness mark. The floor sets the actual height, and ProofHeight governs interaction.",
    ),
    (
        "const PLATE_PROBE_LIFT: Fx = Fx::from_int(4)",
        "Harrowgate floor query starts clear of the frill. The plate lands on terrain, with its spacing from the kill set by ProofOffset.",
    ),
    (
        "land.floor_below(V3::new(v.x, Fx::from_int(500), v.z))",
        "Opening column placement traces down from above the bowl roof to find the upper trail, rather than the cavern floor below it.",
    ),
    (
        "const COPSE_MIN_Y: Fx = Fx::from_int(150)",
        "The copse belongs to the upper land. This map height lies inside the rock between the pit ceiling and the bowl floor and skips tree queries from below.",
    ),
    (
        "const COPSE_PROBE_Y: Fx = Fx::from_int(500)",
        "Both upright and fallen trees sample the upper terrain from above the roof. The returned floor determines where their solids stand.",
    ),
    (
        "const FORMATION_Z: Fx = Fx::from_int(327)",
        "The final formation of the recorded column has an authored map coordinate on the trail. This mark only directs the recorded walk.",
    ),
    (
        "const FORMATION_TOLERANCE: Fx = Fx::ratio(1, 4)",
        "The column director releases forward when an actor reaches its mark. This selects recorded inputs and leaves player movement and replay physics unchanged.",
    ),
    (
        "let guide = target(cart.x.sub(Fx::from_int(14)))",
        "The recorded approach director samples a waypoint ahead along the authored trail to steer its two haulers. This selects recorded inputs and has no effect on cart physics or playback.",
    ),
    (
        "pub const EARSHOT: i32 = 35",
        "how far off the relief captain is still heard, metres: a mark of the camp's layout, like every number in `underfall/camp.rs` (the Underfall lead's real camp replaces them); not a feel number",
    ),
    (
        "pub const PAST: i32 = 10",
        "how near the captain a recruit may walk before he hails without the breath, metres: a mark of the camp's layout, as above; the breath's length is the frames beside it",
    ),
    (
        "if edge.raw() > Fx::ratio(1, 20).raw() {",
        "an epsilon in `camera::let_out_share`: a twentieth of a metre of room under the eye is none; not a feel number",
    ),
    (
        "const STEPS: i32 = 24",
        "the resolution of `camera::kept_out`'s march along the arm (as the drawn arm's own 24); a sampling count, not a feel number",
    ),
    (
        "const CHEST: Fx = Fx::ratio(3, 5)",
        "where on a fighter's body the Thorns' wound is (`state::thorns`): a place on a body",
    ),
    (
        "const UNDER_PLATE: Fx = Fx::ratio(3, 5)",
        "how far out of a tail piece's middle the Thorns root, under its drawn plate",
    ),
    (
        "const DEEP: Fx = Fx::ratio(1, 3)",
        "how far into a creature's part the Thorns root, so that the roots are out of sight",
    ),
    (
        "const OF_THE_WHOLE: Fx = Fx::ratio(1, 3)",
        "the size of a bred animal at the wound, off the ball that holds all of it, for the picture",
    ),
    (
        "pub const BROKEN: i32 = 1 << 20",
        "which bit of the Thorns' effect says the threads were lost",
    ),
    (
        "pub const STEPS: u16 = 3",
        "how many steps the Thorns burst out in: the picture is built in three, and the step's length is the knob",
    ),
    (
        "const SMALL: i32 = 1",
        "a label for how big the Vise came up (`vise`), in two bits of its effect",
    ),
    (
        "const PERSON: i32 = 2",
        "the second of the labels for how big the Vise came up (`vise`)",
    ),
    (
        "const BIG: i32 = 3",
        "the third of the labels for how big the Vise came up (`vise`)",
    ),
    (
        "const SIZE: i32 = 3",
        "the two bits of the effect the size labels are kept in (`vise`), a mask and not a magnitude",
    ),
    (
        "const CRITTER: i32 = 1 << 2",
        "which bit of the Vise's effect says a small animal is held",
    ),
    (
        "const NEAREST: Fx = Fx::ratio(1, 10)",
        "the share of the eye's line nearest the fighter that is not asked (`camera::over_wanted`): it is inside their own body",
    ),
    (
        "const ASKED: i32 = 28",
        "how many places along the eye's line the ground is asked at (`camera::over_wanted`): a sampling, not a distance anybody feels",
    ),
    (
        "const PAST_A_CRACK: Fx = Fx::ratio(1, 16)",
        "how far to one side of a crack a plate is asked about (`arena`): which side of a line, not a distance anybody feels",
    ),
    (
        "const DECIMETRE_SLACK: Fx = Fx::ratio(1, 8)",
        "the rounding of a carcass's place, kept to a decimetre (`breed::world::Carcass`): packing, not feel",
    ),
    (
        "const PLATE_EDGE: Fx = Fx::from_raw(-1)",
        "not a distance: the mark in `Edge::out` that says a hold is a plate's and moves (`arena::Edge`), the smallest number that is not nought",
    ),
    (
        "const FINE: i32 = 64",
        "the unit a point on a creature is stored in (`irons`): 64ths of a metre in two bytes, a precision and no size",
    ),
    (
        "const SIDES: i32 = 16",
        "how many sides of a rest a faller's way back is looked for round (`catch`): a sampling count, and what the side bits of `Player::drawn_way` hold",
    ),
    (
        "const WAYS: i32 = 16",
        "how finely a bred creature looks round itself for a way past a rock: a sampling count, budgeted",
    ),
    (
        "const SHORE: i32 = 3",
        "how many of those looks are still nearer to where it is going, along a shore: the geometry of a sixteenth turn",
    ),
    (
        "const WADES: i32 = 3",
        "how many points of a way the water is asked at: a sampling count, budgeted",
    ),
    (
        "const KEPT_WITHIN: Fx = Fx::from_int(32)",
        "how near a thing that moves stops an answer being remembered (`breed::girth::Lain`): it changes what is worked out again and never what is answered",
    ),
    (
        "const READ_PAST: Fx = Fx::from_int(2)",
        "how far past a body `Place::out_of` reads, for the same memory: a bound on that code, not a distance in the game",
    ),
    (
        "const BEAT: i32 = 32",
        "the unit of a three-bit clock in the snapshot (`breed::girth::Round`): its packing",
    ),
    (
        "pub const SLACK: Fx = Fx::from_raw(65536 / 50)",
        "two centimetres: what the push out of a rock is worked out to, not a distance anybody feels",
    ),
    (
        "const WELL_IN: Fx = Fx::from_raw(",
        "how deep in a rock counts as lost in it, for the way out of last resort between rock and water",
    ),
    (
        "const AFLOAT_A_FRAME: Fx = Fx::ratio(1, 30)",
        "How finely one camera's rule is blended into another's, in `camera`: half a second from the walker's to the swimmer's, so that neither cuts. Where the eye ends up is the Oven's `EyeOverWater`.",
    ),
    (
        "pub const NEVER: u16 = u16::MAX",
        "A mark, not a time, in `glide`: the clock of a pod that is not on the map. How long a taken one is gone is the Oven's `GlideRegrow`.",
    ),
    (
        "roll(Fx::from_int(",
        "The dice of a test in `arena` (`a_resolve_that_asks_first`), which throws bodies at the ground at random to compare two ways of resolving them. It is not compiled into the game.",
    ),
    (
        "const FEEL_ALONG: Fx = Fx::ratio(1, 10)",
        "How finely a clear spot is looked for, in `arena`: ten centimetres at a time out from a rock face, up to the Oven's `LedgeLean`. The resolution of a search, not a size: how far she may hang out is the knob.",
    ),
    (
        "pub const SEEN_FROM: Fx = Fx::from_int(600)",
        "What the pictures draw, in `breed::world`: how far off a bred creature is drawn and so counts as seen when one is put back to rest. Past the length of the Underfall and into the valley's fog; a smaller number is a creature that pops, not a different feel (`tests/no_pops.rs`).",
    ),
    (
        "const AS_IT_LAY: (Fx, Fx)",
        "A tolerance, in `breed::world`: how near its resting place and heading a creature stands for the resting body drawn in its place to look the same. Tuning it could only make the change of one for the other show (`tests/no_pops.rs`).",
    ),
    (
        "const NEARER_BY: Fx",
        "A dead band, in `breed::world`: how much nearer a sleeper has to be than an awake creature to take its slot, so two at one distance do not swap every frame. It decides no fight and is not felt.",
    ),
    (
        "const LETS_GO: Fx",
        "What is seen, in `breed::actor`: how fast a climber that has run out of wall comes down it, which was all in one frame. It carries no blow and nothing waits on it; a drop onto prey is a move, with its own frames.",
    ),
    (
        "let quarter = Fx::ratio(1, 4);",
        "Geometry, in `state::bred`: a quarter turn, the most a body as wide as it is far off reaches either side of its middle as an eye sees it. What opens the screen's cone by a body's width.",
    ),
    (
        "pub const FAR_FROM_INTENT: i32 = 100",
        "Level data, in `breed::marks`: the least metres between an animal's mark and the Underfall's one sign of intent (the builder's spiral), a floor `tests/marks.rs` holds so unrelated interests are not put together (lead brief, signs of intent). The marks are static and drawn, never read by a frame; a different number is a different layout, not a different feel.",
    ),
    (
        "const SET_BACK: i32 = 2",
        "Level data, in `breed::marks`: how far behind its home, in metres, a den's mouth is placed, so a woken creature stands at the mouth rather than in its heap. A static placement on the map, read by the renderer and the marks test only, like the homes' own coordinates.",
    ),
    (
        "pub const MIN_SPACING: i32 = 10",
        "Level data, like the homes' own coordinates in `breed::homes`: the least metres between any two of the Underfall's creatures' homes, which the three tables of points were laid out to and `tests/bred_world.rs` measures pair by pair. A different number is a different layout, not a different feel.",
    ),
    (
        "const STEP: Fx = fx(1, 1)",
        "Geometry of the model, in `breed::swarm`: how far above the swarm's middle a member's floor is looked for (`Place::top`), so a bank or a step a member stands on is found, and what stands higher is kept off as a wall. Not a feel number; how far a swarm spreads is its gene.",
    ),
    (
        "const SAME_WAY: Fx = fx(1, 64)",
        "A tolerance, in `breed::swarm`: two faces whose ways from the swarm differ by less than this are one face met twice along a rush. It saves work and is not felt.",
    ),
    (
        "const HALF: Fx = fx(1, 2)",
        "Half of `breed::swarm`'s own STEP above: the band over which a solid goes from stood on to kept off, so no member jumps as the middle steps up.",
    ),
    (
        "const GOLDEN: Fx = Fx::from_raw(25_033)",
        "A mathematical constant, not a tuning value: the golden angle (the fraction of a turn, 0.381966, that spaces a spiral's members so none lines up behind another), in `breed::swarm`. How far a swarm spreads is its gene and how fast it wanders is the Oven's.",
    ),
    (
        "const MOST_SALVES: i32 = 7",
        "What three bits hold: the Novice's kit packs the salves held into three bits of a byte, and the Oven's carry knob is capped below it (six). A storage width, not a feel number.",
    ),
    (
        "let above = self.players[from].pos.y.add(Fx::from_int(4))",
        "Where the wreck's floor is asked from: four metres over the Novice's feet, so the Lip's floor is found and not the one under it. Level data, as the wreck's own coordinates are.",
    ),
    (
        "const MARCH: Fx = Fx::ONE",
        "A sampling resolution, not a feel number: metres between looks for water along a shot's line (`water::march`). Where a level surface is crossed the share under is read off the two ends, so changing it changes only whether a puddle narrower than it is seen.",
    ),
    (
        "const MARCHES: i32 = 128",
        "A bound on work, not a feel number: the most stretches `water::march` cuts one line into, several times the longest reach in the game.",
    ),
    (
        "const LAND_STEP: i32 = 4",
        "A sampling resolution, not a feel number: metres between looks at the land along a line of sight (`aim::land_clear`). Changing it changes only whether a ridge narrower than it is seen.",
    ),
    (
        "const LAND_SAMPLES: i32 = 64",
        "A cost cap on the same: the most looks one line takes, so a line across the valley costs what a short one does, within a factor.",
    ),
    (
        "const LAND_SKIN: Fx = Fx::from_raw(65536 / 4)",
        "A body's feet are in the ground by a skin; a line this far under the land is on its footing, not behind a rise. Geometry of the model, as the stand skin is.",
    ),
    (
        "const STRETCH: i32 = 32",
        "A cost constant, not a tuning value: how many metres of the crosshair's line `aim::nearest_within` asks the map for at once. Every length gives the same answer; it only sets how many tiles one query covers.",
    ),
    (
        "const SIGHT_SKIN: Fx = Fx::from_raw(65536 / 4)",
        "Arithmetic margin, not a feel number: how far past a line's ends its box is grown for the coarse test of the solids beside it (`aim::solids_clear`), so the normalised direction's rounding can never let a solid the full test would stop slip by. `tests/sight_box.rs` holds it.",
    ),
    (
        "const SIGHT_LENGTH: Fx = Fx::from_int(64)",
        "A cost knob, not a feel number: how much of a long sight line is asked of the atlas at a time (`aim::solids_clear`), short enough that the query walks tiles rather than handing back every box. Changing it changes no answer.",
    ),
    (
        "pub const NONE: i32 = 0",
        "A name in the Brackenmaw take's packed state word (`Monster::own[3]`): a phase number or a flag bit, an identifier and not a tuning value.",
    ),
    (
        "pub const STALK: i32 = 1",
        "A name in the Brackenmaw take's packed state word (`Monster::own[3]`): a phase number or a flag bit, an identifier and not a tuning value.",
    ),
    (
        "pub const RUSH: i32 = 2",
        "A name in the Brackenmaw take's packed state word (`Monster::own[3]`): a phase number or a flag bit, an identifier and not a tuning value.",
    ),
    (
        "pub const STRIKE: i32 = 3",
        "A name in the Brackenmaw take's packed state word (`Monster::own[3]`): a phase number or a flag bit, an identifier and not a tuning value.",
    ),
    (
        "pub const DRAG: i32 = 4",
        "A name in the Brackenmaw take's packed state word (`Monster::own[3]`): a phase number or a flag bit, an identifier and not a tuning value.",
    ),
    (
        "pub const FEED: i32 = 5",
        "A name in the Brackenmaw take's packed state word (`Monster::own[3]`): a phase number or a flag bit, an identifier and not a tuning value.",
    ),
    (
        "pub const BLUFF: i32 = 6",
        "A name in the Brackenmaw take's packed state word (`Monster::own[3]`): a phase number or a flag bit, an identifier and not a tuning value.",
    ),
    (
        "const PHASE: i32 = 0xF",
        "A name in the Brackenmaw take's packed state word (`Monster::own[3]`): a phase number or a flag bit, an identifier and not a tuning value.",
    ),
    (
        "const ALERTED: i32 = 1 << 9",
        "A name in the Brackenmaw take's packed state word (`Monster::own[3]`): a phase number or a flag bit, an identifier and not a tuning value.",
    ),
    (
        "const WITNESSED: i32 = 1 << 15",
        "A name in the Brackenmaw take's packed state word (`Monster::own[3]`): a phase number or a flag bit, an identifier and not a tuning value.",
    ),
    (
        "const PRETEND: i32 = 1 << 18",
        "A name in the Brackenmaw take's packed state word (`Monster::own[3]`): a phase number or a flag bit, an identifier and not a tuning value.",
    ),
    (
        "const CLUMSY: i32 = 1 << 10",
        "A name in the Brackenmaw take's packed state word (`Monster::own[3]`): a phase number or a flag bit, an identifier and not a tuning value.",
    ),
    (
        "const FROZEN: i32 = 1 << 11",
        "A name in the Brackenmaw take's packed state word (`Monster::own[3]`): a phase number or a flag bit, an identifier and not a tuning value.",
    ),
    (
        "const APPLIED: i32 = 1 << 12",
        "A name in the Brackenmaw take's packed state word (`Monster::own[3]`): a phase number or a flag bit, an identifier and not a tuning value.",
    ),
    (
        "const KILLED: i32 = 1 << 13",
        "A name in the Brackenmaw take's packed state word (`Monster::own[3]`): a phase number or a flag bit, an identifier and not a tuning value.",
    ),
    (
        "const BUMPED: i32 = 1 << 14",
        "A name in the Brackenmaw take's packed state word (`Monster::own[3]`): a phase number or a flag bit, an identifier and not a tuning value.",
    ),
    (
        "const CREPT: i32 = 1 << 19",
        "A flag bit in the Brackenmaw take's packed state word (`Monster::own[3]`): this creep is spent and it lies flat. An identifier and not a tuning value; the creep is `Knob::CreepLen` and the lying `Knob::CreepRest`.",
    ),
    (
        "const CREEP_MASK: i32 = 0x7FF",
        "The width of the creep counter's field in the Brackenmaw take's packed state word: eleven bits, a layout and not a tuning value.",
    ),
    (
        "pub const HOME: i32 = 7",
        "A name in the Brackenmaw take's packed state word (`Monster::own[3]`): a phase number or a flag bit, an identifier and not a tuning value.",
    ),
    (
        "pub const REST: i32 = 8",
        "A name in the Brackenmaw take's packed state word (`Monster::own[3]`): a phase number or a flag bit, an identifier and not a tuning value.",
    ),
    (
        "pub const FALLEN: i32 = 9",
        "A name in the Brackenmaw take's packed state word (`Monster::own[3]`): a phase number or a flag bit, an identifier and not a tuning value.",
    ),
    (
        "const FAN_FLAT: i32 = 380",
        "A pose, like every row of `LOW` beside it: how far the fan is turned (thousandths of a turn) to lie along the back at full depth. How far it stands up out of that is `Knob::FinUp`.",
    ),
    (
        "pub const SURFACE: i32 = 0",
        "A datum, not a tuning value: the lake's surface is `y` 0 by the Underfall's layout (`underfall::layout`), which the shallows' floor is measured under.",
    ),
    (
        "const STUNG: i32 = 1 << 1",
        "A flag bit in the Brackenmaw's `Monster::own[0]`: it has flinched since a blow of its own last came out, and does not flinch again until one has. An identifier and not a tuning value; the flinch is the row's own knobs.",
    ),
    (
        "const BROKE: i32 = 1 << 21",
        "A flag bit in the Brackenmaw's `Monster::own[1]`: it has broken off hurt once and goes home again, never to turn on a second flight. An identifier and not a tuning value; the line it breaks at is `Knob::BreakOff`.",
    ),
    (
        "const LOST_MASK: i32 = 0x1FF",
        "The width of the lost-fighter counter's field in the Brackenmaw's `Monster::own[1]`: nine bits, a layout and not a tuning value. How long is `Knob::LostFrames`.",
    ),
    (
        "const CREEP_PER_METRE: i32 = 240",
        "A unit conversion, not a tuning value: a frame's speed shifted down 14 bits, summed, is 240 to the metre (`speed / 60` a frame, times 4). The length of a creep is `Knob::CreepLen`.",
    ),
    (
        "const FIRST: i32 = 1 << 20",
        "A flag bit in the Brackenmaw's `Monster::own[1]` word: its next take is the first, begun already under way. An identifier and not a tuning value; the distance it is begun at is `Knob::FirstOut`.",
    ),
    (
        "pub const FALL_COST: i32 = 120",
        "Level data, the opening's: what a fall off its island costs, judged with the \
         drop it is a fall into, as a course's pit and gates are its arena's.",
    ),
    (
        "pub const HIGH: i32 = 600",
        "Level data, the opening's: how high a hunter must be for the blow that \
         wakes the Warden to topple it -- above anything on the keep's floor's level \
         outside it, below the Warden's back. Set by the keep's heights, judged by \
         `tests/opening.rs`.",
    ),
    (
        "pub const ROOM_CM: i32 = 2400",
        "Level data, the halls': how long a tutorial room is along its hall \
         (`sim::tutorial`), which says which room a body is in. A building, judged \
         by walking it, as `arena/hall.rs` is.",
    ),
    (
        "const TICK: i32 = 4",
        "A coach's line, not a feel: the most a frame of something lingering (a \
         curse's tick, a bleed) takes from the tutorial dummy, so it is not taken for \
         a blow when the tutorial says whether a move landed. Changes no fight.",
    ),
    (
        "pub const BLINKED: i32 = 3",
        "A coach's line, not a feel: a dodge that carried her more than this in one \
         frame was a teleport or a blink, for the tutorial's tick. Changes no fight.",
    ),
    (
        "pub const SLID: i32 = 2",
        "A coach's line, not a feel: a dodge that moved her less than this in one \
         frame was a plain dodge, for the tutorial's tick. Changes no fight.",
    ),
    (
        "pub const BARS_THIRD: i32 = 30",
        "A coach's line, not a feel: the Dual mage's tutorial asks for both bars this \
         full together. The blink's own threshold is the Oven's. Changes no fight.",
    ),
    (
        "const MOST_FOLD: Fx = Fx::ratio(1, 4)",
        "Geometry, not a feel number: the furthest `sim::climb::plant` turns a leg to \
         put its foot where the climb's motion says -- a quarter turn, past which a \
         joint is folded back on itself. Where the foot goes is the climb row's.",
    ),
    (
        "let step = Fx::ratio(1, 64)",
        "Arithmetic, not a magnitude: the nudge `sim::climb::plant` turns a leg by to \
         measure how its foot answers (a numerical derivative), small enough to be \
         the slope and large enough that 16.16 sees the foot move.",
    ),
    (
        "pub const STEEPEST: Fx = Fx::ratio(1, 6)",
        "Geometry, not a feel number: the steepest a body is pitched getting up a \
         ledge (`sim::climb::pitch_of`), past which its forelegs reach for the top \
         rather than its spine standing on end. How high it gets up and how long it \
         takes are the climb row's knobs.",
    ),
    (
        "const WIND_LIT: i32 = 1 << 30",
        "A bit position, not a magnitude: which bit of `Effect::banked` says the \
         Elementalist's wind has caught fire, set well above the Downdraft's one bit \
         per stone.",
    ),
    (
        "sum.sub(Fx::from_int(2)).mul(fx(1732, 1000)).mul(sigma)",
        "Arithmetic, not a magnitude: the sum of four uniform rolls has a mean of two and a \
         standard deviation of the square root of a third, so subtracting two and scaling by \
         the square root of three is what makes `breed::Rng::normal` a bell of the given \
         width. The width itself is the caller's, `cross::Rates::mutation_sigma`.",
    ),
    (
        "pub const LAIN: u16 = 600",
        "Presentation: where a dead creature's clock (`Monster::died`, `breed::world::Live::died`) \
         stops counting, so that a body that lies there hashes the same every frame. No rule reads \
         it; it only has to be longer than the longest fall.",
    ),
    (
        "pub const FORGED_MAX: u16 = (1 << FORGED_BITS) - 1",
        "Presentation, and a bit width: where the Champion's liquid weapon's \
         `Quicksilver::forged` clock stops counting in its packed four bytes. No rule reads \
         it; how fast the weapon forms is `view::arms::FORM_IN`, which must sit under it.",
    ),
    (
        "pub const REST_MAX: u16 = (1 << REST_BITS) - 1",
        "Presentation, and a bit width: where the Champion's liquid weapon's \
         `Quicksilver::rest` clock stops counting in its packed four bytes. No rule reads it; \
         how long a shape is kept and melts is `view::arms::HOLD` and `MELT`, which must sit \
         under it.",
    ),
    (
        "u.mul(u).mul(Fx::from_int(3).sub(u.mul(Fx::from_int(2))))",
        "The smoothstep polynomial 3u^2 - 2u^3 in the camera's eye bubble: the coefficients are \
         what make the ease flat at both ends, a shape rather than a magnitude. How wide the ease \
         is, is the Oven's `Eye bubble, soft edge`.",
    ),
    (
        "if still.raw() <= up.mul(Fx::ratio(1, 4)).raw() {",
        "A numerical tolerance, not a feel: a step taken along a too-steep slope is checked again \
         where it lands, and the slope's turn between two points a few centimetres apart leaves \
         it climbing a hair. A quarter of what it would have climbed is that hair; how steep is \
         too steep is the Oven's `Terrain, steepest walkable`.",
    ),
    (
        "let third = Fx::ratio(1, 3)",
        "Presentation: where a Fire carpet's drawn flame is widest along its trip. The hit \
         test is the capsule, and no flame is drawn wider than it.",
    ),
    (
        "let thins_by = Fx::ratio(3, 4)",
        "Presentation: how far a drawn carpet flame thins by the end of its trip.",
    ),
    (
        "let half = Fx::ratio(1, 2)",
        "Presentation: how small a drawn carpet flame starts, against the strip that burns.",
    ),
    (
        "const CARPET_FLOW: u16 = 30",
        "Presentation: how fast the drawn flames run along a Fire carpet, like the bead \
         counts beside it. The carpet burns the same whatever this is.",
    ),
    (
        "pub const EARTH: u16 = Input::LEFT",
        "A binding, not a magnitude: which button is the Elementalist's earth click.",
    ),
    (
        "pub const FIRE: u16 = Input::MIDDLE",
        "A binding, not a magnitude: which button is her fire click.",
    ),
    (
        "pub const WIND: u16 = Input::RIGHT",
        "A binding, not a magnitude: which button is her wind click.",
    ),
    (
        "pub const STRONG_PUSH: u16 = Input::MECHANIC",
        "A binding, not a magnitude: which button is her strong push.",
    ),
    (
        "pub const WEAK_PUSH: u16 = Input::SPECIAL",
        "A binding, not a magnitude: which button is her weak push.",
    ),
    (
        "pub const DARK: u16 = Input::LEFT",
        "A binding, not a magnitude: which button is the Dual mage's dark click.",
    ),
    (
        "pub const TWILIGHT: u16 = Input::MIDDLE",
        "A binding, not a magnitude: which button is the Dual mage's twilight click.",
    ),
    (
        "pub const LIGHT: u16 = Input::RIGHT",
        "A binding, not a magnitude: which button is the Dual mage's light click.",
    ),
    (
        "pub const DARK_MAJOR: u16 = Input::SPECIAL",
        "A binding, not a magnitude: which button is the Dual mage's dark major.",
    ),
    (
        "pub const LIGHT_MAJOR: u16 = Input::MECHANIC",
        "A binding, not a magnitude: which button is the Dual mage's light major.",
    ),
    (
        "pub const DARK_SPELL: u16 = Input::KEY_F",
        "A binding, not a magnitude: which key is the Dual mage's dark spell.",
    ),
    (
        "pub const LIGHT_SPELL: u16 = Input::KEY_R",
        "A binding, not a magnitude: which key is the Dual mage's light spell.",
    ),
    (
        "pub const FINISHER: u16 = Input::LEFT",
        "A binding, not a magnitude: which button is the Shadow Reaver's finisher click.",
    ),
    (
        "pub const NEUTRAL: u16 = Input::MIDDLE",
        "A binding, not a magnitude: which button is the Shadow Reaver's neutral click.",
    ),
    (
        "pub const SHADOW: u16 = Input::RIGHT",
        "A binding, not a magnitude: which button is the Shadow Reaver's shadow click.",
    ),
    (
        "pub const LOTUS: u16 = Input::SPECIAL",
        "A binding, not a magnitude: which button is the Shadow Reaver's lotus key.",
    ),
    (
        "pub const SENTENCE: u16 = Input::MECHANIC",
        "A binding, not a magnitude: which button is the Shadow Reaver's Sentence key.",
    ),
    (
        "pub const STRIKE: u16 = Input::LEFT",
        "A binding, not a magnitude: which button is the Bulwark's strike click.",
    ),
    (
        "pub const WEIGHT: u16 = Input::MIDDLE",
        "A binding, not a magnitude: which button is the Bulwark's weight click.",
    ),
    (
        "pub const GUARD: u16 = Input::RIGHT",
        "A binding, not a magnitude: which button is the Bulwark's guard click.",
    ),
    (
        "pub const HAND: u16 = Input::LEFT",
        "A binding, not a magnitude: which button is the Blood mage's Red Hand click (Rend and the Red claw).",
    ),
    (
        "pub const SPIKES: u16 = Input::MIDDLE",
        "A binding, not a magnitude: which button is the Blood mage's spikes click.",
    ),
    (
        "pub const SCYTHE: u16 = Input::RIGHT",
        "A binding, not a magnitude: which button is the Blood mage's right click (the Sweep, the Cast and the zip).",
    ),
    (
        "pub const SPIKE_FIELD: i32 = 2",
        "A code, not a magnitude: what `Effect::banked` says a Black spike is (a field of waves).",
    ),
    (
        "pub const SPIKE_AREA: i32 = 3",
        "A code, not a magnitude: what `Effect::banked` says a Black spike is (an area that only hits).",
    ),
    (
        "pub const GATHER: u16 = Input::SPECIAL",
        "A binding, not a magnitude: which button is the Blood mage's Coagulate.",
    ),
    (
        "pub const SPIKE_ERUPTION: i32 = 1",
        "A code, not a magnitude: what `Effect::banked` says a Black spike is (an eruption \
         out of a stain, which spills nothing).",
    ),
    (
        ".add(Fx::ratio(1, 4))",
        "A tolerance, not a feel: the lip a thrall may step up on top of the steepest land, \
         in `World::walk_round`.",
    ),
    (
        "Fx::ratio(1, 12),",
        "A search, not a feel: the headings a thrall tries round a wall, a twelfth of a turn \
         apart out to a third (`World::walk_round`).",
    ),
    (
        "Fx::ratio(1, 6),",
        "A search, not a feel: the headings a thrall tries round a wall (`World::walk_round`).",
    ),
    (
        "Fx::ratio(1, 4),",
        "A search, not a feel: the headings a thrall tries round a wall (`World::walk_round`).",
    ),
    (
        "Fx::ratio(1, 3),",
        "A search, not a feel: the headings a thrall tries round a wall (`World::walk_round`).",
    ),
    (
        "pub const SPIKE_SCALED: i32 = 1000",
        "A code, not a magnitude: from here up, `Effect::banked` on a Black spike is an eruption \
         of its own size, its share of the row in percent above it.",
    ),
    (
        "pub const SPIKE_ECHO: i32 = 2000",
        "A code, not a magnitude: from here up, `Effect::banked` on a Black spike is the eruption \
         out of a spike's own blow, its share of the row in percent above it.",
    ),
    (
        "const PERCENT: i32 = 100",
        "A unit, not a magnitude: a whole in percent.",
    ),
    (
        "spread.mul(Fx::ratio(2 * k + 1 - n_f, 2 * n_f))",
        "A shape, not a feel: `n` pools fanned evenly across the spread. How wide the spread is \
         and how many are the knobs.",
    ),
    (
        "pub const GROWING: i32 = 1",
        "A code, not a magnitude: what `Effect::banked` says a Hemoplague still being held is.",
    ),
    (
        "pub const NO_POOL: u16 = u16::MAX",
        "A code, not a magnitude: the effect slot `Player::blinked` names when she did not blink.",
    ),
    (
        "pub const UNLIT: u16 = u16::MAX",
        "A code, not a magnitude: what `Effect::life` says a stain that is not lit is.",
    ),
    (
        "pub const PLANT: u16 = Input::MECHANIC",
        "A binding, not a magnitude: which button plants the Blood mage's heart.",
    ),
    (
        "r.run().add(Fx::from_int(16)).mul(Fx::from_int(2))",
        "How far past an arena's bounds the aiming ray walks the floor to reach its rim's \
         bank: the bank and the foothills past it, both sides. A reach, not a tuning value.",
    ),
    (
        "rise.raw() <= steepest.mul(run).add(Fx::ratio(1, 50)).raw()",
        "Rounding slack in the steepness test: two samples of the land a step apart differ \
         by a few thousandths along a contour. The steepness itself is the knob.",
    ),
    (
        ".add(Fx::ratio(1, 50))",
        "Rounding slack in the walk test of the Reaver's send (`aim::walk_toward`), the same \
         hair the steepness test above allows: the steepness itself is the knob.",
    ),
    (
        "V3::new(p.pos.x, Fx::from_int(1000), p.pos.z)",
        "Asking for the floor from above everything: a height over any place, not a height \
         anything is at.",
    ),
    (
        "V3::new(mark.at.x, Fx::from_int(1000), mark.at.z)",
        "The same: the floor under a mark, asked from above everything.",
    ),
    (
        "V3::new(m.at.x, Fx::from_int(1000), m.at.z)",
        "The same: the floor under a mark, asked from above everything.",
    ),
    (
        "V3::new(at.x, Fx::from_int(1000), at.z)",
        "The same: the floor under a place's mark, for somebody going there alone.",
    ),
    (
        "pub const HALF: i32 = 400",
        "Level data, like an arena's table: how wide a crag is.",
    ),
    (
        "pub const RISE: i32 = 360",
        "Level data: how far a crag's ledges are apart, sized to the plainest jump's \
         catch (`tests/valley.rs` holds every class to it).",
    ),
    (
        "pub const ACROSS: i32 = 150",
        "Level data: how far apart the two halves of a crag's face its ledges zig-zag on.",
    ),
    (
        "pub const OUT: i32 = 160",
        "Level data: how far a crag's ledge stands out of its face.",
    ),
    (
        "pub const MAX_SPAN_M: i32 = 16_000",
        "What 16.16 can hold, not a size anything is: the widest a map can be with \
         every place still able to see every other.",
    ),
    (
        "const LOWER_LAND: Fx = Fx::from_int(-MAX_SPAN_M)",
        "Not a size: a height under every land, to ask about the lower one from \
         (`atlas::lower_land`).",
    ),
    (
        "let mut y = Fx::from_int(1000)",
        "Not a size: a height over everything, to drop a spawn onto the floor from \
         (`Terrain::over_the_lower`).",
    ),
    (
        "const RESOLVE_REACH: Fx = Fx::from_int(2)",
        "How far round a body the map's tiles are read for the resolve: a search radius, \
         not a size. It has to exceed the furthest one box's push can carry a body in a \
         frame, and any larger value gives the same answer more slowly.",
    ),
    (
        "const CEILING_REACH: Fx = Fx::from_int(16)",
        "How far round a point the map is searched for a sloped ceiling: a search radius. \
         Past it the slope has carried any ceiling above the eye already; the slope is \
         the knob.",
    ),
    (
        "pub const EXTRA: u16 = u16::MAX",
        "A marker meaning 'no place', not a quantity.",
    ),
    (
        "pub const TILE_M: i32 = 16",
        "The side of a map tile: how the world is indexed, not anything in it. Any size \
         gives the same answers; this one only decides how fast they come.",
    ),
    (
        "pub const APRON: i32 = 600",
        "Level design, like an arena table's boxes: how much ground the valley's layout \
         puts round a room. Where things are, not how anything feels.",
    ),
    (
        "const CLIFF_OVER: i32 = 400",
        "Level design: how high the cliff round a room stands over its tallest box.",
    ),
    (
        "const DOOR: i32 = 600",
        "Level design: how wide a doorway into a room is cut.",
    ),
    (
        "const DOOR_HIGH: i32 = 600",
        "Level design: how high every doorway is cut over its floor.",
    ),
    (
        "const CAP: i32 = 300",
        "Level design: how far either side of a joint the caps of two passages are cut. \
         It has to take in the caps' thickness and nothing else.",
    ),
    (
        "const VOID: i32 = -10_000",
        "Where there is no place: a floor far enough under the map that a body there has \
         fallen out of it. Not a height anything is at.",
    ),
    (
        "let across = t::structure_radius().mul(Fx::from_int(2))",
        "A stone's diameter, for the broken ground a pressed stone leaves: twice its \
         radius, because that is what a diameter is. The radius is the knob.",
    ),
    (
        "let knee = |u: Fx| ease.mul(u.mul(u).mul(Fx::from_int(2).sub(u)))",
        "The cubic that leaves flat and arrives at the gradient of the line it \
         joins. Solving for those two conditions is what produces the 2; it is \
         the curve's definition rather than a number with a feel to it.",
    ),
    (
        "V3::new(at.x, at.y.add(t::body_height().div(Fx::from_int(2))), at.z)",
        "Halving a body, not choosing a height. The target is the middle of a \
         fighter standing there, and the middle of anything is half of it.",
    ),
    (
        "ground.y.add(height.div(Fx::from_int(2))),",
        "The same halving, in `aim::standing_middle`: where a shot aimed at a \
         patch of floor actually goes. Not a height with a feel to it -- it is \
         the middle of whatever is standing on that patch, and the middle of \
         anything is half of it.",
    ),
    (
        "let cm = |v: Fx| v.mul(Fx::from_int(100)).to_int().clamp(-32000, 32000) as i16",
        "Metres to centimetres, for the two bytes a critter keeps per axis of its perch \
         on a creature (`critter::Critter::perch`). A unit conversion, not a size: the \
         100 is what a centimetre is, and the clamp is what an i16 holds.",
    ),
    (
        ".add(self.to.sub(self.from).scale(Fx::ONE.div(Fx::from_int(2))))",
        "The midpoint of a hit volume. Halving a line, not choosing a length: the middle \
         of anything is half of it, and any other number would stop it being the middle.",
    ),
    (
        ".sub(ball.at.mul(Fx::from_int(2)))",
        "Turning a screen fraction into a tangent. The 2 is that a fraction is \
         measured from the bottom of the screen while the angle is measured from \
         its middle, which is half of it -- geometry, not a number to tune.",
    ),
    (
        "let screen = standing.radius.mul(tan_half_fov()).mul(Fx::from_int(2))",
        "The same 2, used the other way round: the height of the screen at the \
         sphere's surface is twice the half-height a tangent gives, because a \
         screen has two halves. It turns a share of the screen into metres so \
         the camera can hold still for exactly the rise that carries a fighter \
         up to the crosshair and no further.",
    ),
    (
        ".div(self.sp().brake().mul(Fx::from_int(2)))",
        "The distance to stop from a speed at a constant deceleration is the \
         speed squared over twice the deceleration. The 2 is that formula -- \
         kinematics, not a number with a feel to it. The feel is the braking \
         rate, and that is in the Oven.",
    ),
    (
        "const SHORTEST_STRIDE: Fx = Fx::ratio(1, 10)",
        "A division guard, not a stride. Far below any value the stride constants \
         can produce; it exists so the phase cannot be divided by nearly zero.",
    ),
    (
        "pub const PARRY_FLOURISH: u16 = 14",
        "How long the parry's celebration animation plays. It is a renderer clock kept \
         in the snapshot so it survives a rollback; it decides nothing about combat, \
         and tuning it would change how long a flourish lasts and nothing else.",
    ),
    (
        "const PLANE_STEP: Fx = Fx::from_raw(1 << 15)",
        "An encoding unit, not a quantity: the Pair keeps its den's floor plane in a \
         word's spare byte in half metres, which every place's origin on the map is a \
         whole number of (exploration 0023). Tuning it would only break the encoding.",
    ),
    (
        "const HALF_METRE: i32 = 1 << 15",
        "An encoding unit, not a quantity: the Galewing keeps its den's origin and the \
         plane of its aim height in half metres, which every place's origin on the map \
         is a whole number of (exploration 0023). Tuning it would only break the encoding.",
    ),
    (
        "const QUARTER_TURN: Fx = Fx::from_raw(1 << 14)",
        "An angle unit, not a quantity. A quarter of the u16 turn space, exact by construction.",
    ),
    (
        "const SKIN: Fx = Fx::ratio(1, 32)",
        "Collision epsilon: how far a body is held off a surface so it does not re-collide. \
         Numerically motivated, not felt.",
    ),
    (
        "const NUDGE: Fx = Fx::ratio(1, 20)",
        "The step aside that tells a body held between a stone and the rock from one \
         balanced there (`stones::resolve_against`). A probe, never a movement.",
    ),
    (
        "const AGAIN: Fx = Fx::ratio(1, 1000)",
        "When two collision answers agree or one repeats \
         (`stones::resolve_against`). An epsilon, like the skin.",
    ),
    (
        "const ALONG: i32 = 12",
        "How finely the rest of the Dual mage's ball's flight is sampled when asking a \
         creature which part it carries through to. A discretisation of a continuous test, \
         like the weapon line's samples, not a quantity anybody tunes.",
    ),
    (
        "const SAMPLES: i32 = 5",
        "How finely a weapon's line is sampled when asking the creature which part it \
         touched. A discretisation of a continuous test, not a quantity: the spacing it \
         produces is smaller than the thinnest weapon in the game, and raising it would \
         make the approximation slightly better rather than make anything feel different.",
    ),
    (
        "const GROUND_Y: Fx = Fx::ZERO",
        "The floor is the origin. Moving it would move the world, not change how it feels.",
    ),
    (
        "pub const DT: Fx = Fx::ratio(1, TICK_HZ as i32)",
        "Derived from the tick rate. The tick rate is a networking decision, not a feel one.",
    ),
    (
        "const SMALLEST: Fx = Fx::from_raw(1)",
        "The smallest number 16.16 can hold. It guards two divisions from a retuned speed of \
         exactly zero; it is not a speed, and no value other than the representation's own floor \
         would be correct.",
    ),
    (
        "const QUARTER: Fx = Fx::from_raw(1 << 14)",
        "An angle unit, not a quantity: it puts the shake's pitch wobble a quarter turn out of \
         phase with its yaw. Exact by construction in the u16 turn space.",
    ),
    (
        "const HALF_TURN: Fx = Fx::from_raw(1 << 15)",
        "An angle unit, not a quantity. Half of the u16 turn space, exact by construction, used \
         to face a spawning creature at the hunters without arithmetic.",
    ),
    (
        "Fx::ratio(1, 2)",
        "Half of an overlap, given to each of the two bodies. Arithmetic, not a knob: any other \
         value would move the pair's centre of mass.",
    ),
    (
        "Fx::ratio(1, 10))",
        "A division guard on the knock travel distance, not a distance itself: it only keeps a \
         retuned range from reaching zero and dividing by it. `bolt_knock_range` is the knob.",
    ),
    (
        "Fx::ratio(1, 100))",
        "A division guard on the decel span, not a span itself: it only keeps a retuned decel \
         start of exactly 1 from reaching zero and dividing by it.",
    ),
    (
        "crate::math::lerp3(self.pos, apex, p.mul(Fx::from_int(2)))",
        "Out and back. The blade covers its path twice in one lifetime, so each leg is half of \
         it and the progress through a leg is twice the progress through the throw. The 2 is \
         the word `back`; `bloodletter_flight` is the knob that decides how long it takes.",
    ),
    (
        "crate::math::lerp3(apex, self.home, p.sub(half).mul(Fx::from_int(2)))",
        "The same 2, on the return leg. See above.",
    ),
    (
        "let bulge = Fx::from_int(4).mul(p).mul(Fx::ONE.sub(p))",
        "What normalises `p(1 - p)` so its peak is exactly one. Without it the widest the \
         Grasp's arms reach would be a quarter of `grasp_spread`, and the knob would be lying \
         about what it means. Tuning it would not widen the cone, it would break the knob.",
    ),
    (
        "let along = if line.len().raw() > Fx::ratio(1, 10).raw() {",
        "A degeneracy guard on the line a thrown ability travels along, not a distance: it only \
         catches the case where the crosshair resolved onto the caster's own hand, which would \
         leave nothing to normalise. The ability's reach is the knob.",
    ),
    (
        "if flat.flat_len().raw() < Fx::ratio(1, 100).raw() {",
        "A degeneracy guard, not a distance: straight up or down there is no horizontal \
         'sideways' for a cone to open into, and this is how near vertical counts as vertical. \
         Any small value does; nothing about the game feels different for a different one.",
    ),
    (
        "const OFF: Fx = Fx::ratio(1, 16)",
        "The dead band of a turn on the spot, in `breed::herd`: how far off the way he goes a \
         herd's body may stand before it turns. Nobody sees that body: a herd keeps its members' \
         places whichever way it faces, and the band only keeps the lane from swinging about.",
    ),
    (
        "const ROUND: Fx = Fx::ratio(1, 64)",
        "The other edge of the same dead band: how near the way he goes that turn ends.",
    ),
    (
        "const SETTLES: i32 = 40",
        "What is left of the eight bits a herd's clock has (`breed::herd::Note`) when its three \
         beats, which are knobs, have had their most: the frames its lane opens again over, \
         so that nobody jumps. A longer one does not fit the record.",
    ),
    (
        "let grown = t::air_ball_radius_tap().mul(Fx::ratio(3, 2))",
        "Which button a course target takes an Air ball to have been pressed with: one grown \
         half again past its tapped radius was held. It names what the player did for a \
         target's answer (`targets`) and moves nothing in the fight.",
    ),
    (
        "const STILL: Fx = Fx::ratio(1, 60)",
        "A degeneracy guard, in `breed::herd`: under a metre a second a fighter is standing, and \
         the way he goes is nothing to open a lane along. The slowest walk there is, guarding, \
         is twice that.",
    ),
];

fn sim_sources() -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("read sim/src") {
            let path = entry.expect("dir entry").path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default();
            if !name.ends_with(".rs") || NOT_GAMEPLAY.contains(&name) || LEVEL_DATA.contains(&name)
            {
                continue;
            }
            let shown = path
                .strip_prefix(
                    Path::new(env!("CARGO_MANIFEST_DIR"))
                        .parent()
                        .unwrap()
                        .parent()
                        .unwrap(),
                )
                .unwrap_or(&path)
                .display()
                .to_string();
            out.push((shown, std::fs::read_to_string(&path).expect("read source")));
        }
    }
    out.sort();
    out
}

/// Does this line build a quantity out of a literal?
fn is_a_magnitude(line: &str) -> bool {
    let code = line.split("//").next().unwrap_or(line).trim();
    if code.is_empty() {
        return false;
    }
    // A fixed-point value made from a literal.
    for ctor in ["Fx::ratio(", "Fx::from_int(", "Fx::from_raw("] {
        if let Some(rest) = code.split_once(ctor).map(|(_, r)| r) {
            if rest.starts_with(|c: char| c.is_ascii_digit()) {
                return true;
            }
        }
    }
    // A numeric constant. Counts, indices and tags are not magnitudes, and
    // neither is a `const fn` -- that is a signature, not a value.
    let is_const = (code.starts_with("const ") || code.starts_with("pub const "))
        && !code.contains("const fn");
    let quantity = [": Fx", ": i32", ": u16"]
        .iter()
        .any(|ty| code.contains(ty));
    is_const && quantity
}

#[test]
fn every_magnitude_in_the_simulation_is_reachable_from_the_oven() {
    let mut loose = Vec::new();
    for (file, source) in sim_sources() {
        for (i, line) in source.lines().enumerate() {
            if !is_a_magnitude(line) {
                continue;
            }
            let code = line
                .split("//")
                .next()
                .unwrap_or(line)
                .trim()
                .trim_end_matches(';');
            if EXEMPT.iter().any(|(snippet, _)| code.contains(snippet)) {
                continue;
            }
            loose.push(format!("  {}:{}  {}", file, i + 1, code));
        }
    }
    loose.sort();
    assert!(
        loose.is_empty(),
        "these magnitudes are where the Oven cannot reach them.\n\
         Put each one in the Oven so it can be tuned and baked, or add it to EXEMPT in this file \
         with the reason it is not a tuning value:\n{}",
        loose.join("\n")
    );
}

#[test]
fn every_exemption_gives_a_reason() {
    for (snippet, reason) in EXEMPT {
        assert!(
            reason.len() > 40,
            "{snippet} is exempt without a real reason -- an exemption nobody had to justify is \
             just a way to silence the test"
        );
    }
}
