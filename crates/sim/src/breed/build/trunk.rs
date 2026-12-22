//! **The many-legged trunk** (generator A1): a chain of segments with a leg
//! pair on each, built from a [`Form::trunk`] count rather than the four
//! stations. A centipede, a millipede, a velvet worm, a trilobite.
//!
//! The legs are the first walking pair the stations hold, repeated: that
//! pair's length, girth and tip are the template, so every other gene (a
//! claw or a sucker at the foot, a spindle's reach, a stub's squat) still
//! says what a leg is. What the trunk owns is the chain: one bone a segment,
//! the legs hung from it, and how many of them the bone budget can carry.
//!
//! **The budget** is [`MAX_BONES`] = 40. A segment is one bone and a leg is
//! two (a hip and a knee), five a segment, so a kneed trunk is at most
//! [`KNEED_TRUNK`] = 7 segments, 14 legs. A leg of one straight bone is
//! three a segment, so a stiff-legged trunk is at most [`MAX_TRUNK`] = 13
//! segments, **26 legs** -- one bone for the head, one a segment, one a leg:
//! `1 + 13 + 26 = 40`. The builder takes the knee while it can afford it.

use super::*;
use crate::breed::{KNEED_TRUNK, MAX_TRUNK};

const SEG: [&str; 13] = [
    "seg0", "seg1", "seg2", "seg3", "seg4", "seg5", "seg6", "seg7", "seg8", "seg9", "seg10",
    "seg11", "seg12",
];
const LEFT: [[&str; 3]; 13] = [
    ["t0.l", "t0.l.lower", "t0.l.foot"],
    ["t1.l", "t1.l.lower", "t1.l.foot"],
    ["t2.l", "t2.l.lower", "t2.l.foot"],
    ["t3.l", "t3.l.lower", "t3.l.foot"],
    ["t4.l", "t4.l.lower", "t4.l.foot"],
    ["t5.l", "t5.l.lower", "t5.l.foot"],
    ["t6.l", "t6.l.lower", "t6.l.foot"],
    ["t7.l", "t7.l.lower", "t7.l.foot"],
    ["t8.l", "t8.l.lower", "t8.l.foot"],
    ["t9.l", "t9.l.lower", "t9.l.foot"],
    ["t10.l", "t10.l.lower", "t10.l.foot"],
    ["t11.l", "t11.l.lower", "t11.l.foot"],
    ["t12.l", "t12.l.lower", "t12.l.foot"],
];
const RIGHT: [[&str; 3]; 13] = [
    ["t0.r", "t0.r.lower", "t0.r.foot"],
    ["t1.r", "t1.r.lower", "t1.r.foot"],
    ["t2.r", "t2.r.lower", "t2.r.foot"],
    ["t3.r", "t3.r.lower", "t3.r.foot"],
    ["t4.r", "t4.r.lower", "t4.r.foot"],
    ["t5.r", "t5.r.lower", "t5.r.foot"],
    ["t6.r", "t6.r.lower", "t6.r.foot"],
    ["t7.r", "t7.r.lower", "t7.r.foot"],
    ["t8.r", "t8.r.lower", "t8.r.foot"],
    ["t9.r", "t9.r.lower", "t9.r.foot"],
    ["t10.r", "t10.r.lower", "t10.r.foot"],
    ["t11.r", "t11.r.lower", "t11.r.foot"],
    ["t12.r", "t12.r.lower", "t12.r.foot"],
];

/// Where a trunk stands: measured once from the genome, shared by the
/// builder and the gait (which wants the hip's height).
#[derive(Clone, Copy, Debug)]
pub struct Trunk {
    /// Segments.
    pub n: usize,
    /// Each leg has a knee: two bones, not one.
    pub kneed: bool,
    /// Centre to centre, metres.
    pub spacing: Fx,
    /// A leg's length, metres: the template's, no more than three spacings.
    pub leg: Fx,
    /// Half a segment's width and depth.
    pub half_w: Fx,
    pub half_h: Fx,
    /// The root's height over the floor.
    pub root: Fx,
    /// How far out from the flank a foot stands.
    pub out: Fx,
    /// The template pair's station.
    pub station: usize,
}

/// The station whose pair the trunk's legs are copied from: the first one
/// that walks, fore to hind.
pub fn template(g: &Genome) -> Option<usize> {
    (0..super::super::STATIONS).find(|&i| g.limbs[i].is_some_and(|l| l.role.grounded()))
}

