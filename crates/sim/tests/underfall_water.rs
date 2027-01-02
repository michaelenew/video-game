//! **The land against the water** (round 10, `docs/world/water10/README.md`).
//!
//! The Engine's water (`sim::water`: knee, waist, a swim over the head, a
//! climb out onto what stands within `water_climb_out` of the surface) against
//! the land the owner asked for in round 9 ("this isn't a game about
//! swimming"): the Novice's two ways are dry, the apron and the edges of the
//! ways can be climbed onto from a swim, and nothing strands a swimmer.

use std::collections::HashSet;

use sim::arena::{ArenaId, Terrain};
use sim::tuning as t;
use sim::underfall::{layout, root};
use sim::{Class, Fx, Input, V3, World, valley};

fn recruit() -> World {
    let mut w = World::arrive(
        [Class::Champion, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.recruited(0);
    // The Brackenmaw on its loop is no part of the question.
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    w
}

fn cmf(v: Fx) -> i32 {
    (v.raw() as i64 * 100 / 65536) as i32
}

/// What a metre of the pit is, for the sweep.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Cell {
    /// Water over a head.
    Deep,
    /// Walkable (dry or wading), top as a height over the surface.
    Land,
    /// A stone standing out of the water higher than a swimmer climbs.
    Wall,
}

struct Grid {
    x0: i32,
    z0: i32,
    w: usize,
    h: usize,
    kind: Vec<Cell>,
    /// Top of what a body stands on, centimetres (map y).
    top: Vec<i32>,
    /// Water surface, centimetres (map y).
    surface: Vec<i32>,
    /// What a body stands on here is a stone's top, not the land.
    boxtop: Vec<bool>,
    /// Something hangs over a swimmer here (an island, a slab, a bluff).
    cover: Vec<bool>,
}

impl Grid {
    fn at(&self, x: i32, z: i32) -> Option<usize> {
        let (i, j) = (x - self.x0, z - self.z0);
        (i >= 0 && j >= 0 && (i as usize) < self.w && (j as usize) < self.h)
            .then(|| j as usize * self.w + i as usize)
    }
}

fn sweep(ground: &Terrain, o: V3, x0: i32, z0: i32, x1: i32, z1: i32) -> Grid {
    let (w, h) = ((x1 - x0) as usize, (z1 - z0) as usize);
    let mut g = Grid {
        x0,
        z0,
        w,
        h,
        kind: vec![Cell::Land; w * h],
        top: vec![0; w * h],
        surface: vec![i32::MIN; w * h],
        cover: vec![false; w * h],
        boxtop: vec![false; w * h],
    };
    let deep = t::water_swim_from();
    let reach = t::water_climb_out();
    for j in 0..h {
        for i in 0..w {
            let (x, z) = (
                Fx::from_int(x0 + i as i32).sub(o.x),
                Fx::from_int(z0 + j as i32).sub(o.z),
            );
            let k = j * w + i;
            let relief = ground.relief_at(sim::atlas::lower_land(x, z));
            match ground.water_depth_at(sim::atlas::lower_land(x, z)) {
                None => {
                    g.kind[k] = Cell::Land;
                    let top = ground.ground_under(V3::new(x, relief.add(Fx::from_int(3)), z));
                    g.top[k] = cmf(top.max(relief).add(o.y));
                }
                Some(d) => {
                    let surface = relief.add(d);
                    let top = ground
                        .ground_under(V3::new(x, surface.add(reach), z))
                        .max(relief);
                    let depth = surface.sub(top);
                    g.surface[k] = cmf(surface.add(o.y));
                    g.boxtop[k] = top.raw() > relief.add(Fx::ratio(1, 100)).raw();
                    g.top[k] = cmf(top.add(o.y));
                    g.kind[k] = if depth.raw() >= deep.raw() {
                        Cell::Deep
                    } else {
                        Cell::Land
                    };
                    // A body is 1.8 m tall and stands on the bed, or floats at the
                    // surface in deep water: a stone it cannot step onto, at its
                    // knee or its chest, bars it.
                    let feet = if depth.raw() >= deep.raw() {
                        surface.sub(t::water_float())
                    } else {
                        top
                    };
                    let wall = ground
                        .around(V3::new(x, surface, z), Fx::from_int(1))
                        .any(|s| {
                            s.min.y.raw() < feet.add(Fx::ratio(180, 100)).raw()
                                && s.max.y.raw() > feet.add(t::step_over()).raw()
                                && s.max.y.raw() > surface.add(reach).raw()
                                && [60, 120].iter().any(|&up| {
                                    s.covers_at(
                                        x,
                                        z,
                                        feet.add(Fx::ratio(up, 100)),
                                        Fx::ratio(30, 100),
                                    )
                                })
                        });
                    if wall {
                        g.kind[k] = Cell::Wall;
                    } else if g.kind[k] == Cell::Deep {
                        let at = V3::new(x, surface, z);
                        let head = surface.add(Fx::from_int(2));
                        g.cover[k] = ground.around(at, Fx::ZERO).any(|s| {
                            s.under(x, z, Fx::ZERO)
                                && s.min.y.raw() < head.raw()
                                && s.max.y.raw() > surface.sub(t::water_float()).raw()
                        });
                    }
                }
            }
        }
    }
    g
}

/// The lake, swept once for the tests here that ask it: the same ground.
fn the_lake(ground: &Terrain, o: V3) -> &'static Grid {
    static LAKE: std::sync::OnceLock<Grid> = std::sync::OnceLock::new();
    // Include the toe in the hollow (246, 252) and the water around it.
    // A cut at x = 220 closes the only exit between the two roots.
    LAKE.get_or_init(|| sweep(ground, o, -220, 100, 251, 620))
}

