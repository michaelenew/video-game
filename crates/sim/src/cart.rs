//! **The cart** (`docs/world/intro/briefs/cart.md`): a war sledge on two
//! skids, hauled, ridden, opened.
//!
//! **What is kept** is [`Cart`], in the snapshot (`World::cart`): where it is
//! and which way it lies, how fast it goes and turns, how far open it is, who
//! hauls it and who is lashed to it, and its two irons. **What is worked out**
//! is everything else, from that record: where any point of it is in the world
//! ([`Cart::at`], which the deck, the riders and the drawing all read), and
//! what of it is solid.
//!
//! **The deck is a height, not boxes.** The cart lies at every heading, and a
//! row of boxes square to the world inside a turned deck has holes in it. So
//! the ground carries the deck itself ([`Cart::deck`],
//! `arena::Terrain::set_deck`): a turned rectangle whose top is its own
//! sloping plane, solid from its sides. Only what is small enough that
//! squareness does not show -- the mast, the two engines, the two drums -- is a box.
//!
//! **A line has the cart at one end** and at the other a seat, a creature or
//! a point of the ground. Longer than what is paid out, it pulls
//! ([`line`]). The cart answers as a sledge does: easily along its skids,
//! hardly at all across them, and it turns to face the pull.

use crate::arena::{SKIN, Shape, Solid, Terrain};
use crate::cart_shape as shape;
use crate::fixed::{Fx, cos_turns, sin_turns};
use crate::input::{CrewWord, Destination, Input};
use crate::math::{V3, atan2_turns, wide_flat_len, wrap_turns};
use crate::state::{MAX_PLAYERS, Player, World};
use crate::tuning as t;

/// What an iron is doing. The irons are laid out in the record and not yet
/// fired: nothing sets anything but [`IronState::Loose`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum IronState {
    #[default]
    Loose,
    Flying,
    Fast,
    Cut,
}

/// What the far end of an iron's line is fast to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum FarEnd {
    #[default]
    Nothing,
    /// A creature: its slot, the part, and the point on it (`at`).
    Creature,
    /// A point of the ground (`at`).
    Ground,
}

/// One of the two irons and its line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Iron {
    pub state: IronState,
    pub far: FarEnd,
    pub slot: u8,
    pub part: u8,
    /// The far end: in the world, or on a creature's part.
    pub at: V3,
    /// Its flight.
    pub vel: V3,
    /// How much line is paid out.
    pub paid: Fx,
}

/// **The record**: all of the cart that is in the snapshot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cart {
    /// The ground under its middle.
    pub pos: V3,
    /// Flat.
    pub vel: V3,
    /// Which way its nose points, in turns, as an aim is measured.
    pub heading: Fx,
    /// Turns a second.
    pub turn: Fx,
    /// The slope it lies at, a metre of height a metre along and across, raw
    /// fixed point shifted down two ([`slope`]).
    pub pitch: i16,
    pub roll: i16,
    /// Frames open, nought shut.
    pub open: u16,
    /// Whether there is one at all.
    pub there: bool,
    pub opening: bool,
    /// A bit a seat: who has a hauling line.
    pub hauling: u8,
    /// A bit a seat: who is lashed to the mast.
    pub lashed: u8,
    pub irons: [Iron; 2],
}

const _: () = assert!(core::mem::size_of::<Cart>() <= 128);
const _: () = assert!(MAX_PLAYERS <= 8, "a bit a seat in a byte");

/// A stored slope, as a number.
pub const fn slope(v: i16) -> Fx {
    Fx::from_raw((v as i32) << 2)
}

fn stored(s: Fx) -> i16 {
    (s.raw() >> 2).clamp(i16::MIN as i32, i16::MAX as i32) as i16
}

/// The steepest the cart lies.
fn steepest() -> Fx {
    t::terrain_steepest()
}

