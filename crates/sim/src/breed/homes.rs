//! **Where the Underfall's kinds live** (a dozen in the first slice of putting bred
//! creatures into the world, [`super::world::KINDS`] since round four; `docs/world/creatures/generator/fights.md`)
//! **and the Great Wood's** ([`super::world::WOOD_KINDS`], round five): the Wood's rule is
//! [`wood_haunt`] and its four tables are [`GROVE`], [`BURROW`], [`CLEARING`] and [`WILD`].
//!
//! A simple rule, read off the genes, with no ecology in it: a creature that
//! is not a land animal (`Form::medium` is water, or both) lives in **the
//! near shallows**, where the bowl is knee deep; one that clings
//! (`plan::Caps::clings`) lives **at the foot of the way down's last terrace**,
//! under its wall; the rest are **spread over the basin floor**, away from
//! the start, **no two nearer than [`MIN_SPACING`]**. Each is one fixed point in the Underfall's map coordinates,
//! metres, taken in order within its haunt from the table of that haunt.
//!
//! **Level data**, like the Underfall's layout: where things stand, judged by
//! `tests/bred_world.rs` standing a body on every one of them (dry for a land
//! animal, in water for a swimmer, far from the start, on the floor). A
//! sleeping creature's place is an *index into this table*, so it is never in
//! the snapshot and never in `World::shift`: the map's coordinates are the
//! table's own.

use super::bred::TABLE;
use super::world::{ALL, KINDS};

/// The first hunt's horned quarry has its own [genome](super::first_hunt::GENOME).
/// Only its death wins the hunt ([`super::world::Pool::first_hunt`]).
/// Numbered past every row and the quarry's tail (`quarry::QUARRY` is
/// [`ALL`]).
pub const FIRST_HUNT: usize = ALL + 1;

/// The three grazers have the cavern [`TEACHER`]'s body without its attacks.
/// Numbered right after [`FIRST_HUNT`], laid and woken only where it is
/// ([`super::world::Pool::first_hunt`]). Their deaths are kept apart from the
/// quarry's ([`super::world::Pool::first_small`]).
pub const FIRST_SMALL: [usize; 3] = [FIRST_HUNT + 1, FIRST_HUNT + 2, FIRST_HUNT + 3];

/// **Where each of the small ones lies**, metres from [`FIRST_HUNT_MARK`]
/// (`x`, `z`): a loose group 11 to 13 m round the quarry, beside it and
/// behind it as seen from the gate's side (the hunter comes from the west and
/// looks east), so that two or three are in frame from 15 m back of it. All on
/// the meadow's flat (x 40 to 80, z -34 to -60).
pub const FIRST_SMALL_OFFSET: [(i32, i32); 3] = [(9, 7), (7, -9), (3, -12)];

/// Is this kind the first hunt's quarry or one of its small ones?
pub const fn is_first_hunt_kind(kind: usize) -> bool {
    kind >= FIRST_HUNT && kind <= FIRST_HUNT + 3
}

/// Which of the small ones a kind is, if it is one.
pub const fn first_small_index(kind: usize) -> Option<usize> {
    if kind > FIRST_HUNT && kind <= FIRST_HUNT + 3 {
        Some(kind - FIRST_HUNT - 1)
    } else {
        None
    }
}

/// **Where the first hunt's animal lies**, metres of the valley map (`x`, `z`):
/// the flat of the South Bank meadow over the shallow river (x 40 to 80, z
/// -34 to -60; east of that the ground climbs the valley wall), seen
/// from Hearth's valley gate. A stand-in until the Underfall's lead gives the
/// mark; this constant is the only place it is written.
pub const FIRST_HUNT_MARK: (i32, i32) = (68, -46);
/// Harrowgate's pasture beyond the western saddle, in metres.
pub const HARROW_HUNT_MARK: (i32, i32) = (-219, 57);
/// Approach from the crest of the drove road.
pub const HARROW_HUNT_GATE: (i32, i32) = (-177, 58);
use super::{Diet, Genome, Medium};
use std::sync::OnceLock;