/// Cells of a way, one metre apart along its lines, as grid indices.
fn along(g: &Grid, line: &[(i32, i32)], seeds: &mut Vec<usize>) {
    for pair in line.windows(2) {
        let len = (((pair[1].0 - pair[0].0) as i64).pow(2)
            + ((pair[1].1 - pair[0].1) as i64).pow(2))
        .isqrt() as i32;
        for k in 0..=len / 100 {
            let x = pair[0].0 + (pair[1].0 - pair[0].0) * k * 100 / len.max(1);
            let z = pair[0].1 + (pair[1].1 - pair[0].1) * k * 100 / len.max(1);
            if let Some(c) = g.at(x / 100, z / 100) {
                seeds.push(c);
            }
        }
    }
}

/// Steps a real body tried and could not make: `(from cell, to cell)`.
type Banned = HashSet<(usize, usize)>;

/// May a body at cell `m` go on to the neighbouring cell `n`: a swimmer on
/// to deep water or to a bank she can climb (one `water_climb_out` over the
/// surface, and a stone's top only if it breaks the surface, which
/// `water::buoy` otherwise undoes); a walker on to ground that is not
/// steeper than she walks.
fn can_step(g: &Grid, banned: &Banned, m: usize, n: usize) -> bool {
    if banned.contains(&(m, n)) {
        return false;
    }
    let climb = cmf(t::water_climb_out());
    match (g.kind[m], g.kind[n]) {
        (Cell::Deep, Cell::Deep) | (Cell::Land, Cell::Deep) => true,
        (Cell::Deep, Cell::Land) => {
            g.top[n] <= g.surface[m] + climb && (!g.boxtop[n] || g.top[n] > g.surface[m])
        }
        (Cell::Land, Cell::Land) => (g.top[m] - g.top[n]).abs() <= 90,
        _ => false,
    }
}

