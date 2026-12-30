//! **What grows and lies on the Underfall's ground** (`sim::underfall::growth`,
//! the owner 2026-12-09: "Real life is intricate"): the table is deterministic,
//! natural -- clustered, no two neighbours of a kind alike, nothing in rows --
//! and holds clear what the play needs clear: nothing collides on the take's
//! corridor, the herd's room or loop, the way down's walking line, the carcass
//! or the lines of sight from the places to stand. What a body can hide behind
//! or stand on collides; the rest costs the simulation nothing.

use sim::arena::Shape;
use sim::underfall::growth::{self, Kind, Plant};
use sim::underfall::{HERD_HOME, LOOP, cover, layout};

fn seg_dist(p: (i32, i32), a: (i32, i32), b: (i32, i32)) -> f64 {
    let (px, pz, ax, az, bx, bz) = (
        p.0 as f64, p.1 as f64, a.0 as f64, a.1 as f64, b.0 as f64, b.1 as f64,
    );
    let (dx, dz) = (bx - ax, bz - az);
    let l2 = dx * dx + dz * dz;
    let t = if l2 == 0.0 {
        0.0
    } else {
        (((px - ax) * dx + (pz - az) * dz) / l2).clamp(0.0, 1.0)
    };
    ((px - ax - dx * t).powi(2) + (pz - az - dz * t).powi(2)).sqrt()
}

fn hard() -> Vec<Plant> {
    growth::table().iter().filter(|p| p.hard).copied().collect()
}

/// The table is the same every time and has every kind in it.
#[test]
fn the_table_is_deterministic_and_has_every_kind() {
    let a = growth::table();
    for k in growth::KINDS {
        let n = a.iter().filter(|p| p.kind == k).count();
        assert!(n >= 20, "{k:?}: only {n}");
    }
    // Landmarks: a few trees much bigger than the rest.
    let big = a
        .iter()
        .filter(|p| p.kind == Kind::Tree && p.h >= 2600)
        .count();
    assert!((3..=60).contains(&big), "{big} landmark trees");
    // The same solids twice.
    let (x, y) = (growth::solids(), growth::solids());
    assert_eq!(x.len(), y.len());
    for (a, b) in x.iter().zip(&y) {
        assert_eq!((a.min, a.max), (b.min, b.max));
    }
}

/// Only what a body can hide behind or stand on collides, and the small stuff
/// does not.
#[test]
fn only_trunks_boulders_and_big_logs_collide() {
    for p in growth::table() {
        match p.kind {
            Kind::Tree | Kind::Boulder | Kind::Log => {}
            _ => assert!(!p.hard, "{:?} at ({}, {}) collides", p.kind, p.x, p.z),
        }
        if p.kind == Kind::Log && p.hard {
            assert!(p.h >= 55, "a small log collides");
        }
    }
    let solids = growth::solids();
    assert!(solids.len() >= 100, "{} solids", solids.len());
    assert!(
        solids.len() <= 900,
        "{} solids of growth: the sim reads these near a body",
        solids.len()
    );
    for s in &solids {
        assert!(
            !matches!(s.shape, Shape::Box),
            "a ruled box of growth: {s:?}"
        );
    }
    let all = layout::extras(&layout::land());
    for s in &solids {
        assert!(
            all.iter().any(|a| a.min == s.min && a.max == s.max),
            "not in the map"
        );
    }
}

