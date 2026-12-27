//! **Body families**: one hand-made skeleton and gait, from which many species
//! are cut by a small table of proportions. In use: the Brackenmaw is a cut of
//! [`hound`], and the Lakestilts are drawn from the wader cut. The wader here
//! is not registered itself: no `SpeciesId`, no `COUNT`.
//!
//! A family is the same machinery a species table is -- [`Bone`]s, [`Part`]s,
//! [`Leg`]s, a [`Pose`] per frame, a [`Species`] the [`Rig`] builds from --
//! with the numbers pulled out into a [`Cut`]. The bones and parts are
//! `const fn`s of a cut, so a species is a cut and one `cut_species!`, the
//! way the Warden is the Ridgeback's tables with its own numbers.
//!
//! This one is the **two-legged wader**: a body on two long legs, a neck of
//! three links and a head with a bill, wings folded and a tail. Its gait is
//! not a baked clip. A baked clip is one species' motion at one set of
//! proportions, and a family exists to be cut at many; so the gait is a
//! function of the cut, solved each frame the way the Siegeshell's feet are
//! (`species/siegeshell/gait.rs`): where each foot is is a function of the
//! cycle's phase, and the leg is a two-link solve to meet it. Fixed point,
//! `Copy` values, no allocation.
//!
//! What the cut is, what it cannot change, and what a species still owns is
//! `docs/world/creatures/notes/body-route-2.md`.

use crate::arena::SKIN;
use crate::beast::{Bone, Leg, NO_PARENT, Part, Pose, Rig, bone, part, paw};
use crate::fixed::{Fx, cos_turns, sin_turns};
use crate::math::{self, V3};
use crate::species::Species;

pub mod entries;
pub mod hound;

/// The bones, by index. The same in every cut of the family.
pub mod b {
    pub const ROOT: usize = 0;
    pub const BODY: usize = 1;
    pub const NECK1: usize = 2;
    pub const NECK2: usize = 3;
    pub const NECK3: usize = 4;
    pub const HEAD: usize = 5;
    pub const BILL: usize = 6;
    pub const TAIL: usize = 7;
    pub const WING_L: usize = 8;
    pub const WING_R: usize = 9;
    pub const THIGH_L: usize = 10;
    pub const SHIN_L: usize = 11;
    pub const PAW_L: usize = 12;
    pub const THIGH_R: usize = 13;
    pub const SHIN_R: usize = 14;
    pub const PAW_R: usize = 15;
    pub const COUNT: usize = 16;
}

/// The parts, by index.
pub mod p {
    pub const BODY: usize = 0;
    pub const NECK1: usize = 1;
    pub const NECK2: usize = 2;
    pub const NECK3: usize = 3;
    pub const HEAD: usize = 4;
    pub const BILL: usize = 5;
    pub const TAIL: usize = 6;
    pub const WING_L: usize = 7;
    pub const WING_R: usize = 8;
    pub const THIGH_L: usize = 9;
    pub const THIGH_R: usize = 10;
    pub const SHANK_L: usize = 11;
    pub const SHANK_R: usize = 12;
    pub const TOES_L: usize = 13;
    pub const TOES_R: usize = 14;
    pub const COUNT: usize = 15;
}

/// **One species of the family, as numbers.** Lengths in centimetres, angles
/// in thousandths of a turn, shares in percent. Nothing else distinguishes
/// two species of a family: not a bone, not a part, not a line of code.
#[derive(Clone, Copy, Debug)]
pub struct Cut {
    pub name: &'static str,
    // ---- legs: two links, bending backward at the middle like a bird's ----
    /// The upper link, hip to the middle joint.
    pub thigh: i32,
    /// The lower link, the middle joint to the ankle.
    pub shank: i32,
    /// The ankle's height over the sole.
    pub ankle: i32,
    /// Half the thickness of the upper link; the lower is three quarters.
    pub girth: i32,
    /// Half the distance between the hips.
    pub hip_span: i32,
    /// How far under the belly the hip joint sits.
    pub hip_drop: i32,
    /// The toes' length and half width.
    pub toe: i32,
    pub toe_wide: i32,
    /// How straight it stands: the legs' reach held, percent.
    pub stand: i32,
    // ---- body ----
    pub body_len: i32,
    pub body_deep: i32,
    pub body_wide: i32,
    pub tail: i32,
    pub wing: i32,
    // ---- neck and head ----
    pub neck: [i32; 3],
    pub neck_girth: i32,
    /// Where each neck link points at rest, from its parent: the S.
    pub neck_pitch: [i32; 3],
    pub head: i32,
    pub head_deep: i32,
    pub head_wide: i32,
    pub head_pitch: i32,
    pub bill: i32,
    pub bill_deep: i32,
    pub bill_wide: i32,
    pub bill_pitch: i32,
    // ---- gait ----
    /// How far one cycle (two steps) carries it: the default of the species'
    /// own `gait_stride` knob.
    pub cycle: i32,
    /// The share of a cycle a foot is on the ground.
    pub duty: i32,
    /// How high a foot is lifted in its swing.
    pub lift: i32,
    /// How far the hips sway side to side.
    pub sway: i32,
    /// How far the head bobs, thousandths of a turn.
    pub bob: i32,
    /// Where the neck, head and bill point at full reach, absolute, thousandths
    /// of a turn (down is negative): a drink is the S drawn out toward this.
    pub drink: i32,
    /// How far the whole body pitches forward over its hips at full reach,
    /// thousandths of a turn; its legs hold. Nought for a body that stays level.
    pub dip: i32,
}