/// How far (in metres of swimming and walking) every cell is from the ways,
/// by the rules of the water: `None` where there is no way back.
fn way_back(g: &Grid, banned: &Banned, seeds: &[usize]) -> Vec<Option<u32>> {
    let mut dist: Vec<Option<u32>> = vec![None; g.w * g.h];
    let mut now: Vec<usize> = Vec::new();
    for &s in seeds {
        if g.kind[s] == Cell::Land && dist[s].is_none() {
            dist[s] = Some(0);
            now.push(s);
        }
    }
    let mut level = 0;
    while !now.is_empty() {
        level += 1;
        let mut next = Vec::new();
        for &n in &now {
            let (nx, nz) = ((n % g.w) as i32, (n / g.w) as i32);
            for (dx, dz) in [
                (-1, 0),
                (1, 0),
                (0, -1),
                (0, 1),
                (-1, -1),
                (1, 1),
                (-1, 1),
                (1, -1),
            ] {
                let (mx, mz) = (nx + dx, nz + dz);
                if mx < 0 || mz < 0 || mx >= g.w as i32 || mz >= g.h as i32 {
                    continue;
                }
                let m = mz as usize * g.w + mx as usize;
                if dist[m].is_some() {
                    continue;
                }
                let ok = can_step(g, banned, m, n);
                if ok {
                    dist[m] = Some(level);
                    next.push(m);
                }
            }
        }
        now = next;
    }
    dist
}

/// How far a swimmer is from a bank she can climb onto that is land the ways
/// are on, in metres swum: `None` where there is none.
fn swim_back(g: &Grid, banned: &Banned, home: &[Option<u32>]) -> Vec<Option<u32>> {
    let mut dist: Vec<Option<u32>> = vec![None; g.w * g.h];
    let mut now: Vec<usize> = Vec::new();
    for k in 0..g.kind.len() {
        if g.kind[k] == Cell::Land && home[k].is_some() {
            dist[k] = Some(0);
            now.push(k);
        }
    }
    let mut level = 0;
    while !now.is_empty() {
        level += 1;
        let mut next = Vec::new();
        for &n in &now {
            let (nx, nz) = ((n % g.w) as i32, (n / g.w) as i32);
            for (dx, dz) in [
                (-1, 0),
                (1, 0),
                (0, -1),
                (0, 1),
                (-1, -1),
                (1, 1),
                (-1, 1),
                (1, -1),
            ] {
                let (mx, mz) = (nx + dx, nz + dz);
                if mx < 0 || mz < 0 || mx >= g.w as i32 || mz >= g.h as i32 {
                    continue;
                }
                let m = mz as usize * g.w + mx as usize;
                if dist[m].is_some() || g.kind[m] != Cell::Deep {
                    continue;
                }
                let ok = can_step(g, banned, m, n);
                if ok {
                    dist[m] = Some(level);
                    next.push(m);
                }
            }
        }
        now = next;
    }
    dist
}

fn ways_seeds(g: &Grid) -> Vec<usize> {
    let mut seeds = Vec::new();
    let mut main: Vec<(i32, i32)> = vec![(-2400, 7700)];
    main.extend(&sim::underfall::stops::ways()[5..]);
    main.push((layout::APRON.x, layout::APRON.z));
    along(g, &main, &mut seeds);
    let mut other: Vec<(i32, i32)> = vec![(1500, 7500), (5600, 10500), (9000, 14000)];
    other.extend(layout::OTHER_WAY);
    along(g, &other, &mut seeds);
    seeds
}

fn m(cm: i32) -> Fx {
    Fx::ratio(cm, 100)
}

/// A body of the world, standing (or floating) at map `(x, z)` centimetres,
/// its feet at map height `y` centimetres.
fn put(w: &mut World, x: i32, y: i32, z: i32, floating: bool) {
    let o = w.map_origin();
    let p = &mut w.players[0];
    p.pos = V3::new(m(x).sub(o.x), m(y).sub(o.y), m(z).sub(o.z));
    p.vel = V3::ZERO;
    p.grounded = !floating;
    p.health = p.health.max(1000);
}

fn here(w: &World) -> (i32, i32, i32) {
    let o = w.map_origin();
    let p = w.players[0].pos;
    (cmf(p.x.add(o.x)), cmf(p.y.add(o.y)), cmf(p.z.add(o.z)))
}

fn swimming(w: &World) -> bool {
    sim::water::afloat(&w.players[0], &w.terrain())
}

