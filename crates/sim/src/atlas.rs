//! **The atlas**: many places laid out on one map, and the tiles that let a
//! query touch only what is near it.
//!
//! An [`Arena`] is one table of boxes, walked from end to end by every query.
//! That is why an arena was capped at sixty-four of them, and why the valley
//! was a string of separate rooms joined by teleports. The atlas is the other
//! half: it takes places, each an arena drawn in its own coordinates, puts each
//! at an offset on one map, cuts the doorways where two of them meet, and
//! sorts every box into square **tiles**. A question about a point or a small
//! box reads the few tiles under it and nothing else, so what a frame costs
//! depends on what is near the bodies, not on how big the world is.
//!
//! - **The map is composed once**, the first time it is asked for, and never
//!   changes after. It is not in the snapshot: both machines build the same
//!   one from the same tables, the way both read the same arena tables.
//!   Building it allocates; asking it anything does not.
//! - **Order is kept.** A tile lists its boxes in map order, and a query over
//!   several tiles merges them in map order, each once. Collision resolves one
//!   box at a time, so the order is part of the answer, and this keeps it the
//!   same on every machine and wherever the question is asked from.
//! - **A place keeps its own coordinates.** The simulation runs in the
//!   coordinates of the place the fighters are in (`World::arena`), so a
//!   creature's fight is the fight it was tuned in, floor at zero and all. The
//!   atlas only says where that place sits on the map, which is what turns the
//!   neighbours' boxes into the same coordinates (`arena::Terrain`).
//!
//! The valley's layout is [`crate::valley::layout`]. The design is
//! `docs/design/atlas.md`.

use std::sync::OnceLock;

use crate::arena::{self, Arena, ArenaId, Material, Solid};
use crate::fixed::Fx;
use crate::math::V3;
use crate::valley::land::Land;
use crate::valley::{Gate, Zone};

/// The side of a tile, in whole metres.
///
/// Small enough that a body's own box is one to four of them, large enough
/// that a long cliff is a dozen entries rather than a hundred. A world of a
/// million boxes at the valley's density is a few hundred thousand tiles, and
/// a query still reads four.
pub const TILE_M: i32 = 16;

/// **The widest a map may be**, in metres each way: 16.16 holds about
/// 32 km either side of zero, and a place at one edge of the map has to see
/// the other edge, with room for anything thrown past it.
pub const MAX_SPAN_M: i32 = 16_000;

/// The most tiles one query merges at a time. A box wider than this many
/// tiles is answered by walking every solid in order instead, which is
/// correct and slow -- and only the rare whole-place questions ask one.
pub const MAX_TILES: usize = 64;

/// **A height below every land**: what [`lower_land`] asks from. Under any
/// map's void and any dividing height, and far inside what 16.16 holds.
const LOWER_LAND: Fx = Fx::from_int(-MAX_SPAN_M);

/// **A point to ask about the lower land from**, at (x, z): for the callers
/// that have no height of their own -- planning, tests, map tools, the
/// picture of the lower land. **A frame does not use it**: a frame asks
/// from the height of the thing it is asking about, or it is answered by the
/// wrong land under [`Upper`]. The one thing in a frame that does is a bred
/// creature's home, a row of a table with no height, on the lower land.
pub const fn lower_land(x: Fx, z: Fx) -> V3 {
    V3::new(x, LOWER_LAND, z)
}

/// **A second land, over the first** ([`Plan::upper`]): a green bowl above a
/// roofed pit, on the same map over the same x and z. Every question about
/// the ground is asked from a height, and from `above` or higher, outside
/// the `holes`, this land answers; otherwise the map answers as if this were
/// not here. It has no places of its own and no floor kept by one.
///
/// `above` is meant to lie in solid rock, over everything of the lower land
/// and under every point of this one. **The boxes round a hole's edge must
/// reach down to it**: a body below the upper ground and out of the hole's
/// column is inside the upper land.
#[derive(Clone, Debug, Default)]
pub struct Upper {
    pub land: Land,
    /// **How high the land's own zero is on the map**: added to every height
    /// it answers, its water's too. A land is written near zero (it caps its
    /// hills at 180 m), and put up here.
    pub at: Fx,
    /// The dividing height, on the map.
    pub above: Fx,
    /// What its floor is where it is not water, rock or a path.
    pub floor: Material,
    /// Where it is absent. The rim of a hole is boxes whose tops are level
    /// with the land, standing inside the hole.
    pub holes: Holes,
}

impl Upper {
    /// Its ground's height on the map at (x, z).
    fn height(&self, x: Fx, z: Fx) -> Fx {
        self.land.height(x, z).add(self.at)
    }
}

/// A rectangle of map (x, z) the upper land is absent from: `lo` in it, `hi`
/// not, so that two side by side leave no seam of land between them.
#[derive(Clone, Copy, Debug)]
pub struct Hole {
    pub lo: (Fx, Fx),
    pub hi: (Fx, Fx),
}

impl Hole {
    fn holds(&self, x: Fx, z: Fx) -> bool {
        x.raw() >= self.lo.0.raw()
            && x.raw() < self.hi.0.raw()
            && z.raw() >= self.lo.1.raw()
            && z.raw() < self.hi.1.raw()
    }
}

/// How many rectangles share a box round them ([`Holes`]).
const TOGETHER: usize = 8;

/// The upper land's holes. A round hole is a hundred strips, so neighbours in
/// the list share a box, and one box round them all turns most points away.
#[derive(Clone, Debug, Default)]
pub struct Holes {
    rects: Vec<Hole>,
    /// Round each [`TOGETHER`] of them, and round every one.
    groups: Vec<Hole>,
    round: Option<Hole>,
}