/// **Nothing collides on the take's corridor or the herd's loop and room, the
/// way down's walking line, the carcass, or the lines of sight.**
#[test]
fn nothing_collides_where_play_needs_it_clear() {
    let (hx, hz) = HERD_HOME;
    let loop_pts: Vec<(i32, i32)> =
        std::iter::once((hx + sim::underfall::DEN.0, hz + sim::underfall::DEN.1))
            .chain(LOOP.iter().map(|&(dx, dz)| (hx + dx, hz + dz)))
            .map(|(x, z)| (x * 100, z * 100))
            .collect();
    let line = growth::walking_line();
    let herd = (hx * 100, hz * 100);
    let body = ((hx + 10) * 100, (hz - 35) * 100);
    let mut checked = 0;
    for p in hard() {
        let at = (p.x, p.z);
        let r = p.r as f64;
        // The hunter's loop and its drag.
        for w in loop_pts.windows(2) {
            assert!(
                seg_dist(at, w[0], w[1]) > r + 500.0,
                "{:?} at {at:?} is on the take's loop",
                p.kind
            );
        }
        // The corridor from the water to the body (x -3..12, z 88..102).
        assert!(
            !(p.x + p.r > -300 && p.x - p.r < 1200 && p.z + p.r > 8800 && p.z - p.r < 10200),
            "{:?} at {at:?} is in the hunter's corridor",
            p.kind
        );
        // The herd's room and the hunter's: the water from z 100, 48 m across.
        assert!(
            !(p.x + p.r > -4800 && p.x - p.r < 4800 && p.z + p.r > 7600 && p.z - p.r < 15000),
            "{:?} at {at:?} is in the herd's room",
            p.kind
        );
        // The way down's walking line, and the walk to the bank.
        for w in line.windows(2) {
            assert!(
                seg_dist(at, w[0], w[1]) > r + 300.0,
                "{:?} at {at:?} is on the way down's walking line",
                p.kind
            );
        }
        // The carcass.
        assert!(
            seg_dist(at, (800, 7800), (1400, 7900)) > r + 400.0,
            "{:?} at {at:?} is on the carcass",
            p.kind
        );
        // The places to stand see the herd and the body.
        for &(name, sx, sz) in cover::SPOTS {
            for to in [herd, body] {
                assert!(
                    seg_dist(at, (sx, sz), to) > r + 200.0,
                    "{:?} at {at:?} is on the line from {name}",
                    p.kind
                );
            }
        }
        checked += 1;
    }
    assert!(checked > 100);
}

/// **No two neighbours of a kind alike in size, and no three in a row.**
#[test]
fn nothing_is_alike_or_in_a_row() {
    let t = growth::table();
    // Index by seven-metre squares so that this checks every plant.
    // A stride skipped different rows each time a distant tree moved.
    let cell = |p: &Plant| (p.kind, p.x.div_euclid(700), p.z.div_euclid(700));
    let mut grid = std::collections::HashMap::new();
    for (i, p) in t.iter().enumerate() {
        grid.entry(cell(p)).or_insert_with(Vec::new).push(i);
    }
    let near = |i: usize| {
        let p = &t[i];
        let (kind, x, z) = cell(p);
        let mut out = Vec::new();
        for dx in -1..=1 {
            for dz in -1..=1 {
                if let Some(bucket) = grid.get(&(kind, x + dx, z + dz)) {
                    for &j in bucket {
                        let (a, b) = (t[j].x - p.x, t[j].z - p.z);
                        if j != i && a * a + b * b < 700 * 700 {
                            out.push(j);
                        }
                    }
                }
            }
        }
        out.sort_unstable();
        out
    };
    let (mut alike, mut rows, mut n) = (0, 0, 0);
    let dist =
        |a: &Plant, b: &Plant| (((a.x - b.x) as f64).powi(2) + ((a.z - b.z) as f64).powi(2)).sqrt();
    for i in 0..t.len() {
        n += 1;
        let ns = near(i);
        for &j in &ns {
            let (a, b) = (&t[i], &t[j]);
            if (a.r - b.r).abs() * 20 <= a.r.max(b.r) && (a.h - b.h).abs() * 20 <= a.h.max(b.h) {
                alike += 1;
                eprintln!("alike: {a:?} / {b:?}");
            }
        }
        // The two nearest, on a line through it, spaced alike.
        let mut by: Vec<(f64, usize)> = ns.iter().map(|&j| (dist(&t[i], &t[j]), j)).collect();
        by.sort_by(|a, b| a.0.total_cmp(&b.0));
        if by.len() >= 2 {
            let (a, b, c) = (&t[by[0].1], &t[i], &t[by[1].1]);
            let (ax, az) = ((a.x - b.x) as f64, (a.z - b.z) as f64);
            let (cx, cz) = ((c.x - b.x) as f64, (c.z - b.z) as f64);
            let (la, lc) = ((ax * ax + az * az).sqrt(), (cx * cx + cz * cz).sqrt());
            let cos = (ax * cx + az * cz) / (la * lc);
            if cos < -0.99 && (la - lc).abs() * 10.0 <= la.max(lc) {
                rows += 1;
                eprintln!("in a row: {a:?} / {:?} / {c:?}", t[i]);
            }
        }
    }
    eprintln!("{n} checked: {alike} alike, {rows} in a row");
    assert_eq!(alike, 0, "{alike} neighbours alike in size");
    assert_eq!(rows, 0, "{rows} of three in a row");
}

