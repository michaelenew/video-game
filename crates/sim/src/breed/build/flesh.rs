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
//! **How much, and where, is the genome's** ([`Cut::of`]), so that kinds
//! grow apart and not alike: a jumper is all haunch and a pillar of a leg
//! hardly tapers; a grazer carries its weight in its belly and a hunter in
//! its chest; the fast are tucked up and the heavy are not; a long neck is a
//! wedge with a head on it that looks ahead; a muzzle is what its jaw needs.
//!
//! **It moves no measurement** ([`super::Proportions`] is not touched) and no
//! joint but one ([`root_the_tail`]), so what a body weighs, how it balances and where its feet go are
//! what they were. What changes is what is hit and what hits: the box drawn
//! is the box struck. Every rule is a multiple of the box it reshapes, so a
//! body has the same boxes in the same order in every pose, and one that
//! swells or curls swells its flesh with it.

use super::{Fx, LIMB_NAMES, Part, Proportions, Rig, V3, v3};
use crate::beast::MAX_PARTS;
use crate::breed::bred::TABLE;
use crate::breed::{Build, Diet, Genome, HeadKind, Jaw, Stance, Station};
use crate::tuning;

fn fx(n: i32, d: i32) -> Fx {
    Fx::ratio(n, d)
}

/// The rows of the baked table that wear it. **A row with a skin**
/// (`game::bredskin`) goes in with that skin baked on the new boxes, in one
/// commit; one with none is drawn as its boxes and needs nothing. The set
/// stays apart in outline (`tests/generate.rs`).
const FLESHED: &[usize] = &[
    0, 3, 4, 6, 7, 8, 9, 10, 11, 14, 15, 16, 17, 20, 21, 23, 24, 25, 26, 28, 29, 30, 31, 32,
];

/// **The seam.** The builder makes the hand-written cast, their crossbreeds
/// and the search's candidates too, and those are what they were: a genome is
/// fleshed when it is one of the generator's own rows, whole. A body bred on
/// from one is no longer that row.
pub fn worn_by(g: &Genome) -> bool {
    tuning::bred_flesh()
        && (g.menace.flesh
            || FLESHED
                .iter()
                .any(|&k| TABLE[k].genome.sliders.size == g.sliders.size && TABLE[k].genome == *g))
        || stood_row(g)
}

/// **A hunter's head is heavy**: a body that wears flesh by the gene and bites
/// (teeth, fangs, a maw) has the heavier head, the thicker neck and chest and
/// the fangs a collared one has. The head's weight is a constant here; it
/// should be a function of the body's size and diet (calibration.md).
fn hunter(g: &Genome) -> bool {
    g.menace.flesh && matches!(g.minors.jaw, Jaw::Teeth | Jaw::Fangs | Jaw::Maw) && !listed(g)
}

/// One of the 24 fleshed rows, at any size, with the gene or without it.
fn listed(g: &Genome) -> bool {
    FLESHED.iter().any(|&k| {
        let mut row = TABLE[k].genome;
        row.sliders.size = g.sliders.size;
        row.menace.flesh = g.menace.flesh;
        row == *g
    })
}

/// **A collar**: a frill all the way round the head, on a head heavier than the
/// plan's (the owner, 2026-12-27: 33:5 "looks better with the frill all the way
/// around. It reads more triceratops. You can add a heavier head."). A rule for
/// any frilled body that wears flesh by the gene or on the stand path, and
/// never for the 24 fleshed rows, which stay as they were.
pub(super) fn collared(g: &Genome) -> bool {
    tuning::bred_collar()
        && g.minors.crown == crate::breed::Crown::Frill
        && (g.menace.flesh || stood_row(g))
        && !listed(g)
}

/// DEV, the stand tool only (`breed::stand`, `SHOT_STAND`): **flesh by rule for
/// any genome**. The pass reads everything from the genome (`Cut::of`); only
/// this gate is the table's, so a stood body -- a fresh seed or a row at another
/// length -- is fleshed as the rows are. Off unless a stand knob is set, so the
/// world and the search never see it.
fn stood_row(g: &Genome) -> bool {
    let _ = g;
    tuning::bred_flesh()
        && (tuning::bred_stand() != 0
            || (0..3).any(|i| tuning::bred_stand_slot(i) != 0)
            || tuning::bred_stand_length() != 0)
}

/// The mass where a leg meets the trunk, by station and side.
const ROOTS: [[&str; 2]; super::super::STATIONS] = [
    ["fore.l.root", "fore.r.root"],
    ["midfore.l.root", "midfore.r.root"],
    ["midhind.l.root", "midhind.r.root"],
    ["hind.l.root", "hind.r.root"],
];

/// Whether a part is one of those masses.
pub fn is_root(name: &str) -> bool {
    name.ends_with(".root")
}

