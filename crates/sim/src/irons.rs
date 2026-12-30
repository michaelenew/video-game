//! **The cart's irons** (`docs/world/intro/briefs/cart.md`): two harpoons,
//! their lines and the pull that drags the cart.
//!
//! An iron is fired from its engine along the crosshair of whoever is at it
//! (`aim::iron_path`), flies, and strikes once. It **holds** in a socket of the
//! quarry, in the ground or a wall, and in a creature big enough to pull. It
//! glances off a whole plate, and off the cart and a stone; it knocks a
//! fighter or a small animal and holds in neither.
//!
//! **The pull** is the cart's own rule for a line ([`crate::cart::line`]).
//! The line is slack until the far end is further than what is out; then it is
//! taut, the cart takes a share of the line's speed at once and is dragged,
//! and the drum gives line when it is stretched too far. All of it is in the
//! iron's record (`cart::Iron`), so a rollback agrees. **What the far end
//! makes of it is not written here**: it asks [`World::cart_pull`].
//!
//! The order in a frame: the lines pull and the cart moves first
//! (`World::tend_the_cart`), then the creatures and the fighters step, and
//! last the irons ([`World::tend_the_irons`]): the engines turn, the words to
//! fire and cut are obeyed, the flying fly, and each far end is read off the
//! creature it is in, to be pulled on next frame.

use crate::aim::{self, Contact};
use crate::arena::Terrain;
use crate::breed::quarry;
use crate::cart::{Cart, FarEnd, Iron, IronState, line};
use crate::cart_shape as shape;
use crate::fixed::Fx;
use crate::input::{CrewWord, Destination, Input};
use crate::math::{Mat3, V3, wide_flat_len, wide_len};
use crate::state::{Hit, MAX_PLAYERS, World, apply_hit};
use crate::tuning as t;
use crate::{DT, TICK_HZ, pack, stones};

/// A point on a creature is kept in this many to the metre.
const FINE: i32 = 64;

/// **One iron's pull, as the far end is to be told of it.**
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IronPull {
    /// The iron is fast and its line is whole.
    pub whole: bool,
    pub taut: bool,
    /// What it is in: see [`FarEnd`].
    pub far: FarEnd,
    pub slot: u8,
    /// The monster's part, or the quarry's plate.
    pub part: u8,
    /// Where the iron stands, and how that point moves (m/s).
    pub at: V3,
    pub going: V3,
    /// The pull **on the cart**, flat, toward `at` (m/s2 of the cart); the
    /// far end is pulled the other way by it.
    pub pull: V3,
    /// Its size.
    pub size: Fx,
}

/// **The cart and its lines, this frame.**
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CartPull {
    pub there: bool,
    pub pos: V3,
    /// Turns.
    pub heading: Fx,
    pub vel: V3,
    pub speed: Fx,
    pub irons: [IronPull; 2],
}

/// Inside the actual breached span. The upper atlas also cuts out
/// standing rock at the rim, which still bears weight.
pub fn open_span(ground: &Terrain, x: Fx, z: Fx) -> bool {
    if !ground.in_hole(x, z) {
        return false;
    }
    static PLUG: std::sync::OnceLock<Vec<crate::arena::Solid>> = std::sync::OnceLock::new();
    let x = x.add(ground.origin().x);
    let z = z.add(ground.origin().z);
    PLUG.get_or_init(crate::underfall::bowl::plug)
        .iter()
        .any(|s| x >= s.min.x && x < s.max.x && z >= s.min.z && z < s.max.z)
}

