//! **What a body asks of the place it is in** (generator A3, A4, A6).
//!
//! A bred body is stepped by [`super::actor::Actor`] on a flat floor and
//! knows nothing of the ground. A swimmer has to know where there is water
//! and how deep, a clinger where the roof and the walls are, a ball which
//! way is down. This is the one narrow set of questions it asks, so the actor
//! can be run on the real map ([`crate::arena::Terrain`], which answers them
//! as the rest of the simulation reads the ground) and, in a test, on a
//! place made of three lines. Nothing here allocates.
//!
//! Every answer is in the place's coordinates, metres. A question about the
//! ground is asked from a point, height and all: where one land lies over
//! another (`crate::atlas::Upper`) the height says which is meant.

use super::girth::{Disc, Out};
use crate::arena::{Hem, Solid, Terrain};
use crate::fixed::Fx;
use crate::math::V3;

/// The questions.
pub trait Place {
    /// The height of the floor under `at`.
    fn floor(&self, at: V3) -> Fx;

    /// **The floor with nothing broken in it** (`crate::heave`): where it was
    /// before a plate of it moved. What stands under the ground and is why it
    /// breaks is not lifted by it. The floor, where no ground breaks.
    fn still(&self, at: V3) -> Fx {
        self.floor(at)
    }

    /// **What there is to stand on at a point, as high as `ceiling`**: the floor
    /// and any solid's top on it that is no higher than `ceiling` (a low bank, a
    /// step, a sill -- `floor` is the land's own and does not know them). A
    /// place with nothing on its floor answers `floor`, the default. What a
    /// swarm's members stand over, so none is inside a bank.
    fn top(&self, x: Fx, z: Fx, ceiling: Fx) -> Fx {
        self.floor(V3::new(x, ceiling, z))
    }

    /// **Is a point inside a solid?** Over a solid's footprint, its own shape,
    /// and between its bottom and its top. A place with nothing in it answers no,
    /// the default. What a swarm's member asks of where it was put, since a
    /// sector's three lines pass either side of a corner.
    fn buried(&self, _at: V3) -> bool {
        false
    }

    /// **What is solid within `reach` of `at`**, each as its [`Hem`] from
    /// there, those that stand above `over` and begin below `under`: as many
    /// as `out` holds. What a swarm's members keep off. A place with nothing
    /// in it has none, the default.
    fn hems(&self, _at: V3, _reach: Fx, _over: Fx, _under: Fx, _out: &mut [Hem]) -> usize {
        0
    }

    /// The depth of the water over the floor there, or `None` where it is
    /// dry.
    fn water(&self, at: V3) -> Option<Fx>;

    /// [`Place::water`] over the land alone: the depth over the bed, with no
    /// stone standing in it. A pure function of the point (the land's own
    /// memory answers it again), where `water` also asks the solids about the
    /// bed, which is dear; what a long line of points is asked of.
    fn land_water(&self, at: V3) -> Option<Fx> {
        self.water(at)
    }

    /// **How far along the unit `dir` a shot gets** on `budget` of reach
    /// (`crate::water::coast`): all of it in a place with no water.
    fn shot_run(&self, _from: V3, _dir: V3, budget: Fx) -> Fx {
        budget
    }

    /// The reach the line from `a` to `b` costs a shot (`crate::water::time_between`):
    /// its length in a place with no water.
    fn shot_cost(&self, a: V3, b: V3) -> Fx {
        b.sub(a).len()
    }

    /// **The column of water at a point**: its surface and the top of what is
    /// under it (`crate::water::column`). A top at or over the surface is
    /// something standing out of the water. `None` where there is no water at
    /// all. A place of a test's three lines is its `water` over its floor.
    fn water_column(&self, at: V3) -> Option<(Fx, Fx)> {
        let floor = self.floor(at);
        self.water(at).map(|d| (floor.add(d), floor))
    }