/// The water over the ground a body is standing on, centimetres (0 on dry
/// ground).
fn wet_under(w: &World) -> i32 {
    let ground = w.terrain();
    sim::water::wet(&ground, w.players[0].pos).map_or(0, |wet| cmf(wet.depth))
}

/// One frame of holding forward toward a map point (centimetres), jumping
/// now and then when not in the water.
fn step_toward(w: &mut World, to: (i32, i32), frame: u32, jumps: bool) {
    let (x, _, z) = here(w);
    let (dx, dz) = (m(to.0 - x), m(to.1 - z));
    let aim = sim::math::atan2_turns(dz, dx).raw() as u16;
    let jump = if jumps && frame % 90 == 89 && !swimming(w) {
        Input::SPACE
    } else {
        0
    };
    w.advance([Input::looking_at(Input::W | jump, aim, 0), Input::new(0)]);
}

fn flat(a: (i32, i32, i32), b: (i32, i32)) -> i32 {
    (((a.0 - b.0) as i64).pow(2) + ((a.2 - b.1) as i64).pow(2)).isqrt() as i32
}

/// **How wet a way is, on paper**: the deepest water over the ground (stone
/// included) along every half metre of the line, centimetres, and where.
fn deepest(ground: &Terrain, o: V3, line: &[(i32, i32)]) -> (i32, (i32, i32)) {
    let (mut worst, mut at) = (0, (0, 0));
    for pair in line.windows(2) {
        let len = (((pair[1].0 - pair[0].0) as i64).pow(2)
            + ((pair[1].1 - pair[0].1) as i64).pow(2))
        .isqrt() as i32;
        for k in 0..=len / 50 {
            let x = pair[0].0 + (pair[1].0 - pair[0].0) * k * 50 / len.max(1);
            let z = pair[0].1 + (pair[1].1 - pair[0].1) * k * 50 / len.max(1);
            let (lx, lz) = (m(x).sub(o.x), m(z).sub(o.z));
            if let Some(d) = ground.water_depth_at(sim::atlas::lower_land(lx, lz)) {
                let relief = ground.relief_at(sim::atlas::lower_land(lx, lz));
                let surface = relief.add(d);
                let top = ground
                    .ground_under(V3::new(lx, surface.add(t::water_climb_out()), lz))
                    .max(relief);
                let depth = cmf(surface.sub(top));
                if depth > worst {
                    (worst, at) = (depth, (x, z));
                }
            }
        }
    }
    (worst, at)
}

fn main_way() -> Vec<(i32, i32)> {
    let mut line: Vec<(i32, i32)> = vec![(-2400, 7700)];
    line.extend(&sim::underfall::stops::ways()[5..]);
    line.push((layout::APRON.x, layout::APRON.z));
    line
}

fn other_way() -> Vec<(i32, i32)> {
    let mut line: Vec<(i32, i32)> = vec![(1500, 7500), (5600, 10500), (9000, 14000)];
    line.extend(layout::OTHER_WAY);
    line
}

/// **Neither dry way is deeper than the knee**, anywhere along it, stone
/// counted: wading is for a way's edges, never its line.
#[test]
fn the_ways_are_never_deeper_than_the_knee() {
    let w = recruit();
    let (ground, o) = (w.terrain(), w.map_origin());
    let knee = cmf(t::water_knee());
    for (name, line) in [("main way", main_way()), ("other way", other_way())] {
        let (worst, at) = deepest(&ground, o, &line);
        println!("{name}: the deepest water over its line is {worst} cm at {at:?} (knee {knee})");
        assert!(worst <= knee, "{name}: {worst} cm of water at {at:?}");
    }
    // The measure can tell: the straight line across the lake is over a head.
    let (across, at) = deepest(
        &ground,
        o,
        &[(-2400, 7700), (layout::APRON.x, layout::APRON.z)],
    );
    println!("the straight line over the lake: {across} cm at {at:?}");
    assert!(
        across >= cmf(t::water_swim_from()),
        "the lake is {across} cm deep on the line"
    );
}

/// Where a body first swam, if it did: map centimetres.
type Swam = Option<(i32, i32, i32)>;