/// Last point on the collapsing bank under a loaded cable, or the
/// fairlead on the prow when the sled has reached the opening.
pub fn tow_lip(w: &World, side: usize, ground: &crate::arena::Terrain) -> Option<V3> {
    use crate::{cart::IronState, cart_shape};
    let iron = w.cart.irons[side];
    if w.heave.breach().is_none() || !matches!(iron.state, IronState::Fast | IronState::Taut) {
        return None;
    }
    let from = w.cart.at(cart_shape::PIVOTS[side]);
    let to = iron.at;
    if from.y <= to.y || !open_span(ground, to.x, to.z) {
        return None;
    }
    // The prow is itself the last support when it overhangs the pit.
    let fairlead = w.cart.at(V3::new(
        cart_shape::NOSE.x,
        Fx::from_int(2),
        cart_shape::PIVOTS[side].z,
    ));
    if open_span(ground, fairlead.x, fairlead.z) {
        return Some(fairlead);
    }
    use crate::math;
    let mut low = Fx::ZERO;
    let mut high = Fx::ONE;
    for _ in 0..12 {
        let mid = low.add(high).mul(Fx::ratio(1, 2));
        let p = math::lerp3(from, to, mid);
        if open_span(ground, p.x, p.z) {
            high = mid;
        } else {
            low = mid;
        }
    }
    let mut p = math::lerp3(from, to, low);
    let y = Fx::ratio(crate::underfall::bowl::DATUM, 100).add(Fx::ratio(1, 5));
    if p.y >= y {
        return None;
    }
    p.y = y;
    let remaining = w.cart.local(p).x.sub(cart_shape::NOSE.x);
    Some(math::lerp3(
        fairlead,
        p,
        remaining.div(Fx::from_int(6)).clamp(Fx::ZERO, Fx::ONE),
    ))
}

/// A suspended line has two pulling directions if it bends over the
/// broken bank. Both runs must be paid out by the same drum.
#[derive(Clone, Copy)]
pub(crate) struct Span {
    length: Fx,
    near: V3,
    far: V3,
}

impl World {
    pub(crate) fn suspended_span(&self, k: usize) -> Option<Span> {
        self.heave.breach()?;
        let start = self.cart.at(shape::PIVOTS[k]);
        let end = self.cart.irons[k].at;
        let edge = tow_lip(self, k, &self.terrain_without_scenery());
        let first = edge.unwrap_or(end).sub(start);
        let last = end.sub(edge.unwrap_or(start));
        let far = crate::math::wide_normalized(last);
        let on_cart =
            edge.is_some_and(|p| self.cart.local(p).x <= shape::NOSE.x.add(Fx::ratio(1, 10)));
        Some(Span {
            length: if edge.is_some() {
                wide_len(first).add(wide_len(last))
            } else {
                wide_len(first)
            },
            near: if on_cart {
                far
            } else {
                crate::math::wide_normalized(first)
            },
            far,
        })
    }
}

fn cable(on: V3, end: V3, paid: Fx, suspended: Option<Span>) -> Option<(V3, Fx)> {
    let Some(span) = suspended else {
        return line(on, end, paid);
    };
    (span.length > paid && span.length > Fx::ZERO).then(|| (span.near, span.length.sub(paid)))
}

impl Cart {
    /// The line takes the load at the pivot, whichever way the engine
    /// swings. A Bear stroke through that point shears the loaded line
    /// just like a cut at the drum. Slack in flight is no such purchase.
    pub(crate) fn shear_lines(&mut self, elbow: V3, paw: V3, radius: Fx) {
        if !self.there {
            return;
        }
        for (k, pivot) in shape::PIVOTS.into_iter().enumerate() {
            if matches!(self.irons[k].state, IronState::Fast | IronState::Taut) {
                let at = self.at(pivot);
                if crate::math::segment_gap(elbow, paw, at, at) <= radius {
                    cut(&mut self.irons[k]);
                    self.sheared |= 1 << k;
                }
            }
        }
    }

    /// The pull of line `k` on the cart as the record stands, and nothing from
    /// a line that is not taut.
    pub fn line_pull(&self, k: usize) -> V3 {
        self.cable_pull(k, None)
    }

    fn cable_pull(&self, k: usize, suspended: Option<Span>) -> V3 {
        let iron = &self.irons[k];
        if iron.state != IronState::Taut {
            return V3::ZERO;
        }
        let Some((dir, over)) = cable(self.at(shape::PIVOTS[k]), iron.at, iron.paid, suspended)
        else {
            return V3::ZERO;
        };
        let closing = iron
            .vel
            .dot(suspended.map_or(dir, |s| s.far))
            .sub(self.vel.dot(dir));
        // At its end it holds, and hauls the cart after it whatever that
        // takes. Short of it, a line alone pulls harder than each of two.
        let most = if iron.paid.raw() >= t::cart_line_end().raw() {
            t::cart_line_end_most()
        } else if self.alone(k) {
            t::cart_lone_most()
        } else {
            t::cart_line_most()
        };
        let force = over
            .mul(t::cart_line_stiff())
            .add(closing.mul(t::cart_line_damp()))
            .clamp(Fx::ZERO, most);
        dir.scale(force)
    }

