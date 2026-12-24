//! **Round 12, SIDES**: the bonus branches' ends, and the first look.
//!
//! 1. **No stone a Novice can reach is a place it cannot leave.** The round-12 blind testers stood
//!    3 to 5 minutes on stones with 70 to 84 m drops beside them and refused a fatal fall (one hand-made
//!    fall cost 524 hp with no warning). From every stand of the course and every tread of the hill that a
//!    Novice reaches by hops and by catches, a way down is asked for: a chain of hops, each a drop
//!    a body takes for nothing (the nine metres a fall is free, `docs/design/` fall damage), each across a
//!    gap it can jump, to the ground it came from. A stone whose only way off is a long fall fails here.
//! 2. **The first look shows the fall alone as the goal.** From the wake spot, the builder's hill (the
//!    one sign of intent) stands well off the fall's bearing, so the two do not seem related.

use sim::underfall::course::{self, APRON, TIER_RUN, Tier};
use sim::underfall::{layout, lip, rent, spray};

/// The most a Novice is lifted by a jump plus the catch of the hands, centimetres (6.25 m measured,
/// `docs/world/underfall-sections.md`), less a quarter metre of margin.
const CATCH_RISE: i32 = 600;
/// The across of a jump at that rise, the least of the movers (6.1 m at +3 m), less a margin.
const CATCH_RUN: i32 = 300;
/// What a fall costs nothing from, centimetres (`LANDING_Y`: nine metres).
const FREE_FALL: i32 = 900;
/// The widest gap a body jumps across going down, centimetres (level: 6.2 m plain, a margin off it).
const DOWN_RUN: i32 = 450;

/// One place to stand: its top, and where it is as a rectangle or a polygon's gap to another.
struct Node {
    name: String,
    top: i32,
    poly: Vec<(i64, i64)>,
}

fn rect(x: (i32, i32), z: (i32, i32)) -> Vec<(i64, i64)> {
    vec![
        (x.0 as i64, z.0 as i64),
        (x.1 as i64, z.0 as i64),
        (x.1 as i64, z.1 as i64),
        (x.0 as i64, z.1 as i64),
    ]
}

/// The nearest two points of two convex outlines, centimetres, by sampling the edges: good to a
/// few centimetres, which is what a margin of tens is for.
fn gap(a: &[(i64, i64)], b: &[(i64, i64)]) -> i32 {
    fn edge_pts(p: &[(i64, i64)]) -> Vec<(f64, f64)> {
        let mut out = Vec::new();
        for i in 0..p.len() {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            for k in 0..=40 {
                let t = k as f64 / 40.0;
                out.push((
                    a.0 as f64 + (b.0 - a.0) as f64 * t,
                    a.1 as f64 + (b.1 - a.1) as f64 * t,
                ));
            }
        }
        out
    }
    fn inside(p: &[(i64, i64)], q: (f64, f64)) -> bool {
        let mut sign = 0.0;
        for i in 0..p.len() {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            let c =
                (b.0 - a.0) as f64 * (q.1 - a.1 as f64) - (b.1 - a.1) as f64 * (q.0 - a.0 as f64);
            if c != 0.0 {
                if sign != 0.0 && (c > 0.0) != (sign > 0.0) {
                    return false;
                }
                sign = c;
            }
        }
        true
    }
    let (pa, pb) = (edge_pts(a), edge_pts(b));
    if inside(a, pb[0]) || inside(b, pa[0]) {
        return 0;
    }
    let mut best = f64::MAX;
    for p in &pa {
        for q in &pb {
            best = best.min((p.0 - q.0).hypot(p.1 - q.1));
        }
    }
    best as i32
}

/// **Every stone of the course and the hill a Novice stands on**, with the ground the way in is from.
fn nodes() -> Vec<Node> {
    let c = course::course();
    let mut out = Vec::new();
    for (i, s) in c.stands.iter().enumerate() {
        // The branches' stones are out of reach (the next test); the pillar is a column under the
        // lookout and no place to stand.
        if matches!(s.tier, Tier::Foot | Tier::Line) && s.sort != course::Sort::Pillar {
            out.push(Node {
                name: format!("course stand {i} ({:?}, {:?})", s.tier, s.sort),
                top: s.top,
                poly: s.poly(),
            });
        }
    }
    // The hill's treads stand only with the high crag laid.
    let heaps = if layout::CRAG_LAID {
        spray::heaps()
    } else {
        Vec::new()
    };
    for h in heaps {
        for (i, l) in h.stands.iter().enumerate() {
            out.push(Node {
                name: format!("{} tread {i}", h.name),
                top: l.top,
                poly: rect(l.x, l.z),
            });
        }
        for (what, l) in [("entry", &h.entry), ("exit", &h.exit)] {
            out.push(Node {
                name: format!("{} {what}", h.name),
                top: l.top,
                poly: rect(l.x, l.z),
            });
        }
    }
    out
}