/// Walk the Novice along `line` with the real body and report the deepest
/// water over its feet and whether it ever swam, as `(deepest cm, swam at)`.
fn walk_wet(line: &[(i32, i32)]) -> Result<(i32, Swam), String> {
    let mut w = recruit();
    // The question is the ground and the water, not the creatures: the crossing's hunters now chase
    // and floor a walker who ignores them (D, `places/underfall-threat.md`), which is not what this asks.
    w.bred.on = false;
    let y = growth_height;
    put(&mut w, line[0].0, y(line[0]), line[0].1, false);
    let (mut deepest, mut swam) = (0, None);
    for goal in &line[1..] {
        let (mut best, mut since) = (i32::MAX, 0);
        for f in 0..3000 {
            deepest = deepest.max(wet_under(&w));
            if swimming(&w) && swam.is_none() {
                swam = Some(here(&w));
            }
            let d = flat(here(&w), *goal);
            if d < 150 {
                break;
            }
            if d < best - 20 {
                best = d;
                since = f;
            }
            if f - since > 240 {
                return Err(format!("held up at {:?} on the way to {goal:?}", here(&w)));
            }
            step_toward(&mut w, *goal, f, true);
        }
    }
    Ok((deepest, swam))
}

fn growth_height(p: (i32, i32)) -> i32 {
    sim::underfall::growth::height(p.0, p.1)
}

/// **The real body never swims on either way**, and wades no deeper than the
/// knee (the walker's feet are on the way, give or take the jump).
#[test]
fn the_novice_walks_both_ways_without_swimming() {
    let knee = cmf(t::water_knee());
    for (name, line) in [("main way", main_way()), ("other way", other_way())] {
        let (deepest, swam) = walk_wet(&line).unwrap();
        println!("{name}: deepest water under the Novice's feet {deepest} cm; swam {swam:?}");
        assert!(swam.is_none(), "{name}: swam at {swam:?}");
        assert!(deepest <= knee, "{name}: waded {deepest} cm deep");
    }
}