    /// Is line `k`'s iron the only one that is fast in something? A second
    /// line gone slack for a moment still counts: it is the crew's second.
    fn alone(&self, k: usize) -> bool {
        !matches!(self.irons[1 - k].state, IronState::Fast | IronState::Taut)
    }

    /// The drag a single line adds, short of its end: it hauls from one side
    /// of the bow, and the flukes that side dig in the harder for speed
    /// (m/s2 for the m/s it goes).
    pub(crate) fn lone_drag(&self) -> Fx {
        let hauls = |k: usize| {
            let i = &self.irons[k];
            i.state == IronState::Taut && i.paid.raw() < t::cart_line_end().raw() && self.alone(k)
        };
        if (0..2).any(hauls) {
            t::cart_lone_drag().mul(wide_flat_len(self.vel))
        } else {
            Fx::ZERO
        }
    }

    /// **Line `k`'s frame**: it goes taut or slack, jerks the cart as it goes
    /// taut, the drum gives under strain, and what it pulls comes back.
    pub(crate) fn tend_the_line(&mut self, k: usize, suspended: Option<Span>) -> V3 {
        let iron = self.irons[k];
        if !matches!(iron.state, IronState::Fast | IronState::Taut) {
            return V3::ZERO;
        }
        let on = self.at(shape::PIVOTS[k]);
        match cable(on, iron.at, iron.paid, suspended) {
            Some((dir, over)) => {
                if iron.state == IronState::Fast {
                    self.irons[k].state = IronState::Taut;
                    let closing = iron
                        .vel
                        .dot(suspended.map_or(dir, |s| s.far))
                        .sub(self.vel.dot(dir))
                        .max(Fx::ZERO);
                    let jerk = closing
                        .mul(Fx::ratio(t::cart_jerk_share(), 100))
                        .min(t::cart_jerk_most());
                    self.vel = self.vel.add(dir.scale(jerk));
                }
                let give = t::cart_line_give();
                if over.raw() > give.raw() {
                    let end = t::cart_line_end().max(iron.paid);
                    self.irons[k].paid = iron.paid.add(over.sub(give)).min(end);
                }
            }
            None => {
                // Slack again only once it has come in a little.
                let d = V3::new(iron.at.x.sub(on.x), Fx::ZERO, iron.at.z.sub(on.z));
                let long = if let Some(span) = suspended {
                    span.length
                } else {
                    wide_flat_len(d)
                };
                if iron.paid.sub(long).raw() > Fx::ratio(1, 2).raw() {
                    self.irons[k].state = IronState::Fast;
                }
                // And the drum winds the slack back in, all but what it is
                // left to lie loose by: a moment's slack is not wound.
                let least = long
                    .add(t::cart_line_loose())
                    .max(t::cart_line_out())
                    .min(iron.paid);
                self.irons[k].paid = iron.paid.sub(t::cart_line_reel().mul(DT)).max(least);
            }
        }
        self.cable_pull(k, suspended)
    }

    /// A direction of the world in the cart's frame, flat axes.
    fn turned_in(&self, d: V3) -> V3 {
        let (fwd, side) = self.axes();
        V3::new(
            d.x.mul(fwd.x).add(d.z.mul(fwd.z)),
            d.y,
            d.x.mul(side.x).add(d.z.mul(side.z)),
        )
    }

    /// And out of it.
    pub fn turned_out(&self, d: V3) -> V3 {
        let (fwd, side) = self.axes();
        let mut out = fwd.scale(d.x).add(side.scale(d.z));
        out.y = d.y;
        out
    }