/// Boxes kept back from the hips: a muzzle, a frill's root, a lamp, a gland and
/// three looks.
const SPARE: usize = 7;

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
fn trunk(p: &mut Part, deep: Fx, wide: Fx, hang: Fx, room: Fx) {
    let gained = half(p).z.mul(deep.sub(Fx::ONE)).max(Fx::ZERO);
    let gained = gained.add(gained);
    let under = gained.mul(hang).min(room);
    let up = gained.mul(fx(1, 2)).sub(under);
    cut(p, v3(Fx::ONE, wide, deep), v3(Fx::ZERO, Fx::ZERO, up));
}

/// Run a trunk box from `from` to `to` along it, off its own joint.
fn stretch(p: &mut Part, from: Fx, to: Fx) {
    p.shape.min.x = from;
    p.shape.max.x = to;
}

/// How much flesh a genome wears, and where.
struct Cut {
    /// Depth and width of the trunk's three pieces, of the plan's.
    chest: (Fx, Fx),
    belly: (Fx, Fx),
    hips: (Fx, Fx),
    /// How much of a shin's thinning a heavy body is spared.
    stout: Fx,
    /// Thickness of a neck at each end, of the plan's.
    neck: (Fx, Fx),
    /// The head's size, and its muzzle's length and thickness.
    head: Fx,
    muzzle: (Fx, Fx),
    /// The head is tipped level on its neck.
    level: bool,
    /// How steeply a head carried high may look up.
    up: Option<Fx>,
    /// How much of the trunk's length its hips and its chest are.
    ends: (Fx, Fx),
    /// Its legs are the plan's.
    bare_legs: bool,
    /// How much of the plan's width is left it.
    drawn_in: Fx,
}

/// `k` moved a share of the way back to one.
fn spared(k: Fx, share: Fx) -> Fx {
    k.add(Fx::ONE.sub(k).mul(share))
}

impl Cut {
    fn of(g: &Genome, p: &Proportions) -> Cut {
        let one = Fx::ONE;
        let s = &g.sliders;
        // Past the middle of the slider: nought to one.
        let over = |v: Fx, from: Fx| {
            v.sub(from)
                .div(one.sub(from).max(fx(1, 100)))
                .clamp(Fx::ZERO, one)
        };
        let stout = over(s.mass, fx(3, 5)).mul(tuning::bred_stout());
        let tuck = over(s.speed, fx(1, 2)).mul(tuning::bred_tuck());
        let long = g.form.neck > 0;

        let mut chest = tuning::bred_chest_deep();
        let mut belly = tuning::bred_belly_deep();
        let hips = spared(tuning::bred_hips_deep(), stout);
        if g.diet() == Diet::Grazer {
            let moved = chest.sub(one).max(Fx::ZERO).mul(tuning::bred_gut());
            chest = chest.sub(moved);
            belly = belly.add(moved);
        }
        belly = belly.mul(one.sub(tuck));
        // A chest is round enough to be one however flat the plan drew the
        // trunk, and no trunk is shallower than its thickest leg; the rest of
        // it keeps its proportion to that.
        let leg = p.girth.iter().fold(Fx::ZERO, |a, b| a.max(*b));
        let round = p
            .half_w
            .mul(tuning::bred_chest_round())
            .max(leg.mul(fx(3, 2)))
            .div(p.half_h.mul(chest.max(belly)).max(fx(1, 1000)))
            .max(one);
        let wide = tuning::bred_chest_wide();
        let narrow = spared(tuning::bred_hips_wide(), stout);
        let middle = wide.add(narrow).mul(fx(1, 2));

        let grazes = g.minors.jaw == Jaw::Grinder;
        let past = tuning::bred_muzzle();
        let mut cut = Cut {
            chest: (chest.mul(round), wide),
            belly: (
                belly.mul(round),
                if g.diet() == Diet::Grazer {
                    wide
                } else {
                    middle.mul(one.sub(tuck.mul(fx(1, 2))))
                },
            ),
            hips: (hips.mul(round), narrow),
            stout,
            neck: if long {
                (tuning::bred_long_base(), tuning::bred_long_top())
            } else {
                (tuning::bred_neck_base(), tuning::bred_neck_top())
            },
            head: if long { tuning::bred_long_head() } else { one },
            muzzle: (
                if matches!(g.minors.jaw, Jaw::Teeth | Jaw::Beak) {
                    past.mul(tuning::bred_muzzle_teeth())
                } else {
                    past
                },
                if grazes {
                    tuning::bred_muzzle_grazer()
                } else {
                    tuning::bred_muzzle_thick()
                },
            ),
            level: g.stance == Stance::Upright,
            // One held out level looks ahead already.
            up: (g.stance != Stance::Upright
                && (long || matches!(g.head, HeadKind::Raised | HeadKind::Merged)))
            .then(tuning::bred_head_up),
            ends: (tuning::bred_hips_long(), tuning::bred_chest_long()),
            bare_legs: false,
            drawn_in: one,
        };
        // **A trunk broader than it is long** -- a toad, a crab -- is a dome:
        // deepest in the middle, lower and narrower at both ends. The rule
        // for the rest makes a stair of slabs of it, the tallest in front of
        // everything behind the head.
        if p.half_w.add(p.half_w) > p.torso {
            let ends = tuning::bred_broad_ends();
            cut.chest = (tuning::bred_broad_chest(), tuning::bred_broad_front());
            cut.belly = (tuning::bred_broad_belly(), one);
            cut.hips = (tuning::bred_broad_hips(), tuning::bred_broad_rear());
            cut.ends = (ends, ends);
            // And no wider than it is long by much: at nearly twice it was a
            // wall walking sideways on, with a head in the middle of it.
            // One with a tail has a length to be seen by, and a head that is
            // the body's front is as broad as the body.
            if g.segments.tail == crate::breed::Tail::None && g.head != HeadKind::Merged {
                let most = p.torso.mul(tuning::bred_broad_most());
                cut.drawn_in = most.div(p.half_w.add(p.half_w)).min(one);
            }
            for w in [&mut cut.chest.1, &mut cut.belly.1, &mut cut.hips.1] {
                *w = w.mul(cut.drawn_in);
            }
        }
        // **Builds of their own**, behind `bred_own_build`: kinds
        // that came out too like another when every part of them was fuller.
        // The lightest have a bird's legs. What swallows whole is one mass from
        // its mouth to its rump. One with a long neck out of a shell has its
        // bulk in the shell, and stands on bare legs.
        if tuning::bred_own_build() {
            let howdah = p.shell && long && g.stance == Stance::Level;
            cut.bare_legs = s.mass < tuning::bred_light() || howdah;
            if howdah || g.minors.jaw == Jaw::Maw {
                (cut.chest.0, cut.belly.0, cut.hips.0) = (one, one, one);
            }
        }
        cut
    }
}