impl Cart {
    /// A cart standing at `at`, shut.
    pub fn new(at: V3, heading: Fx) -> Cart {
        Cart {
            there: true,
            pos: at,
            heading,
            ..Cart::default()
        }
    }

    /// Unit vectors along its length and across it, flat.
    pub fn axes(&self) -> (V3, V3) {
        let (c, s) = (cos_turns(self.heading), sin_turns(self.heading));
        (V3::new(c, Fx::ZERO, s), V3::new(s.neg(), Fx::ZERO, c))
    }

    /// **Where a point of the cart is in the world**: `local` in the cart's
    /// frame (`x` forward, `y` up, `z` to its side). The one function; the
    /// cart's pitch and roll lift the point by their slopes.
    pub fn at(&self, local: V3) -> V3 {
        let (fwd, side) = self.axes();
        let up = local
            .y
            .add(local.x.mul(slope(self.pitch)))
            .add(local.z.mul(slope(self.roll)));
        let mut out = self.pos.add(fwd.scale(local.x)).add(side.scale(local.z));
        out.y = out.y.add(up);
        out
    }

    /// The other way: a point of the world in the cart's frame.
    pub fn local(&self, p: V3) -> V3 {
        let (fwd, side) = self.axes();
        let d = p.sub(self.pos);
        let x = d.x.mul(fwd.x).add(d.z.mul(fwd.z));
        let z = d.x.mul(side.x).add(d.z.mul(side.z));
        let y =
            d.y.sub(x.mul(slope(self.pitch)))
                .sub(z.mul(slope(self.roll)));
        V3::new(x, y, z)
    }

    /// How far open it is, nought to one.
    pub fn openness(&self) -> Fx {
        let all = t::cart_open_frames();
        Fx::ratio((self.open as i32).min(all), all)
    }

    /// How high the engines stand over the deck.
    pub fn engine_high(&self) -> Fx {
        // They rise in the last two thirds of the opening.
        let third = Fx::ratio(1, 3);
        let k = self
            .openness()
            .sub(third)
            .max(Fx::ZERO)
            .div(Fx::ONE.sub(third));
        crate::math::lerp(shape::ENGINE_SHUT, shape::ENGINE_OPEN, k)
    }

    /// **The deck, as a solid of the ground**: the turned rectangle, its top
    /// the sloping plane, going down into the ground. Its box is the box
    /// round all of it.
    pub fn deck(&self) -> Solid {
        let (c, s) = (cos_turns(self.heading), sin_turns(self.heading));
        let (h, w) = (shape::DECK_HALF, shape::DECK_HALF_WIDE);
        let ex = c.abs().mul(h).add(s.abs().mul(w));
        let ez = s.abs().mul(h).add(c.abs().mul(w));
        let mid = self.pos.y.add(shape::DECK);
        let lean = slope(self.pitch)
            .abs()
            .mul(h)
            .add(slope(self.roll).abs().mul(w));
        Solid {
            min: V3::new(
                self.pos.x.sub(ex),
                self.pos.y.sub(shape::DECK).sub(lean),
                self.pos.z.sub(ez),
            ),
            max: V3::new(self.pos.x.add(ex), mid.add(lean), self.pos.z.add(ez)),
            material: crate::arena::Material::Wood,
            shape: Shape::deck(h, w, c, s, slope(self.pitch), slope(self.roll)),
        }
    }

    /// The boxes: the mast, the two engines and the two drums of line.
    fn boxes(&self) -> [Solid; 5] {
        let post = |local: V3, wide: Fx, high: Fx| {
            let at = self.at(local);
            let h = crate::math::half(wide);
            Solid {
                min: V3::new(at.x.sub(h), at.y.sub(SKIN), at.z.sub(h)),
                max: V3::new(at.x.add(h), at.y.add(high), at.z.add(h)),
                material: crate::arena::Material::Wood,
                shape: Shape::Box,
            }
        };
        let high = self.engine_high();
        [
            post(shape::MAST, shape::MAST_WIDE, shape::MAST_HIGH),
            post(shape::ENGINES[0], shape::ENGINE_WIDE, high),
            post(shape::ENGINES[1], shape::ENGINE_WIDE, high),
            post(shape::DRUMS[0], shape::DRUM_WIDE, shape::DRUM_HIGH),
            post(shape::DRUMS[1], shape::DRUM_WIDE, shape::DRUM_HIGH),
        ]
    }