    /// **Which way engine `k` points**, in the world: along its crosshair's
    /// line while it is loaded, after its iron once that is away.
    pub fn engine_way(&self, k: usize) -> V3 {
        let iron = &self.irons[k];
        let way = match iron.state {
            IronState::Loose => self.turned_out(iron.vel),
            _ => iron.at.sub(self.at(shape::PIVOTS[k])).normalized(),
        };
        if way == V3::ZERO { self.axes().0 } else { way }
    }

    /// Is a point on or in the cart?
    fn holds_point(&self, p: V3) -> bool {
        let l = self.local(p);
        let skin = shape::IRON_SKIN;
        l.x.abs().raw() <= shape::DECK_HALF.add(skin).raw()
            && l.z.abs().raw() <= shape::DECK_HALF_WIDE.add(skin).raw()
            && l.y.raw() <= shape::DECK.add(shape::MAST_HIGH).raw()
            && l.y.raw() >= Fx::ZERO.raw()
    }
}

/// Let the line go: it falls from where its end is.
fn cut(iron: &mut Iron) {
    iron.state = IronState::Cut;
    iron.clock = 0;
    iron.vel = V3::ZERO;
}

fn kept(local: V3) -> [i16; 3] {
    let f = |v: Fx| {
        v.mul(Fx::from_int(FINE))
            .to_int()
            .clamp(i16::MIN as i32, i16::MAX as i32) as i16
    };
    [f(local.x), f(local.y), f(local.z)]
}

fn unkept(on: [i16; 3]) -> V3 {
    let f = |v: i16| Fx::ratio(v as i32, FINE);
    V3::new(f(on[0]), f(on[1]), f(on[2]))
}

impl World {
    /// **What the far ends of the lines are asked**: each iron's pull, the
    /// cart's place, heading and speed, and whether each line is whole. Good
    /// at any point after the cart has moved in a frame, so before the quarry
    /// steps.
    pub fn cart_pull(&self) -> CartPull {
        let cart = &self.cart;
        if !cart.there {
            return CartPull::default();
        }
        let irons = std::array::from_fn(|k| {
            let i = &cart.irons[k];
            let whole = matches!(i.state, IronState::Fast | IronState::Taut);
            if !whole {
                return IronPull::default();
            }
            let pull = cart.cable_pull(k, self.suspended_span(k));
            IronPull {
                whole,
                taut: i.state == IronState::Taut,
                far: i.far,
                slot: i.slot,
                part: i.part,
                at: i.at,
                going: i.vel,
                pull,
                size: wide_len(pull),
            }
        });
        CartPull {
            there: true,
            pos: cart.pos,
            heading: cart.heading,
            vel: cart.vel,
            speed: wide_flat_len(cart.vel),
            irons,
        }
    }

    /// Developer's hook: every iron fast in the ground is towed at `vel`.
    pub fn tow_irons(&mut self, vel: V3) {
        for i in &mut self.cart.irons {
            if i.far == FarEnd::Ground && matches!(i.state, IronState::Fast | IronState::Taut) {
                i.vel = vel;
            }
        }
    }

    /// Developer's hook: take plate `n` off the quarry.
    pub fn strip_quarry(&mut self, n: usize) {
        for l in self.bred.live.iter_mut() {
            if quarry::is(l) && n < quarry::PLATES {
                let mut tail = quarry::Tail::of(l);
                tail.strip(n);
                tail.keep(l);
            }
        }
    }

    /// Developer's hook: crack the quarry's plate `n`.
    pub fn crack_quarry(&mut self, n: usize) {
        for l in self.bred.live.iter_mut() {
            if quarry::is(l) && n < quarry::PLATES {
                let mut tail = quarry::Tail::of(l);
                tail.crack(n);
                tail.keep(l);
            }
        }
    }

    /// The seat at `at` of the cart, if anybody: the nearest within reach.
    fn at_work(&self, at: V3) -> Option<usize> {
        (0..self.present())
            .filter(|&i| self.may_work(i, at))
            .min_by_key(|&i| wide_flat_len(self.players[i].pos.sub(at)).raw())
    }

    fn may_work(&self, seat: usize, at: V3) -> bool {
        let p = &self.players[seat];
        let d = V3::new(p.pos.x.sub(at.x), Fx::ZERO, p.pos.z.sub(at.z));
        let reach = t::cart_engine_reach();
        self.is_present(seat)
            && p.health > 0
            && !p.aboard()
            && wide_flat_len(d).raw() <= reach.raw()
            && p.pos.y.sub(at.y).abs().raw() <= reach.raw()
    }

