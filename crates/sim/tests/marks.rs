//! **The marks the Underfall's kinds leave** (`sim::breed::marks`,
//! `docs/world/creatures/marks.md`): read off the genes, set at the kind's home,
//! kept off the one sign of intent and off every way, standing on dry level
//! ground, the same every time -- and **no byte** of the snapshot.

use sim::Fx;
use sim::breed::bred::TABLE;
use sim::breed::marks::{self, FAR_FROM_INTENT, Kind, Mark};
use sim::breed::world::{KINDS, Pool};
use sim::breed::{Medium, ecology_baked, homes};
use sim::underfall::{layout, signs};

/// Metres between two centimetre points.
fn metres((ax, az): (i32, i32), (bx, bz): (i32, i32)) -> f64 {
    let (dx, dz) = ((ax - bx) as f64, (az - bz) as f64);
    (dx * dx + dz * dz).sqrt() / 100.0
}

/// Metres from a centimetre point to a polyline of centimetre points.
fn from_line(p: (i32, i32), line: &[(i32, i32)]) -> f64 {
    line.windows(2)
        .map(|s| {
            let (a, b) = (
                (s[0].0 as f64, s[0].1 as f64),
                (s[1].0 as f64, s[1].1 as f64),
            );
            let (dx, dz) = (b.0 - a.0, b.1 - a.1);
            let t = (((p.0 as f64 - a.0) * dx + (p.1 as f64 - a.1) * dz) / (dx * dx + dz * dz))
                .clamp(0.0, 1.0);
            let c = (a.0 + dx * t, a.1 + dz * t);
            (((p.0 as f64 - c.0).powi(2) + (p.1 as f64 - c.1).powi(2)).sqrt()) / 100.0
        })
        .fold(f64::MAX, f64::min)
}

fn all() -> Vec<Mark> {
    marks::underfall().collect()
}

/// **From the genes and nothing else**: a kind leaves a den exactly when its
/// genome holds a home on land, and a kind that does not leaves nothing.
#[test]
fn a_den_is_what_a_den_gene_leaves() {
    for (row, kind) in TABLE.iter().enumerate().take(KINDS) {
        let g = &kind.genome;
        let wants = g.mind.den.raw() > 0
            && g.form.medium == Medium::Land
            && !sim::breed::habitat::builds(g);
        assert_eq!(marks::marks_of(row).is_some(), wants, "row {row}");
    }
    let marks = all();
    assert!(!marks.is_empty(), "the Underfall has a kind that dens");
    for m in &marks {
        assert_eq!(m.kind, Kind::Den);
        assert_eq!(m.lives, ecology_baked::PLACED[m.row as usize].lives);
    }
    // Wider for a bigger kind.
    let size = |m: &Mark| TABLE[m.row as usize].genome.sliders.size.raw();
    for a in &marks {
        for b in &marks {
            if size(a) < size(b) {
                assert!(a.width <= b.width);
            }
        }
    }
    println!(
        "{} marks: {}",
        marks.len(),
        marks
            .iter()
            .map(|m| format!(
                "U{:02} {:?} at ({},{}) m, {} cm wide, {}",
                m.row,
                m.kind,
                m.x / 100,
                m.z / 100,
                m.width,
                if m.lives { "fresh" } else { "old" }
            ))
            .collect::<Vec<_>>()
            .join("; ")
    );
}

/// The mouth is two metres behind the den site, away from the feeding ground.
#[test]
fn every_mark_is_at_its_kinds_den() {
    for m in all() {
        let (hx, hz) = homes::den(m.row as usize);
        let d = metres((m.x, m.z), (hx * 100, hz * 100));
        assert!(
            (1.5..=2.5).contains(&d),
            "U{:02} is {d} m from its home",
            m.row
        );
    }
}