    /// **Is there water enough here for a body this tall to swim in**
    /// (`crate::water::draught`)? What a home for a creature of the water is
    /// asked, with [`super::actor::Actor::height`].
    fn deep_enough(&self, at: V3, height: Fx) -> bool {
        let need = crate::water::draught(height);
        self.water(at).is_some_and(|d| d >= need)
    }

    /// **How far from `from` along the flat direction `dir` the water stays
    /// at least `need` deep**, up to `reach`: asked every metre or less (at
    /// most thirty-two times), so a post narrower than that is missed.
    fn deep_room(&self, from: V3, dir: V3, reach: Fx, need: Fx) -> Fx {
        let n = (reach.to_int() + 1).clamp(1, 32);
        let step = reach.div(Fx::from_int(n));
        for i in 1..=n {
            let d = step.mul(Fx::from_int(i));
            let (x, z) = (from.x.add(dir.x.mul(d)), from.z.add(dir.z.mul(d)));
            if !self
                .water(V3::new(x, from.y, z))
                .is_some_and(|deep| deep >= need)
            {
                return step.mul(Fx::from_int(i - 1));
            }
        }
        reach
    }

    /// The underside of the roof over a point, if there is one to hang
    /// from.
    fn roof(&self, at: V3) -> Option<Fx>;

    /// How much of a wall stands behind a body at `at`, against a face
    /// looking along `normal`, over `height` metres (see
    /// [`Terrain::wall_face`]): the height of face there is to hold to.
    fn wall(&self, at: V3, normal: V3, height: Fx) -> Fx;

    /// **Can something at `from` see `to`?** Nothing solid between them and
    /// no smoke ([`crate::aim::terrain_sight`]). A place with nothing in it
    /// answers yes, the default.
    fn clear(&self, _from: V3, _to: V3) -> bool {
        true
    }

    /// **How far a thing thrown from `from` along `dir` flies before
    /// something solid stops it**, up to `reach` ([`crate::aim::room_along`]
    /// on the map): what a spit asks of its lane (generator C2). A place
    /// with nothing in it answers `reach`, the default.
    fn room(&self, _from: V3, _dir: V3, reach: Fx) -> Fx {
        reach
    }

    /// **Where the upper land is asked about from**, over (x, z): `None` where
    /// there is none (`crate::atlas::Upper`), or a hole in it. What a creature
    /// that lives up there finds its ground by.
    fn upper(&self, _x: Fx, _z: Fx) -> Option<V3> {
        None
    }

    /// **How much light there is at a point**, nought (black) to one
    /// (daylight): what a creature that sees by it, or shuns it, asks
    /// (generator B1, B6). A place that says nothing is daylight.
    fn light(&self, _at: V3) -> Fx {
        Fx::ONE
    }

    /// **What takes a body out of what is solid here** ([`super::girth`]): the
    /// flat push that clears every one of its discs of everything that stands
    /// between their undersides and their tops, and how deep it still is after.
    /// A place with nothing in it answers clear, the default. **A place that
    /// wraps another has to pass this on**, or its creatures walk through it.
    fn out_of(&self, _body: &[Disc]) -> Out {
        Out::CLEAR
    }

    /// **Is a body in anything solid at all**: [`Place::out_of`] is not
    /// [`Out::CLEAR`], which is all that somebody looking for a way asks, and
    /// is known at the first thing it touches.
    fn touches(&self, body: &[Disc]) -> bool {
        self.out_of(body) != Out::CLEAR
    }

    /// **Which ground this is, if nothing within `reach` of a point can
    /// move**: then [`Place::out_of`] asked there answers tomorrow what it
    /// answers today, and an answer may be kept
    /// ([`Actor::lies_at`](super::actor::Actor)). `None`, the default, is a
    /// place that does not say. A place that wraps another passes it on.
    fn unmoving(&self, _at: V3, _reach: Fx) -> Option<Ground> {
        None
    }