/// Clumps with gaps: thick where it is damp, thin on the trodden ground.
#[test]
fn it_is_clustered_and_it_follows_the_ground() {
    // Reeds stand at the waterline and nowhere dry.
    let t = growth::table();
    let reeds: Vec<&Plant> = t.iter().filter(|p| p.kind == Kind::Reed).collect();
    assert!(reeds.len() >= 150, "{} reed clumps", reeds.len());
    let mean_damp: i32 =
        reeds.iter().map(|p| growth::damp(p.x, p.z)).sum::<i32>() / reeds.len() as i32;
    assert!(mean_damp > 800, "reeds stand at mean damp {mean_damp}");
    // Bushes: more of them on damp or sheltered ground than on dry open.
    let bushes: Vec<&Plant> = t.iter().filter(|p| p.kind == Kind::Bush).collect();
    let sheltered = bushes
        .iter()
        .filter(|p| growth::lee(p.x, p.z) > 450 || growth::damp(p.x, p.z) > 450)
        .count();
    assert!(
        sheltered * 100 / bushes.len() >= 55,
        "{sheltered} of {} bushes in the lee or the damp",
        bushes.len()
    );
    // Clustering: count of bushes per 12 m cell has a spread, not a plain.
    let mut cells = std::collections::HashMap::new();
    for p in &bushes {
        *cells.entry((p.x / 1200, p.z / 1200)).or_insert(0) += 1;
    }
    let max = cells.values().copied().max().unwrap_or(0);
    let mean = bushes.len() as f64 / cells.len() as f64;
    assert!(
        max as f64 > mean * 2.2,
        "bushes are spread evenly: max {max}, mean {mean:.1}"
    );
    // Trodden ground: held low. The walking line, the loop and the carcass.
    for &(x, z) in &growth::walking_line() {
        assert!(growth::trodden(x, z) >= 800, "({x}, {z}) is not trodden");
    }
    let (hx, hz) = HERD_HOME;
    for (dx, dz) in LOOP {
        assert!(growth::trodden((hx + dx) * 100, (hz + dz) * 100) >= 800);
    }
    // Every field is in range, everywhere.
    for x in (-20000..=20000).step_by(1700) {
        for z in (2600..=40000).step_by(1900) {
            for v in [
                growth::damp(x, z),
                growth::lee(x, z),
                growth::trodden(x, z),
                growth::rock(x, z),
                growth::density(Kind::Bush, x, z),
            ] {
                assert!((0..=1000).contains(&v), "{v} at ({x}, {z})");
            }
        }
    }
}