/// **A swimmer's way home, flown by the real body**: from where she floats,
/// follow the descent of the way home (cell by cell) until she stands on a
/// cell of the ways. Where she is held (she does not move for a second and a
/// half) the step she was making is struck from the map -- a stone whose
/// top she cannot get a hand to -- the way home is worked out again, and she
/// goes on by another. `Ok(frames)` or where she gave up.
fn swims_home(
    w: &mut World,
    g: &Grid,
    seeds: &[usize],
    banned: &mut Banned,
    from: (i32, i32),
    limit: u32,
) -> Result<u32, String> {
    let o = w.map_origin();
    let ground = w.terrain();
    let (lx, lz) = (m(from.0 * 100).sub(o.x), m(from.1 * 100).sub(o.z));
    let d = ground
        .water_depth_at(sim::atlas::lower_land(lx, lz))
        .expect("water");
    let surface = ground
        .relief_at(sim::atlas::lower_land(lx, lz))
        .add(d)
        .add(o.y);
    put(
        w,
        from.0 * 100,
        cmf(surface.sub(t::water_float())),
        from.1 * 100,
        true,
    );
    let mut home = way_back(g, banned, seeds);
    let (mut anchor, mut since, mut struck) = (here(w), 0, 0);
    let mut target = None;
    // The nearest home it has been on this way, and when.
    let (mut best, mut better) = (u32::MAX, 0);
    for f in 0..limit {
        let (px, _, pz) = here(w);
        let (cx, cz) = ((px + 50).div_euclid(100), (pz + 50).div_euclid(100));
        // The lake's creatures wound and now throw a swimmer (knockdown,
        // docs/design/stun.md); a body killed mid-swim is put back at the
        // spawn, off the grid. What is asked here is whether the *water* lets
        // her home, so she is kept alive and on her feet.
        {
            let p = &mut w.players[0];
            if p.impact_recovery() != sim::state::ImpactRecovery::None {
                p.impact = sim::state::Fall::default();
                p.action = sim::state::Action::Free;
            }
            p.health = p.health.max(1000);
        }
        let Some(cell) = g.at(cx, cz) else {
            return Err(format!("left the grid at {:?}", here(w)));
        };
        if home[cell] == Some(0) && !swimming(w) {
            return Ok(f);
        }
        // Held: she has not moved a third of a metre in 90 frames, or is no
        // nearer home in 240 (a quick wader overshoots, and goes to and fro
        // between two cells beside a stone without ever standing still).
        if let Some(n) = home[cell]
            && n < best
        {
            (best, better) = (n, f);
        }
        let moved = flat(here(w), (anchor.0, anchor.2));
        let circling = f - better > 240;
        if moved > 33 && !circling {
            (anchor, since) = (here(w), f);
        } else if f - since > 90 || circling {
            (best, better) = (u32::MAX, f);
            if let Some((a, b)) = target {
                banned.insert((a, b));
                struck += 1;
                if struck > 40 {
                    return Err(format!("held up again and again, at {:?}", here(w)));
                }
                home = way_back(g, banned, seeds);
            }
            (anchor, since) = (here(w), f);
        }
        // Follow the descent one cell on; pressed against a stone the grid
        // calls a wall, back to the nearest cell that has a way home.
        let mut go = None;
        if let Some(mine) = home[cell] {
            let mut pick = mine;
            for (dx, dz) in [
                (-1, 0),
                (1, 0),
                (0, -1),
                (0, 1),
                (-1, -1),
                (1, 1),
                (-1, 1),
                (1, -1),
            ] {
                if let Some(c) = g.at(cx + dx, cz + dz) {
                    if let (Some(n), true) = (home[c], can_step(g, banned, cell, c)) {
                        if n < pick {
                            pick = n;
                            go = Some((cx + dx, cz + dz, c));
                        }
                    }
                }
            }
        } else {
            let mut near: Option<(i32, i32, i32)> = None;
            for r in 1..=3i32 {
                for dz in -r..=r {
                    for dx in -r..=r {
                        if g.at(cx + dx, cz + dz).is_some_and(|c| home[c].is_some())
                            && near.is_none_or(|(d, _, _)| r * r < d)
                        {
                            near = Some((r * r, cx + dx, cz + dz));
                        }
                    }
                }
                if near.is_some() {
                    break;
                }
            }
            let Some((_, nx, nz)) = near else {
                return Err(format!("no way home from {:?}", here(w)));
            };
            go = Some((nx, nz, g.at(nx, nz).unwrap()));
        }
        let Some((gx, gz, c)) = go else {
            return Err(format!("no better cell at {:?}", here(w)));
        };
        target = Some((cell, c));
        step_toward(w, (gx * 100, gz * 100), f, false);
    }
    Err(format!("still at {:?} after {limit} frames", here(w)))
}

fn cell_of(g: &Grid, k: usize) -> (i32, i32) {
    ((k % g.w) as i32 + g.x0, (k / g.w) as i32 + g.z0)
}

/// From the narrow end between the roots, swim east to the low toe. Use
/// only the landmarks and forward input, independent of the grid's route.
#[test]
fn a_swimmer_leaves_the_hollow_on_the_low_root() {
    let mut w = recruit();
    put(&mut w, 21100, -cmf(t::water_float()), 26600, true);
    assert!(swimming(&w));
    let toe = root::root_solids(11);
    for frame in 0..60 * 20 {
        step_toward(&mut w, (24600, 25200), frame, false);
        let p = &w.players[0];
        let q = p.pos.add(w.map_origin());
        if p.grounded
            && q.y.raw() > 0
            && toe.iter().any(|s| {
                s.covers_at(q.x, q.z, q.y.sub(m(5)), m(45))
                    && (s.max.y.raw() - q.y.raw()).abs() < m(10).raw()
            })
        {
            return;
        }
    }
    panic!(
        "swimmer did not reach the toe from the hollow: {:?}",
        here(&w)
    );
}