/// The guard waits at the second ford. An intruder at its den must still
/// be within the half of the leash where the guard fights hardest.
#[test]
fn the_ford_guard_can_defend_its_den() {
    let row = homes::FORD_GUARD;
    let (x, z) = homes::home(row);
    assert_eq!((x, z), (48, 394), "the post at the lip of the ford");
    let den = marks::marks_of(row).expect("the ford guard keeps a den");
    let (length, _) = sim::breed::world::size_of(row);
    let leash = length.mul(TABLE[row].genome.mind.den);
    let distance = metres((x * 100, z * 100), (den.x, den.z));
    assert!(distance <= f64::from(leash.to_f32_for_render()) / 2.0);
}

/// **Alone with the sign of intent**: nothing within [`FAR_FROM_INTENT`] metres
/// of the builder's hill (the spiral and its den), none near the herd's trail
/// of signs, and no two marks within ten metres of one another.
#[test]
fn no_mark_crowds_the_sign_of_intent_or_another() {
    let marks = all();
    for m in &marks {
        let d = metres((m.x, m.z), layout::HILL);
        assert!(
            d >= FAR_FROM_INTENT as f64,
            "U{:02} is {d:.0} m from the hill",
            m.row
        );
        for s in signs::SIGNS.iter() {
            let d = metres((m.x, m.z), (s.x, s.z));
            assert!(
                d >= 20.0,
                "U{:02} is {d:.0} m from a sign of the herd",
                m.row
            );
        }
    }
    for (i, a) in marks.iter().enumerate() {
        for b in &marks[i + 1..] {
            assert!(metres((a.x, a.z), (b.x, b.z)) >= 10.0);
        }
    }
}

/// **Off every way**: the three ways over the crossing and the way down the
/// last terrace are a player's route, and a den is not on one.
#[test]
fn no_mark_is_on_a_way() {
    let way_down = [(-2600, 7600), (-2600, 5300)];
    for m in all() {
        let p = (m.x, m.z);
        for (name, line) in [
            ("the main way", &layout::MAIN_WAY[..]),
            ("the other way", &layout::OTHER_WAY[..]),
            ("the west way", &layout::WEST_WAY[..]),
            ("the way down", &way_down[..]),
        ] {
            let d = from_line(p, line);
            assert!(d >= 12.0, "U{:02} is {d:.1} m from {name}", m.row);
        }
    }
}

/// **Dry, level ground**: a mark is drawn on the land, so the land under it
/// holds no water and does not slope by more than half a metre across the
/// mouth.
#[test]
fn every_mark_stands_on_dry_level_ground() {
    let land = layout::land();
    let at = |x: i32, z: i32| land.sample(Fx::from_raw(x * 655), Fx::from_raw(z * 655));
    for m in all() {
        let c = at(m.x, m.z);
        assert!(
            c.water.is_none_or(|w| w.raw() <= c.height.raw() + 1311),
            "U{:02} is in water",
            m.row
        );
        let r = m.width / 2 + 100;
        for (dx, dz) in [(r, 0), (-r, 0), (0, r), (0, -r)] {
            let s = at(m.x + dx, m.z + dz);
            let rise = (s.height.raw() - c.height.raw()).abs();
            assert!(
                rise <= 32768,
                "U{:02} slopes {:.2} m",
                m.row,
                rise as f64 / 65536.0
            );
        }
    }
}

/// **Static**: the same table every time, and not a byte of the pool.
#[test]
fn marks_are_static_and_cost_no_bytes() {
    assert_eq!(all(), all());
    let pool = std::mem::size_of::<Pool>();
    println!("Pool is {pool} B (ceiling 1024)");
    assert!(pool <= 1024);
    // Den marks live on the map. A Reaver's marks live on the animal
    // and leave with it, so a new occupant starts with a clean tally.
    use sim::breed::world::{LIVE, Live};
    const TALLY: usize = size_of::<sim::shadow::Tally>();
    assert_eq!(TALLY, 4);
    assert_eq!(size_of::<Live>(), 116 + TALLY);
    assert_eq!(pool, LIVE * size_of::<Live>() + 48);
    assert_eq!(pool - LIVE * TALLY, 976);
}