    /// **The irons' frame**, after everything has moved.
    pub(crate) fn tend_the_irons(&mut self, inputs: &[Input; MAX_PLAYERS], ground: &Terrain) {
        if !self.cart.there {
            return;
        }
        for (seat, input) in inputs.iter().enumerate() {
            if let Some(Destination::Crew(word)) = input.travel.destination() {
                match word {
                    CrewWord::FireOne => self.fire_iron(0, seat, *input, ground),
                    CrewWord::FireTwo => self.fire_iron(1, seat, *input, ground),
                    CrewWord::CutOne => self.cut_iron(0, seat),
                    CrewWord::CutTwo => self.cut_iron(1, seat),
                    _ => {}
                }
            }
        }
        for k in 0..2 {
            match self.cart.irons[k].state {
                IronState::Loose => self.turn_engine(k, inputs, ground),
                IronState::Flying => self.fly_iron(k, ground),
                IronState::Fast | IronState::Taut => self.follow_far_end(k),
                IronState::Cut => self.drop_iron(k, ground),
            }
        }
    }

    /// Where an iron of engine `k` would go, aimed by `seat`.
    fn iron_aim(&self, k: usize, seat: usize, look: Input, ground: &Terrain) -> aim::Path {
        let field = stones::gather(&self.players);
        let scene = self.scene(&field, ground);
        aim::iron_path(
            seat,
            look,
            self.cart.at(shape::PIVOTS[k]),
            shape::MUZZLE,
            t::cart_iron_range(),
            t::cart_iron_socket(),
            &scene,
        )
    }

    /// **Which socket of the quarry's an iron from engine `k` would reach**,
    /// laid by `seat` looking `look`, and in how many frames: what a gunner
    /// judges down the engine before letting go, leading a tail that is moving
    /// as it is moving. Changes nothing.
    pub(crate) fn iron_would_bite(
        &self,
        k: usize,
        seat: usize,
        look: Input,
    ) -> Option<(usize, u16)> {
        let ground = self.terrain();
        let field = stones::gather(&self.players);
        // The tail as it will be so many frames on, going on with what it is
        // doing.
        let ahead = |frames: i32| {
            let mut pool = self.bred;
            for l in pool.live.iter_mut().filter(|l| quarry::is(l)) {
                *l = quarry::foreseen(l, frames);
            }
            pool
        };
        let mut now = self.scene(&field, &ground);
        let next = ahead(1);
        now.bred.pool = Some(&next);
        let path = aim::iron_path(
            seat,
            look,
            self.cart.at(shape::PIVOTS[k]),
            shape::MUZZLE,
            t::cart_iron_range(),
            t::cart_iron_socket(),
            &now,
        );
        // Flown leg by leg as it will be, since where the iron stands when it
        // strikes is what says which plate it has struck.
        let (mut at, way, mut flown) = (path.from, path.dir(), Fx::ZERO);
        for frame in 1.. {
            let step = t::cart_iron_speed()
                .mul(DT)
                .min(t::cart_iron_range().sub(flown));
            if step.raw() <= 0 {
                break;
            }
            let leg = aim::Path {
                from: at,
                to: at.add(way.scale(step)),
            };
            let pool = ahead(frame);
            let mut then = self.scene(&field, &ground);
            then.bred.pool = Some(&pool);
            if let Some(met) = aim::iron_meets(leg, t::cart_iron_girth(), seat as u8, &then) {
                let Contact::Bred { slot, .. } = met else {
                    return None;
                };
                let l = &pool.live[slot];
                let n = quarry::is(l)
                    .then(|| quarry::piece_at(l, leg.from.add(way.scale(met.dist()))))?;
                return quarry::socket(l, n).map(|_| (n, frame as u16));
            }
            (at, flown) = (leg.to, flown.add(step));
        }
        None
    }