impl Holes {
    pub fn new(rects: Vec<Hole>) -> Holes {
        let about = |some: &[Hole]| {
            some.iter().copied().reduce(|a, b| Hole {
                lo: (a.lo.0.min(b.lo.0), a.lo.1.min(b.lo.1)),
                hi: (a.hi.0.max(b.hi.0), a.hi.1.max(b.hi.1)),
            })
        };
        Holes {
            groups: rects.chunks(TOGETHER).filter_map(about).collect(),
            round: about(&rects),
            rects,
        }
    }

    /// Is the map point (x, z) in one of them?
    pub fn holds(&self, x: Fx, z: Fx) -> bool {
        self.round.is_some_and(|r| r.holds(x, z))
            && self
                .groups
                .iter()
                .zip(self.rects.chunks(TOGETHER))
                .any(|(g, some)| g.holds(x, z) && some.iter().any(|h| h.holds(x, z)))
    }
}

/// A place, put down on the map.
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    pub arena: ArenaId,
    /// Where its own origin is on the map.
    pub at: V3,
    /// Its footprint on the map (x, z): its bounds, and every box it has,
    /// whichever is larger. A point in it is in this place.
    pub lo: (Fx, Fx),
    pub hi: (Fx, Fx),
    /// Its boxes are `solids[first..end]` of the map, in its own order (with
    /// any cut into pieces where a doorway goes through it).
    pub first: u32,
    pub end: u32,
    /// It keeps its own floor over its footprint ([`PlanPlace::pad`]).
    pub pad: bool,
    /// **Only between these heights** on the map, if it says ([`PlanPlace::band`]).
    pub band: Option<(Fx, Fx)>,
}

impl Placed {
    pub fn get(&self) -> &'static Arena {
        self.arena.get()
    }

    /// Is the map point (x, z) in its footprint? Edges count.
    pub fn holds(&self, x: Fx, z: Fx) -> bool {
        x.raw() >= self.lo.0.raw()
            && x.raw() <= self.hi.0.raw()
            && z.raw() >= self.lo.1.raw()
            && z.raw() <= self.hi.1.raw()
    }

    /// Is the map point (x, z) within `margin` of its footprint -- in it, or
    /// that far past any edge? Edges count.
    pub fn holds_within(&self, x: Fx, z: Fx, margin: Fx) -> bool {
        x.raw() >= self.lo.0.sub(margin).raw()
            && x.raw() <= self.hi.0.add(margin).raw()
            && z.raw() >= self.lo.1.sub(margin).raw()
            && z.raw() <= self.hi.1.add(margin).raw()
    }

    /// Is the map point in it, height and all: in its footprint, and within
    /// its band if it has one.
    pub fn holds_feet(&self, feet: V3) -> bool {
        self.holds(feet.x, feet.z) && self.in_band(feet.y)
    }

    /// Is a map height within its band? Always, for a place with none.
    pub fn in_band(&self, y: Fx) -> bool {
        self.band
            .is_none_or(|(lo, hi)| y.raw() >= lo.raw() && y.raw() <= hi.raw())
    }

    /// A point in its own coordinates, on the map.
    pub fn to_map(&self, p: V3) -> V3 {
        p.add(self.at)
    }

    /// A map point, in its own coordinates.
    pub fn from_map(&self, p: V3) -> V3 {
        p.sub(self.at)
    }
}

/// Where a box of the map came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Source {
    /// The place, by its index in [`Atlas::places`], or [`EXTRA`].
    pub place: u16,
    /// Its index in that place's own table.
    pub index: u16,
}

/// A box the layout adds that belongs to no place: a bridge, a yard's wall.
pub const EXTRA: u16 = u16::MAX;

/// **A doorway**: where two places meet, cut through whatever stood there.
#[derive(Clone, Copy, Debug)]
pub struct Door {
    /// The box that was cut, on the map. A body walks through it.
    pub cut: Zone,
    /// The two sides: a place and the seam of it that leads through.
    pub a: (ArenaId, u8),
    pub b: (ArenaId, u8),
    /// What lets you through. A waystone's door is shut, by a box the shape
    /// of the doorway, while the stone is dark and you are on its near side.
    pub gate: Gate,
    /// The near side of a gated door: the one it is shut from.
    pub near: ArenaId,
}

/// **What a map is composed from**: every place and where it goes, every
/// doorway, and the boxes that belong to no place. Worked out from a layout
/// of joints by [`crate::valley::layout::plan`]; anything else can write one
/// directly.
#[derive(Clone, Debug, Default)]
pub struct Plan {
    /// Each place, where its origin goes on the map, and how much ground it
    /// has round its own footprint. The order is the order their boxes are
    /// resolved in, and where footprints overlap the earlier place's floor is
    /// the floor.
    pub places: Vec<PlanPlace>,
    pub doors: Vec<DoorPlan>,
    /// Boxes cut out of everything they meet: a room's wall where its path
    /// arrives.
    pub carves: Vec<Solid>,
    /// The land between the places that keep their own floors
    /// ([`crate::valley::land`]), if the map has any: without it, the floor
    /// anywhere is the place's own, and the void where no place is.
    pub land: Option<Land>,
    /// A second land over the first ([`Upper`]), if the map has one.
    pub upper: Option<Upper>,
    /// Boxes in no place, on the map: cliffs round a room, a door's sill.
    pub extras: Vec<Solid>,
    /// **Extras not drawn as boxes**, by their indices in [`Plan::extras`]:
    /// a grown tree's wood, which the renderer draws as the tree it is
    /// (`Plan::trees`) from the skeleton the boxes were made from.
    pub hidden: Vec<std::ops::Range<usize>>,
    /// **Extras the camera passes through whatever their size**: the grown
    /// trees' wood, which the renderer cuts away round the line to the
    /// fighter. Not the same as [`Plan::hidden`]: a sculpted cliff is not
    /// drawn as boxes either, and nothing cuts a hole in it.
    pub cut_away: Vec<std::ops::Range<usize>>,
    /// **The grown trees** (`crate::valley::trees`), for the renderer.
    pub trees: Vec<crate::valley::trees::Tree>,
    /// **The boxes that move** (`crate::drift`), in map coordinates.
    pub drifts: Vec<crate::drift::Drift>,
    /// **Updrafts on the map** (`crate::valley::Vent`), in map coordinates:
    /// ones made where a grown thing stands, not a place's table.
    pub vents: Vec<crate::valley::Vent>,
    /// **Stone arches** (`crate::valley::dragon::arches`): the Sleeper's
    /// horns, each a curve of points on the map and the stone's radius at
    /// each, for the renderer. Their rock is in [`Plan::extras`], hidden.
    pub arches: Vec<Vec<(V3, Fx)>>,
    /// The floor where no place is: far enough under every place that
    /// anything there has fallen out of the world.
    pub void: Fx,
}