/// Where a creature lives, from its genes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Haunt {
    /// The knee-deep bowl of the near lake.
    Shallows = 0,
    /// The foot of a wall.
    Wall = 1,
    /// The basin floor.
    Floor = 2,
    /// **The Great Wood**: at the foot of a giant, where what flies or clings
    /// keeps to the trees.
    Grove = 3,
    /// The Wood's open ground, level and far from any trunk's roots, where
    /// what burrows has soft floor to dig in.
    Burrow = 4,
    /// The Wood's clearing, in the open away from the trees: what grazes.
    Clearing = 5,
    /// The rest of the Wood's creatures, spread over it, nearer the trees.
    Wild = 6,
}

/// How many haunts there are.
const HAUNTS: usize = 7;

/// The least two homes of the table may be apart, metres (round 4: forty
/// creatures to a place, and no two asleep on top of each other).
/// `tests/bred_world.rs` measures every pair, across the three tables.
pub const MIN_SPACING: i32 = 10;

/// The near shallows, round the lake's middle (x, z): the first six were the
/// dozen's, the rest are found the same way (wet, the floor level a body
/// length round it, nothing over it) by walking a lattice of the bowl.
pub const SHALLOWS: [(i32, i32); 12] = [
    (-8, 115),
    (14, 128),
    (-22, 140),
    (20, 142),
    (-4, 152),
    (8, 164),
    (-8, 100),
    (-24, 108),
    (12, 108),
    (24, 116),
    (-32, 120),
    (0, 128),
];
/// Under the last terrace's front (z 73): a creature that climbs finds its
/// wall a step ahead (x, z).
///
/// **In the order they are given out**: the way down's own point (x -26,
/// where `tests/underfall.rs` walks every mover down the terraces) last, so
/// the clingers are not hung over it (round 6: the second hung over the stair
/// and dropped on the first fighter to come down). [`PERCH`] is in the same
/// order.
pub const WALL: [(i32, i32); 6] = [(-52, 76), (-2, 76), (50, 76), (70, 76), (24, 76), (-26, 76)];
/// **The Great Wood's homes**, in the valley map's metres (`x`, `z`; the Wood's
/// own origin is the map's, `sim::atlas`). Level data like the Underfall's:
/// found by laying a six-metre lattice over the clearing -- from 236 m to 440 m
/// south of Hearth's gate and no wider than 170 m either side, where the land
/// is level -- keeping the points clear of every giant (`arena::wood::GIANTS`,
/// by the trunk's surface: 45 m for the open haunts, 14 m for the rest) and
/// far from where a fighter arrives (the Needle's seam is at z -145, so the
/// nearest home is 85 m from it, and `bred_near` is 45), and taking the
/// farthest point from every home already chosen, a haunt at a time
/// ([`GROVE`], [`BURROW`], [`CLEARING`], [`WILD`]), so no two are nearer than
/// [`MIN_SPACING`]. `tests/bred_world.rs` stands a body on every one.
///
/// **At the foot of a giant**: nine metres off the trunk's surface, on the
/// side away from the Great Tree, for four of the six trees that stand
/// round it. A creature that clings would hold the trunk and wait on its
/// face, as the Underfall's do (`PERCH`); **none of the Wood's does** (the
/// table has no clinger), so no perch is kept and one added later sleeps at
/// the foot until somebody gives it a face.
pub const GROVE: [(i32, i32); 4] = [(-123, -326), (-95, -433), (102, -424), (122, -317)];
/// Open and level ground, as far from the trees as the clearing goes.
pub const BURROW: [(i32, i32); 6] = [
    (-170, -236),
    (166, -236),
    (-170, -398),
    (166, -380),
    (166, -440),
    (-116, -266),
];
/// The clearing, away from the trees.
pub const CLEARING: [(i32, i32); 11] = [
    (-170, -440),
    (-170, -278),
    (124, -236),
    (166, -278),
    (-170, -356),
    (166, -338),
    (-134, -380),
    (124, -374),
    (100, -266),
    (142, -410),
    (-134, -236),
];
/// Anywhere in the Wood that is not on a root, nearer the trees.
pub const WILD: [(i32, i32); 10] = [
    (-2, -326),
    (4, -434),
    (-26, -236),
    (-56, -374),
    (52, -374),
    (34, -272),
    (-62, -302),
    (64, -320),
    (-2, -380),
    (-44, -422),
];