/// How much of the legs' taper a leg built this way has.
fn taper(g: &Genome, b: Build) -> Fx {
    match b {
        // A body stood up is carried on its legs as a bird is, whatever
        // they are.
        Build::Column if g.stance == Stance::Upright => tuning::bred_flesh_upright(),
        Build::Sprung => tuning::bred_flesh_sprung(),
        Build::Column => tuning::bred_flesh_column(),
        Build::Stub => tuning::bred_flesh_stub(),
        Build::Spade => tuning::bred_flesh_spade(),
        Build::Spindle | Build::Raptorial | Build::Wing => Fx::ONE,
    }
}

/// `k` as far from one as `share` of the way it is.
fn by(k: Fx, share: Fx) -> Fx {
    Fx::ONE.add(k.sub(Fx::ONE).mul(share))
}

/// Reshape a built body.
pub(super) fn fill(g: &Genome, p: &Proportions, r: &mut Rig) {
    let one = Fx::ONE;
    let mut c = Cut::of(g, p);
    let collar = collared(g);
    let heavy = collar || hunter(g);
    if heavy {
        // A heavier head on a thicker neck and a deeper chest.
        let body = tuning::bred_collar_body();
        c.head = c.head.mul(tuning::bred_head_heavy());
        c.neck = (c.neck.0.mul(body), c.neck.1.mul(body));
        c.chest = (c.chest.0.mul(body), c.chest.1.mul(body));
    }
    if g.has_wings() {
        wings(r);
    }
    // What the standing body has between its belly and the floor, a third of
    // it for flesh: read off the posture, so it is the same in every pose.
    let room = r.body.hips.sub(p.half_h).max(Fx::ZERO).mul(fx(1, 3));
    let hang = tuning::bred_flesh_hang();
    let ringed = g.form.trunk > 0 || g.stance == Stance::Limbless;
    let rings = r
        .body
        .parts()
        .iter()
        .filter(|q| q.name.starts_with("seg") || q.name.starts_with("tail"))
        .count()
        .max(1);
    // Where the three pieces of the trunk meet, along it from the root: the
    // plan's are equal thirds, and equal steps read as a stair.
    let third = p.torso.mul(fx(1, 3));
    let front_end = third.mul(fx(1, 2));
    let rear_end = front_end.neg();
    let waist = rear_end.add(p.torso.mul(c.ends.0));
    let ribs = third.add(third).add(front_end).sub(p.torso.mul(c.ends.1));
    let (mut necks, mut ring) = (0, 0);
    let mut head = None;
    let mut jaw = None;
    let mut rear = None;
    let mut plate = None;
    for i in 0..r.body.part_count {
        let part = &mut r.body.parts[i];
        match part.name {
            "haunch" => {
                trunk(part, c.hips.0, c.hips.1, hang, room);
                stretch(part, rear_end, waist);
            }
            "barrel" => {
                trunk(part, c.belly.0, c.belly.1, tuning::bred_belly_hang(), room);
                stretch(part, waist.sub(third), ribs.sub(third));
            }
            // Behind a front segment the shoulders are what joins it on.
            "shoulders" if p.thorax => {
                let deep = c.chest.0.add(c.belly.0).mul(fx(1, 2));
                trunk(part, deep, c.chest.1, hang, room);
                stretch(part, ribs.sub(third).sub(third), front_end);
            }
            "shoulders" => {
                trunk(part, c.chest.0, c.chest.1, hang, room);
                stretch(part, ribs.sub(third).sub(third), front_end);
            }
            "thorax" => cut(part, v3(one, tuning::bred_thorax(), one), V3::ZERO),
            "abdomen" if g.minors.back != crate::breed::Back::Sacs => {
                rear = Some((i, rump(p, part)));
            }
            "neck" => {
                let k = if necks == 0 { c.neck.0 } else { c.neck.1 };
                necks += 1;
                cut(part, v3(one, k, k), V3::ZERO);
            }
            "head" => head = Some(i),
            "jaw" => jaw = Some(i),
            "frill" => plate = Some(i),
            name if ringed && (name.starts_with("seg") || name.starts_with("tail")) => {
                // The rings thin toward the last.
                ring += 1;
                let lost = one.sub(tuning::bred_rings());
                let k = one.sub(lost.mul(Fx::ratio(ring - 1, rings as i32)));
                cut(part, v3(one, k, k), V3::ZERO);
            }
            _ => {}
        }
    }

    if !ringed {
        root_the_tail(p, r, rear);
        backs(g, p, r);
    }
    if !c.bare_legs {
        legs(g, p, &c, r);
    }

    let Some(i) = head else { return };
    if c.level {
        level(r, i);
    }
    if let Some(up) = c.up {
        look_ahead(r, i, up);
    }
    // A collar is the plan's whole disc stood up behind the skull; the rest
    // are swept back into fans.
    // A collared head's muzzle is level or a little down, whatever its neck's pitch
    // is (`BredHeadNose`), so the collar stands up behind it.
    if collar {
        nose(r, i);
    }
    if let Some(k) = plate {
        if collar {
            collar_plate(r, i, k, c.head);
        } else {
            frill(p, r, i, k);
        }
    }
    // The skull, then its muzzle and its jaw.
    let deep = if heavy {
        tuning::bred_head_deep()
    } else {
        Fx::ONE
    };
    cut(
        &mut r.body.parts[i],
        v3(c.head, c.head, c.head.mul(deep)),
        V3::ZERO,
    );
    let skull = r.body.parts[i];
    let h = half(&skull);
    let mid = skull.shape.min.add(skull.shape.max).scale(fx(1, 2));
    // How far it goes past the skull, and how far back into it, so the two
    // are one head.
    let past = h.x.mul(c.muzzle.0);
    let into = h.x.mul(fx(2, 5));
    let thick = c.muzzle.1;
    let long = past.add(into).mul(fx(1, 2));
    let m = v3(long, h.y.mul(thick), h.z.mul(thick));
    let at = v3(
        mid.x.add(h.x).add(past).sub(long),
        mid.y,
        mid.z.sub(h.z.mul(fx(1, 5))),
    );
    let n = r.part(MUZZLE, skull.shape.bone, at.sub(m), at.add(m));
    r.body.axes[n] = r.body.axes[i];
    // **A hunter's teeth** show on a collared head: two fangs hanging from the
    // front of the muzzle (decoration, never hit).
    if heavy
        && tuning::bred_fang() > Fx::ZERO
        && matches!(g.minors.jaw, Jaw::Teeth | Jaw::Fangs | Jaw::Maw)
    {
        let len = h.z.mul(tuning::bred_fang());
        let w = h.x.mul(fx(1, 10));
        let bottom = at.z.sub(m.z);
        for side in [fx(-1, 1), fx(1, 1)] {
            let x = at.x.add(m.x.mul(fx(7, 10)));
            let y = at.y.add(m.y.mul(fx(3, 5)).mul(side));
            let n = r.part(
                "tusk",
                skull.shape.bone,
                v3(x.sub(w), y.sub(w), bottom.sub(len)),
                v3(x.add(w), y.add(w), bottom.add(len.mul(fx(1, 4)))),
            );
            r.body.axes[n] = r.body.axes[i];
        }
    }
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
    // **A grazer's head hung low keeps its nose where the plan had it**, up
    // its neck by its muzzle: it feeds at the floor, and one longer went into
    // every slope it stood facing.
    if g.head == HeadKind::Low && g.minors.jaw == Jaw::Grinder {
        let back = past.mul(tuning::bred_low_tuck());
        let bone = r.body.parts[i].shape.bone;
        for part in r.body.parts[..r.body.part_count].iter_mut() {
            if part.shape.bone == bone && !part.name.starts_with("neck") {
                part.shape.min.x = part.shape.min.x.sub(back);
                part.shape.max.x = part.shape.max.x.sub(back);
            }
        }
        // And the neck's end with it, or it stands out of the face.
        let last = r.body.parts().iter().rposition(|q| q.name == "neck");
        if let Some(k) = last {
            let s = &mut r.body.parts[k].shape;
            s.max.x = s.max.x.sub(back).max(s.min.x.add(back.mul(fx(1, 4))));
        }
    }
}