/// One place of a [`Plan`].
#[derive(Clone, Copy, Debug)]
pub struct PlanPlace {
    pub arena: ArenaId,
    /// Where its origin goes on the map.
    pub at: V3,
    /// Level ground round its footprint.
    pub apron: Fx,
    /// It keeps its own floor -- the town, the Ring, a room -- where the land
    /// would otherwise be. A place that does not (a reach) is the land.
    pub pad: bool,
    /// **A place stacked over another** (2026-10-15): it is only where it is
    /// between these heights on the map -- the roost on the Needle's dome,
    /// over the plaza the Needle stands on. [`Atlas::place_at`], which asks
    /// in the floor plane, never finds it; [`Atlas::place_for`] does.
    pub band: Option<(Fx, Fx)>,
}

/// One doorway of a [`Plan`].
#[derive(Clone, Copy, Debug)]
pub struct DoorPlan {
    pub a: (ArenaId, u8),
    pub b: (ArenaId, u8),
    /// The doorway, on the map: where it is, for the sky's blend and for
    /// which seam the world came in by, and the wall a dark waystone shuts
    /// it with. Nothing is cut by it: [`Plan::carves`] is what cuts.
    pub cut: Solid,
}

/// **The map**: every place, every box, every doorway, and the tiles.
#[derive(Debug)]
pub struct Atlas {
    pub places: Vec<Placed>,
    /// Every box on the map, in map coordinates and map order: each place's
    /// in turn, then the extras.
    pub solids: Vec<Solid>,
    /// Where each box came from, index for index.
    pub sources: Vec<Source>,
    pub doors: Vec<Door>,
    /// The floor where no place is.
    pub void: Fx,
    /// The land between the pads, if there is any.
    pub land: Option<Land>,
    /// The land over that one, if there is any ([`Upper`]).
    pub upper: Option<Upper>,
    /// Everything on the map lies inside this (x, z).
    pub lo: (Fx, Fx),
    pub hi: (Fx, Fx),
    /// **Not drawn as a box**, box for box: a grown tree's wood, a sculpted
    /// cliff ([`Plan::hidden`]).
    pub hidden: Vec<bool>,
    /// **The camera passes through it**, box for box ([`Plan::cut_away`]).
    pub cut_away: Vec<bool>,
    /// The grown trees, drawn from their skeletons.
    pub trees: Vec<crate::valley::trees::Tree>,
    /// **The boxes that move** (`crate::drift`), in map coordinates: not in
    /// the tiles, because they do not stay in one; the world raises the ones
    /// near a fighter each frame.
    pub drifts: Vec<crate::drift::Drift>,
    /// **Updrafts on the map** (`crate::valley::Vent`), in map coordinates,
    /// over and above every place's own table.
    pub vents: Vec<crate::valley::Vent>,
    /// **Stone arches** on the map ([`Plan::arches`]).
    pub arches: Vec<Vec<(V3, Fx)>>,
    grid: Grid,
}

/// The tiles: for each, the boxes that touch it and the places whose
/// footprint does, both ascending.
#[derive(Debug)]
struct Grid {
    /// The tile coordinate of the first column and row.
    x0: i32,
    z0: i32,
    w: i32,
    h: i32,
    starts: Vec<u32>,
    entries: Vec<u32>,
    /// **Each entry's box** (min x, max x, min z, max z, min y, max y, raw), run for run
    /// beside `entries`: what [`Atlas::near`] turns a tile's boxes away on
    /// without reading the box -- a tile under a great tree holds hundreds
    /// of them, and a body's query overlaps a handful. Dense on purpose: a
    /// query walks a tile's run of these, not the scattered boxes.
    reach: Vec<[i32; 6]>,
    /// Whether each entry's box holds the camera off
    /// ([`Atlas::holds_the_camera`]), run for run beside `entries`: a tile
    /// under a great tree is nearly all wood the camera passes through, and
    /// a query for the boxes that hold it should not read it.
    held: Vec<bool>,
    place_starts: Vec<u32>,
    place_entries: Vec<u16>,
}

/// The tile a map coordinate is in, along one axis.
fn tile_of(v: Fx) -> i32 {
    // Floor division of the raw value by the tile's raw size: a point on a
    // tile's lower edge is in that tile, whichever side of zero it is.
    let size = TILE_M as i64 * Fx::ONE.raw() as i64;
    (v.raw() as i64).div_euclid(size) as i32
}

