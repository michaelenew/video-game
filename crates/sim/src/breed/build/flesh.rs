//! **Flesh**: the taper a built body wears, on the boxes it is hit by.
//!
//! `build_body` lays a body out in tubes of one thickness -- a leg the same at
//! the hip and the shin, a trunk the same at the chest and the hips -- and a
//! skin can only follow the boxes under it (the owner, 2026-12-23: "all still
//! just glue blocks"). This pass reshapes those boxes by five rules, each true
//! of every plan, all read off the box it is given:
//!
//! 1. a leg is a thick thigh and a thin shin, and the pair that drives a body
//!    -- its rearmost -- is thicker still;
//! 2. a leg meets the trunk in a mass of its own, a haunch or a shoulder;
//! 3. the trunk is deepest at the chest, less at the belly, least at the hips;
//! 4. the neck narrows from the shoulders to the head;
//! 5. the head has a muzzle ahead of the skull, and the jaw runs its length.
//!
//! **It moves no bone and no measurement** ([`super::Proportions`] is not
//! touched), so what a body weighs, how it balances and where its feet go are
//! what they were. What changes is what is hit and what hits: the box drawn
//! is the box struck. Every rule is a multiple of the box it reshapes, so a
//! body has the same boxes in the same order in every pose, and one that
//! swells or curls swells its flesh with it.

use super::{Fx, LIMB_NAMES, Part, Proportions, Rig, V3, v3};
use crate::breed::bred::TABLE;
use crate::breed::{Genome, Station};
use crate::tuning;

fn fx(n: i32, d: i32) -> Fx {
    Fx::ratio(n, d)
}

/// The rows of the baked table that wear it.
const FLESHED: &[usize] = &[7];

/// **The seam.** The builder makes the hand-written cast, their crossbreeds
/// and the search's candidates too, and those are what they were: a genome is
/// fleshed when it is one of the generator's own rows, whole. A body bred on
/// from one is no longer that row.
pub fn worn_by(g: &Genome) -> bool {
    FLESHED
        .iter()
        .any(|&k| TABLE[k].genome.sliders.size == g.sliders.size && TABLE[k].genome == *g)
}

/// The mass where a leg meets the trunk, by station and side.
const ROOTS: [[&str; 2]; super::super::STATIONS] = [
    ["fore.l.root", "fore.r.root"],
    ["midfore.l.root", "midfore.r.root"],
    ["midhind.l.root", "midhind.r.root"],
    ["hind.l.root", "hind.r.root"],
];

/// The muzzle. A name that starts with "head", so what strikes with its head
/// strikes with this.
pub const MUZZLE: &str = "head, muzzle";

/// A box's half-extents, along its axis, across it and up.
fn half(p: &Part) -> V3 {
    p.shape.max.sub(p.shape.min).scale(fx(1, 2))
}

/// Multiply a box about its middle, then slide it `by` in its own frame.
fn cut(p: &mut Part, k: V3, by: V3) {
    let c = p.shape.min.add(p.shape.max).scale(fx(1, 2)).add(by);
    let h = half(p);
    let h = v3(h.x.mul(k.x), h.y.mul(k.y), h.z.mul(k.z));
    p.shape.min = c.sub(h);
    p.shape.max = c.add(h);
}

/// Make a trunk box deeper and wider. Of the depth it gains, a share hangs
/// under it, but never more than `room`: what hangs must clear the floor.
fn trunk(p: &mut Part, deep: Fx, wide: Fx, room: Fx) {
    let gained = half(p).z.mul(deep.sub(Fx::ONE)).max(Fx::ZERO);
    let gained = gained.add(gained);
    let under = gained.mul(tuning::bred_flesh_hang()).min(room);
    let up = gained.mul(fx(1, 2)).sub(under);
    cut(p, v3(Fx::ONE, wide, deep), v3(Fx::ZERO, Fx::ZERO, up));
}