/// Where the climb out of the Underfall comes up on its lid (x, z): what the
/// sleepers up there look toward.
pub const CLIMB_OUT: (i32, i32) = (-24, 574);

/// **Where walkers come from**, a point for the Underfall and one for the Wood
/// (the places' own map metres): the foot of the way down, and the seam from the
/// Needle. What a creature at rest looks toward (`breed::world`).
pub const WAY_IN: [(i32, i32); 2] = [(0, 96), (13, -150)];

/// The basin floor, a hex lattice twelve metres a side over the dry floor
/// west and east of the bowl and below the way down (x, z): rows eleven
/// metres apart from z 88, every other row half a step along, a point kept
/// where it is dry, level, roofless and far from the start.
pub const FLOOR: [(i32, i32); 40] = [
    (-72, 88),
    (-60, 88),
    (-48, 88),
    (-24, 88),
    (-12, 88),
    (0, 88),
    (12, 88),
    (24, 88),
    (36, 88),
    (48, 88),
    (60, 88),
    (-66, 99),
    (-54, 99),
    (-42, 99),
    (-30, 99),
    (-18, 99),
    (6, 99),
    (30, 99),
    (42, 99),
    (54, 99),
    (66, 99),
    (-72, 110),
    (-60, 110),
    (-48, 110),
    (-36, 110),
    (36, 110),
    (48, 110),
    (60, 110),
    (-66, 121),
    (-54, 121),
    (-42, 121),
    (42, 121),
    (54, 121),
    (66, 121),
    (-72, 132),
    (-60, 132),
    (-48, 132),
    (60, 132),
    (-66, 143),
    (-54, 143),
];

/// Which haunt a genome has in the Underfall.
pub fn haunt(g: &Genome) -> Haunt {
    if g.form.medium != Medium::Land {
        Haunt::Shallows
    } else if super::plan::assess(g).caps.clings {
        Haunt::Wall
    } else {
        Haunt::Floor
    }
}

/// **Which haunt a genome has in the Great Wood**, by the same kind of rule
/// read off its genes: what **flies or clings** keeps to the trees
/// ([`Haunt::Grove`]); what **burrows** to open soft ground ([`Haunt::Burrow`]);
/// **a grazer** to the clearing ([`Haunt::Clearing`]); the rest are spread
/// over the Wood ([`Haunt::Wild`]). (The Wood has no water: a swimmer has no
/// home here, and the generator bred none for it.)
pub fn wood_haunt(g: &Genome) -> Haunt {
    let caps = super::plan::assess(g).caps;
    if caps.flies || caps.clings {
        Haunt::Grove
    } else if caps.burrows {
        Haunt::Burrow
    } else if g.diet() == Diet::Grazer {
        Haunt::Clearing
    } else {
        Haunt::Wild
    }
}

/// Where each kind sleeps: the next free point of its haunt's table, in the
/// order of the rows, worked out once from the genes.
fn placed() -> &'static [(Haunt, usize); ALL] {
    static PLACED: OnceLock<[(Haunt, usize); ALL]> = OnceLock::new();
    crate::lazy::table(&PLACED, || {
        let mut out = [(Haunt::Floor, 0usize); ALL];
        let mut used = [0usize; HAUNTS];
        for (k, o) in out.iter_mut().enumerate() {
            let mine = if k < KINDS {
                haunt(&TABLE[k].genome)
            } else {
                wood_haunt(&TABLE[k].genome)
            };
            let which = mine as usize;
            *o = (mine, used[which]);
            used[which] += 1;
        }
        out
    })
}

/// Work the kinds' haunts out now: a load, not the frame one first wakes.
pub(super) fn warm() {
    placed();
}