const fn cm(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

const fn turns(milli: i32) -> Fx {
    Fx::ratio(milli, 1000)
}

const fn at(x: i32, y: i32, z: i32) -> V3 {
    V3::new(cm(x), cm(y), cm(z))
}

impl Cut {
    /// The ankle held this far under the hip joint when standing.
    pub const fn hold(&self) -> i32 {
        (self.thigh + self.shank) * self.stand / 100
    }

    /// Where the hips ride over the floor.
    pub const fn hips_at(&self) -> i32 {
        self.ankle + self.hold() + self.hip_drop
    }

    /// The belly's underside over the floor.
    pub const fn belly(&self) -> i32 {
        self.hips_at() - self.hip_drop
    }
}

/// The skeleton of a cut.
pub const fn bones(c: &Cut) -> [Bone; b::COUNT] {
    let mut o = [bone("", NO_PARENT, V3::ZERO, 0); b::COUNT];
    o[b::ROOT] = bone("root", NO_PARENT, at(0, c.hips_at(), 0), 0);
    o[b::BODY] = bone("body", b::ROOT, at(0, c.body_deep / 2 - c.hip_drop, 0), 0);
    o[b::NECK1] = bone(
        "neck1",
        b::BODY,
        at(c.body_len / 2 - 15, c.body_deep / 2 - 25, 0),
        0,
    );
    o[b::NECK2] = bone("neck2", b::NECK1, at(c.neck[0], 0, 0), 0);
    o[b::NECK3] = bone("neck3", b::NECK2, at(c.neck[1], 0, 0), 0);
    o[b::HEAD] = bone("head", b::NECK3, at(c.neck[2], 0, 0), 0);
    o[b::BILL] = bone("bill", b::HEAD, at(c.head, 0, 0), 0);
    o[b::TAIL] = bone("tail", b::BODY, at(-c.body_len / 2 + 10, 5, 0), 0);
    o[b::WING_L] = bone(
        "wing.l",
        b::BODY,
        at(0, c.body_deep / 2 - 10, -c.body_wide / 2),
        -1,
    );
    o[b::WING_R] = bone(
        "wing.r",
        b::BODY,
        at(0, c.body_deep / 2 - 10, c.body_wide / 2),
        1,
    );
    o[b::THIGH_L] = bone("thigh.l", b::ROOT, at(0, -c.hip_drop, -c.hip_span), -1);
    o[b::SHIN_L] = bone("shin.l", b::THIGH_L, at(0, -c.thigh, 0), -1);
    o[b::PAW_L] = paw("paw.l", b::SHIN_L, at(0, -c.shank, 0), -1);
    o[b::THIGH_R] = bone("thigh.r", b::ROOT, at(0, -c.hip_drop, c.hip_span), 1);
    o[b::SHIN_R] = bone("shin.r", b::THIGH_R, at(0, -c.thigh, 0), 1);
    o[b::PAW_R] = paw("paw.r", b::SHIN_R, at(0, -c.shank, 0), 1);
    o
}

/// The left and right bones a mirrored clip swaps.
pub const MIRROR: [(usize, usize); 4] = [
    (b::WING_L, b::WING_R),
    (b::THIGH_L, b::THIGH_R),
    (b::SHIN_L, b::SHIN_R),
    (b::PAW_L, b::PAW_R),
];

/// The neck, base to tip, for the head's tracking.
pub const NECK_CHAIN: [usize; 4] = [b::NECK1, b::NECK2, b::NECK3, b::HEAD];

/// The boxes of a cut. The body is stood on and its base is soft; the
/// shanks are what breaks.
pub const fn parts(c: &Cut) -> [Part; p::COUNT] {
    let z = cm(0);
    let g = c.neck_girth / 2;
    let lg = c.girth;
    let sg = c.girth * 3 / 4;
    let tt = c.tail / 8 + 2;
    let mut o = [part("", 0, V3::ZERO, V3::ZERO, 0); p::COUNT];
    o[p::BODY] = part(
        "body",
        b::BODY,
        at(-c.body_len / 2, -c.body_deep / 2, -c.body_wide / 2),
        at(c.body_len / 2, c.body_deep / 2, c.body_wide / 2),
        0,
    )
    .mountable();
    o[p::NECK1] = part(
        "neck1",
        b::NECK1,
        V3::new(z, cm(-g), cm(-g)),
        at(c.neck[0], g, g),
        0,
    )
    .weak_point();
    o[p::NECK2] = part(
        "neck2",
        b::NECK2,
        V3::new(z, cm(-g), cm(-g)),
        at(c.neck[1], g, g),
        0,
    );
    o[p::NECK3] = part(
        "neck3",
        b::NECK3,
        V3::new(z, cm(-g), cm(-g)),
        at(c.neck[2], g, g),
        0,
    );
    o[p::HEAD] = part(
        "head",
        b::HEAD,
        at(0, -c.head_deep / 2, -c.head_wide / 2),
        at(c.head, c.head_deep / 2, c.head_wide / 2),
        0,
    );
    o[p::BILL] = part(
        "bill",
        b::BILL,
        at(0, -c.bill_deep / 2, -c.bill_wide / 2),
        at(c.bill, c.bill_deep / 2, c.bill_wide / 2),
        0,
    );
    o[p::TAIL] = part("tail", b::TAIL, at(-c.tail, -tt, -tt), at(0, tt, tt), 0);
    o[p::WING_L] = part(
        "wing.l",
        b::WING_L,
        at(-c.wing, -c.body_deep * 4 / 10, -3),
        at(c.wing / 4, c.body_deep / 10, 3),
        0,
    );
    o[p::WING_R] = part(
        "wing.r",
        b::WING_R,
        at(-c.wing, -c.body_deep * 4 / 10, -3),
        at(c.wing / 4, c.body_deep / 10, 3),
        0,
    );
    o[p::THIGH_L] = part(
        "thigh.l",
        b::THIGH_L,
        at(-lg, -c.thigh, -lg),
        at(lg, 0, lg),
        0,
    );
    o[p::THIGH_R] = part(
        "thigh.r",
        b::THIGH_R,
        at(-lg, -c.thigh, -lg),
        at(lg, 0, lg),
        0,
    );
    o[p::SHANK_L] = part(
        "shank.l",
        b::SHIN_L,
        at(-sg, -c.shank, -sg),
        at(sg, 0, sg),
        0,
    )
    .breakable();
    o[p::SHANK_R] = part(
        "shank.r",
        b::SHIN_R,
        at(-sg, -c.shank, -sg),
        at(sg, 0, sg),
        0,
    )
    .breakable();
    o[p::TOES_L] = part(
        "toes.l",
        b::PAW_L,
        at(-c.toe / 5, -c.ankle, -c.toe_wide),
        at(c.toe, 0, c.toe_wide),
        0,
    );
    o[p::TOES_R] = part(
        "toes.r",
        b::PAW_R,
        at(-c.toe / 5, -c.ankle, -c.toe_wide),
        at(c.toe, 0, c.toe_wide),
        0,
    );
    o
}

/// The legs, as the break rules and the lean read them.
pub const LEGS: [Leg; 2] = [
    Leg {
        upper: p::THIGH_L,
        foot: p::SHANK_L,
        hip: b::THIGH_L,
        knee: b::SHIN_L,
        front: true,
        side: -1,
    },
    Leg {
        upper: p::THIGH_R,
        foot: p::SHANK_R,
        hip: b::THIGH_R,
        knee: b::SHIN_R,
        front: true,
        side: 1,
    },
];

/// Declare a species of the family: its cut, its tables, its [`Species`].
/// Its id is the Ridgeback's (the spike registers nothing): the one thing a
/// `Rig` reads through the id is `scale`, which is one there.
#[macro_export]
macro_rules! cut_species {
    ($cut:ident, $bones:ident, $parts:ident, $species:ident, $name:literal, $c:expr) => {
        pub const $cut: $crate::family::Cut = $c;
        pub static $bones: [$crate::beast::Bone; $crate::family::b::COUNT] =
            $crate::family::bones(&$cut);
        pub static $parts: [$crate::beast::Part; $crate::family::p::COUNT] =
            $crate::family::parts(&$cut);
        pub static $species: $crate::species::Species = $crate::species::Species {
            id: $crate::species::SpeciesId::RIDGEBACK,
            name: $name,
            bones: &$bones,
            mirror: &$crate::family::MIRROR,
            neck: &$crate::family::NECK_CHAIN,
            follows: &[0],
            parts: &$parts,
            breakable: $crate::beast::breakables(&$parts),
            legs: &$crate::family::LEGS,
            moves: &[],
            clips: &[],
            stock: $crate::species::Stock {
                idle: 0,
                walk: 0,
                gallop: 0,
                flinch: 0,
                stumble: 0,
                topple: 0,
                dead: 0,
            },
            span: &[],
            rows: 0,
            row: |_| &[],
            own: &[],
            tuned: &[],
            tuned_path: "",
            pack: None,
            fight: &$crate::species::FightDecl::PLAIN,
        };
    };
}

// ---------------------------------------------------------------------------
// The gait: a function of the cut and the phase
// ---------------------------------------------------------------------------

/// `acos`, in turns, of a cosine. (The Siegeshell and the Broodmother each
/// keep a copy; a family is the third reader, and this wants to be `math`'s.)
fn acos_turns(c: Fx) -> Fx {
    let c = c.clamp(Fx::ONE.neg(), Fx::ONE);
    let s = Fx::ONE.sub(c.mul(c)).max(Fx::ZERO).sqrt();
    math::atan2_turns(s, c)
}

/// Put one leg's ankle `dx` ahead of its hip and `lift` off the floor: a
/// two-link solve in the leg's plane, its middle joint behind the line.
fn plant(p: &mut Pose, c: &Cut, left: bool, dx: Fx, lift: Fx) {
    let (hip, shin) = if left {
        (b::THIGH_L, b::SHIN_L)
    } else {
        (b::THIGH_R, b::SHIN_R)
    };
    let (l1, l2) = (cm(c.thigh), cm(c.shank));
    let dy = cm(c.hold()).neg().add(lift);
    let lo = l1.sub(l2).abs().add(SKIN);
    let hi = l1.add(l2).sub(SKIN);
    let d = V3::new(dx, dy, Fx::ZERO).len().clamp(lo, hi);
    let phi = math::atan2_turns(dy, dx);
    let cosine = l1
        .mul(l1)
        .add(d.mul(d))
        .sub(l2.mul(l2))
        .div(l1.mul(d).add(l1.mul(d)));
    let upper = phi.sub(acos_turns(cosine));
    let (kx, ky) = (l1.mul(cos_turns(upper)), l1.mul(sin_turns(upper)));
    let lower = math::atan2_turns(dy.sub(ky), dx.sub(kx));
    // The links hang down at rest, a quarter turn under the +x the angles are
    // measured from.
    let quarter = math::half(math::half(Fx::ONE));
    p.bone[hip] = V3::new(upper.add(quarter), Fx::ZERO, Fx::ZERO);
    p.bone[shin] = V3::new(lower.sub(upper), Fx::ZERO, Fx::ZERO);
}

/// Standing: the S in the neck, the bill down, both feet under the hips.
pub fn stand(c: &Cut) -> Pose {
    let mut p = Pose::rest(b::COUNT);
    for (i, bone) in [b::NECK1, b::NECK2, b::NECK3].into_iter().enumerate() {
        p.bone[bone] = V3::new(turns(c.neck_pitch[i]), Fx::ZERO, Fx::ZERO);
    }
    p.bone[b::HEAD] = V3::new(turns(c.head_pitch), Fx::ZERO, Fx::ZERO);
    p.bone[b::BILL] = V3::new(turns(c.bill_pitch), Fx::ZERO, Fx::ZERO);
    plant(&mut p, c, true, Fx::ZERO, Fx::ZERO);
    plant(&mut p, c, false, Fx::ZERO, Fx::ZERO);
    p
}

/// Where one foot is at `u` through its own cycle: ahead of its hip, and how
/// high it is lifted. On the ground it slides back at the body's pace; in the
/// air it goes forward by a smoothstep with a hump of lift.
fn foot(c: &Cut, cycle: Fx, u: Fx) -> (Fx, Fx) {
    let duty = Fx::ratio(c.duty, 100);
    let stance = cycle.mul(duty);
    let half = math::half(stance);
    if u.raw() < duty.raw() {
        (half.sub(stance.mul(u.div(duty))), Fx::ZERO)
    } else {
        let s = u.sub(duty).div(Fx::ONE.sub(duty));
        let x = stance.mul(math::smoothstep(s)).sub(half);
        (x, cm(c.lift).mul(math::hump(s)))
    }
}

/// **The walk** at `phase` through a cycle, the cycle being `cycle` metres of
/// ground (the species' `gait_stride` knob). Pure: the same cut and phase are
/// the same pose, which is the one property a pose has to have.
pub fn walk(c: &Cut, phase: Fx, cycle: Fx) -> Pose {
    let mut p = stand(c);
    let u = math::wrap_unit(phase);
    let (xl, ll) = foot(c, cycle, u);
    let (xr, lr) = foot(c, cycle, math::wrap_unit(u.add(math::half(Fx::ONE))));
    plant(&mut p, c, true, xl, ll);
    plant(&mut p, c, false, xr, lr);
    // The hips sway to the leg that carries, the head bobs twice a cycle.
    p.hips = V3::new(Fx::ZERO, Fx::ZERO, cm(c.sway).mul(sin_turns(u)));
    let bob = turns(c.bob).mul(cos_turns(u.add(u)));
    p.bone[b::NECK1] = p.bone[b::NECK1].add(V3::new(bob, Fx::ZERO, Fx::ZERO));
    p.bone[b::HEAD] = p.bone[b::HEAD].sub(V3::new(bob, Fx::ZERO, Fx::ZERO));
    p
}

/// The neck drawn out toward its drinking line by `share` (nought standing,
/// one at full reach), the body pitching over its hips as it goes.
fn bent(c: &Cut, share: Fx) -> Pose {
    let mut p = stand(c);
    // The line is measured in the world; the body is pitched under it.
    let down = turns(c.drink + c.dip);
    // Each link's absolute pitch moves `share` of the way to the line; its own
    // is what is left over the link before it.
    let (mut was, mut now) = (Fx::ZERO, Fx::ZERO);
    for (bone, rest) in [
        (b::NECK1, c.neck_pitch[0]),
        (b::NECK2, c.neck_pitch[1]),
        (b::NECK3, c.neck_pitch[2]),
        (b::HEAD, c.head_pitch),
        (b::BILL, c.bill_pitch),
    ] {
        was = was.add(turns(rest));
        let to = was.add(share.mul(down.sub(was)));
        p.bone[bone] = V3::new(to.sub(now), Fx::ZERO, Fx::ZERO);
        now = to;
    }
    let dip = share.mul(turns(c.dip));
    p.bone[b::ROOT] = V3::new(dip.neg(), Fx::ZERO, Fx::ZERO);
    for thigh in [b::THIGH_L, b::THIGH_R] {
        p.bone[thigh] = p.bone[thigh].add(V3::new(dip, Fx::ZERO, Fx::ZERO));
    }
    p
}

/// The bill's tip, in the world, with the creature at `origin`.
pub fn tip(sp: &'static Species, origin: V3, p: &Pose) -> V3 {
    let rig = Rig::build(sp, origin, Fx::ZERO, p);
    let sh = sp.shape(self::p::BILL);
    rig.part_to_world(self::p::BILL, V3::new(sh.max.x, Fx::ZERO, Fx::ZERO))
}

/// **Reach**: draw the neck out until the bill's tip is `target` over the
/// floor, or as low as the cut goes. Returns the pose and where the tip got
/// to. A search of fourteen halvings, each a rig; the same answer everywhere.
pub fn reach(sp: &'static Species, c: &Cut, target: Fx) -> (Pose, Fx) {
    let full = bent(c, Fx::ONE);
    let low = tip(sp, V3::ZERO, &full).y;
    if low.raw() > target.raw() {
        return (full, low);
    }
    let (mut lo, mut hi) = (Fx::ZERO, Fx::ONE);
    for _ in 0..14 {
        let mid = math::midpoint(lo, hi);
        if tip(sp, V3::ZERO, &bent(c, mid)).y.raw() > target.raw() {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let pose = bent(c, hi);
    let y = tip(sp, V3::ZERO, &pose).y;
    (pose, y)
}