/// **A wing of skin has as many boxes open as folded, and in the same order.**
/// The plan folds one into four -- the arm's two bones, the hand, the arm's
/// skin -- and opens it into six, a plane and a finger to each of three
/// segments; what is drawn from the boxes at rest had nothing for the last
/// two. Open, it keeps the three planes and the middle finger.
fn wings(r: &mut Rig) {
    let mut to = 0;
    let mut i = 0;
    while i < r.body.part_count {
        let name = r.body.parts[i].name;
        let open = name.starts_with("wing_membrane")
            && i + 5 < r.body.part_count
            && r.body.parts[i + 1].name == name;
        let (keep, seen): (&[usize], usize) = if open { (&[0, 2, 4, 3], 6) } else { (&[0], 1) };
        let mut held = [(r.body.parts[i], r.body.axes[i]); 4];
        for (h, k) in held.iter_mut().zip(keep) {
            *h = (r.body.parts[i + k], r.body.axes[i + k]);
        }
        // The legs know their parts by number.
        for l in r.body.legs[..r.body.leg_count].iter_mut() {
            for part in [&mut l.upper, &mut l.foot] {
                if *part == i {
                    *part = to;
                }
            }
        }
        for (k, h) in held.iter().take(keep.len()).enumerate() {
            (r.body.parts[to + k], r.body.axes[to + k]) = *h;
        }
        to += keep.len();
        i += seen;
    }
    r.body.part_count = to;
}