/// How many kinds of the Underfall have each haunt: shallows, wall, floor.
pub fn crowd() -> [usize; 3] {
    let mut n = [0; 3];
    for (h, _) in &placed()[..KINDS] {
        n[*h as usize] += 1;
    }
    n
}

/// How many points each haunt's table holds: shallows, wall, floor.
pub const CAPACITY: [usize; 3] = [SHALLOWS.len(), WALL.len(), FLOOR.len()];

/// How many kinds of the Great Wood have each haunt: grove, burrow,
/// clearing, wild.
pub fn wood_crowd() -> [usize; 4] {
    let mut n = [0; 4];
    for (h, _) in &placed()[KINDS..] {
        n[*h as usize - Haunt::Grove as usize] += 1;
    }
    n
}

/// How many points each of the Wood's haunts' tables holds, in the same order.
pub const WOOD_CAPACITY: [usize; 4] = [GROVE.len(), BURROW.len(), CLEARING.len(), WILD.len()];

/// **How many homes a haunt has**, in whichever place it is: what the search
/// may keep of a haunt's kind, so no table sends more kinds to a haunt than
/// it has points for (`tests/bred_world.rs`, `tests/bred_wood.rs` count).
pub const fn capacity_of(h: Haunt) -> usize {
    match h {
        Haunt::Shallows => SHALLOWS.len(),
        Haunt::Wall => WALL.len(),
        Haunt::Floor => FLOOR.len(),
        Haunt::Grove => GROVE.len(),
        Haunt::Burrow => BURROW.len(),
        Haunt::Clearing => CLEARING.len(),
        Haunt::Wild => WILD.len(),
    }
}

/// The haunt a genome has in a place (the Underfall's rule for place 0, the
/// Wood's for place 1).
pub fn haunt_in(place: usize, g: &Genome) -> Haunt {
    if place == 0 { haunt(g) } else { wood_haunt(g) }
}

/// The map point (metres, `x` and `z`) the creature of table row `kind`
/// sleeps at: the next free one of its haunt's table, in the order of the
/// rows. A table that ran out would wrap round and stack two homes, which
/// `tests/bred_world.rs` forbids by counting. For the Wood's rows the point
/// is in the valley map's own metres.
pub fn home(kind: usize) -> (i32, i32) {
    if kind == FIRST_HUNT {
        return FIRST_HUNT_MARK;
    }
    if let Some(i) = first_small_index(kind) {
        let (dx, dz) = FIRST_SMALL_OFFSET[i];
        return (FIRST_HUNT_MARK.0 + dx, FIRST_HUNT_MARK.1 + dz);
    }
    if let Some(r) = pack_of(kind) {
        return PACKS[r].home_of(0);
    }
    if let Some(s) = KNOT_HOMES.iter().find(|s| s.0 == kind) {
        return s.1;
    }
    match SETTLED.iter().find(|s| s.0 == kind) {
        Some(s) => s.1,
        None => super::ecology_baked::PLACED[kind].home,
    }
}

/// **A pack: several individuals of one kind awake together** (2026-12-28, the
/// owner: "we need more than 4 animals live at once"). One row of the kind
/// table stays one kind (its genome, its mind, its `slain` bit); a pack row
/// says it has `count` members, each its own record in the pool, each its own
/// health, at a home of its own round `centre`. What differs between members
/// is **derived from the row and the member's number, never stored**: a size
/// dial (0 to 15, 0.85 to 1.15 of the kind's size), and the young and sex
/// bits (`FLAG_*`), so a rollback has nothing of it to get wrong.
///
/// A kind with no row keeps exactly today's single home and bit. The Underfall
/// lead owns this table; the first row is three of kind 9.
#[derive(Clone, Copy, Debug)]
pub struct PackRow {
    pub kind: u8,
    /// 2 to [`PACK_MOST`].
    pub count: u8,
    /// Map metres, `x` and `z`: the middle of the ring the members sleep on.
    pub centre: (i32, i32),
    /// A size dial a member (0 to 15; 7.5 is the kind's own size).
    pub dial: [u8; PACK_MOST],
    /// Bit 0 [`FLAG_FEMALE`], bit 1 [`FLAG_YOUNG`], a member.
    pub flags: [u8; PACK_MOST],
}