/// **Nothing strands a swimmer**: on a one-metre grid over the lake, every
/// cell of deep water has a way out to a bank she can climb onto
/// (`water_climb_out` over the surface), from which land leads to the ways,
/// and no swim is long; and the real body, put in the water on a coarser
/// grid and under everything that hangs over it, finds that way and stands
/// on the ways.
#[test]
fn nothing_strands_a_swimmer() {
    let mut w = recruit();
    let (ground, o) = (w.terrain(), w.map_origin());
    let g = the_lake(&ground, o);
    let seeds = ways_seeds(g);
    let mut banned = Banned::new();
    let home = way_back(g, &banned, &seeds);
    let swim = swim_back(g, &banned, &home);
    let (mut deep, mut stranded, mut far) = (0, Vec::new(), 0);
    for k in 0..g.kind.len() {
        if g.kind[k] == Cell::Deep {
            deep += 1;
            match swim[k] {
                None => stranded.push(cell_of(g, k)),
                Some(n) => far = far.max(n),
            }
        }
    }
    println!(
        "deep cells {deep}, stranded {}, the longest swim to a bank {far} m",
        stranded.len()
    );
    // **A gap narrower than the grid's metre is a wall to it and not to her**:
    // the pocket between three of the climb's boulders at (-11, 553). So a
    // cell it gives up on is asked of the body itself, which must get out to
    // a cell with a way by holding one direction, and by one in five of them
    // at the least: a person tries a few.
    let given_up = stranded.clone();
    stranded.retain(|&(x, z)| {
        let out = (0..32)
            .filter(|k| {
                put(&mut w, x * 100, -100, z * 100, true);
                let aim = (k * 2048) as u16;
                (0..420).any(|_| {
                    w.advance([Input::looking_at(Input::W, aim, 0), Input::new(0)]);
                    let at = here(&w);
                    g.at(at.0.div_euclid(100), at.2.div_euclid(100))
                        .is_some_and(|c| swim[c].is_some() || home[c] == Some(0))
                })
            })
            .count();
        println!("({x}, {z}): out by {out} of 32 bearings");
        out < 7
    });
    assert!(
        stranded.is_empty(),
        "{} deep cells have no way out; first {:?}",
        stranded.len(),
        &stranded[..stranded.len().min(12)]
    );
    assert!(far <= 90, "a swim of {far} m");

    // **The swims are independent, so they are flown in four threads**
    // (2027-01-02: 688 swims, 45 s in one): every swim of a thread is the
    // same as it was, each thread with a copy of the world and of the steps
    // struck from the map so far, and the jobs dealt round in the order the
    // grid gives them, so what every thread does is the same on every run.
    let mut jobs = Vec::new();
    for k in 0..g.kind.len() {
        if g.kind[k] != Cell::Deep {
            continue;
        }
        let (x, z) = cell_of(g, k);
        // The pilot steers by the grid, which has no way from these: the
        // body found it above, to a cell it does steer from.
        if given_up.contains(&(x, z)) {
            continue;
        }
        let under = g.cover[k];
        if !(under || (x.rem_euclid(16) == 0 && z.rem_euclid(16) == 0)) {
            continue;
        }
        jobs.push((x, z, under));
    }
    const THREADS: usize = 4;
    let (tried, covered) = (jobs.len(), jobs.iter().filter(|j| j.2).count());
    let mut failures = Vec::new();
    std::thread::scope(|scope| {
        let mut flying = Vec::new();
        for n in 0..THREADS {
            let (mut w, mut banned) = (w.clone(), banned.clone());
            let (seeds, jobs) = (&seeds, &jobs);
            flying.push(scope.spawn(move || {
                let mut failed = Vec::new();
                for &(x, z, under) in jobs.iter().skip(n).step_by(THREADS) {
                    if let Err(e) = swims_home(&mut w, g, seeds, &mut banned, (x, z), 9000) {
                        failed.push(format!(
                            "from ({x}, {z}){}: {e}",
                            if under { " under cover" } else { "" }
                        ));
                    }
                }
                (failed, banned)
            }));
        }
        for t in flying {
            let (failed, struck) = t.join().unwrap();
            failures.extend(failed);
            banned.extend(struck);
        }
    });
    println!(
        "the real body tried {tried} swims ({covered} under cover): {} did not get home; {} steps from water to a stone did not work",
        failures.len(),
        banned.len()
    );
    let mut bad: Vec<_> = banned
        .iter()
        .map(|&(a, b)| (cell_of(g, a), cell_of(g, b)))
        .collect();
    bad.sort();
    for (a, b) in bad.iter().take(40) {
        println!("  no step from {a:?} to {b:?}");
    }
    for f in failures.iter().take(20) {
        println!("  {f}");
    }
    assert!(
        failures.is_empty(),
        "{} swims did not get home",
        failures.len()
    );
}