/// **A collar's plate**: the plan's disc at its full size, stood up behind the
/// skull and leaned back over the neck (`BredCollarLean`), a thick plate
/// with a rim, so that it is seen from the side as a broad sloping shield and
/// from the front as a ring round the head.
fn collar_plate(r: &mut Rig, head: usize, plate: usize, head_k: Fx) {
    let h = half(&r.body.parts[plate]);
    let skull = half(&r.body.parts[head]);
    let u = r.body.axes[head];
    // Stood up in the WORLD's up, not the head's own: a head held up on a raised
    // neck has its own up swung back, and a collar placed by it lay behind the
    // head at the head's height (measured: its top 0.16 m over the head's). Its
    // middle is a head's half-height over the skull's, as the 6 m body whose
    // collar read from the side has it (0.9).
    let world_up = v3(Fx::ZERO, Fx::ONE, Fx::ZERO);
    let level = v3(u.x, Fx::ZERO, u.z);
    let fwd = if level.len() > fx(1, 100) {
        level.normalized()
    } else {
        u
    };
    let lean = tuning::bred_collar_lean();
    let thin = fwd
        .scale(crate::fixed::cos_turns(lean))
        .add(world_up.scale(crate::fixed::sin_turns(lean)));
    let (_, rise) = super::frame(thin);
    // Rooted at the back of the skull (`BredCollarRoot` > 0): its middle is that
    // share of its own height up the plate from the root, so a leaned plate lies
    // back over the neck and not forward over the face.
    let root = tuning::bred_collar_root();
    let from = if root > Fx::ZERO {
        fwd.scale(skull.x.mul(head_k).neg())
            .add(rise.scale(h.z.mul(root)))
    } else {
        fwd.scale(skull.x.mul(fx(-9, 10)))
            .add(world_up.scale(skull.z.mul(tuning::bred_collar_rise())))
    };
    let bone = r.body.parts[plate].shape.bone;
    let tall = h.z;
    // Wide to both sides of the head: `BredCollarSpread` times the head's own
    // width (the plan's disc was three times its head's), never less than the
    // plan's.
    let wide = skull
        .y
        .mul(head_k)
        .mul(tuning::bred_collar_spread())
        .max(h.y);
    let top = r.along("frill", bone, from, thin, v3(h.x.mul(fx(2, 1)), tall, wide));
    r.body.parts.swap(top, plate);
    r.body.axes.swap(top, plate);
    r.body.part_count = top;
}