    /// Put it on the ground: its deck and its boxes.
    pub(crate) fn raise(&self, ground: &mut Terrain) {
        if !self.there {
            return;
        }
        let moving = self.vel != V3::ZERO || self.turn != Fx::ZERO;
        ground.set_deck(self.deck());
        for b in self.boxes() {
            ground.raise_moving(b, moving);
        }
    }

    /// **The height, pitch and roll it lies at**, from the ground under each
    /// end of each skid, asked with that end's whole position.
    pub(crate) fn lie(&mut self, ground: &Terrain) {
        let (u, w) = (shape::SKID_HALF, shape::SKID_SIDE);
        let ends = [(u, w), (u, w.neg()), (u.neg(), w), (u.neg(), w.neg())];
        let h = ends.map(|(x, z)| {
            let mut p = self.at(V3::new(x, Fx::ZERO, z));
            p.y = p.y.add(shape::SKID_LOOK);
            ground.floor_below(p)
        });
        let mean = |a: Fx, b: Fx| crate::math::midpoint(a, b);
        let (ahead, astern) = (mean(h[0], h[1]), mean(h[2], h[3]));
        let (right, left) = (mean(h[0], h[2]), mean(h[1], h[3]));
        self.pos.y = mean(ahead, astern);
        let most = steepest();
        let climb = |rise: Fx, run: Fx| stored(rise.div(run.add(run)).clamp(most.neg(), most));
        self.pitch = climb(ahead.sub(astern), u);
        self.roll = climb(right.sub(left), w);
    }

    /// Is something in the way of the end going `ahead`, too high to ride?
    fn blocked(&self, ground: &Terrain, ahead: bool) -> bool {
        let ends = if ahead { shape::PROW } else { shape::STERN };
        ends.iter().any(|&e| {
            let p = self.at(e);
            let mut up = p;
            up.y = up.y.add(t::cart_step());
            ground.ground_under(up).sub(p.y).raw() > t::cart_step().raw()
        })
    }

    /// Is a body standing on it: feet over the deck, at its top or above?
    pub fn under_foot(&self, p: &Player) -> bool {
        let deck = self.deck();
        let high = p.pos.y.sub(deck.deck_top(p.pos.x, p.pos.z));
        deck.over(p.pos.x, p.pos.z, t::body_radius())
            && high.raw() >= SKIN.add(SKIN).neg().raw()
            && high.raw() <= t::body_height().add(Fx::ONE).raw()
    }

    /// Does this body hold on to the deck: standing on it (or on what stands
    /// on it), or hanging from its edge?
    fn holds(&self, p: &Player) -> bool {
        if p.aboard() || p.health <= 0 {
            return false;
        }
        if p.ledge.is_some() {
            let e = p.ledge.edge.at;
            let deck = self.deck();
            let skin = SKIN.add(SKIN);
            return e.y.sub(deck.deck_top(e.x, e.z)).abs().raw() <= t::body_radius().raw()
                && deck.over(e.x, e.z, skin);
        }
        p.grounded && self.under_foot(p)
    }

    /// Into another frame of coordinates.
    pub(crate) fn shift(&mut self, d: V3) {
        if !self.there {
            return;
        }
        self.pos = self.pos.add(d);
        for i in &mut self.irons {
            if i.state != IronState::Loose {
                i.at = i.at.add(d);
            }
        }
    }