impl Grid {
    /// The tiles under a box, clamped to the grid; `None` if it misses the
    /// grid entirely.
    fn span(&self, lo: (Fx, Fx), hi: (Fx, Fx)) -> Option<(i32, i32, i32, i32)> {
        let (ax, az) = (tile_of(lo.0) - self.x0, tile_of(lo.1) - self.z0);
        let (bx, bz) = (tile_of(hi.0) - self.x0, tile_of(hi.1) - self.z0);
        if bx < 0 || bz < 0 || ax >= self.w || az >= self.h {
            return None;
        }
        Some((ax.max(0), az.max(0), bx.min(self.w - 1), bz.min(self.h - 1)))
    }

    fn index(&self, tx: i32, tz: i32) -> usize {
        (tz * self.w + tx) as usize
    }

    fn solids(&self, t: usize) -> &[u32] {
        &self.entries[self.starts[t] as usize..self.starts[t + 1] as usize]
    }

    fn places(&self, t: usize) -> &[u16] {
        &self.place_entries[self.place_starts[t] as usize..self.place_starts[t + 1] as usize]
    }
}

/// **An arena's footprint** in its own coordinates (x, z): its bounds, and
/// every box it has, whichever reaches further.
pub fn footprint(arena: &Arena) -> ((Fx, Fx), (Fx, Fx)) {
    let b = arena.bounds;
    let (mut lo, mut hi) = ((b.lo_x, b.lo_z), (b.hi_x, b.hi_z));
    for s in arena.solids {
        lo = (lo.0.min(s.min.x), lo.1.min(s.min.z));
        hi = (hi.0.max(s.max.x), hi.1.max(s.max.z));
    }
    (lo, hi)
}

/// A box minus another: the pieces of `s` outside `cut`, in a fixed order.
/// `s` itself if they do not overlap.
fn carve(s: &Solid, cut: &Solid, out: &mut Vec<Solid>) {
    let overlaps = s.min.x.raw() < cut.max.x.raw()
        && s.max.x.raw() > cut.min.x.raw()
        && s.min.y.raw() < cut.max.y.raw()
        && s.max.y.raw() > cut.min.y.raw()
        && s.min.z.raw() < cut.max.z.raw()
        && s.max.z.raw() > cut.min.z.raw();
    // Only a box is cut: a round or turned solid is never in a doorway.
    if !overlaps || s.shape != crate::arena::Shape::Box {
        out.push(*s);
        return;
    }
    let piece = |min: V3, max: V3| Solid {
        min,
        max,
        material: s.material,
        shape: crate::arena::Shape::Box,
    };
    let (x0, x1) = (s.min.x.max(cut.min.x), s.max.x.min(cut.max.x));
    let (z0, z1) = (s.min.z.max(cut.min.z), s.max.z.min(cut.max.z));
    // Either side in x, the whole box's height and depth.
    if s.min.x.raw() < cut.min.x.raw() {
        out.push(piece(s.min, V3::new(cut.min.x, s.max.y, s.max.z)));
    }
    if s.max.x.raw() > cut.max.x.raw() {
        out.push(piece(V3::new(cut.max.x, s.min.y, s.min.z), s.max));
    }
    // Either side in z, within the cut's x.
    if s.min.z.raw() < cut.min.z.raw() {
        out.push(piece(
            V3::new(x0, s.min.y, s.min.z),
            V3::new(x1, s.max.y, cut.min.z),
        ));
    }
    if s.max.z.raw() > cut.max.z.raw() {
        out.push(piece(
            V3::new(x0, s.min.y, cut.max.z),
            V3::new(x1, s.max.y, s.max.z),
        ));
    }
    // Under and over, within the cut's x and z: a floor stays a floor, and a
    // lintel stays a lintel.
    if s.min.y.raw() < cut.min.y.raw() {
        out.push(piece(V3::new(x0, s.min.y, z0), V3::new(x1, cut.min.y, z1)));
    }
    if s.max.y.raw() > cut.max.y.raw() {
        out.push(piece(V3::new(x0, cut.max.y, z0), V3::new(x1, s.max.y, z1)));
    }
}