/// Measure a trunk. `None` when the genome has no trunk.
pub fn measure(g: &Genome, p: &Proportions) -> Option<Trunk> {
    if g.form.trunk == 0 {
        return None;
    }
    let n = (g.form.trunk as usize).clamp(2, MAX_TRUNK);
    let kneed = n <= KNEED_TRUNK;
    let station = template(g)?;
    let head = p.head_half.mul(Fx::from_int(2));
    let spacing = p.len.sub(head).div(Fx::from_int(n as i32)).max(fx(1, 100));
    let leg = p.limb[station]
        .min(spacing.mul(Fx::from_int(3)))
        .max(fx(1, 50));
    // Segments are rings: no wider than they are long, a little deeper for a
    // heavy body.
    let half_w = p
        .len
        .mul(fx(3, 100).add(g.sliders.mass.mul(fx(3, 100))))
        .min(spacing.mul(fx(3, 4)))
        .max(fx(1, 100));
    let half_h = half_w.mul(fx(4, 5));
    // A leg's foot stands three quarters of its length out from the flank,
    // the hip a little over half its length up: nearly straight, as a
    // centipede's is.
    let out = leg.mul(fx(3, 4));
    let reach = leg.mul(fx(19, 20));
    let up = reach
        .mul(reach)
        .sub(out.mul(out))
        .max(Fx::ZERO)
        .sqrt()
        .max(fx(1, 100));
    let root = up.add(half_h.mul(fx(1, 2)));
    Some(Trunk {
        n,
        kneed,
        spacing,
        leg,
        half_w,
        half_h,
        root,
        out,
        station,
    })
}

/// How far into its cycle each leg of a trunk is, left then right: a wave
/// from the rear to the front of the body, `waves` of it along the body at
/// once, the right side half a cycle behind the left (a centipede's).
pub fn offsets(n: usize, k: usize) -> [Fx; 2] {
    let waves = Fx::from_int(((n / 6).max(1)) as i32);
    // A foot lifts when its cycle reaches the stance's end, so the larger
    // its offset the earlier it lifts: the rear leg has the most, and the
    // lifting goes forward from it, a step each.
    let step = wrap(Fx::ratio(k as i32, n as i32).mul(waves));
    [step, wrap(step.add(fx(1, 2)))]
}

fn wrap(x: Fx) -> Fx {
    let w = x.sub(Fx::from_int(x.to_int()));
    if w < Fx::ZERO { w.add(Fx::ONE) } else { w }
}