/// **A frill** stands behind the skull and leans back over the shoulders,
/// narrow where it is rooted, so that the head is seen ahead of it: the
/// plan's was a wall across the neck, and it hid the whole body from in
/// front. It is never wider or taller than a share of the trunk's width.
/// Two boxes: the root, and the plate on it.
fn frill(p: &Proportions, r: &mut Rig, head: usize, plate: usize) {
    let h = half(&r.body.parts[plate]);
    let skull = half(&r.body.parts[head]);
    let most = p.half_w.mul(tuning::bred_frill_cap());
    let wide = h.y.mul(tuning::bred_frill_wide()).min(most);
    let tall = h.z.mul(tuning::bred_frill_tall()).min(most);
    let u = r.body.axes[head];
    let (_, up) = super::frame(u);
    // Its thin way tipped up, so what stands on it tips back.
    let lean = tuning::bred_frill_lean();
    let thin = u
        .scale(crate::fixed::cos_turns(lean))
        .add(up.scale(crate::fixed::sin_turns(lean)));
    let (_, rise) = super::frame(thin);
    let from = u
        .scale(skull.x.mul(fx(-4, 5)))
        .add(up.scale(skull.z.mul(fx(1, 4))));
    let bone = r.body.parts[plate].shape.bone;
    // A third of its height is the root.
    let low = tall.mul(fx(1, 3));
    let high = tall.sub(low);
    // The plate takes the plan's place in the order of parts, and the root
    // the slot that leaves.
    let top = r.along(
        "frill",
        bone,
        from.add(rise.scale(low.add(low).add(high))),
        thin,
        v3(h.x.mul(fx(4, 5)), high, wide),
    );
    r.body.parts.swap(top, plate);
    r.body.axes.swap(top, plate);
    r.body.part_count = top;
    r.along(
        "frill",
        bone,
        from.add(rise.scale(low)),
        thin,
        v3(h.x, low.mul(fx(5, 4)), wide.mul(fx(1, 2))),
    );
}

/// **The rear segment**: the narrow end of the body, held at its front. One
/// with a tail is shorter again, and wears the tail at its end: the plan hung
/// both from the hips, so the tail lay inside the segment, struck and never
/// seen. How far back that end is.
fn rump(p: &Proportions, part: &mut Part) -> Fx {
    let h = half(part);
    let k = tuning::bred_rump();
    let long = if p.tail_len > Fx::ZERO {
        h.x.mul(tuning::bred_rump_tailed())
    } else {
        h.x.mul(k)
    };
    // Its axis points back, so its front is its near end.
    cut(
        part,
        v3(long.div(h.x.max(fx(1, 1000))), k, k),
        v3(long.sub(h.x), Fx::ZERO, Fx::ZERO),
    );
    part.shape.max.x
}

/// **The tail is rooted in the body.** Behind a rear segment its first joint
/// goes to the segment's end (the one joint this pass moves: what sweeps with
/// it reaches that much further back); behind the hips its first piece, which
/// the plan starts a stride behind them, runs up into them.
fn root_the_tail(p: &Proportions, r: &mut Rig, rear: Option<(usize, Fx)>) {
    let Some(first) = r.body.parts().iter().position(|q| q.name == "tail") else {
        return;
    };
    // Where the first joint is, behind the hips.
    let joint = p.tail_len.mul(fx(1, 3));
    if let Some((segment, end)) = rear {
        // `end` is from the segment's own joint, at the haunch's rear; the
        // tail is sunk its own thickness into it.
        let back = end.sub(p.rear_attach).sub(joint).sub(p.tail_th);
        let axis = r.body.axes[segment];
        let bone = r.body.parts[first].shape.bone;
        let b = &mut r.body.bones[bone];
        b.rest = b.rest.add(axis.scale(back.max(Fx::ZERO)));
    } else if !p.shell {
        // (Out of a shell, the tail comes from the shell.)
        let gap = joint.add(p.rear_attach).max(Fx::ZERO).add(p.tail_th);
        let part = &mut r.body.parts[first];
        part.shape.min.x = part.shape.min.x.sub(gap);
    }
}

/// Tip a head on a raised neck toward level, and all that is on it, about the
/// joint it hangs from. The neck's own height sets how far, so a head thrown
/// forward to bite is on its neck's line still.
fn level(r: &mut Rig, head: usize) {
    let bone = r.body.parts[head].shape.bone;
    let keep = Fx::ONE.sub(tuning::bred_head_level());
    for i in 0..r.body.part_count {
        let a = r.body.axes[i];
        if r.body.parts[i].shape.bone == bone && a.y > Fx::ZERO {
            r.body.axes[i] = super::unit(v3(a.x, a.y.mul(keep), a.z));
        }
    }
}