impl Atlas {
    /// **Compose a layout**: put each place down, cut the doorways, and sort
    /// every box into its tiles.
    pub fn compose(plan: &Plan) -> Atlas {
        let cuts: Vec<Solid> = plan.carves.clone();
        let cut_all = |s: Solid| {
            let mut pieces = vec![s];
            for cut in &cuts {
                let mut next = Vec::with_capacity(pieces.len() + 2);
                for p in &pieces {
                    carve(p, cut, &mut next);
                }
                pieces = next;
            }
            pieces
        };

        let mut places = Vec::with_capacity(plan.places.len());
        let mut solids = Vec::new();
        let mut sources = Vec::new();
        for (k, pp) in plan.places.iter().enumerate() {
            let (id, at, apron) = (pp.arena, pp.at, pp.apron);
            let arena = id.get();
            let (lo, hi) = footprint(arena);
            let (lo, hi) = (
                (lo.0.sub(apron), lo.1.sub(apron)),
                (hi.0.add(apron), hi.1.add(apron)),
            );
            let first = solids.len() as u32;
            for (i, s) in arena.solids.iter().enumerate() {
                let moved = Solid {
                    min: s.min.add(at),
                    max: s.max.add(at),
                    material: s.material,
                    shape: s.shape,
                };
                for piece in cut_all(moved) {
                    solids.push(piece);
                    sources.push(Source {
                        place: k as u16,
                        index: i as u16,
                    });
                }
            }
            places.push(Placed {
                arena: id,
                at,
                lo: (lo.0.add(at.x), lo.1.add(at.z)),
                hi: (hi.0.add(at.x), hi.1.add(at.z)),
                first,
                end: solids.len() as u32,
                pad: pp.pad,
                band: pp.band,
            });
        }
        let mut hidden = vec![false; solids.len()];
        let mut cut_away = hidden.clone();
        for (i, s) in plan.extras.iter().enumerate() {
            let unseen = plan.hidden.iter().any(|r| r.contains(&i));
            let cut = plan.cut_away.iter().any(|r| r.contains(&i));
            for piece in cut_all(*s) {
                solids.push(piece);
                hidden.push(unseen);
                cut_away.push(cut);
                sources.push(Source {
                    place: EXTRA,
                    index: (i as u32).min(u16::MAX as u32 - 1) as u16,
                });
            }
        }

        let doors = plan
            .doors
            .iter()
            .map(|d| {
                let seam_gate = |(id, k): (ArenaId, u8)| {
                    crate::valley::place(id)
                        .and_then(|p| p.seam(k))
                        .map_or(Gate::Open, |s| s.gate)
                };
                let (gate, near) = match (seam_gate(d.a), seam_gate(d.b)) {
                    (g @ Gate::Waystone { .. }, _) => (g, d.a.0),
                    (_, g @ Gate::Waystone { .. }) => (g, d.b.0),
                    _ => (Gate::Open, d.a.0),
                };
                Door {
                    cut: Zone {
                        min: d.cut.min,
                        max: d.cut.max,
                    },
                    a: d.a,
                    b: d.b,
                    gate,
                    near,
                }
            })
            .collect();

        // The extent of everything: every footprint and every box.
        let mut lo = (Fx::from_raw(i32::MAX), Fx::from_raw(i32::MAX));
        let mut hi = (Fx::from_raw(i32::MIN), Fx::from_raw(i32::MIN));
        let mut grow = |a: (Fx, Fx), b: (Fx, Fx)| {
            lo = (lo.0.min(a.0), lo.1.min(a.1));
            hi = (hi.0.max(b.0), hi.1.max(b.1));
        };
        for p in &places {
            grow(p.lo, p.hi);
        }
        for s in &solids {
            grow((s.min.x, s.min.z), (s.max.x, s.max.z));
        }
        if places.is_empty() && solids.is_empty() {
            lo = (Fx::ZERO, Fx::ZERO);
            hi = (Fx::ZERO, Fx::ZERO);
        }
        // **The map has to fit the numbers.** Positions are 16.16, about
        // 32 km either side of zero, and the world runs in the coordinates of
        // one place with the rest of the map around it -- so everything on
        // the map has to be within that of every place, which is the map no
        // wider than [`MAX_SPAN_M`] each way. Past it a sum would saturate in
        // the middle of a frame and a wall would be somewhere else; that is
        // a map to build differently (`docs/design/atlas.md`), and finding it
        // out here, as the map is built, is better than finding it there.
        let wide = |a: Fx, b: Fx| (b.raw() as i64 - a.raw() as i64) > MAX_SPAN_M as i64 * 65536;
        assert!(
            !wide(lo.0, hi.0) && !wide(lo.1, hi.1),
            "the map is wider than {MAX_SPAN_M} m: 16.16 cannot hold one place's view of the rest"
        );

        let (x0, z0) = (tile_of(lo.0), tile_of(lo.1));
        let (w, h) = (tile_of(hi.0) - x0 + 1, tile_of(hi.1) - z0 + 1);
        let tiles = (w * h) as usize;
        let span = |a: (Fx, Fx), b: (Fx, Fx)| {
            (
                tile_of(a.0) - x0,
                tile_of(a.1) - z0,
                tile_of(b.0) - x0,
                tile_of(b.1) - z0,
            )
        };
        // Two passes each: count, then fill, so every tile's list is one run
        // of one array and ascending by construction.
        let mut counts = vec![0u32; tiles];
        let mut place_counts = vec![0u32; tiles];
        let each = |(ax, az, bx, bz): (i32, i32, i32, i32), f: &mut dyn FnMut(usize)| {
            for tz in az..=bz {
                for tx in ax..=bx {
                    f((tz * w + tx) as usize);
                }
            }
        };
        for s in &solids {
            each(span((s.min.x, s.min.z), (s.max.x, s.max.z)), &mut |t| {
                counts[t] += 1
            });
        }
        for p in &places {
            each(span(p.lo, p.hi), &mut |t| place_counts[t] += 1);
        }
        let prefix = |counts: &[u32]| {
            let mut starts = Vec::with_capacity(counts.len() + 1);
            let mut sum = 0;
            starts.push(0);
            for c in counts {
                sum += c;
                starts.push(sum);
            }
            starts
        };
        let starts = prefix(&counts);
        let place_starts = prefix(&place_counts);
        let mut entries = vec![0u32; *starts.last().unwrap_or(&0) as usize];
        let mut reach = vec![[0i32; 6]; entries.len()];
        let mut place_entries = vec![0u16; *place_starts.last().unwrap_or(&0) as usize];
        let mut fill = starts.clone();
        for (i, s) in solids.iter().enumerate() {
            each(span((s.min.x, s.min.z), (s.max.x, s.max.z)), &mut |t| {
                entries[fill[t] as usize] = i as u32;
                reach[fill[t] as usize] = [
                    s.min.x.raw(),
                    s.max.x.raw(),
                    s.min.z.raw(),
                    s.max.z.raw(),
                    s.min.y.raw(),
                    s.max.y.raw(),
                ];
                fill[t] += 1;
            });
        }
        let mut fill = place_starts.clone();
        for (k, p) in places.iter().enumerate() {
            each(span(p.lo, p.hi), &mut |t| {
                place_entries[fill[t] as usize] = k as u16;
                fill[t] += 1;
            });
        }

        let mut atlas = Atlas {
            places,
            solids,
            sources,
            doors,
            void: plan.void,
            land: plan.land.clone(),
            upper: plan.upper.clone(),
            lo,
            hi,
            hidden,
            cut_away,
            trees: plan.trees.clone(),
            drifts: plan.drifts.clone(),
            vents: plan.vents.clone(),
            arches: plan.arches.clone(),
            grid: Grid {
                x0,
                z0,
                w,
                h,
                starts,
                entries,
                reach,
                held: Vec::new(),
                place_starts,
                place_entries,
            },
        };
        atlas.grid.held = atlas
            .grid
            .entries
            .iter()
            .map(|&i| atlas.holds_the_camera(i as usize))
            .collect();
        atlas
    }