    /// Every field of it, for the checksum.
    pub(crate) fn fold(&self, mut put: impl FnMut(i32)) {
        let v = |put: &mut dyn FnMut(i32), v: V3| {
            put(v.x.raw());
            put(v.y.raw());
            put(v.z.raw());
        };
        v(&mut put, self.pos);
        v(&mut put, self.vel);
        put(self.heading.raw());
        put(self.turn.raw());
        put((self.pitch as u16 as u32 | (self.roll as u16 as u32) << 16) as i32);
        put((self.open as u32 | (self.opening as u32) << 16) as i32);
        put(self.hauling as i32 | (self.lashed as i32) << 8);
        for i in &self.irons {
            put(i32::from_le_bytes([
                i.state as u8,
                i.far as u8,
                i.slot,
                i.part,
            ]));
            v(&mut put, i.at);
            v(&mut put, i.vel);
            put(i.paid.raw());
        }
    }
}

/// **The one rule for a line**: from a point of the cart to its far end, with
/// `paid` out. Longer than that, it pulls: which way, flat, and by how much it
/// is over.
pub fn line(on_cart: V3, far: V3, paid: Fx) -> Option<(V3, Fx)> {
    let d = V3::new(far.x.sub(on_cart.x), Fx::ZERO, far.z.sub(on_cart.z));
    let long = wide_flat_len(d);
    let over = long.sub(paid);
    (over.raw() > 0 && long.raw() > 0).then(|| (d.scale(Fx::ONE.div(long)), over))
}

/// `v` brought toward nought by `by`.
fn dragged(v: Fx, by: Fx) -> Fx {
    if v.raw() > by.raw() {
        v.sub(by)
    } else if v.raw() < -by.raw() {
        v.add(by)
    } else {
        Fx::ZERO
    }
}

/// Is `p` within `reach` of a point of the cart, sideways, and level with it?
fn within(p: &Player, at: V3, reach: Fx) -> bool {
    let d = V3::new(p.pos.x.sub(at.x), Fx::ZERO, p.pos.z.sub(at.z));
    wide_flat_len(d).raw() <= reach.raw() && p.pos.y.sub(at.y).abs().raw() <= reach.raw()
}

/// What carrying did to each body this frame: the velocity it keeps if it
/// lets go of the deck.
pub(crate) type Carried = [Option<V3>; MAX_PLAYERS];

impl World {
    /// **A cart on the ground** at `at`, shut, its nose at `heading` (turns).
    /// What `--cart` and a test put there.
    pub fn put_cart(&mut self, at: V3, heading: Fx) {
        let mut cart = Cart::new(at, heading);
        let ground = self.ground_without_the_cart();
        cart.pos.y = ground.floor_below(V3::new(at.x, at.y.add(shape::PUT_LOOK), at.z));
        cart.lie(&ground);
        self.cart = cart;
    }

    /// A cart a few metres ahead of player one, side on (`--cart`).
    pub fn put_cart_ahead(&mut self) {
        let p = self.players[0];
        let ahead = Fx::from_int(t::cart_dev_ahead());
        let fwd = p.facing;
        let side = V3::new(fwd.z.neg(), Fx::ZERO, fwd.x);
        self.put_cart(p.pos.add(fwd.scale(ahead)), atan2_turns(side.z, side.x));
    }

    /// The ground the cart itself lies on.
    fn ground_without_the_cart(&self) -> Terrain {
        if self.valley.on {
            self.valley_ground()
        } else {
            Terrain::bare(self.arena.get())
        }
    }