/// **A collared head's own pitch**: every part on its bone (but the collar) is
/// turned to the same slight nose-down, `BredHeadNose` turns below level, along
/// the way it already faces. A head held up on a neck had its muzzle pointing at
/// the sky, 20 to 30 degrees up (measured).
fn nose(r: &mut Rig, head: usize) {
    // Nought is off: the head keeps the pitch its neck and `level` gave it.
    if tuning::bred_head_nose() == Fx::ZERO {
        return;
    }
    let bone = r.body.parts[head].shape.bone;
    // The whole head turns about the bone by the angle that takes its own pitch
    // to the wanted one: horns and tusks keep their place on it.
    let h = r.body.axes[head];
    let (sin0, cos0) = (h.y, Fx::ONE.sub(h.y.mul(h.y)).max(Fx::ZERO).sqrt());
    let want = tuning::bred_head_nose().neg();
    let (sin_t, cos_t) = (crate::fixed::sin_turns(want), crate::fixed::cos_turns(want));
    // sin and cos of the turn, wanted minus own.
    let sin_d = sin_t.mul(cos0).sub(cos_t.mul(sin0));
    let cos_d = cos_t.mul(cos0).add(sin_t.mul(sin0));
    let ahead = super::unit(v3(h.x, Fx::ZERO, h.z));
    for i in 0..r.body.part_count {
        if r.body.parts[i].shape.bone != bone || r.body.parts[i].name == "frill" {
            continue;
        }
        let a = r.body.axes[i];
        let p = super::dot(v3(a.x, Fx::ZERO, a.z), ahead);
        let side = v3(a.x, Fx::ZERO, a.z).sub(ahead.scale(p));
        let up = a.y;
        let p2 = p.mul(cos_d).sub(up.mul(sin_d));
        let up2 = p.mul(sin_d).add(up.mul(cos_d));
        r.body.axes[i] = super::unit(ahead.scale(p2).add(side).add(v3(Fx::ZERO, up2, Fx::ZERO)));
    }
}

/// **A head carried high looks where it is going**, and not at the sky: what
/// it looks up past `up` (the sine) is cut to what `level` keeps, so one that
/// is thrown up in a move goes on moving. Less as it is thrown back to the
/// upright, and not at all past it, or it would flip over in a frame.
fn look_ahead(r: &mut Rig, head: usize, up: Fx) {
    let bone = r.body.parts[head].shape.bone;
    let keep = Fx::ONE.sub(tuning::bred_head_level());
    let ahead = r
        .body
        .parts()
        .iter()
        .position(|q| q.name == "shoulders")
        .map_or(v3(Fx::ONE, Fx::ZERO, Fx::ZERO), |i| r.body.axes[i]);
    let ahead = super::unit(v3(ahead.x, Fx::ZERO, ahead.z));
    for i in 0..r.body.part_count {
        let a = r.body.axes[i];
        if r.body.parts[i].shape.bone != bone || a.y <= up {
            continue;
        }
        let flat = v3(a.x, Fx::ZERO, a.z);
        let forward = super::dot(flat, ahead)
            .div(tuning::bred_head_back())
            .clamp(Fx::ZERO, Fx::ONE);
        let cut = a.y.sub(up).mul(Fx::ONE.sub(keep)).mul(forward);
        let y = a.y.sub(cut);
        if cut <= Fx::ZERO {
            continue;
        }
        let out = Fx::ONE.sub(y.mul(y)).max(Fx::ZERO).sqrt();
        r.body.axes[i] = super::unit(super::unit(flat).scale(out).add(v3(Fx::ZERO, y, Fx::ZERO)));
    }
}

/// **What a back carries stands on its flesh**: a deeper trunk swallowed the
/// sail and the ridge the plan had stood on a thin one, and came out through
/// a shell. They lie along the trunk, on its bone, so their frames are one.
fn backs(g: &Genome, p: &Proportions, r: &mut Rig) {
    let trunk = |q: &&Part| matches!(q.name, "haunch" | "barrel" | "shoulders");
    let far = |of: fn(&Part) -> Fx| {
        r.body
            .parts()
            .iter()
            .filter(trunk)
            .map(of)
            .fold(Fx::ZERO, Fx::max)
    };
    let (top, wide) = (far(|q| q.shape.max.z), far(|q| q.shape.max.y));
    for part in r.body.parts[..r.body.part_count].iter_mut() {
        match part.name {
            "sail" | "ridge" => {
                let tall = part.shape.max.z.sub(part.shape.min.z);
                let least = top.add(tall.mul(tuning::bred_back_shows()));
                let lift = least.sub(part.shape.max.z).max(Fx::ZERO);
                part.shape.min.z = part.shape.min.z.add(lift);
                part.shape.max.z = part.shape.max.z.add(lift);
            }
            // One stood up wears its shell behind it, as a pack.
            "shell" if g.stance != Stance::Upright => {
                let over = p.half_h.mul(tuning::bred_shell_over());
                let s = &mut part.shape;
                s.max.z = s.max.z.max(top.add(over));
                s.max.y = s.max.y.max(wide.add(over));
                s.min.y = s.min.y.min(wide.add(over).neg());
            }
            _ => {}
        }
    }
}