    /// The slope of the floor: how much it rises for a metre east and a
    /// metre south, from a half-metre either side of the point.
    fn slope(&self, at: V3) -> (Fx, Fx) {
        let e = Fx::ratio(1, 2);
        let h = |x: Fx, z: Fx| self.floor(V3::new(x, at.y, z));
        let gx = h(at.x.add(e), at.z).sub(h(at.x.sub(e), at.z));
        let gz = h(at.x, at.z.add(e)).sub(h(at.x, at.z.sub(e)));
        (gx, gz)
    }
}

/// A ground that does not move: whose it is, and where its map's origin is
/// from here.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ground {
    arena: crate::arena::ArenaId,
    mapped: bool,
    origin: V3,
}

/// The most boxes a body is pushed out of at once.
const MOST: usize = 64;

/// The boxes a body could be pushed out of or into, read into `near`: how many.
fn beside(ground: &Terrain, body: &[Disc], near: &mut [Solid; MOST]) -> usize {
    let Some(first) = body.first() else {
        return 0;
    };
    let (mut lo, mut hi) = (first.at, first.at);
    for d in body {
        let r = d.radius;
        lo = V3::new(
            lo.x.min(d.at.x.sub(r)),
            lo.y.min(d.at.y),
            lo.z.min(d.at.z.sub(r)),
        );
        hi = V3::new(
            hi.x.max(d.at.x.add(r)),
            hi.y.max(d.top),
            hi.z.max(d.at.z.add(r)),
        );
    }
    let mut n = 0;
    // A push moves it, so what is a little past it is read too.
    let pad = V3::new(Fx::ONE, Fx::ZERO, Fx::ONE);
    let (lo, hi) = (lo.sub(pad), hi.add(pad));
    for s in ground.near_between(lo, hi) {
        if s.max.y <= lo.y
            || s.min.y >= hi.y
            || s.max.x <= lo.x
            || s.min.x >= hi.x
            || s.max.z <= lo.z
            || s.min.z >= hi.z
        {
            continue;
        }
        // A cliff is a hundred boxes; one no disc could be pushed into is not
        // asked again.
        let reach = Fx::ONE;
        if !body.iter().any(|d| {
            let r = d.radius.add(reach);
            d.at.x.add(r) > s.min.x
                && d.at.x.sub(r) < s.max.x
                && d.at.z.add(r) > s.min.z
                && d.at.z.sub(r) < s.max.z
                && d.top > s.min.y
                && d.at.y < s.max.y
        }) {
            continue;
        }
        if n < MOST {
            near[n] = s;
            n += 1;
        }
    }
    n
}

impl Place for Terrain {
    /// Everything but the land and the tables' own boxes is raised, the cart's
    /// deck, or broken ground.
    fn unmoving(&self, at: V3, reach: Fx) -> Option<Ground> {
        let clear = |s: &Solid| {
            s.max.x < at.x.sub(reach)
                || s.min.x > at.x.add(reach)
                || s.max.z < at.z.sub(reach)
                || s.min.z > at.z.add(reach)
        };
        (self.heave.line == 0 && self.raised().iter().chain(self.deck()).all(clear)).then(|| {
            Ground {
                arena: self.arena.id,
                mapped: self.atlas().is_some(),
                origin: self.origin(),
            }
        })
    }

    fn floor(&self, at: V3) -> Fx {
        self.relief_at(at)
    }

    fn still(&self, at: V3) -> Fx {
        self.still_at(at)
    }

    /// As the walk judges it: a hole in an upper land is no slope.
    fn slope(&self, at: V3) -> (Fx, Fx) {
        let e = Fx::ratio(1, 2);
        let h = |x: Fx, z: Fx| self.relief_beside(at, x, z);
        (
            h(at.x.add(e), at.z).sub(h(at.x.sub(e), at.z)),
            h(at.x, at.z.add(e)).sub(h(at.x, at.z.sub(e))),
        )
    }

    fn top(&self, x: Fx, z: Fx, ceiling: Fx) -> Fx {
        self.floor_below(V3::new(x, ceiling, z))
    }