    /// The place an arena is on this map, by its index, if it is on it.
    pub fn index_of(&self, id: ArenaId) -> Option<usize> {
        self.places.iter().position(|p| p.arena == id)
    }

    /// The place an arena is on this map, if it is on it.
    pub fn placed(&self, id: ArenaId) -> Option<&Placed> {
        self.places.iter().find(|p| p.arena == id)
    }

    /// **The place a map point is in**: the first, in layout order, whose
    /// footprint holds it.
    pub fn place_at(&self, x: Fx, z: Fx) -> Option<&Placed> {
        let (tx, tz) = (tile_of(x) - self.grid.x0, tile_of(z) - self.grid.z0);
        if tx < 0 || tz < 0 || tx >= self.grid.w || tz >= self.grid.h {
            return None;
        }
        self.grid
            .places(self.grid.index(tx, tz))
            .iter()
            .map(|&k| &self.places[k as usize])
            .find(|p| p.band.is_none() && p.holds(x, z))
    }

    /// **The place a body's feet are in**, height and all: a place stacked
    /// over another ([`PlanPlace::band`]) where the feet are in its band,
    /// and otherwise [`Atlas::place_at`]. What decides the frame the world
    /// runs in (`valley::open`).
    pub fn place_for(&self, feet: V3) -> Option<&Placed> {
        let (tx, tz) = (
            tile_of(feet.x) - self.grid.x0,
            tile_of(feet.z) - self.grid.z0,
        );
        if tx < 0 || tz < 0 || tx >= self.grid.w || tz >= self.grid.h {
            return None;
        }
        self.grid
            .places(self.grid.index(tx, tz))
            .iter()
            .map(|&k| &self.places[k as usize])
            .find(|p| p.band.is_some() && p.holds_feet(feet))
            .or_else(|| self.place_at(feet.x, feet.z))
    }

    /// The upper land, if it is what answers a question asked from the map
    /// point `at` ([`Upper`]).
    fn upper_at(&self, at: V3) -> Option<&Upper> {
        self.upper
            .as_ref()
            .filter(|u| at.y.raw() >= u.above.raw() && !u.holes.holds(at.x, at.z))
    }

    /// Does the upper land answer a question asked from `at`?
    pub fn on_upper(&self, at: V3) -> bool {
        self.upper_at(at).is_some()
    }

    /// Is the upper land absent over the map point (x, z)? Never, on a map
    /// without one.
    pub fn in_hole(&self, x: Fx, z: Fx) -> bool {
        self.upper.as_ref().is_some_and(|u| u.holes.holds(x, z))
    }

    /// **The floor's height at a map point**, asked from `at`'s height: the
    /// upper land's, where it answers ([`Upper`]); else the relief of the
    /// place the point is in, raised to where that place sits, and the void
    /// anywhere else.
    pub fn relief_at(&self, at: V3) -> Fx {
        let (x, z) = (at.x, at.z);
        if let Some(u) = self.upper_at(at) {
            return u.height(x, z);
        }
        if let Some(land) = &self.land {
            return match self.pad_at(at) {
                Some(p) => p.get().relief_at(x.sub(p.at.x), z.sub(p.at.z)).add(p.at.y),
                None => land.height(x, z),
            };
        }
        match self.place_at(x, z) {
            Some(p) => p.get().relief_at(x.sub(p.at.x), z.sub(p.at.z)).add(p.at.y),
            None => self.void,
        }
    }

    /// **The floor at (x, z) as a slope from `from` sees it**: of the same
    /// land as the floor under `from`, and on the upper land a point in a
    /// hole counts as level with `from`'s own. The rim of a hole is not a
    /// cliff: the land stops there and the boxes take over.
    pub fn relief_beside(&self, from: V3, x: Fx, z: Fx) -> Fx {
        match self.upper_at(from) {
            Some(u) if u.holes.holds(x, z) => u.height(from.x, from.z),
            Some(u) => u.height(x, z),
            // The lower land's even where (x, z) is out of the hole `from` is
            // in, above the dividing height.
            None => self.relief_at(lower_land(x, z)),
        }
    }

    /// The place with its own floor that a map point is on, if any: the
    /// town, the Ring, a room. Elsewhere on a map with land, the land is the
    /// floor. None where the upper land answers.
    pub fn pad_at(&self, at: V3) -> Option<&Placed> {
        if self.on_upper(at) {
            return None;
        }
        self.place_at(at.x, at.z).filter(|p| p.pad)
    }

    /// Is the floor one plane at this map point -- no hills, no ramps? The
    /// void counts as flat.
    pub fn is_flat_at(&self, at: V3) -> bool {
        if self.on_upper(at) || (self.land.is_some() && self.pad_at(at).is_none()) {
            return false;
        }
        self.place_at(at.x, at.z)
            .is_none_or(|p| arena::relief::is_flat(p.arena))
    }