/// The legs. A walking wing's arm is a wing's, and a leg of one piece has no
/// thigh.
fn legs(g: &Genome, p: &Proportions, c: &Cut, r: &mut Rig) {
    let one = Fx::ONE;
    let grounded = |s: &&Station| g.pair(**s).is_some_and(|l| l.role.grounded());
    let rearmost = Station::ALL.iter().rev().find(grounded);
    let foremost = Station::ALL.iter().find(grounded);
    // A mass at every hip where there is room for the boxes; the first and
    // the last pair's where there is not. (The rest is the head's, a frill's
    // and the organs'.)
    let all = r.body.part_count + r.body.leg_count + SPARE <= MAX_PARTS;
    for l in 0..r.body.leg_count {
        let leg = r.body.legs[l];
        if leg.upper == leg.foot {
            continue;
        }
        // A many-legged trunk's are all one pair, a segment each: thigh and
        // shin, and nothing where they meet a ring no wider than they are.
        if g.form.trunk > 0 {
            let build = super::trunk::template(g).and_then(|k| g.limbs[k]);
            let share = build.map_or(one, |b| taper(g, b.build));
            for (part, k) in [
                (leg.upper, tuning::bred_thigh()),
                (leg.foot, tuning::bred_shin()),
            ] {
                let k = by(k, share);
                cut(&mut r.body.parts[part], v3(one, k, k), V3::ZERO);
            }
            continue;
        }
        let name = r.body.parts[leg.upper].name;
        let Some((st, side)) = Station::ALL
            .iter()
            .flat_map(|s| [(s, 0), (s, 1)])
            .find(|&(s, k)| LIMB_NAMES[s.index()][k][0] == name)
        else {
            continue;
        };
        let Some(pair) = g.pair(*st) else { continue };
        // The first pair and the last are what a body is hung from; one
        // between them is lighter.
        let ends = Some(st) == rearmost || Some(st) == foremost;
        let share = if ends {
            taper(g, pair.build)
        } else {
            taper(g, pair.build).mul(tuning::bred_middle())
        };
        let was = half(&r.body.parts[leg.upper]);
        let drives = Some(st) == rearmost;
        let more = if drives {
            by(tuning::bred_drive(), share)
        } else {
            one
        };
        let thigh = by(tuning::bred_thigh(), share).mul(more);
        cut(
            &mut r.body.parts[leg.upper],
            v3(one, thigh, thigh),
            V3::ZERO,
        );
        // However hard the rule pulls, a shin is still seen across a fight.
        let shin = spared(by(tuning::bred_shin(), taper(g, pair.build)), c.stout)
            .max(tuning::bred_shin_least());
        cut(&mut r.body.parts[leg.foot], v3(one, shin, shin), V3::ZERO);
        if !all && !ends {
            continue;
        }
        // The haunch, or the shoulder: down the top of the thigh from the
        // hip, and no bigger than suits the trunk it sits on.
        let mut bulk = was.y.mul(by(tuning::bred_root(), share).mul(more)).min(
            p.half_h
                .mul(c.chest.0.max(c.belly.0))
                .mul(tuning::bred_root_cap()),
        );
        let long = was.x.mul(tuning::bred_root_long());
        // One held out to the side is seen from under and from ahead: deeper
        // than it is long, it is a block hung beside the body.
        let out = g.stance == Stance::Lowslung
            || matches!(pair.build, Build::Spindle | Build::Stub | Build::Spade);
        if out {
            bulk = bulk.min(long.mul(tuning::bred_root_square()));
        }
        // What flies carries its legs light.
        if g.has_wings() {
            bulk = bulk.mul(tuning::bred_root_flier());
        }
        // From a trunk drawn in, it reaches as far further in.
        let gap = p.half_w.mul(one.sub(c.drawn_in)).mul(fx(1, 2));
        let axis = r.body.axes[leg.upper];
        r.along(
            ROOTS[st.index()][side],
            leg.hip,
            axis.scale(long.mul(fx(3, 5)).sub(gap)),
            axis,
            v3(long.add(gap), bulk, bulk.mul(tuning::bred_root_flat())),
        );
    }
}
