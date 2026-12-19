//! **The low-hunter family**: a long, low four-legged body with a heron's
//! neck, a tail ending in a knob, a ridge of plates and a fan across the
//! shoulders. The second family after the two-legged wader ([`super`]), and
//! built the same way: a [`Cut`] of integers (centimetres) from which the
//! bones, the parts and the legs are `const fn`s, so a species is a cut and a
//! table of which part is worth what.
//!
//! What the family fixes: four legs of two links and a flat paw, a hip-high
//! body in three blocks (hips, spine, chest), a neck of two links and a head,
//! a two-segment tail, three plates down the back and a fan on the chest.
//! What a species owns: the numbers of the cut and its [`Vulns`] (the
//! own-knob each part's multiplier is). Its gait is a pose, solved each frame
//! from the stride phase ([`walk`]), not a baked clip: the cut can change and
//! the gait follows it.
//!
//! The first cut is the Brackenmaw (`species::brackenmaw`,
//! `docs/world/creatures/brackenmaw.md`).

use crate::beast::{Bone, Leg, NO_PARENT, Part, Pose, bone, part, paw};
use crate::fixed::{Fx, sin_turns};
use crate::math::V3;

const fn cm(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

const fn at(x: i32, y: i32, z: i32) -> V3 {
    V3::new(cm(x), cm(y), cm(z))
}

/// The bones, by index. The same in every cut of the family.
pub mod b {
    pub const ROOT: usize = 0;
    pub const SPINE: usize = 1;
    pub const CHEST: usize = 2;
    pub const NECK1: usize = 3;
    pub const NECK2: usize = 4;
    pub const HEAD: usize = 5;
    pub const TAIL1: usize = 6;
    pub const TAIL2: usize = 7;
    pub const FAN: usize = 8;
    pub const SHOULDER_L: usize = 9;
    pub const FOREARM_L: usize = 10;
    pub const SHOULDER_R: usize = 11;
    pub const FOREARM_R: usize = 12;
    pub const THIGH_L: usize = 13;
    pub const SHIN_L: usize = 14;
    pub const THIGH_R: usize = 15;
    pub const SHIN_R: usize = 16;
    pub const FOREPAW_L: usize = 17;
    pub const FOREPAW_R: usize = 18;
    pub const HINDPAW_L: usize = 19;
    pub const HINDPAW_R: usize = 20;
    pub const COUNT: usize = 21;
}

/// The parts, by index.
pub mod p {
    pub const SKULL: usize = 0;
    pub const THROAT: usize = 1;
    pub const NECK: usize = 2;
    pub const PLATE_NECK: usize = 3;
    pub const PLATE_MIDDLE: usize = 4;
    pub const PLATE_TAIL: usize = 5;
    pub const FAN: usize = 6;
    pub const SHOULDERS: usize = 7;
    pub const BARREL: usize = 8;
    pub const BELLY: usize = 9;
    pub const FLANK: usize = 10;
    pub const TAIL_ROOT: usize = 11;
    pub const TAIL_KNOB: usize = 12;
    pub const FORELEG_L: usize = 13;
    pub const FOREFOOT_L: usize = 14;
    pub const FORELEG_R: usize = 15;
    pub const FOREFOOT_R: usize = 16;
    pub const HINDLEG_L: usize = 17;
    pub const HINDFOOT_L: usize = 18;
    pub const HINDLEG_R: usize = 19;
    pub const HINDFOOT_R: usize = 20;
    pub const COUNT: usize = 21;
}

/// **One species of the family, as numbers**, in centimetres and thousandths
/// of a turn.
#[derive(Clone, Copy, Debug)]
pub struct Cut {
    pub name: &'static str,
    /// The hips' height over the floor.
    pub hips: i32,
    /// Hips to the spine's joint, and the spine's to the chest's.
    pub back: [i32; 2],
    /// Half the width between the legs.
    pub wide: i32,
    /// The foreleg's two links, and the paw under the second.
    pub fore: [i32; 3],
    /// The hindleg's two links, and the paw.
    pub hind: [i32; 3],
    /// The neck's two links, the head's length.
    pub neck: [i32; 3],
    pub neck_girth: i32,
    /// The tail's two links.
    pub tail: [i32; 2],
    /// The plates' floors over the ground, neck, middle, tail.
    pub plates: [i32; 3],
    pub plate_thick: i32,
    /// How high the fan stands over its joint, and half its span.
    pub fan: i32,
    pub fan_span: i32,
    /// Gait: how far a stride swings a leg, and how far a foot folds as it
    /// lifts, thousandths of a turn.
    pub swing: i32,
    pub lift: i32,
}

/// The skeleton of a cut.
pub const fn bones(c: &Cut) -> [Bone; b::COUNT] {
    let mut o = [bone("", NO_PARENT, V3::ZERO, 0); b::COUNT];
    o[b::ROOT] = bone("root", NO_PARENT, at(0, c.hips, 0), 0);
    o[b::SPINE] = bone("spine", b::ROOT, at(c.back[0], 10, 0), 0);
    o[b::CHEST] = bone("chest", b::SPINE, at(c.back[1], 5, 0), 0);
    o[b::NECK1] = bone("neck1", b::CHEST, at(15, 5, 0), 0);
    o[b::NECK2] = bone("neck2", b::NECK1, at(c.neck[0], 0, 0), 0);
    o[b::HEAD] = bone("head", b::NECK2, at(c.neck[1], 0, 0), 0);
    o[b::TAIL1] = bone("tail1", b::ROOT, at(-35, -30, 0), 0);
    o[b::TAIL2] = bone("tail2", b::TAIL1, at(-c.tail[0], 0, 0), 0);
    o[b::FAN] = bone("fan", b::CHEST, at(-15, 50, 0), 0);
    o[b::SHOULDER_L] = bone("shoulder.l", b::CHEST, at(0, -15, -c.wide), -1);
    o[b::FOREARM_L] = bone("forearm.l", b::SHOULDER_L, at(0, -c.fore[0], 0), -1);
    o[b::SHOULDER_R] = bone("shoulder.r", b::CHEST, at(0, -15, c.wide), 1);
    o[b::FOREARM_R] = bone("forearm.r", b::SHOULDER_R, at(0, -c.fore[0], 0), 1);
    o[b::THIGH_L] = bone("thigh.l", b::ROOT, at(-20, -10, -c.wide), -1);
    o[b::SHIN_L] = bone("shin.l", b::THIGH_L, at(0, -c.hind[0], 0), -1);
    o[b::THIGH_R] = bone("thigh.r", b::ROOT, at(-20, -10, c.wide), 1);
    o[b::SHIN_R] = bone("shin.r", b::THIGH_R, at(0, -c.hind[0], 0), 1);
    o[b::FOREPAW_L] = paw("forepaw.l", b::FOREARM_L, at(3, -c.fore[1], 0), -1);
    o[b::FOREPAW_R] = paw("forepaw.r", b::FOREARM_R, at(3, -c.fore[1], 0), 1);
    o[b::HINDPAW_L] = paw("hindpaw.l", b::SHIN_L, at(3, -c.hind[1], 0), -1);
    o[b::HINDPAW_R] = paw("hindpaw.r", b::SHIN_R, at(3, -c.hind[1], 0), 1);
    o
}

/// The left and right bones a mirrored clip swaps.
pub const MIRROR: [(usize, usize); 6] = [
    (b::SHOULDER_L, b::SHOULDER_R),
    (b::FOREARM_L, b::FOREARM_R),
    (b::THIGH_L, b::THIGH_R),
    (b::SHIN_L, b::SHIN_R),
    (b::FOREPAW_L, b::FOREPAW_R),
    (b::HINDPAW_L, b::HINDPAW_R),
];

/// The neck, base to tip, for the head's tracking.
pub const NECK_CHAIN: [usize; 3] = [b::NECK1, b::NECK2, b::HEAD];

/// Which bone a move's `Follows` number means: the body, the head, the tail's
/// knob, the right forepaw.
pub const FOLLOWS: [usize; 4] = [b::ROOT, b::HEAD, b::TAIL2, b::FOREPAW_R];

/// Which own-knob each kind of part's damage multiplier is: what a species
/// says about its hide. Indices into the species' own knobs.
#[derive(Clone, Copy, Debug)]
pub struct Vulns {
    pub skull: u16,
    pub throat: u16,
    pub neck: u16,
    pub plate: u16,
    pub fan: u16,
    pub body: u16,
    pub flank: u16,
    pub belly: u16,
    pub tail_root: u16,
    pub tail_knob: u16,
    pub leg: u16,
    pub wrist: u16,
}

/// The boxes of a cut. Armour is solid; the soft places are not, so a swing
/// passes through to them and a body does not stop on them.
pub const fn parts(c: &Cut, v: &Vulns) -> [Part; p::COUNT] {
    let g = c.neck_girth;
    let w = c.wide;
    let pt = c.plate_thick;
    // A plate's box is in the frame of the bone it sits on: its floor height
    // less where that bone is.
    let chest_y = c.hips + 10 + 5;
    let spine_y = c.hips + 10;
    let mut o = [part("", 0, V3::ZERO, V3::ZERO, 0); p::COUNT];
    o[p::SKULL] = part(
        "skull",
        b::HEAD,
        at(0, -11, -11),
        at(c.neck[2], 13, 11),
        v.skull,
    );
    o[p::THROAT] = part(
        "throat",
        b::NECK2,
        at(5, -g - 6, -g),
        at(c.neck[1], -2, g),
        v.throat,
    )
    .soft()
    .weak_point();
    o[p::NECK] = part("neck", b::NECK1, at(0, -g, -g), at(c.neck[0], g, g), v.neck);
    o[p::PLATE_NECK] = part(
        "plate, neck",
        b::CHEST,
        at(-5, c.plates[0] - chest_y, -14),
        at(35, c.plates[0] - chest_y + pt, 14),
        v.plate,
    )
    .breakable();
    o[p::PLATE_MIDDLE] = part(
        "plate, middle",
        b::SPINE,
        at(-25, c.plates[1] - spine_y, -14),
        at(25, c.plates[1] - spine_y + pt, 14),
        v.plate,
    );
    o[p::PLATE_TAIL] = part(
        "plate, tail",
        b::ROOT,
        at(-25, c.plates[2] - c.hips, -12),
        at(25, c.plates[2] - c.hips + pt, 12),
        v.plate,
    );
    o[p::FAN] = part(
        "fan",
        b::FAN,
        at(-3, 0, -c.fan_span),
        at(3, c.fan, c.fan_span),
        v.fan,
    )
    .soft();
    o[p::SHOULDERS] = part(
        "shoulders",
        b::CHEST,
        at(-55, -30, -w - 5),
        at(35, 20, w + 5),
        v.body,
    );
    o[p::BARREL] = part(
        "barrel",
        b::SPINE,
        at(-60, -40, -w - 4),
        at(60, 12, w + 4),
        v.body,
    );
    o[p::BELLY] = part(
        "belly",
        b::SPINE,
        at(-45, -80, -22),
        at(45, -35, 22),
        v.belly,
    )
    .soft()
    .weak_point();
    // The left flank, under the withered leg: soft, on the left side only.
    o[p::FLANK] = part(
        "left flank",
        b::SPINE,
        at(-55, -65, -w - 12),
        at(55, -5, -w + 6),
        v.flank,
    )
    .soft();
    o[p::TAIL_ROOT] = part(
        "tail root",
        b::TAIL1,
        at(-c.tail[0], -9, -9),
        at(5, 9, 9),
        v.tail_root,
    )
    .soft();
    o[p::TAIL_KNOB] = part(
        "tail knob",
        b::TAIL2,
        at(-c.tail[1], -12, -12),
        at(0, 12, 12),
        v.tail_knob,
    );
    o[p::FORELEG_L] = part(
        "left foreleg",
        b::SHOULDER_L,
        at(-8, -c.fore[0], -8),
        at(8, 0, 8),
        v.leg,
    );
    o[p::FOREFOOT_L] = part(
        "left forefoot",
        b::FOREARM_L,
        at(-7, -c.fore[1] - c.fore[2], -7),
        at(10, 0, 7),
        v.leg,
    )
    .breakable();
    o[p::FORELEG_R] = part(
        "right foreleg",
        b::SHOULDER_R,
        at(-9, -c.fore[0], -9),
        at(9, 0, 9),
        v.leg,
    );
    o[p::FOREFOOT_R] = part(
        "right forefoot",
        b::FOREARM_R,
        at(-8, -c.fore[1] - c.fore[2], -8),
        at(14, 0, 8),
        v.wrist,
    );
    o[p::HINDLEG_L] = part(
        "left hindleg",
        b::THIGH_L,
        at(-10, -c.hind[0], -10),
        at(10, 0, 10),
        v.leg,
    );
    o[p::HINDFOOT_L] = part(
        "left hindfoot",
        b::SHIN_L,
        at(-8, -c.hind[1] - c.hind[2], -8),
        at(12, 0, 8),
        v.leg,
    );
    o[p::HINDLEG_R] = part(
        "right hindleg",
        b::THIGH_R,
        at(-10, -c.hind[0], -10),
        at(10, 0, 10),
        v.leg,
    );
    o[p::HINDFOOT_R] = part(
        "right hindfoot",
        b::SHIN_R,
        at(-8, -c.hind[1] - c.hind[2], -8),
        at(12, 0, 8),
        v.leg,
    );
    o
}

/// The legs, as the break rules, the lean and the turn read them.
pub const LEGS: [Leg; 4] = [
    Leg {
        upper: p::FORELEG_L,
        foot: p::FOREFOOT_L,
        hip: b::SHOULDER_L,
        knee: b::FOREARM_L,
        front: true,
        side: -1,
    },
    Leg {
        upper: p::FORELEG_R,
        foot: p::FOREFOOT_R,
        hip: b::SHOULDER_R,
        knee: b::FOREARM_R,
        front: true,
        side: 1,
    },
    Leg {
        upper: p::HINDLEG_L,
        foot: p::HINDFOOT_L,
        hip: b::THIGH_L,
        knee: b::SHIN_L,
        front: false,
        side: -1,
    },
    Leg {
        upper: p::HINDLEG_R,
        foot: p::HINDFOOT_R,
        hip: b::THIGH_R,
        knee: b::SHIN_R,
        front: false,
        side: 1,
    },
];

fn turns(milli: i32) -> Fx {
    Fx::ratio(milli, 1000)
}

/// **The walk** at `phase` through a stride: a diagonal gait, each leg
/// swinging at the hip and folding at the knee as it lifts. A pure function of
/// the cut and the phase. The left foreleg never swings: it is the one a
/// species withers.
pub fn walk(c: &Cut, phase: Fx) -> Pose {
    let mut pose = stand(c, Fx::ZERO);
    let u = crate::math::wrap_unit(phase);
    let swing = turns(c.swing);
    let lift = turns(c.lift);
    let half = crate::math::half(Fx::ONE);
    // Front left with hind right, front right with hind left, half a stride
    // apart.
    let legs = [
        (b::SHOULDER_L, b::FOREARM_L, Fx::ZERO, true),
        (b::THIGH_R, b::SHIN_R, Fx::ZERO, false),
        (b::SHOULDER_R, b::FOREARM_R, half, true),
        (b::THIGH_L, b::SHIN_L, half, false),
    ];
    for (hip, knee, offset, front) in legs {
        if hip == b::SHOULDER_L {
            // The withered one never swings: the species' lame layer carries
            // it folded.
            continue;
        }
        let s = sin_turns(crate::math::wrap_unit(u.add(offset)));
        let lifted = s.max(Fx::ZERO);
        let sign = if front { Fx::ONE.neg() } else { Fx::ONE };
        pose.bone[hip].x = swing.mul(s).mul(sign);
        pose.bone[knee].x = lift.mul(lifted).mul(sign.neg());
    }
    // The head bobs against the front.
    pose.bone[b::NECK1].x = pose.bone[b::NECK1]
        .x
        .add(turns(c.swing / 8).mul(sin_turns(u.add(u))));
    pose
}

/// Standing: the neck carried forward and down by `low` of the way (nought is
/// the neck level, one is the head to its lowest), the tail down.
pub fn stand(c: &Cut, low: Fx) -> Pose {
    let _ = c;
    let mut pose = Pose::rest(b::COUNT);
    pose.bone[b::NECK1].x = turns(-60).mul(low);
    pose.bone[b::NECK2].x = turns(-90).mul(low);
    pose.bone[b::HEAD].x = turns(-60).mul(low);
    pose.bone[b::TAIL1].x = turns(-30);
    pose
}