    /// The land that answers a question asked from `at`, if land does: the
    /// upper where it is, and elsewhere the map's own, off the pads.
    fn land_under(&self, at: V3) -> Option<&Land> {
        match self.upper_at(at) {
            Some(u) => Some(&u.land),
            None => self.land.as_ref(),
        }
    }

    /// **How deep the water is over the ground at a map point**: the land's
    /// surface minus its height, or `None` where it is dry (and in a place
    /// with its own floor -- a room, the town -- which holds none). The one
    /// answer to *how deep is it here*, for a body (`crate::water`), a
    /// creature's roam and the rig's reach alike; `floor_at` says only that
    /// it is water. **Nothing is in water too steep to swim**
    /// (`water::too_steep`): there this is `None`.
    pub fn water_depth_at(&self, at: V3) -> Option<Fx> {
        let land = self.land_under(at)?;
        if !land.may_be_wet(at.x, at.z) || self.pad_at(at).is_some() {
            return None;
        }
        let sample = land.sample(at.x, at.z);
        sample
            .water
            .filter(|_| !crate::water::too_steep(sample.pitch))
            .map(|surface| surface.sub(sample.height))
    }

    /// **The water's surface over a map point**, or `None` where it is dry:
    /// what is there to be drawn and heard, however steep. Asked at the point
    /// snapped to a quarter metre of the map, so that a line marched from
    /// nearly the same place asks the same points and the land answers from
    /// what it remembers.
    pub fn water_surface_at(&self, at: V3) -> Option<Fx> {
        self.surface_over(at).map(|(surface, _)| surface)
    }

    /// [`Atlas::water_surface_at`], of water a thing can be in: what a shot's
    /// path asks of every metre of itself (`crate::water`).
    pub fn swim_surface_at(&self, at: V3) -> Option<Fx> {
        self.surface_over(at)
            .filter(|&(_, pitch)| !crate::water::too_steep(pitch))
            .map(|(surface, _)| surface)
    }

    /// The water's surface over a map point and its slope there.
    fn surface_over(&self, at: V3) -> Option<(Fx, Fx)> {
        let land = self.land_under(at)?;
        let snap = |v: Fx| Fx::from_raw(v.raw() & !0x3FFF);
        let (x, z) = (snap(at.x), snap(at.z));
        if !land.may_be_wet(x, z) || self.pad_at(V3::new(x, at.y, z)).is_some() {
            return None;
        }
        let up = self.upper_at(at).map_or(Fx::ZERO, |u| u.at);
        let sample = land.sample(x, z);
        sample.water.map(|surface| (surface.add(up), sample.pitch))
    }

    /// What the floor is made of at a map point, ignoring every box.
    pub fn floor_at(&self, at: V3) -> Material {
        let (x, z) = (at.x, at.z);
        let upper = self.upper_at(at);
        if let Some(land) = self.land_under(at) {
            if self.pad_at(at).is_none() {
                // The land's own: under water, water; too steep to stand
                // on, bare rock; down the middle of a way, the trodden path;
                // otherwise whatever the place says its ground is.
                let sample = land.sample(x, z);
                if sample.water.is_some() {
                    return Material::Water;
                }
                if land.steepness(x, z).raw() > crate::tuning::terrain_steepest().raw() {
                    return Material::Rock;
                }
                if sample.path.raw() < crate::valley::land::PATH_HALF.raw() {
                    return Material::Ground;
                }
            }
        }
        if let Some(u) = upper {
            return u.floor;
        }
        match self.place_at(x, z) {
            Some(p) => p.get().floor_at(x.sub(p.at.x), z.sub(p.at.z)),
            // Only the training yard has its own footprint on the camp map.
            None if matches!(self.places.as_slice(), [p] if crate::harrow::is(p.arena)) => {
                crate::harrow::land::surface(at)
            }
            None => Material::Rock,
        }
    }

    /// **The boxes near a map box**, by index, ascending, each once: every
    /// box in a tile the query box touches. A superset of the boxes that
    /// overlap it, never a subset.
    pub fn near(&self, lo: (Fx, Fx), hi: (Fx, Fx)) -> Near<'_> {
        self.near_between(lo, hi, (Fx::from_raw(i32::MIN), Fx::from_raw(i32::MAX)))
    }

    /// [`Atlas::near`], and only boxes that overlap the heights `y` (low,
    /// high) too: what a line high over a tree's foot asks, so it is not
    /// handed the trunk's whole stack.
    pub fn near_between(&self, lo: (Fx, Fx), hi: (Fx, Fx), y: (Fx, Fx)) -> Near<'_> {
        let mut near = Near {
            atlas: self,
            cursors: [(0, 0); MAX_TILES],
            n: 0,
            last: None,
            all: None,
            lo: (lo.0.raw(), lo.1.raw()),
            hi: (hi.0.raw(), hi.1.raw()),
            y: (y.0.raw(), y.1.raw()),
            held: false,
        };
        let Some((ax, az, bx, bz)) = self.grid.span(lo, hi) else {
            return near;
        };
        let count = ((bx - ax + 1) * (bz - az + 1)) as usize;
        if count > MAX_TILES {
            near.all = Some(0);
            return near;
        }
        for tz in az..=bz {
            for tx in ax..=bx {
                let t = self.grid.index(tx, tz);
                let (s, e) = (self.grid.starts[t], self.grid.starts[t + 1]);
                if s < e {
                    near.cursors[near.n as usize] = (s, e);
                    near.n += 1;
                    near.pass_over(near.n as usize - 1);
                }
            }
        }
        near
    }

    /// The most boxes any one tile holds: what a query near a body costs at
    /// worst, per tile. `tests/atlas.rs` holds it under a budget.
    pub fn busiest_tile(&self) -> usize {
        (0..(self.grid.w * self.grid.h) as usize)
            .map(|t| self.grid.solids(t).len())
            .max()
            .unwrap_or(0)
    }

    /// How many tiles there are, and how many entries they hold between them.
    pub fn tile_count(&self) -> (usize, usize) {
        (
            (self.grid.w * self.grid.h) as usize,
            self.grid.entries.len(),
        )
    }

    /// The tile (column, row) a map point is in: what the renderer keys what
    /// it has loaded by.
    pub fn tile_at(&self, x: Fx, z: Fx) -> (i32, i32) {
        (tile_of(x), tile_of(z))
    }

    /// The boxes of one tile, by its (column, row): the renderer's unit of
    /// loading. Empty off the grid.
    pub fn tile(&self, tx: i32, tz: i32) -> &[u32] {
        let (x, z) = (tx - self.grid.x0, tz - self.grid.z0);
        if x < 0 || z < 0 || x >= self.grid.w || z >= self.grid.h {
            return &[];
        }
        self.grid.solids(self.grid.index(x, z))
    }

    /// Is box `i` *homed* in tile (tx, tz) -- the tile its lower corner is
    /// in? A box spanning many tiles is drawn once, by its home.
    pub fn homed(&self, i: u32, tx: i32, tz: i32) -> bool {
        let s = &self.solids[i as usize];
        tile_of(s.min.x) == tx && tile_of(s.min.z) == tz
    }
}