/// The most members a pack has.
pub const PACK_MOST: usize = 5;
/// A member's sex bit: a small size and colour difference.
pub const FLAG_FEMALE: u8 = 1;
/// A member's young bit: smaller and faster.
pub const FLAG_YOUNG: u8 = 2;

/// Where member `m` of a pack sleeps, metres from the row's `centre`: a ring
/// within six metres. (Snapped to flat dry ground by whoever writes a row.)
pub const RING: [(i32, i32); PACK_MOST] = [(0, 0), (4, 0), (-4, 0), (0, 4), (0, -4)];

/// **The packs**: the table the Underfall lead adds rows to. Rows are in the
/// order of `PackRow::kind` not required; at most one row a kind.
pub const PACKS: [PackRow; 1] = [PackRow {
    kind: 9,
    count: 3,
    // Kind 9 is the middle of the east grazers' knot; member zero sleeps
    // on its marked home and the other pack members ring it.
    centre: (102, 150),
    dial: [6, 8, 10, 0, 0],
    flags: [0, FLAG_FEMALE, FLAG_YOUNG, 0, 0],
}];

/// The pack row of a kind, if it has one: its index in [`PACKS`].
pub fn pack_of(kind: usize) -> Option<usize> {
    PACKS.iter().position(|r| r.kind as usize == kind)
}

impl PackRow {
    /// Where member `m` sleeps: map metres.
    pub const fn home_of(&self, m: usize) -> (i32, i32) {
        (self.centre.0 + RING[m].0, self.centre.1 + RING[m].1)
    }
}

/// **The knots** (the owner, 2026-12-28: "a monster every couple of meters ...
/// but no species clusters"): the Underfall's kinds are met in **six groups of
/// kin**, with open ground between, rather than one animal every twenty metres.
/// Kin is the generator's cell (band, feeding, mode, `bred::TABLE[k].cell`): the
/// same role in the web, **not** a shared body plan (legs, head and tail differ
/// inside every group) and **not** a shared colour (`look::brood::coats` spreads
/// colour so that kinds that live near each other are far apart on screen), so
/// a walker sees a crowd of one role, a swarm and its cousins, not a family.
/// A swarm kind is the middle of its group. Each is 15 to 30 metres across
/// and one's middle is at least seventy metres from the next's, down the walk:
/// the mites (0 with 12), the west hunters (19 with 27, 13), the
/// scavengers (8 with 6, 18, 10, 16, the loosest, 50 m), the lake (5 with 15,
/// 4: 15 is the beast and lies elsewhere, see below), and the meadow giants (14, 28). (29, the east grazers' other, left them on 2027-01-02 for the lookout's shelf: [`SETTLED`].)
/// **Lone**, not a knot: the islands' four (20, 7, 21, 25, [`SETTLED`], about
/// 55 m across), the west giants (24, 31, 32, huge dens kept 45 m apart by the
/// den rule), the teacher (30) and the lairs on the way (1, 11, 17, 22, 23), the wall's two
/// clingers (2, 3, which a perch holds to [`WALL`]), and 26.
/// Placement only: a kind's body, mind and count are the generator's.
pub const KNOTS: [&[usize]; 5] = [
    &[0, 12],
    &[19, 27, 13],
    &[8, 6, 18, 10, 16],
    // 15 is the lake's beast and lies in the fall's pool ([`BEAST`]), ~140 m
    // from this knot; it stays in the list so the knot's middle, and the
    // seventy metres to the next, are as the tests measured them.
    &[5, 15, 4],
    &[14, 28],
];