/// **Reeds along the whole waterline**: wherever the shallows meet the bank, a
/// reed bed is within a few metres, but at the herd's own wallow, which is bare
/// on purpose.
#[test]
fn the_whole_waterline_has_reeds() {
    let t = growth::table();
    let land = layout::land();
    let wet = |x: i32, z: i32| {
        land.sample(sim::Fx::ratio(x, 100), sim::Fx::ratio(z, 100))
            .water
            .is_some()
    };
    let (mut edge, mut with, mut herd) = (0, 0, 0);
    for z in (12000..=70000).step_by(300) {
        for x in (-25000..=25000).step_by(200) {
            if wet(x, z) != wet(x + 200, z) {
                if growth::trodden(x, z) > 450 {
                    herd += 1;
                    continue;
                }
                edge += 1;
                let near = t.iter().any(|p| {
                    p.kind == Kind::Reed && (p.x - x).abs() < 1400 && (p.z - z).abs() < 1400
                });
                with += near as i32;
            }
        }
    }
    eprintln!("{edge} bank points, {with} with reeds in 14 m, {herd} trodden");
    assert!(edge > 200);
    assert!(
        with * 100 / edge >= 80,
        "{with} of {edge} waterline points have reeds"
    );
}

/// A stable report of what the table is made of.
#[test]
fn the_counts() {
    let t = growth::table();
    for k in growth::KINDS {
        let n = t.iter().filter(|p| p.kind == k).count();
        let h = t.iter().filter(|p| p.kind == k && p.hard).count();
        eprintln!("{k:?}: {n} ({h} collide)");
    }
    eprintln!("{} entries, {} solids", t.len(), growth::solids().len());
}

/// **Trodden is the paths, not the bank**: the dry ground within sixty metres
/// of the herd's home is mostly not trodden (the grass grows there), while the
/// walking line, the loop, the carcass and the prints are.
#[test]
fn trodden_is_the_paths_not_the_bank() {
    let land = layout::land();
    let (hx, hz) = HERD_HOME;
    let (cx, cz) = (hx * 100, hz * 100);
    let (mut dry, mut worn) = (0, 0);
    for z in ((cz - 6000)..=(cz + 6000)).step_by(100) {
        for x in ((cx - 6000)..=(cx + 6000)).step_by(100) {
            if land
                .sample(sim::Fx::ratio(x, 100), sim::Fx::ratio(z, 100))
                .water
                .is_some()
            {
                continue;
            }
            dry += 1;
            worn += (growth::trodden(x, z) > 500) as i32;
        }
    }
    eprintln!("bank share trodden: {worn} of {dry}");
    assert!(dry > 3000);
    assert!(
        worn * 100 / dry < 25,
        "{worn} of {dry} dry bank points are trodden"
    );
    for (dx, dz) in LOOP {
        assert!(growth::trodden((hx + dx) * 100, (hz + dz) * 100) >= 800);
    }
    for p in growth::walking_line().windows(2) {
        let (x, z) = ((p[0].0 + p[1].0) / 2, (p[0].1 + p[1].1) / 2);
        assert!(growth::trodden(x, z) >= 800, "walking line at ({x}, {z})");
    }
    assert!(growth::trodden(1400, 7850) >= 800, "carcass");
    let (f, t) = (sim::underfall::signs::FROM, sim::underfall::signs::TO);
    for i in 0..=4 {
        let (x, z) = (f.0 + (t.0 - f.0) * i / 4, f.1 + (t.1 - f.1) * i / 4);
        assert!(
            growth::trodden(x * 100, z * 100) >= 800,
            "prints at ({x}, {z})"
        );
    }
}

// ------------------------------------------------------------------ the lens

use sim::underfall::{DEN, WAY_HOME};
use sim::{Fx, Input, V3};

type Discs = Vec<(f64, f64, f64, f64, f64)>;

/// One entry's occluding discs in plan, metres, with the vertical span of
/// each `(x, z, r, y_lo, y_hi)`: a tree its trunk and its crown, a log its
/// length, the rest a footprint.
fn discs(p: &Plant) -> Discs {
    let (x, z, y, r, h) = (
        p.x as f64 / 100.0,
        p.z as f64 / 100.0,
        p.y as f64 / 100.0,
        p.r as f64 / 100.0,
        p.h as f64 / 100.0,
    );
    match p.kind {
        Kind::Tree => vec![(x, z, r, y, y + h), (x, z, h * 0.22, y + h * 0.4, y + h)],
        Kind::Log => {
            let t = p.yaw as f64 / 65536.0 * std::f64::consts::TAU;
            let g = (h / 2.0).max(0.3);
            (-2..=2)
                .map(|k| {
                    let s = r * k as f64 / 2.0;
                    (x + s * t.cos(), z + s * t.sin(), g, y, y + h)
                })
                .collect()
        }
        _ => vec![(x, z, r, y, y + h)],
    }
}