/// The boxes near a query, in map order: a merge of the tiles' lists.
pub struct Near<'a> {
    atlas: &'a Atlas,
    cursors: [(u32, u32); MAX_TILES],
    n: u8,
    last: Option<u32>,
    /// Too many tiles: every box in order, from here.
    all: Option<u32>,
    /// The query box (x, z, raw): a box outside it, or outside `y`, is never
    /// yielded.
    lo: (i32, i32),
    hi: (i32, i32),
    /// The heights it is within (raw): everything, unless asked.
    y: (i32, i32),
    /// Only the boxes that hold the camera off.
    held: bool,
}

impl Near<'_> {
    /// **Only the boxes that hold the camera off**
    /// ([`Atlas::holds_the_camera`]): what [`Terrain::seen_around`] reads,
    /// turned away here rather than after each is read.
    ///
    /// [`Terrain::seen_around`]: crate::arena::Terrain::seen_around
    pub fn held(mut self) -> Self {
        self.held = true;
        for k in 0..self.n as usize {
            self.pass_over(k);
        }
        self
    }

    /// Move cursor `k` on to the next box that overlaps the query box
    /// (touching counts), leaving it where it is if it is on one.
    fn pass_over(&mut self, k: usize) {
        let (mut pos, end) = self.cursors[k];
        let reach = &self.atlas.grid.reach;
        while pos < end {
            let r = &reach[pos as usize];
            if r[1] >= self.lo.0
                && r[0] <= self.hi.0
                && r[3] >= self.lo.1
                && r[2] <= self.hi.1
                && r[5] >= self.y.0
                && r[4] <= self.y.1
                && (!self.held || self.atlas.grid.held[pos as usize])
            {
                break;
            }
            pos += 1;
        }
        self.cursors[k].0 = pos;
    }
}

impl Iterator for Near<'_> {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if let Some(i) = self.all {
            if (i as usize) < self.atlas.solids.len() {
                self.all = Some(i + 1);
                return Some(i);
            }
            return None;
        }
        loop {
            let mut best: Option<(usize, u32)> = None;
            for k in 0..self.n as usize {
                let (pos, end) = self.cursors[k];
                if pos < end {
                    let v = self.atlas.grid.entries[pos as usize];
                    if best.is_none_or(|(_, b)| v < b) {
                        best = Some((k, v));
                    }
                }
            }
            let (k, v) = best?;
            self.cursors[k].0 += 1;
            self.pass_over(k);
            if self.last != Some(v) {
                self.last = Some(v);
                return Some(v);
            }
        }
    }
}

/// **The valley, as one map**: composed from [`crate::valley::layout`] the
/// first time anything asks, and the same map for the life of the program.
pub fn valley() -> &'static Atlas {
    static VALLEY: OnceLock<Atlas> = OnceLock::new();
    crate::lazy::table(&VALLEY, || Atlas::compose(&crate::valley::layout::plan()))
}

/// **The Underfall, as one map**: composed from [`crate::underfall::plan`]
/// the first time anything asks. A second atlas, beside the valley's and
/// touching nothing of it.
pub fn underfall() -> &'static Atlas {
    static UNDERFALL: OnceLock<Atlas> = OnceLock::new();
    crate::lazy::table(&UNDERFALL, || Atlas::compose(&crate::underfall::plan()))
}

/// **The hunters' camp, as one map** (`crate::harrow`): the training yard
/// and the small valley round it.
pub fn harrow() -> &'static Atlas {
    static HARROW: OnceLock<Atlas> = OnceLock::new();
    crate::lazy::table(&HARROW, || Atlas::compose(&crate::harrow::plan()))
}

/// **The map an arena is on**: the Underfall's for its own places
/// ([`crate::underfall::is`]), the valley's for everything else. Decided by
/// the id alone, so it is the same on every machine and in every rollback;
/// a `OnceLock` read and a compare, so cheap enough for a frame -- but hoist
/// it out of an inner loop.
pub fn of(id: ArenaId) -> &'static Atlas {
    if crate::underfall::is(id) {
        underfall()
    } else if crate::harrow::is(id) {
        harrow()
    } else {
        valley()
    }
}