/// **Where the knots' other members lie** (x, z), over the ecology's choice:
/// snapped to ground the baked placement itself offers (dry for a land animal,
/// wet for a swimmer, level, nothing over it, outside the wreck's fifty metres
/// and the teacher's thirty, a huge one thirty metres off every way and
/// forty-five from another huge; the hurler 26 on a flat seven-metre square,
/// which `tests/stone.rs` stages its blows on). Level data, like [`SETTLED`], which wins
/// where a kind is in both.
pub const KNOT_HOMES: [(usize, (i32, i32)); 15] = [
    (12, (42, 121)),
    (10, (-66, 198)),
    (13, (-66, 138)),
    (8, (-42, 204)),
    (6, (-30, 204)),
    (18, (-54, 204)),
    (16, (-18, 204)),
    // The spined charger of the lake's knot is the lake's beast: it lives in
    // the deep water under the fall, not at the ford ([`BEAST`]).
    (15, BEAST_HOME),
    // The six-legged ambusher waits just in the water, facing the ford.
    (4, (54, 182)),
    (9, (102, 150)),
    // The root bay flooded their old bank. A dry meadow west of the lake
    // has room for the pair well clear of the crossing and the den uphill.
    (14, (-78, 282)),
    (28, (-72, 294)),
    (31, (-120, 360)),
    (32, (-120, 414)),
    (26, (-84, 222)),
];

/// **The lake's beast** (the owner, 2027-01-02: "swimming should be a nerve
/// wracking moment, so perhaps there is something big and nasty in the water
/// that starts coming for you if you enter the water"): the spined
/// charger of the lake's knot (kind 15: the six-legged ambusher, kind 4, is
/// the ford's and stays there), alone. It cruises its ring in the deep water under the
/// fall with its back showing, goes for a fighter who is **swimming** within
/// reach and for nobody on land, and never leaves the water
/// (`breed::beast`, `tests/underfall_beast.rs`).
pub const BEAST: usize = 15;

/// Where the beast lies (x, z, map metres): in the fall's pool, west of the
/// apron and the course's axis, so that a fall from the climb lands in its
/// water, and the apron's edge is the last dry place within its wake
/// (`BredNear`: 45 m), which is where it is first seen from.
pub const BEAST_HOME: (i32, i32) = (-38, 552);

/// The guard of the second ford in the Underfall.
pub const FORD_GUARD: usize = 7;

/// **The crossing's hunters** (2027-01-02, the owner: the first fight should
/// force a fight or some skill to evade it): the ford's six-legged hunter, the
/// den's guard, the armoured swimmer and the far shore's. They chase a fighter
/// who walks on ([`tuning::route_pace`], [`tuning::route_leash`]) and tell
/// their heavy moves on the floor as the first hunt's animal does.
pub const ROUTE: [usize; 4] = [4, FORD_GUARD, 22, 23];

/// Whether this is the body of one of the crossing's hunters ([`ROUTE`]),
/// whose heavy moves are told on the floor as the first hunt's animal's are
/// ([`tells_on_the_floor`]).
pub fn is_route_body(g: &super::Genome) -> bool {
    ROUTE.iter().any(|&k| *g == super::bred::TABLE[k].genome)
}

/// **Which moves of the crossing's hunters are told on the floor** (2027-01-02,
/// the owner: one language for a heavy move): the Rush's lane for all four, the
/// ford hunter's Stomp and Rear slam, the guard's Belly flop. The same violet
/// through the windup and red while it is out as the first hunt's animal's
/// (`stone::cue`).
pub fn tells_on_the_floor(g: &super::Genome, kind: super::build::MoveKind) -> bool {
    use super::build::MoveKind::{BellyFlop, RearSlam, Rush, Stomp};
    is_route_body(g) && matches!(kind, Rush | Stomp | RearSlam | BellyFlop)
}

/// The spitter of the den's edge, which leads its shot ([`tuning::route_lead`]).
pub const SPITTER: usize = 17;

/// Is this row one of the crossing's hunters ([`ROUTE`])?
pub fn on_route(kind: usize) -> bool {
    ROUTE.contains(&kind)
}

/// A den is usually dug where the animal wakes. The guard of the second
/// ford waits on the lip of the crossing and keeps its den on dry ground
/// between the two paths. Its wake point and leash stay at [`home`].
pub fn den(kind: usize) -> (i32, i32) {
    if kind == FORD_GUARD {
        (55, 388)
    } else {
        home(kind)
    }
}