/// Reshape a built body.
pub(super) fn fill(g: &Genome, p: &Proportions, r: &mut Rig) {
    let one = Fx::ONE;
    // A chest is round enough to be one however flat the plan drew the
    // trunk, and the rest of the trunk keeps its proportion to it.
    let deep = tuning::bred_chest_deep();
    let round = p
        .half_w
        .mul(tuning::bred_chest_round())
        .div(p.half_h.mul(deep).max(fx(1, 1000)))
        .max(one);
    let chest = (deep.mul(round), tuning::bred_chest_wide());
    let hips = (
        tuning::bred_hips_deep().mul(round),
        tuning::bred_hips_wide(),
    );
    let belly = (
        tuning::bred_belly_deep().mul(round),
        chest.1.add(hips.1).mul(fx(1, 2)),
    );
    // What the standing body has between its belly and the floor, a third of
    // it for flesh: read off the posture, so it is the same in every pose.
    let room = r.body.hips.sub(p.half_h).max(Fx::ZERO).mul(fx(1, 3));
    let mut necks = 0;
    let mut head = None;
    let mut jaw = None;
    for i in 0..r.body.part_count {
        let part = &mut r.body.parts[i];
        match part.name {
            "haunch" => trunk(part, hips.0, hips.1, room),
            "barrel" => trunk(part, belly.0, belly.1, room),
            "shoulders" => trunk(part, chest.0, chest.1, room),
            "neck" => {
                let k = if necks == 0 {
                    tuning::bred_neck_base()
                } else {
                    tuning::bred_neck_top()
                };
                necks += 1;
                cut(part, v3(one, k, k), V3::ZERO);
            }
            "head" => head = Some(i),
            "jaw" => jaw = Some(i),
            _ => {}
        }
    }

    // The legs. A trunk with no waist to speak of (`build::trunk`) has its
    // own legs, and a walking wing's arm is a wing's.
    let rearmost = Station::ALL
        .iter()
        .rev()
        .find(|s| g.pair(**s).is_some_and(|l| l.role.grounded()))
        .map(|s| s.index());
    let foremost = Station::ALL
        .iter()
        .find(|s| g.pair(**s).is_some_and(|l| l.role.grounded()))
        .map(|s| s.index());
    for l in 0..r.body.leg_count {
        let leg = r.body.legs[l];
        if leg.upper == leg.foot {
            continue;
        }
        let name = r.body.parts[leg.upper].name;
        let Some((st, side)) = (0..super::super::STATIONS)
            .flat_map(|s| [(s, 0), (s, 1)])
            .find(|&(s, k)| LIMB_NAMES[s][k][0] == name)
        else {
            continue;
        };
        let was = half(&r.body.parts[leg.upper]);
        let girth = was.y;
        let drives = Some(st) == rearmost;
        let more = if drives { tuning::bred_drive() } else { one };
        let thigh = tuning::bred_thigh().mul(more);
        cut(
            &mut r.body.parts[leg.upper],
            v3(one, thigh, thigh),
            V3::ZERO,
        );
        let shin = tuning::bred_shin();
        cut(&mut r.body.parts[leg.foot], v3(one, shin, shin), V3::ZERO);
        if !drives && Some(st) != foremost {
            continue;
        }
        // The haunch, or the shoulder: down the top of the thigh from the
        // hip, and never bigger than the trunk it sits on.
        let bulk = girth
            .mul(tuning::bred_root().mul(more))
            .min(p.half_h.mul(chest.0));
        let long = was.x.mul(tuning::bred_root_long());
        let axis = r.body.axes[leg.upper];
        r.along(
            ROOTS[st][side],
            leg.hip,
            axis.scale(long.mul(fx(3, 5))),
            axis,
            v3(long, bulk, bulk.mul(fx(4, 5))),
        );
    }

    // The head.
    if let Some(i) = head {
        let skull = r.body.parts[i];
        let h = half(&skull);
        let c = skull.shape.min.add(skull.shape.max).scale(fx(1, 2));
        // How far it goes past the skull, and how far back into it, so the
        // two are one head.
        let past = h.x.mul(tuning::bred_muzzle());
        let into = h.x.mul(fx(2, 5));
        let thick = tuning::bred_muzzle_thick();
        let long = past.add(into).mul(fx(1, 2));
        let m = v3(long, h.y.mul(thick), h.z.mul(thick));
        let at = v3(
            c.x.add(h.x).add(past).sub(long),
            c.y,
            c.z.sub(h.z.mul(fx(1, 5))),
        );
        let n = r.part(MUZZLE, skull.shape.bone, at.sub(m), at.add(m));
        r.body.axes[n] = r.body.axes[i];
        if let Some(j) = jaw {
            let part = &mut r.body.parts[j];
            // From its hinge to the muzzle's end.
            let long = half(part).x;
            let k = one.add(past.div(long.add(long).max(fx(1, 1000))));
            cut(
                part,
                v3(k, thick.mul(fx(5, 4)).min(one), one),
                v3(past.mul(fx(1, 2)), Fx::ZERO, Fx::ZERO),
            );
        }
    }
}