    fn turn_engine(&mut self, k: usize, inputs: &[Input; MAX_PLAYERS], ground: &Terrain) {
        if self.cart.openness().raw() < Fx::ONE.raw() {
            return;
        }
        let Some(seat) = self.at_work(self.cart.at(shape::ENGINES[k])) else {
            return;
        };
        let path = self.iron_aim(k, seat, inputs[seat], ground);
        self.cart.irons[k].vel = self.cart.turned_in(path.dir());
    }

    fn fire_iron(&mut self, k: usize, seat: usize, look: Input, ground: &Terrain) {
        if self.cart.irons[k].state != IronState::Loose
            || self.cart.openness().raw() < Fx::ONE.raw()
            || !self.may_work(seat, self.cart.at(shape::ENGINES[k]))
        {
            return;
        }
        let path = self.iron_aim(k, seat, look, ground);
        self.cart.irons[k] = Iron {
            state: IronState::Flying,
            slot: seat as u8,
            at: path.from,
            vel: path.dir(),
            ..Iron::default()
        };
    }

    fn cut_iron(&mut self, k: usize, seat: usize) {
        let whole = matches!(
            self.cart.irons[k].state,
            IronState::Flying | IronState::Fast | IronState::Taut
        );
        if whole && self.may_work(seat, self.cart.at(shape::DRUMS[k])) {
            cut(&mut self.cart.irons[k]);
        }
    }

    /// A frame of flight, and what it flies into.
    fn fly_iron(&mut self, k: usize, ground: &Terrain) {
        let mut iron = self.cart.irons[k];
        iron.clock = iron.clock.saturating_add(1);
        let step = t::cart_iron_speed()
            .mul(DT)
            .min(t::cart_iron_range().sub(iron.paid))
            .max(Fx::ZERO);
        let leg = aim::Path {
            from: iron.at,
            to: iron.at.add(iron.vel.scale(step)),
        };
        let owner = iron.slot;
        let met = {
            let field = stones::gather(&self.players);
            let scene = self.scene(&field, ground);
            aim::iron_meets(leg, t::cart_iron_girth(), owner, &scene)
        };
        let Some(met) = met else {
            iron.at = leg.to;
            iron.paid = iron.paid.add(step);
            if iron.paid.raw() >= t::cart_iron_range().raw() {
                cut(&mut iron);
            }
            self.cart.irons[k] = iron;
            return;
        };
        let point = leg.from.add(iron.vel.scale(met.dist()));
        iron.paid = iron.paid.add(met.dist());
        iron.at = point;
        let along = V3::new(iron.vel.x, Fx::ZERO, iron.vel.z).normalized();
        let held = self.iron_strikes(&mut iron, met, point, along);
        if held {
            iron.state = IronState::Fast;
            iron.vel = V3::ZERO;
            iron.paid = iron.paid.add(t::cart_line_slack()).max(t::cart_line_out());
        } else {
            cut(&mut iron);
        }
        self.cart.irons[k] = iron;
    }