/// **The lairs that are put somewhere by hand**, over the ecology's choice
/// (the ground is `opening ground`'s, `ecology_place::Ground::wayside`). The
/// teacher is on the way. The rest of them are **the life along the way**: the
/// ecology denned nothing past its first quarter, and a walker had a minute of
/// empty ground to the fall. Keep the fleeing and foraging animals:
/// their behaviour makes the hunters legible. Separate the challenges on
/// foot, with clear water and the pod route as ways around them.
pub const SETTLED: [(usize, (i32, i32)); 18] = [
    (TEACHER, TEACHER_HOME),
    // Keep the clingers on their own perches across ecology bakes.
    (2, WALL[0]),
    (3, WALL[1]),
    // The mites, in sight of the teacher and near enough to eat it.
    (0, (36, 106)),
    // Two small ones that lay by the teacher's first place.
    (19, (-66, 126)),
    (27, (-72, 110)),
    // The glowing swarm, in the shallows west of the way.
    (5, (44, 200)),
    // On the islands of the lake: what runs from you, then what can be seen
    // from the path at the size of a horse and more -- a picker, the big den
    // guard on the far bank, the grazer that flees. (No swarm here: the
    // islands are too narrow for one to rush on, `tests/swarm_flow.rs`.)
    (1, (56, 250)),
    (11, (52, 274)), // A small pursuit beyond the scavenger.
    (20, (46, 306)), // The sail on the inside bend, guarding the shallows.
    (FORD_GUARD, (48, 394)),
    (21, (52, 324)),
    (25, (52, 350)),
    (17, (40, 374)), // Hunts the far edge of the grazers’ island.
    // The armoured roller, in the last shallows before the fall.
    (22, (58, 420)), // Pass the east lip and it can rush the exposed bank.
    (23, (8, 470)),  // One last challenger before the rest at the apron.
    // The lookout's shelf, the climb's first rest (`underfall::shelf`): the
    // ledge fight's animal, a charge from the lip over the lake.
    (29, (3, 558)),
    // The builder, beside its ring on the hill.
    (24, BUILDER_HOME),
];

/// Where the builder lies: the ecology's own choice by the foot of the high
/// crag's way, or at its den on the low hill (`underfall::spray::BUILDER_DEN`),
/// which is up off the basin the ecology looks at.
const BUILDER_HOME: (i32, i32) = if crate::underfall::layout::CRAG_LAID {
    super::ecology_baked::PLACED[24].home
} else {
    crate::underfall::spray::BUILDER_DEN
};

/// **The one that teaches the dodge** (the owner, 2026-12-24: they had never
/// used it): the squat plated one, whose flash of light a walker is caught by
/// twice as often as one who dodges
/// (`docs/world/creatures/dodge-teacher-proposal.md`).
pub const TEACHER: usize = 30;

/// Where it is met: **on the main way**, past the terraces' foot, before the
/// lake and the first hunt, with thirty metres round it to be met alone in
/// (`tests/teacher.rs`; nobody but the mites, who do nothing to anybody).
pub const TEACHER_HOME: (i32, i32) = (56, 94);

/// Whether this is the teacher's body and no other's.
pub fn teaches(g: &super::Genome) -> bool {
    *g == super::bred::TABLE[TEACHER].genome
}

/// **The kind whose Rush is told on the floor** (2027-01-02, the lookout's
/// shelf, `underfall::shelf`): kind 29, whose drive runs the lane off an edge
/// for a fighter to dodge at.
pub const LANE_KIND: usize = 29;

/// Whether this is the body whose Rush is told on the floor ([`LANE_KIND`]).
pub fn tells_its_lane(g: &super::Genome) -> bool {
    *g == super::bred::TABLE[LANE_KIND].genome
}

/// Whether this is the first hunt's quarry's body (33:5, `breed::first_hunt`):
/// the one body that carries the hunt's charge.
pub fn is_first_quarry(g: &super::Genome) -> bool {
    *g == super::first_hunt::GENOME
}

/// Where the first hunt's hunter comes from, metres of the valley map: just
/// out of Hearth's valley gate. What its animal looks toward.
pub const FIRST_HUNT_GATE: (i32, i32) = (45, 0);