/// **The apron can be climbed onto from a swim**: the lake round it is
/// shallows for 13 m or more (nothing is deep within 3 m of its rim), and
/// the nearest deep water in every direction is crossed on foot and
/// climbed out of by the real body, onto the apron.
#[test]
fn a_swimmer_climbs_onto_the_apron() {
    let mut w = recruit();
    let (ground, o) = (w.terrain(), w.map_origin());
    let g = the_lake(&ground, o);
    let (cx, cz, r) = (layout::APRON.x, layout::APRON.z, layout::APRON.radius);
    let disc: Vec<usize> = (0..g.kind.len())
        .filter(|&k| {
            let (x, z) = cell_of(g, k);
            g.kind[k] == Cell::Land && flat((x * 100, 0, z * 100), (cx, cz)) <= r
        })
        .collect();
    let mut banned = Banned::new();
    let mut nearest = [(i32::MAX, 0, 0); 12];
    for k in 0..g.kind.len() {
        if g.kind[k] != Cell::Deep {
            continue;
        }
        let (x, z) = cell_of(g, k);
        let (dx, dz) = (x * 100 - cx, z * 100 - cz);
        let far = flat((x * 100, 0, z * 100), (cx, cz)) - r;
        let a = (dz as f32).atan2(dx as f32);
        let sector = (((a / std::f32::consts::TAU + 1.0).fract() * 12.0) as usize).min(11);
        if far < nearest[sector].0 {
            nearest[sector] = (far, x, z);
        }
    }
    for (sector, &(far, x, z)) in nearest.iter().enumerate() {
        assert!(far < i32::MAX, "no deep water in sector {sector}");
        assert!(
            far >= 300,
            "deep water {far} cm off the rim, sector {sector}"
        );
        let got = swims_home(&mut w, g, &disc, &mut banned, (x, z), 9000);
        println!(
            "sector {sector}: deep water {} m off the rim at ({x}, {z}): {got:?}",
            far / 100
        );
        assert!(got.is_ok(), "sector {sector}: {got:?}");
    }
}

/// **Every place the lake touches a way can be climbed onto**: from every
/// cell of deep water within 12 m of the ways, the real body gets onto them.
#[test]
fn every_edge_of_the_ways_can_be_climbed_onto() {
    let mut w = recruit();
    let (ground, o) = (w.terrain(), w.map_origin());
    let g = the_lake(&ground, o);
    let seeds = ways_seeds(g);
    let pts: Vec<(i32, i32)> = seeds.iter().map(|&k| cell_of(g, k)).collect();
    let mut banned = Banned::new();
    let (mut tried, mut failed) = (0, Vec::new());
    for k in 0..g.kind.len() {
        if g.kind[k] != Cell::Deep {
            continue;
        }
        let (x, z) = cell_of(g, k);
        if pts
            .iter()
            .all(|p| (p.0 - x).pow(2) + (p.1 - z).pow(2) > 12 * 12)
        {
            continue;
        }
        tried += 1;
        if let Err(e) = swims_home(&mut w, g, &seeds, &mut banned, (x, z), 6000) {
            failed.push(format!("({x}, {z}): {e}"));
        }
    }
    println!(
        "{tried} swims from deep water within 12 m of the ways, {} failed",
        failed.len()
    );
    assert!(tried > 0 && failed.is_empty(), "{failed:?}");
}