    fn hems(&self, at: V3, reach: Fx, over: Fx, under: Fx, out: &mut [Hem]) -> usize {
        let mut n = 0;
        for s in self.around(at, reach) {
            if n == out.len() {
                break;
            }
            if s.max.y <= over || s.min.y >= under || self.hangs_from(&s, at.y) {
                continue;
            }
            if let Some(hem) = s.hem(at.x, at.z, reach) {
                out[n] = hem;
                n += 1;
            }
        }
        n
    }

    fn buried(&self, at: V3) -> bool {
        self.near(at, at).any(|s| {
            s.over(at.x, at.z, Fx::ZERO)
                && at.y > s.min.y
                && at.y < s.max.y
                && !self.hangs_from(&s, at.y)
        })
    }

    fn upper(&self, x: Fx, z: Fx) -> Option<V3> {
        let from = self.atlas()?.upper.as_ref()?.above.sub(self.origin().y);
        Some(V3::new(x, from, z)).filter(|p| self.on_upper(*p))
    }

    fn water(&self, at: V3) -> Option<Fx> {
        // The land's own surface over its bed or a stone in it, as a fighter
        // is told it. An arena fought on alone holds no depth of water (its
        // pool is a box to stand on), so no creature swims there either.
        crate::water::column(self, at)
            .map(|(surface, bed)| surface.sub(bed))
            .filter(|d| *d > Fx::ZERO)
    }

    fn land_water(&self, at: V3) -> Option<Fx> {
        self.water_depth_at(at)
    }

    fn water_column(&self, at: V3) -> Option<(Fx, Fx)> {
        crate::water::column(self, at)
    }

    fn shot_run(&self, from: V3, dir: V3, budget: Fx) -> Fx {
        crate::water::coast(self, from, dir, budget).dist
    }

    fn shot_cost(&self, a: V3, b: V3) -> Fx {
        crate::water::time_between(self, a, b)
    }

    fn roof(&self, at: V3) -> Option<Fx> {
        self.ceiling_over(at.x, at.z, self.relief_at(at))
    }

    fn wall(&self, at: V3, normal: V3, height: Fx) -> Fx {
        self.wall_face(at, normal, Fx::ratio(1, 4), height, Fx::ratio(1, 2))
    }

    fn clear(&self, from: V3, to: V3) -> bool {
        crate::aim::terrain_sight(from, to, self)
    }

    fn room(&self, from: V3, dir: V3, reach: Fx) -> Fx {
        crate::aim::room_along(from, dir, reach, self)
    }