/// **The lattice's own choice**, before the ecology run: the next free point
/// of the kind's haunt's table, in the order of the rows. Kept as what the
/// tables are *for* (the ecology's candidate points are these and a lattice
/// of the ground beside them) and as the reference the ecology's placement
/// is compared with.
pub fn lattice_home(kind: usize) -> (i32, i32) {
    let (mine, ordinal) = placed()[kind];
    match mine {
        Haunt::Shallows => SHALLOWS[ordinal % SHALLOWS.len()],
        Haunt::Wall => WALL[ordinal % WALL.len()],
        Haunt::Floor => FLOOR[ordinal % FLOOR.len()],
        Haunt::Grove => GROVE[ordinal % GROVE.len()],
        Haunt::Burrow => BURROW[ordinal % BURROW.len()],
        Haunt::Clearing => CLEARING[ordinal % CLEARING.len()],
        Haunt::Wild => WILD[ordinal % WILD.len()],
    }
}

/// How many of a kind there are once the web has settled
/// ([`super::ecology`]): heads, a swarm kind counting its members. Baked, and
/// never in the snapshot: the pool wakes a kind, not an animal, so the count
/// is read by the report and by whatever is later given the bytes to show it.
pub fn count(kind: usize) -> u32 {
    super::ecology_baked::PLACED[kind].count
}

/// Where the kind feeds (metres of its place's map) and how far its ground
/// reaches: offline data, the other half of its home.
pub fn feeding_ground(kind: usize) -> ((i32, i32), i32) {
    let p = &super::ecology_baked::PLACED[kind];
    (p.feed, p.radius)
}

/// Which haunt the creature of row `kind` has.
pub fn haunt_of(kind: usize) -> Haunt {
    placed()[super::world::row_of(kind)].0
}

/// **Where a clinger hangs** while it waits: on the face of the last terrace,
/// above where a fighter walks at its foot. The map's own coordinates, in
/// centimetres so a face can sit between metres (`x`, `z`, how far up the
/// face it holds above the floor), one for each of [`WALL`]'s homes, `None`
/// where that terrace has no face to hold.
///
/// **Why the face and not the roof** (the engine lead asked for the roof, and
/// the roof was looked for): the roof over the Underfall's basin is the lid,
/// 134.7 m up (`Habitat::roof`'s 135), and a clinger hung there drops 134 m
/// and is a speck nobody sees; the only hanging solid near the clingers'
/// homes is a catwalk's underside over the terrace at x -24 to -18, a patch
/// a few metres across. A face is eight metres of cliff (9.0 over a 1.0
/// floor), the creature hangs five up it, and it drops where the fighter
/// walks. Each is a point `Terrain::wall` holds a body to, a tenth of a
/// metre inside the farthest z that does (found by sweeping it along z):
/// `tests/bred_world.rs` keeps them honest.
const PERCH: [Option<(i32, i32, i32)>; 6] = [
    // x -52: held out to z 68.0.
    Some((-52_00, 67_90, 5_00)),
    // x -2: held out to z 69.3.
    Some((-2_00, 69_20, 5_00)),
    // x 50: held out to z 65.0.
    Some((50_00, 64_90, 5_00)),
    // x 70: held out to z 64.3.
    Some((70_00, 64_20, 5_00)),
    // x 24: no terrace there, a ramp.
    None,
    // x -26: held out to z 70.8.
    Some((-26_00, 70_70, 5_00)),
];

/// Where the creature of table row `kind` waits if it hangs: centimetres
/// `(x, z, rise)` and the turn its wall's normal points -- out of the cliff,
/// toward the basin, `+z`. `None` for one that sleeps on the ground.
pub fn perch(kind: usize) -> Option<((i32, i32, i32), i32)> {
    let &(mine, _) = placed().get(kind)?;
    if mine != Haunt::Wall {
        return None;
    }
    // Which of the wall's six homes the ecology put it at.
    let at = WALL.iter().position(|w| *w == home(kind))?;
    // A quarter turn: +z.
    PERCH[at].map(|p| (p, 16384))
}