type Tall = std::collections::HashMap<(i32, i32), Vec<(Plant, Discs)>>;

/// The table's entries taller than a knee, by four-metre cell, with their
/// discs.
fn tall() -> Tall {
    let mut m: Tall = Default::default();
    for p in growth::table().iter().filter(|p| p.h > growth::KNEE) {
        let d = discs(p);
        let reach = d.iter().map(|d| d.2).fold(0.0, f64::max);
        let (x, z) = (p.x as f64 / 100.0, p.z as f64 / 100.0);
        let cells = |v: f64| {
            (((v - reach - 1.0).floor() as i32).div_euclid(4))
                ..=(((v + reach + 1.0).ceil() as i32).div_euclid(4))
        };
        for cx in cells(x) {
            for cz in cells(z) {
                m.entry((cx, cz)).or_default().push((*p, d.clone()));
            }
        }
    }
    m
}

/// The chase camera's eye for a fighter at `at` (feet, metres) looking along
/// `yaw` (turns) at `pitch` (turns): `camera::eye`, the boom the drawn camera
/// rides.
fn eye_for(at: V3, yaw: f64, pitch: f64) -> V3 {
    let look = Input::looking_at(
        0,
        (yaw.rem_euclid(1.0) * 65536.0) as u16,
        (pitch * 65536.0) as i16,
    );
    sim::camera::eye(at, look, Fx::ZERO, Fx::ZERO)
}

fn f(v: Fx) -> f64 {
    v.to_f32_for_render() as f64
}

/// The turn that faces `(dx, dz)`: zero along `+x`, a quarter along `+z`.
fn turns(dx: f64, dz: f64) -> f64 {
    dz.atan2(dx) / std::f64::consts::TAU
}

struct Stand {
    at: V3,
    name: String,
    /// The directions faced there, `(dx, dz)`.
    faces: Vec<(f64, f64)>,
    watches: bool,
}

/// **Where a fighter stands to look**, sampled independently of the table's
/// own list (other phases, other lateral offsets): the way down's walking line
/// every 1.3 m; the third terrace's last stretch and the plain to 84
/// (`x -28`, a metre either side); the lowest terrace about `(-12, 72)`; and
/// the three places of cover. She faces the herd's home, and where she is
/// walking (the way's heading on the stretch).
fn stands() -> Vec<Stand> {
    let herd = (HERD_HOME.0 as f64, HERD_HOME.1 as f64);
    let ground = |x: f64, z: f64| {
        V3::new(
            Fx::ratio((x * 100.0) as i32, 100),
            Fx::ratio(growth::height((x * 100.0) as i32, (z * 100.0) as i32), 100),
            Fx::ratio((z * 100.0) as i32, 100),
        )
    };
    let mut out = Vec::new();
    let line = growth::walking_line();
    for w in line.windows(2) {
        let (a, b) = (
            (w[0].0 as f64 / 100.0, w[0].1 as f64 / 100.0),
            (w[1].0 as f64 / 100.0, w[1].1 as f64 / 100.0),
        );
        let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
        let n = (len / 1.3).ceil() as i32;
        for k in 0..=n {
            let t = k as f64 / n.max(1) as f64;
            let (x, z) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            out.push(Stand {
                at: ground(x, z),
                name: format!("the way down at ({x:.1}, {z:.1})"),
                faces: vec![(herd.0 - x, herd.1 - z), (b.0 - a.0, b.1 - a.1)],
                watches: false,
            });
        }
    }
    let heading = (-0.1219, 0.9925);
    for dx in [-1.0, 0.0, 1.0] {
        for z in 65..=84 {
            let (x, z) = (-28.0 + dx, z as f64);
            out.push(Stand {
                at: ground(x, z),
                name: format!("the stretch at ({x:.1}, {z:.1})"),
                faces: vec![(herd.0 - x, herd.1 - z), heading],
                watches: true,
            });
        }
    }
    for x in -14..=-10 {
        for z in 70..=74 {
            let (x, z) = (x as f64, z as f64);
            out.push(Stand {
                at: ground(x, z),
                name: format!("the lowest terrace at ({x:.1}, {z:.1})"),
                faces: vec![(herd.0 - x, herd.1 - z), heading],
                watches: true,
            });
        }
    }
    for &(name, sx, sz) in cover::SPOTS {
        let (x, z) = (sx as f64 / 100.0, sz as f64 / 100.0);
        out.push(Stand {
            at: ground(x, z),
            name: format!("cover: {name}"),
            faces: vec![
                (herd.0 - x, herd.1 - z),
                (herd.0 + 10.0 - x, herd.1 - 35.0 - z),
            ],
            watches: true,
        });
    }
    out
}