    /// The same push a fighter gets ([`Solid::side_push`]), a disc at a time,
    /// the whole body moved by each. Three rounds: a corner is out in two, and
    /// what is left after three is a place with no room. The solids are read
    /// once, into a table of [`MOST`].
    fn out_of(&self, body: &[Disc]) -> Out {
        let mut near = [Solid::new(V3::ZERO, V3::ZERO); MOST];
        let n = beside(self, body, &mut near);
        let mut push = V3::ZERO;
        let mut left = Fx::ZERO;
        for _ in 0..3 {
            left = Fx::ZERO;
            for d in body {
                // The land itself, where it stands up like a wall: back down it.
                let (x, z) = (d.at.x.add(push.x), d.at.z.add(push.z));
                let over = self.relief_at(V3::new(x, d.at.y, z)).sub(d.bank);
                if over > Fx::ZERO {
                    let (gx, gz) = self.slope(V3::new(x, d.at.y, z));
                    let up = V3::new(gx, Fx::ZERO, gz);
                    let steep = up.len();
                    // Nearly level, there is no way down it to be pushed.
                    if steep > super::fx(1, 4) {
                        let back = over.div(steep).add(Fx::ratio(1, 50)).min(Fx::ONE);
                        push = push.sub(up.scale(back.div(steep)));
                        left = left.max(over);
                    }
                }
                for s in &near[..n] {
                    if s.max.y <= d.at.y || s.min.y >= d.top {
                        continue;
                    }
                    let (x, z) = (d.at.x.add(push.x), d.at.z.add(push.z));
                    if let Some(side) = s.side_push(x, z, d.radius, d.at.y, d.top) {
                        push.x = push.x.add(side.push.0);
                        push.z = push.z.add(side.push.1);
                        left = left.max(side.depth);
                    }
                }
            }
            if left == Fx::ZERO {
                break;
            }
        }
        if left > super::girth::SLACK && n > 0 {
            // One box's shortest way out may be into the next: a cliff is many
            // side by side. So the nearest of the ways round that is out of
            // them all, up to the metre that was read.
            let clear = |push: V3| {
                body.iter().all(|d| {
                    near[..n].iter().all(|s| {
                        s.max.y <= d.at.y
                            || s.min.y >= d.top
                            || s.side_push(
                                d.at.x.add(push.x),
                                d.at.z.add(push.z),
                                d.radius,
                                d.at.y,
                                d.top,
                            )
                            .is_none()
                    })
                })
            };
            for far in [Fx::ratio(1, 4), Fx::ratio(1, 2), Fx::ONE] {
                for k in 0..8 {
                    let way = V3::from_turns(Fx::ratio(k, 8)).scale(far);
                    if clear(way) {
                        return Out {
                            push: way,
                            left: Fx::ZERO,
                        };
                    }
                }
            }
        }
        Out { push, left }
    }

    /// The first round of [`Place::out_of`] and no more of it: a body that is
    /// pushed there is never left where it was by the rounds after, for from
    /// where it was it would be pushed again.
    fn touches(&self, body: &[Disc]) -> bool {
        let mut near = [Solid::new(V3::ZERO, V3::ZERO); MOST];
        let n = beside(self, body, &mut near);
        let in_rock = |d: &Disc| {
            near[..n].iter().any(|s| {
                s.max.y > d.at.y
                    && s.min.y < d.top
                    && s.side_push(d.at.x, d.at.z, d.radius, d.at.y, d.top)
                        .is_some_and(|p| p.depth > Fx::ZERO || p.push != (Fx::ZERO, Fx::ZERO))
            })
        };
        // **A bank is asked at the half metre** (2026-12-31): a creature pressed
        // against a face looks round it by some thirty ways a frame, each a few
        // discs, each five samples of the land that no frame had asked before
        // (`tests/budget.rs`, home 29: a third of a frame). The same half metres
        // are asked again by the next way, the next disc and the next frame, and
        // the land remembers an answer it has given.
        let half = |v: Fx| Fx::from_raw(v.raw().wrapping_add(1 << 14) & !((1 << 15) - 1));
        let in_a_bank = |d: &Disc| {
            let at = V3::new(half(d.at.x), d.at.y, half(d.at.z));
            self.relief_at(at) > d.bank && {
                let (gx, gz) = self.slope(at);
                V3::new(gx, Fx::ZERO, gz).len() > super::fx(1, 4)
            }
        };
        body.iter().any(in_rock) || body.iter().any(in_a_bank)
    }

    /// **A stub, and honest about it**: the map has no light yet -- no sun,
    /// no night, no lamp, no glow (C1 waits on all of them). What it does
    /// have is a roof, and under one it is dark, [`crate::tuning::breed_gloom`];
    /// anywhere else it is daylight. **The Underfall is all under one**: its
    /// lid is ninety metres up, which the roof query (a hanging solid over
    /// the floor in a tile's reach) does not find, so the basin read as
    /// daylight and every creature that sees by the dark was blind in it. The
    /// holes in the lid that daylight comes down, and the crystals' own
    /// light, are not modelled. Whoever gives the map its light replaces this
    /// one function.
    fn light(&self, at: V3) -> Fx {
        if crate::underfall::is(self.arena.id) || self.roof(at).is_some() {
            crate::tuning::breed_gloom()
        } else {
            Fx::ONE
        }
    }
}
