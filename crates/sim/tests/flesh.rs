//! The flesh on a bred body (`sim::breed::build::flesh`): who wears it, and
//! what must hold of one that does.

use sim::V3;
use sim::breed::actor::Actor;
use sim::breed::archetypes::CAST;
use sim::breed::bred::TABLE;
use sim::breed::build::{self, Body, flesh};
use sim::breed::posture;
use sim::breed::strike;
use sim::fixed::Fx;

fn worn() -> Vec<usize> {
    (0..TABLE.len())
        .filter(|&k| flesh::worn_by(&TABLE[k].genome))
        .collect()
}

fn same(a: &Body, b: &Body) -> bool {
    a.part_count == b.part_count
        && (0..a.part_count).all(|i| {
            a.parts[i].name == b.parts[i].name
                && a.parts[i].shape.min == b.parts[i].shape.min
                && a.parts[i].shape.max == b.parts[i].shape.max
                && a.axes[i] == b.axes[i]
        })
}

#[test]
fn the_cast_wears_none_and_a_bred_row_does() {
    for (_, name, g, _) in CAST {
        assert!(!flesh::worn_by(g), "{name}");
        assert!(same(&build::body(g), &build::plan_body(g)), "{name}");
    }
    let worn = worn();
    assert!(!worn.is_empty());
    for k in worn {
        let g = &TABLE[k].genome;
        assert!(
            !same(&build::body(g), &build::plan_body(g)),
            "row {k} is fleshed and no different"
        );
        // One gene off and it is another animal.
        let mut child = *g;
        child.sliders.speed = child.sliders.speed.add(Fx::ratio(1, 100));
        assert!(!flesh::worn_by(&child), "row {k}");
    }
}

/// What is drawn is drawn from the boxes at rest, so a move has the same ones.
#[test]
fn a_fleshed_body_has_the_same_boxes_in_every_frame_of_every_move() {
    for k in worn() {
        let a = Actor::new(&TABLE[k].genome, V3::ZERO, Fx::ZERO);
        let rest = build::body_in(&a.genome, &a.posture);
        assert!(!rest.overflow, "row {k}");
        for (spec, m) in a.kit.iter().flatten() {
            for frame in 0..(spec.startup + spec.active + spec.recovery) {
                let b = strike::body_at(&a.genome, &a.posture, m, spec, frame);
                assert!(!b.overflow, "row {k} {:?} frame {frame}", spec.kind);
                assert!(
                    b.part_count == rest.part_count
                        && b.parts()
                            .iter()
                            .zip(rest.parts())
                            .all(|(x, y)| { x.name == y.name && x.shape.bone == y.shape.bone }),
                    "row {k} {:?} frame {frame}: other boxes than at rest",
                    spec.kind
                );
            }
        }
    }
}

/// Row 17's tail lay inside its rear segment, where nobody saw it.
#[test]
fn a_tail_shows_behind_the_segment_it_comes_out_of() {
    for k in worn() {
        let b = build::body(&TABLE[k].genome);
        let named = |n: &str| b.parts().iter().position(|p| p.name == n);
        let (Some(segment), Some(tail)) = (named("abdomen"), named("tail")) else {
            continue;
        };
        let back = |i: usize| {
            b.corners(i)
                .iter()
                .fold(Fx::from_int(1000), |m, c| m.min(c.x))
        };
        assert!(
            back(tail) < back(segment),
            "row {k}: the tail's first piece ends inside its rear segment"
        );
    }
}

/// A head carried high is tipped level (`flesh::fill`), and a neck swings
/// through the upright in a move: the head must not flip over with it. No
/// more than an eighth of a turn in a frame.
#[test]
fn a_head_tipped_level_does_not_flip() {
    for k in worn() {
        let a = Actor::new(&TABLE[k].genome, V3::ZERO, Fx::ZERO);
        for (spec, m) in a.kit.iter().flatten() {
            let looks = |frame| {
                let b = strike::body_at(&a.genome, &a.posture, m, spec, frame);
                let i = b.parts().iter().position(|p| p.name == "head");
                b.axes[i.expect("a head")]
            };
            let mut was = looks(0);
            for frame in 1..(spec.startup + spec.active + spec.recovery) {
                let now = looks(frame);
                assert!(
                    was.dot(now) > Fx::ratio(7, 10),
                    "row {k} {:?} frame {frame}: its head turned over",
                    spec.kind
                );
                was = now;
            }
        }
    }
}

/// A muzzle is ahead of the skull, and a bite is thrown that much less: what
/// strikes goes no further than the plan's head did.
#[test]
fn a_blow_goes_no_further_than_the_plans() {
    for k in worn() {
        let a = Actor::new(&TABLE[k].genome, V3::ZERO, Fx::ZERO);
        let bare = posture::bare(&a.genome);
        for (spec, m) in a.kit.iter().flatten() {
            if m.delivery != strike::Delivery::Swept || !m.strikers.contains(&"head") {
                continue;
            }
            let whole = strike::kit(&a.genome, &bare).0;
            let same = whole.iter().flatten().find(|(s, _)| s.kind == spec.kind);
            let Some((s, plan)) = same else { continue };
            let far = |q, m, s: &build::MoveSpec| {
                strike::hit_at(&a.genome, q, m, s, s.startup + s.active - 1)
                    .iter()
                    .map(|s| s.at.x.add(s.radius))
                    .fold(Fx::MIN, Fx::max)
            };
            let (mine, plans) = (far(&a.posture, m, spec), far(&bare, plan, s));
            assert!(
                mine <= plans.add(Fx::ratio(1, 10)),
                "row {k} {:?}: {mine:?} m ahead, the plan's {plans:?}",
                spec.kind
            );
        }
    }
}

/// **The flesh gene** (`Menace::flesh`): off, a body is what it was and the
/// rows that wear flesh are the list; on, any body wears it, and a row already
/// on the list is the same body with or without.
#[test]
fn the_flesh_gene_is_off_for_every_row_and_makes_the_rest_wear_it() {
    let list = worn();
    for (k, row) in TABLE.iter().enumerate() {
        let g = row.genome;
        assert!(!g.menace.flesh, "row {k}");
        let mut on = g;
        on.menace.flesh = true;
        if list.contains(&k) {
            // The pose at rest (a jaw's gape, a swell) is drawn from the genome's
            // own hash, which the gene is in, so the boxes move a little; the
            // parts, and who wears flesh, are the row's.
            let (a, b) = (build::body(&on), build::body(&g));
            assert_eq!(a.part_count, b.part_count, "row {k}");
            for i in 0..a.part_count {
                assert_eq!(a.parts[i].name, b.parts[i].name, "row {k}");
            }
            assert!(flesh::worn_by(&on) && flesh::worn_by(&g), "row {k}");
        } else if !build::body(&g).parts().is_empty() && !flesh::worn_by(&g) {
            assert!(flesh::worn_by(&on), "row {k}");
        }
    }
    // A cast member with it on wears flesh and is not the plan's body.
    for (_, name, g, _) in CAST {
        let mut on = *g;
        on.menace.flesh = true;
        assert!(flesh::worn_by(&on), "{name}");
    }
}