    /// A seat's word to the crew, obeyed if it is within reach of the thing.
    fn crew(&mut self, seat: usize, word: CrewWord) {
        let p = self.players[seat];
        if !self.cart.there || !self.is_present(seat) || p.health <= 0 || p.aboard() {
            return;
        }
        let cart = self.cart;
        let bit = 1u8 << seat;
        let at_mast = within(&p, cart.at(shape::MAST), t::cart_reach());
        match word {
            CrewWord::Haul => {
                if cart.hauling & bit != 0 {
                    self.cart.hauling &= !bit;
                } else if cart.lashed & bit == 0
                    && !cart.under_foot(&p)
                    && within(&p, cart.at(shape::NOSE), t::cart_haul_reach())
                {
                    self.cart.hauling |= bit;
                }
            }
            CrewWord::Open => {
                if at_mast {
                    self.cart.opening = true;
                }
            }
            CrewWord::Lash => {
                if cart.lashed & bit != 0 {
                    self.cart.lashed &= !bit;
                } else if at_mast {
                    self.cart.lashed |= bit;
                    self.cart.hauling &= !bit;
                }
            }
            // The irons are not in yet: the words are spoken for.
            CrewWord::FireOne | CrewWord::FireTwo | CrewWord::CutOne | CrewWord::CutTwo => {}
        }
    }

    /// **The cart's own frame**, before the ground is read or anybody steps:
    /// the words, the opening, the lines' pull, and where that takes it.
    /// Hands back the record as it was, which the riders are carried from.
    pub(crate) fn tend_the_cart(&mut self, wire: &mut [Input; MAX_PLAYERS]) -> Cart {
        if !self.cart.there {
            return self.cart;
        }
        for (i, input) in wire.iter().enumerate() {
            if let Some(Destination::Crew(word)) = input.travel.destination() {
                self.crew(i, word);
            }
        }
        // The lashed may look and turn and use their arms, and not walk.
        for (i, input) in wire.iter_mut().enumerate() {
            let bit = 1u8 << i;
            if self.cart.lashed & bit != 0 {
                if self.players[i].health <= 0 || !self.is_present(i) {
                    self.cart.lashed &= !bit;
                    continue;
                }
                input.bits &= !(Input::W
                    | Input::A
                    | Input::S
                    | Input::D
                    | Input::SPACE
                    | Input::SHIFT
                    | Input::CROUCH);
            }
        }
        let was = self.cart;
        let mut cart = self.cart;
        if cart.opening && (cart.open as i32) < t::cart_open_frames() {
            cart.open += 1;
        }

        // The lines.
        let dt = crate::DT;
        let nose = cart.at(shape::NOSE);
        let mut pull = V3::ZERO;
        for i in 0..MAX_PLAYERS {
            let bit = 1u8 << i;
            if cart.hauling & bit == 0 {
                continue;
            }
            let present = self.is_present(i);
            let p = &mut self.players[i];
            let paid = t::cart_haul_length();
            let taut = line(nose, p.pos, paid);
            // Let go: dead, gone, up on a creature or on the cart itself, or
            // carried off further than a line holds.
            if !present
                || p.health <= 0
                || p.aboard()
                || cart.under_foot(p)
                || taut.is_some_and(|(_, over)| over.raw() > t::cart_haul_snap().raw())
            {
                cart.hauling &= !bit;
                continue;
            }
            p.slow(2, Fx::ratio(t::cart_haul_walk(), 100));
            let Some((dir, over)) = taut else {
                continue;
            };
            let closing = p.vel.dot(dir).sub(cart.vel.dot(dir));
            let force = over
                .mul(t::cart_haul_stiff())
                .add(closing.mul(t::cart_haul_damp()))
                .clamp(Fx::ZERO, t::cart_haul_most());
            pull = pull.add(dir.scale(force));
            // And the hauler is pulled back by it: a share of the stretch,
            // and all of it past what the line gives.
            let back = over
                .mul(t::cart_haul_held())
                .max(over.sub(t::cart_haul_give()));
            p.pos = p.pos.sub(dir.scale(back));
        }

        // The sledge.
        let (fwd, side) = cart.axes();
        let open = cart.openness();
        let drag = crate::math::lerp(t::cart_skid_drag(), t::cart_open_drag(), open);
        let along = pull.dot(fwd);
        let across = pull.dot(side);
        let mut vf = cart.vel.dot(fwd).add(along.mul(dt));
        let mut vs = cart
            .vel
            .dot(side)
            .add(across.mul(t::cart_side_give()).mul(dt));
        vf = dragged(vf, drag.mul(dt));
        vs = vs.sub(vs.mul(t::cart_grip().mul(dt).min(Fx::ONE)));
        vs = dragged(vs, drag.mul(dt));
        let top = t::cart_top_speed();
        vf = vf.clamp(top.neg(), top);
        cart.vel = fwd.scale(vf).add(side.scale(vs));

        // It turns to face the pull, while there is one.
        let want = if pull == V3::ZERO {
            Fx::ZERO
        } else {
            let off = atan2_turns(across, along);
            let most = Fx::ratio(t::cart_turn_most(), 360);
            // A faint pull turns it faintly, and the flukes hold it.
            let strength = crate::math::wide_flat_len(pull)
                .div(t::cart_skid_drag().max(Fx::ONE))
                .min(Fx::ONE);
            wrap_turns(off)
                .mul(t::cart_turn_gain())
                .clamp(most.neg(), most)
                .mul(strength)
                .mul(Fx::ONE.sub(open.mul(Fx::ratio(t::cart_open_turn_loss(), 100))))
        };
        cart.turn = cart.turn.add(
            want.sub(cart.turn)
                .mul(t::cart_turn_ease().mul(dt).min(Fx::ONE)),
        );
        if want == Fx::ZERO && cart.turn.abs().raw() < t::cart_turn_still().raw() {
            cart.turn = Fx::ZERO;
        }

        if cart.vel != V3::ZERO || cart.turn != Fx::ZERO {
            let ground = self.ground_without_the_cart();
            let mut next = cart;
            next.pos = next.pos.add(cart.vel.scale(dt));
            next.heading = wrap_turns(next.heading.add(cart.turn.mul(dt)));
            if next.blocked(&ground, vf.raw() >= 0) {
                cart.vel = V3::ZERO;
                cart.turn = Fx::ZERO;
            } else {
                next.lie(&ground);
                cart = next;
            }
        }
        self.cart = cart;
        was
    }