/// **A way down from every stone a Novice can reach.** The ground is the apron (the course) or the
/// hill's own ground (a tread's way is entered from, and left onto, ground the land makes), both
/// "down" for this test: a stand with a hop-down of at most the free fall onto a stand lower than
/// itself, and so on to a stand that is the lowest of its set, is one whose way down costs nothing.
#[test]
fn every_stone_a_novice_reaches_has_a_way_down_that_costs_nothing() {
    let nodes = nodes();
    let n = nodes.len();
    // Reached: from the apron or the hill's ground, by hops up (Novice tier, or caught).
    let mut reached = vec![false; n];
    for (i, a) in nodes.iter().enumerate() {
        let apron_ring = {
            let (at, r) = (APRON.0, APRON.1);
            (0..32)
                .map(|k| {
                    let t = k as f64 / 32.0 * std::f64::consts::TAU;
                    (
                        at.0 as i64 + (r as f64 * t.cos()) as i64,
                        at.1 as i64 + (r as f64 * t.sin()) as i64,
                    )
                })
                .collect::<Vec<_>>()
        };
        let from_apron = a.top - APRON.2 <= CATCH_RISE && gap(&apron_ring, &a.poly) <= CATCH_RUN;
        // The hill's entries are the ground it is entered from.
        if from_apron || a.name.ends_with("entry") {
            reached[i] = true;
        }
    }
    let mut changed = true;
    while changed {
        changed = false;
        for i in 0..n {
            if !reached[i] {
                continue;
            }
            for j in 0..n {
                if reached[j] {
                    continue;
                }
                let rise = nodes[j].top - nodes[i].top;
                if rise <= CATCH_RISE
                    && rise > -FREE_FALL
                    && gap(&nodes[i].poly, &nodes[j].poly) <= CATCH_RUN
                {
                    reached[j] = true;
                    changed = true;
                }
            }
        }
    }
    let reached_count = reached.iter().filter(|r| **r).count();
    // The hill's treads are most of the stones, and stand only with the high
    // crag laid; the low hill is walked, and the course's own are left.
    let least = if layout::CRAG_LAID { 20 } else { 3 };
    assert!(
        reached_count > least,
        "only {reached_count} stones reached: the graph is wrong"
    );
    // Down: a stone has a way down if a stone no higher than it, reached too, is a drop of at most the free
    // fall across a gap it can jump, or it is a lowest stone (its set's way is the ground).
    let mut fails = Vec::new();
    for i in 0..n {
        if !reached[i] {
            continue;
        }
        let down = (0..n).any(|j| {
            j != i
                && reached[j]
                && nodes[j].top < nodes[i].top
                && nodes[i].top - nodes[j].top <= FREE_FALL
                && gap(&nodes[i].poly, &nodes[j].poly) <= DOWN_RUN
        });
        let ground_low = nodes[i].top - APRON.2 <= FREE_FALL || nodes[i].name.ends_with("entry");
        if !down && !ground_low {
            fails.push(format!(
                "{} (top {} cm) has no stone to drop to within {} cm and {} cm across",
                nodes[i].name, nodes[i].top, FREE_FALL, DOWN_RUN
            ));
        }
    }
    println!("{reached_count} of {n} stones reached");
    assert!(fails.is_empty(), "{:#?}", fails);
    // And the chain ends on the ground: following the lowest drop from each stone reaches a stand
    // no higher than the free fall over its ground, in a bounded number of hops.
    for i in 0..n {
        if !reached[i] {
            continue;
        }
        let mut at = i;
        let mut hops = 0;
        loop {
            if nodes[at].top - APRON.2 <= FREE_FALL || nodes[at].name.ends_with("entry") {
                break;
            }
            let next = (0..n)
                .filter(|&j| {
                    reached[j]
                        && nodes[j].top < nodes[at].top
                        && nodes[at].top - nodes[j].top <= FREE_FALL
                        && gap(&nodes[at].poly, &nodes[j].poly) <= DOWN_RUN
                })
                .min_by_key(|&j| nodes[j].top);
            let Some(j) = next else {
                panic!("{} has no way on down at hop {hops}", nodes[at].name)
            };
            at = j;
            hops += 1;
            assert!(hops < 400, "{} never gets down", nodes[i].name);
        }
    }
    let _ = TIER_RUN;
}

/// **The first look**: from the wake spot, looking at the great fall, the builder's hill (its dome, the
/// broadest of it) is at least this many degrees off the fall's own edge. Before round 12 it stood 16
/// degrees off the fall's bearing and its dome touched the fall's (the owner: "they should not seem related").
const APART_DEGREES: f64 = 10.0;

#[test]
fn from_the_wake_spot_the_builders_hill_is_not_beside_the_fall() {
    let (wx, wz) = (lip::SPAWN_X[0] as f64, 23.8);
    let bearing = |x: f64, z: f64| (x - wx).atan2(z - wz).to_degrees();
    // The fall: its water's two ends at the lid.
    let fall = rent::FALLS[0];
    let (lo, hi) = (
        bearing(fall.x[0] as f64, fall.tip as f64),
        bearing(fall.x[1] as f64, fall.tip as f64),
    );
    // The hill: the dome (the broadest of its mounds) as a disc.
    let hill = layout::hill();
    let dome = hill[0];
    let (hx, hz, hr) = (
        dome.x as f64 / 100.0,
        dome.z as f64 / 100.0,
        dome.radius as f64 / 100.0,
    );
    let d = (hx - wx).hypot(hz - wz);
    let mid = bearing(hx, hz);
    let half = (hr / d).asin().to_degrees();
    let (h_lo, h_hi) = (mid - half, mid + half);
    let apart = if h_lo > hi { h_lo - hi } else { lo - h_hi };
    println!(
        "fall {lo:.1}..{hi:.1} deg; hill {h_lo:.1}..{h_hi:.1} deg ({d:.0} m off); {apart:.1} deg clear, {:.0} m from the fall",
        (hx.powi(2) + (hz - 590.0).powi(2)).sqrt()
    );
    assert!(
        apart >= APART_DEGREES,
        "the hill is {apart:.1} degrees clear of the fall from the wake spot"
    );
    // And it is still far from the fall.
    assert!((hx.powi(2) + (hz - 590.0).powi(2)).sqrt() >= 250.0);
}