pub(super) fn build(g: &Genome, d: &Drive, p: &Proportions) -> Body {
    let mut r = Rig::new();
    let t = measure(g, p).expect("a trunk");
    let swell = Fx::ONE.add(d.swell).add(d.curl.mul(fx(1, 6))).max(fx(1, 2));
    let (half_w, half_h) = (t.half_w.mul(swell), t.half_h.mul(swell));
    let hip_h = half_h.mul(fx(1, 2));
    // A foot's own box is kept where the parts allow it: 48 less the head,
    // jaw, crown, ridge and shell.
    let per_seg = if t.kneed { 7 } else { 5 };
    let boxed_feet = per_seg * t.n <= MAX_PARTS - 5;
    r.body.length = p.len;
    r.body.hips = t.root;
    r.body.half_width = half_w;
    let root = r.bone(
        "root",
        NO_PARENT,
        v3(d.surge, t.root.add(d.lift), Fx::ZERO),
        0,
    );
    let ahead = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);

    // The head, at the front, and its jaw and crown: a trunk's head is the
    // front of its body.
    let head_half = p.head_half;
    let head = r.bone(
        "head",
        root,
        v3(t.spacing.mul(fx(1, 2)).add(head_half), Fx::ZERO, Fx::ZERO),
        0,
    );
    r.along("head", head, V3::ZERO, ahead, v3(head_half, half_h, half_w));
    match g.minors.crown {
        Crown::Horns => {
            r.along(
                "horns",
                head,
                v3(head_half.mul(fx(1, 2)), half_h, Fx::ZERO),
                ahead,
                v3(head_half.mul(fx(1, 2)), head_half.mul(fx(1, 2)), half_w),
            );
        }
        Crown::Crest => {
            r.along(
                "crest",
                head,
                v3(Fx::ZERO, half_h, Fx::ZERO),
                ahead,
                v3(
                    head_half.mul(fx(3, 5)),
                    head_half.mul(fx(1, 2)),
                    head_half.mul(fx(1, 5)),
                ),
            );
        }
        Crown::Feelers | Crown::Frill | Crown::None => {}
    }
    if g.minors.jaw != Jaw::Grinder {
        let gape = d.jaw.mul(fx(1, 8));
        let dir = v3(cos_turns(gape.neg()), sin_turns(gape.neg()), Fx::ZERO);
        r.along(
            "jaw",
            head,
            v3(
                head_half.mul(fx(1, 2)),
                half_h.neg().mul(fx(3, 5)),
                Fx::ZERO,
            )
            .add(dir.scale(head_half.mul(fx(1, 2)))),
            dir,
            v3(
                head_half.mul(fx(3, 5)),
                head_half.mul(fx(1, 4)),
                half_w.mul(fx(3, 5)),
            ),
        );
    }

    // The chain, front to back: each segment a bone a spacing behind the
    // last, yawed a little further round by the wave.
    let mut parent = root;
    let mut yaw = Fx::ZERO;
    let mut first = true;
    for k in 0..t.n {
        let bone = if first {
            root
        } else {
            if let Some((phase, sway)) = d.wave {
                yaw = sin_turns(phase.sub(Fx::ratio(k as i32, 5))).mul(sway);
            }
            // A trunk curling up goes round on itself: a turn along its
            // whole length, the ring a pill millipede rolls into.
            let heading = yaw.add(d.curl.mul(Fx::ratio(k as i32, t.n as i32)));
            let off = v3(
                t.spacing.neg().mul(cos_turns(heading)),
                Fx::ZERO,
                t.spacing.neg().mul(sin_turns(heading)),
            );
            r.bone(SEG[k], parent, off, 0)
        };
        first = false;
        parent = bone;
        let heading = yaw.add(d.curl.mul(Fx::ratio(k as i32, t.n as i32)));
        let dir = v3(cos_turns(heading), Fx::ZERO, sin_turns(heading));
        r.along(
            SEG[k],
            bone,
            V3::ZERO,
            dir,
            v3(t.spacing.mul(fx(11, 20)), half_h, half_w),
        );
        // The pair.
        let girth = p.girth[t.station].min(t.leg.mul(fx(1, 6))).max(fx(1, 200));
        let front = k * 2 < t.n;
        for (side_i, side) in [-1, 1].into_iter().enumerate() {
            let names = if side_i == 0 { LEFT[k] } else { RIGHT[k] };
            let sd = Fx::from_int(side);
            let hip = r.bone(
                names[0],
                bone,
                v3(Fx::ZERO, hip_h.neg(), half_w.mul(sd)),
                side,
            );
            let foot = d.trunk[k][side_i];
            let (swing, lift) = (t.leg.mul(foot.forward), t.leg.mul(foot.lift));
            // From the hip to the foot on the floor.
            let drop = t.root.add(d.lift).sub(hip_h).sub(lift).max(fx(1, 100));
            let to = v3(swing, drop.neg(), t.out.mul(sd));
            let tip_half = v3(girth.mul(fx(3, 2)), girth, girth);
            if t.kneed {
                let reach = vlen(to).min(t.leg);
                let half = t.leg.mul(fx(1, 2));
                let h = half
                    .mul(half)
                    .sub(reach.mul(reach).mul(fx(1, 4)))
                    .max(Fx::ZERO)
                    .sqrt();
                let (_, up) = frame(to);
                let knee_at = to.scale(fx(1, 2)).add(up.scale(h));
                let knee = r.bone(names[1], hip, knee_at, side);
                let lower = to.sub(knee_at);
                let upper_p = r.segment(names[0], hip, knee_at, girth);
                let lower_p = r.segment(names[1], knee, lower, girth);
                if boxed_feet {
                    r.along(names[2], knee, lower, lower, tip_half);
                }
                r.leg(upper_p, lower_p, hip, knee, front, side);
            } else {
                let leg_p = r.segment(names[0], hip, to, girth);
                if boxed_feet {
                    r.along(names[2], hip, to, to, tip_half);
                }
                r.leg(leg_p, leg_p, hip, hip, front, side);
            }
        }
    }
    if g.minors.back == Back::Ridge {
        r.along(
            "ridge",
            root,
            v3(
                t.spacing.mul(Fx::from_int(t.n as i32 / 2)).neg(),
                half_h.mul(fx(4, 3)),
                Fx::ZERO,
            ),
            ahead,
            v3(
                t.spacing.mul(Fx::from_int(t.n as i32)).mul(fx(1, 2)),
                half_h.mul(fx(1, 3)),
                half_w.mul(fx(1, 4)),
            ),
        );
    }
    if p.shell {
        r.along(
            "shell",
            root,
            v3(
                t.spacing.mul(Fx::from_int(t.n as i32 / 2)).neg(),
                half_h.mul(fx(3, 2)),
                Fx::ZERO,
            ),
            ahead,
            v3(
                t.spacing.mul(Fx::from_int(t.n as i32)).mul(fx(1, 2)),
                half_h.mul(fx(1, 2)),
                half_w.mul(fx(11, 10)),
            ),
        );
    }
    if d.yaw != Fx::ZERO {
        turn(&mut r.body, d.yaw);
    }
    r.body
}