    /// The one blow an iron strikes, and whether it holds there (in which case
    /// the record's far end is filled in).
    fn iron_strikes(&mut self, iron: &mut Iron, met: Contact, point: V3, along: V3) -> bool {
        let who = iron.slot;
        match met {
            Contact::Fighter { index, .. } => {
                apply_hit(
                    &mut self.players[index],
                    Hit {
                        damage: t::cart_iron_body_damage(),
                        hitstun: t::knockdown_frames(),
                        blockstun: t::knockdown_frames(),
                        knockback: t::cart_iron_knock(),
                        launch: t::cart_iron_lift(),
                        grabs: 0,
                        by: who,
                        dir: along,
                        blocked: false,
                        parried: false,
                        interrupts: true,
                    },
                );
                false
            }
            Contact::Critter { index, .. } => {
                pack::hurt(
                    &mut self.pack,
                    &mut self.critters,
                    index,
                    t::cart_iron_body_damage(),
                    along,
                    t::cart_iron_knock(),
                    t::cart_iron_lift(),
                    crate::pack::By::NOBODY,
                );
                false
            }
            Contact::Quarry { slot, part, .. } => {
                let class = self.players[who as usize].class;
                let Some(beast) = self.monsters[slot].as_mut() else {
                    return false;
                };
                let on = beast.rig().of(part).world_to_local(point);
                beast.take_blow(
                    part,
                    t::cart_iron_damage(),
                    &crate::monster::Blow {
                        from: point.sub(along),
                        unblockable: true,
                        who,
                        class,
                        kind: crate::monster::Blow::NO_MOVE,
                    },
                );
                iron.far = FarEnd::Creature;
                iron.slot = slot as u8;
                iron.part = part as u8;
                iron.on = kept(on);
                true
            }
            Contact::Bred { slot, .. } => {
                let l = self.bred.live[slot];
                if quarry::is(&l) {
                    let n = quarry::piece_at(&l, point);
                    // A whole plate, or a cracked one: it glances off.
                    let Some(socket) = quarry::socket(&l, n) else {
                        return false;
                    };
                    self.bred.hurt_at(slot, t::cart_iron_damage(), point);
                    iron.far = FarEnd::Bred;
                    iron.slot = slot as u8;
                    iron.part = n as u8;
                    iron.at = socket;
                    return true;
                }
                let kind = l.kind as usize;
                let big =
                    crate::breed::world::size_of(kind).0.raw() >= t::cart_iron_holds_size().raw();
                let damage = if big {
                    t::cart_iron_damage()
                } else {
                    t::cart_iron_body_damage()
                };
                let off = point.sub(crate::breed::world::stands(&l));
                let turned = Mat3::from_yaw(Fx::from_raw(l.facing as i32)).unapply(off);
                self.bred.hurt_at(slot, damage, point);
                if big {
                    iron.far = FarEnd::Bred;
                    iron.slot = slot as u8;
                    iron.part = l.kind;
                    iron.on = kept(turned);
                }
                big
            }
            // The ground or a wall; the cart itself turns it away.
            Contact::Terrain { .. } => {
                if self.cart.holds_point(point) {
                    return false;
                }
                iron.far = FarEnd::Ground;
                true
            }
            Contact::Stone { .. } | Contact::Fire { .. } => false,
        }
    }

    /// Where the far end is now, and how it moved: read off what it is in.
    fn follow_far_end(&mut self, k: usize) {
        let mut iron = self.cart.irons[k];
        iron.clock = iron.clock.saturating_add(1);
        let slot = iron.slot as usize;
        let to = match iron.far {
            FarEnd::Creature => self.monsters.get(slot).and_then(|m| m.as_ref()).map(|m| {
                m.rig()
                    .of(iron.part as usize)
                    .local_to_world(unkept(iron.on))
            }),
            FarEnd::Bred => self.bred.live.get(slot).and_then(|l| {
                if quarry::is(l) {
                    return quarry::socket(l, iron.part as usize);
                }
                (l.kind == iron.part).then(|| {
                    let turn = Mat3::from_yaw(Fx::from_raw(l.facing as i32));
                    crate::breed::world::stands(l).add(turn.apply(unkept(iron.on)))
                })
            }),
            FarEnd::Ground => Some(iron.at.add(iron.vel.scale(DT))),
            FarEnd::Nothing => None,
        };
        match to {
            Some(to) => {
                if iron.far != FarEnd::Ground {
                    iron.vel = to.sub(iron.at).scale(Fx::from_int(TICK_HZ as i32));
                }
                iron.at = to;
            }
            None => cut(&mut iron),
        }
        self.cart.irons[k] = iron;
    }

    /// A cut line's end comes down, and in time the engine is loaded again.
    fn drop_iron(&mut self, k: usize, ground: &Terrain) {
        let way = self.cart.engine_way(k);
        let local = self.cart.turned_in(way);
        let iron = &mut self.cart.irons[k];
        iron.clock = iron.clock.saturating_add(1);
        if i32::from(iron.clock) >= t::cart_load_frames() {
            self.cart.sheared &= !(1 << k);
            *iron = Iron {
                vel: local,
                ..Iron::default()
            };
            return;
        }
        let floor = ground.floor_below(iron.at);
        iron.vel.y = iron.vel.y.sub(t::cart_line_falls().mul(DT));
        iron.at = iron.at.add(iron.vel.scale(DT));
        if iron.at.y.raw() <= floor.raw() {
            iron.at.y = floor;
            iron.vel = V3::ZERO;
        }
    }
}