/// The tall entry (if any) whose discs the segment `a..b` (plan metres and
/// the height at each end) meets; `strict` ignores the heights (a footprint on
/// the boom is a footprint), else the segment must be inside a disc's span.
fn first_in_the_way(
    m: &Tall,
    a: (f64, f64, f64),
    b: (f64, f64, f64),
    strict: bool,
) -> Option<Plant> {
    let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
    let n = ((len / 0.1).ceil() as i32).max(1);
    for k in 0..=n {
        let t = k as f64 / n as f64;
        let (x, z, y) = (
            a.0 + (b.0 - a.0) * t,
            a.1 + (b.1 - a.1) * t,
            a.2 + (b.2 - a.2) * t,
        );
        let cell = (
            (x.floor() as i32).div_euclid(4),
            (z.floor() as i32).div_euclid(4),
        );
        let Some(es) = m.get(&cell) else { continue };
        for (p, ds) in es {
            for &(dx, dz, r, lo, hi) in ds {
                if (dx - x).powi(2) + (dz - z).powi(2) < r * r && (strict || (y >= lo && y <= hi)) {
                    return Some(*p);
                }
            }
        }
    }
    None
}

/// **Nothing taller than a knee stands between the chase camera and the
/// fighter where she is meant to look, and the herd is in sight from the
/// stretch** (the owner's picture, `docs/world/creatures/notes/take/
/// thread-fin-f101.png`: on the lowest terrace a bush filled the foreground
/// and hid her). Along the way down, on the shore-watching stretch, about
/// `(-12, 72)` and at each place of cover, for the camera's real position
/// (`camera::eye`, at the pitch that looks at the herd and at level, facing
/// the herd and facing where she walks): no entry taller than 0.5 m has a
/// footprint on the plan segment from the eye to her; and from the stretch
/// and the patch, a line from her eye to the herd's home (a metre over the
/// water) passes under every crown and over every entry's top.
#[test]
fn the_lens_is_clear() {
    let m = tall();
    let (mut booms, mut sights, mut worst) = (0, 0, 0.0f64);
    let mut bad: Vec<String> = Vec::new();
    for st in stands() {
        let (px, py, pz) = (f(st.at.x), f(st.at.y), f(st.at.z));
        for &(dx, dz) in &st.faces {
            let yaw = turns(dx, dz);
            // The pitch that looks at the herd from where the eye ends up
            // (a few rounds, as `aim::look_onto` settles), and level.
            let mut tilt = 0.0f64;
            for _ in 0..4 {
                let e = eye_for(st.at, yaw, tilt);
                let flat = ((HERD_HOME.0 as f64 - f(e.x)).powi(2)
                    + (HERD_HOME.1 as f64 - f(e.z)).powi(2))
                .sqrt();
                tilt = -((f(e.y) - 1.0).atan2(flat)) / std::f64::consts::TAU;
            }
            for pitch in [tilt, 0.0, -0.1 / std::f64::consts::TAU] {
                let e = eye_for(st.at, yaw, pitch);
                let back = ((f(e.x) - px).powi(2) + (f(e.z) - pz).powi(2)).sqrt();
                worst = worst.max(back);
                booms += 1;
                if let Some(p) =
                    first_in_the_way(&m, (px, pz, py + 1.2), (f(e.x), f(e.z), f(e.y)), true)
                {
                    bad.push(format!(
                        "{}: {:?} at ({}, {}) r {} h {} is between the camera and the fighter",
                        st.name, p.kind, p.x, p.z, p.r, p.h
                    ));
                }
            }
        }
        if st.watches {
            sights += 1;
            let to = (HERD_HOME.0 as f64, HERD_HOME.1 as f64, 1.0);
            if let Some(p) = first_in_the_way(&m, (px, pz, py + 1.6), to, false) {
                bad.push(format!(
                    "{}: {:?} at ({}, {}) r {} h {} is on the line to the herd",
                    st.name, p.kind, p.x, p.z, p.r, p.h
                ));
            }
        }
    }
    eprintln!("{booms} camera positions, {sights} sight lines; the boom reaches {worst:.2} m");
    for (k, n) in growth::KINDS.iter().zip(growth::thinned()) {
        eprintln!("thinned {k:?}: {n}");
    }
    assert!(
        worst * 100.0 <= growth::BOOM as f64,
        "the camera sits {worst} m back; the lens's boom is {} cm",
        growth::BOOM
    );
    bad.sort();
    bad.dedup();
    for b in bad.iter().take(30) {
        eprintln!("{b}");
    }
    assert!(bad.is_empty(), "{} entries in the lens", bad.len());
    assert!(booms > 900 && sights > 50);
}