    /// **Move everybody holding the deck with it**, by the whole motion, turn
    /// as well as travel, before their own step.
    pub(crate) fn carry_on_cart(&mut self, was: &Cart) -> Carried {
        let mut carried: Carried = [None; MAX_PLAYERS];
        let now = self.cart;
        if !now.there {
            return carried;
        }
        for i in self.drift_seats() {
            if now.lashed & (1 << i) != 0 {
                continue;
            }
            let p = &mut self.players[i];
            if !was.holds(p) {
                continue;
            }
            // The difference of the point's two places, so that the rounding
            // of turning there and back cancels and a rider does not creep.
            let on = was.local(p.pos);
            let step = now.at(on).sub(was.at(on));
            crate::drift::carry(p, step);
            carried[i] = Some(step.scale(Fx::from_int(crate::TICK_HZ as i32)));
        }
        carried
    }

    /// After the step: whoever left the deck keeps its speed, and whoever is
    /// lashed is at their place round the mast, however it bucks.
    pub(crate) fn let_go_of_cart(&mut self, carried: Carried) {
        let cart = self.cart;
        if !cart.there {
            return;
        }
        for i in self.drift_seats() {
            let p = &mut self.players[i];
            if cart.lashed & (1 << i) != 0 {
                let (x, z) = shape::LASH[i];
                p.pos = cart.at(V3::new(x, shape::DECK, z));
                p.vel = V3::ZERO;
                p.grounded = true;
                p.fall_over = p.pos.y;
                continue;
            }
            if let Some(v) = carried[i]
                && !cart.holds(p)
                && !p.grounded
                && !p.aboard()
            {
                p.vel = p.vel.add(v);
            }
        }
    }
}