/// **The hunter's way home and its den**: nothing hard on the line from the
/// shallows to the den, nothing taller than a knee within 1.5 m of it, and
/// nothing hard at the den.
#[test]
fn the_way_home_and_the_den_are_open() {
    let (hx, hz) = HERD_HOME;
    let c = |p: (i32, i32)| ((hx + p.0) * 100, (hz + p.1) * 100);
    let line: Vec<(i32, i32)> = WAY_HOME.iter().map(|&p| c(p)).collect();
    let den = c(DEN);
    assert_eq!(*line.last().unwrap(), den, "the way home ends at the den");
    let (mut hard_n, mut tall_n) = (0, 0);
    for p in growth::table() {
        let at = (p.x, p.z);
        let r = p.r as f64;
        let d = line
            .windows(2)
            .map(|w| seg_dist(at, w[0], w[1]))
            .fold(f64::MAX, f64::min);
        if p.hard {
            hard_n += 1;
            assert!(d > r + 250.0, "{:?} at {at:?} is on the way home", p.kind);
            assert!(
                seg_dist(at, den, den) > r + 500.0,
                "{:?} at {at:?} is at the den",
                p.kind
            );
        }
        if p.h > growth::KNEE {
            tall_n += 1;
            assert!(
                d > 150.0 && d > r.min(150.0),
                "{:?} (h {}) at {at:?} is on the way home, {d:.0} cm off it",
                p.kind,
                p.h
            );
        }
    }
    assert!(hard_n > 100 && tall_n > 1000);
}

/// **A trodden band is not a ruled strip**: along a straight 20 m of the
/// herd's loop, the distance from the centre to where `trodden` drops under
/// 500 varies by half a metre or more across ten samples, and the centre
/// itself stays worn.
#[test]
fn a_trodden_band_wanders() {
    let (hx, hz) = HERD_HOME;
    let z = (hz + LOOP[1].1) * 100;
    let (mut lo, mut hi) = (i32::MAX, 0);
    for k in 0..10 {
        let x = (hx - 24) * 100 + k * 130;
        assert!(growth::trodden(x, z) >= 800, "centre at x {x}");
        let mut edge = 0;
        for d in 0..600 {
            if growth::trodden(x, z + d) < 500 {
                edge = d;
                break;
            }
        }
        assert!(
            edge > 0,
            "no edge at x {x} z {z}: {} {} {}",
            growth::trodden(x, z),
            growth::trodden(x, z + 300),
            growth::trodden(x, z + 590)
        );
        lo = lo.min(edge);
        hi = hi.max(edge);
    }
    assert!(hi - lo >= 50, "the band's edge varies {} cm only", hi - lo);
}

/// **Bones lie thick round the carcass and thin outwards** (the teeming
/// note, section b): the ring holds many times the bones a patch of the same
/// size has anywhere else, and a bone is drawn-only and low.
#[test]
fn bones_ring_the_carcass_and_thin_outwards() {
    let t = growth::table();
    let bones: Vec<&Plant> = t
        .iter()
        .filter(|p| p.kind == Kind::Scree && p.variant == growth::BONES)
        .collect();
    let within = |lo: i64, hi: i64| {
        bones
            .iter()
            .filter(|p| {
                let (dx, dz) = ((p.x - 1100) as i64, (p.z - 7850) as i64);
                let d2 = dx * dx + dz * dz;
                d2 >= lo * lo && d2 < hi * hi
            })
            .count() as i64
    };
    let (near, mid, far) = (within(0, 700), within(700, 1700), within(1700, 3000));
    // Per square metre (area in cm^2 over 10^4): the density thins outwards.
    let per = |n: i64, lo: i64, hi: i64| n * 1_000_000 / (314 * (hi * hi - lo * lo) / 100);
    assert!(per(near, 0, 700) > per(mid, 700, 1700), "{near} {mid}");
    assert!(
        per(mid, 700, 1700) > 4 * per(far, 1700, 3000).max(1),
        "{mid} {far}"
    );
    assert!(near >= 60, "only {near} bones within 7 m");
    assert!(
        bones.iter().all(|p| !p.hard && p.h <= 60),
        "bones are low and soft"
    );
}

/// **Leafy growth gathers under the roof's rich crystals**: ferns stand only
/// where the glow is, never on the water or in the lens as more than a knee,
/// and a rich patch holds more bushes than the same ground bare of crystals.
#[test]
fn ferns_gather_under_the_crystals() {
    let t = growth::table();
    let ferns: Vec<&Plant> = t
        .iter()
        .filter(|p| p.kind == Kind::Sedge && p.variant == growth::FERN)
        .collect();
    assert!(ferns.len() >= 500, "{} ferns", ferns.len());
    for p in &ferns {
        assert!(
            growth::glow(p.x, p.z) >= 1,
            "a fern at ({}, {}) under no crystals",
            p.x,
            p.z
        );
        assert!(!p.hard && p.h <= 160, "a fern is low and soft");
    }
    // The richer the glow, the thicker the leaves: per hundred square metres
    // of a grid of the dry ground, glow over 400 against none.
    let leafy = |lo: i32, hi: i32| {
        let n = t
            .iter()
            .filter(|p| matches!(p.kind, Kind::Bush | Kind::Sedge) && p.z > 11000)
            .filter(|p| (lo..hi).contains(&growth::glow(p.x, p.z)))
            .count() as f64;
        let mut area: f64 = 0.0;
        for x in (-30000..30000).step_by(300) {
            for z in (11000..40000).step_by(300) {
                if (lo..hi).contains(&growth::glow(x, z)) && growth::height(x, z) >= 0 {
                    area += 9.0;
                }
            }
        }
        n / area.max(1.0)
    };
    let (rich, bare) = (leafy(400, 1001), leafy(0, 1));
    assert!(
        rich > 2.0 * bare,
        "leaves per square metre: rich {rich}, bare {bare}"
    );
}
