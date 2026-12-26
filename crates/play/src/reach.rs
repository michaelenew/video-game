//! **Can the place be walked to at all?** Asked once, before a `goto` takes a
//! step, so a tester is told at frame zero what the planner would otherwise
//! find out after a minute of walking.
//!
//! The question is the terrain's, as everywhere here (`Terrain::ground_under`
//! on a coarse grid; no table of boxes is walked). The grid is *generous*: a
//! step may climb as high as the best held jump (`climb`), fall as far as a
//! planned drop (`FALL_LIMIT`), and cross a short void at the same height
//! (`HOP`). A place the grid cannot reach is therefore out of reach of walking
//! and jumping over this ground for anybody; a place it can reach may still be
//! refused later by the planner's rehearsals, which is the old, slower answer.
//!
//! **A far goal gets a coarser grid, never none** (round 8): the grid is at most `SIDE` cells a side, so a
//! goal 600 m off is judged on cells of 3 m or more (up to `COARSEST`), not waved through to be walked at for
//! two minutes. Past that the grid cannot judge and walking carries on.
//!
//! What is said is what stops the walk and how big it is -- a face, a drop, a
//! gap, a fall of water -- never where to go instead.

use sim::fixed::Fx;
use sim::{V3, World};

use crate::path::FALL_LIMIT;
use crate::{flat_gap, m};

/// Grid cell, metres.
const CELL: f32 = 2.5;
/// How near a place the grid chose is reached, metres: a coarse cell and its corner.
pub(crate) const STEP: f32 = COARSEST * 0.8;
/// The highest step up the grid allows is **the class's own full held jump**
/// (`crate::jump::rise`, measured by running it), not a number written here:
/// the grid and the planner's search for a top (`path::candidates`) agree.
fn climb(w: &World) -> f32 {
    crate::jump::rise(w.players[0].class)
}
/// The widest void crossed at about the same height, in cells.
const HOP: i32 = 3;
/// How far past the two ends the grid reaches, metres.
const MARGIN: f32 = 40.0;
/// Cells a side the grid may have.
const SIDE: i32 = 220;
/// The coarsest cell, metres: a goal so far that even this does not fit is not judged.
const COARSEST: f32 = 10.0;

/// Water this deep is over a head (`tuning::water_swim_from`, in metres): not
/// walked, so not a road for a goto.
fn deep() -> f32 {
    m(sim::tuning::water_swim_from())
}

/// What the grid made of a goal.
pub(crate) enum Verdict {
    /// Walking reaches it, or the grid could not judge: carry on.
    Open,
    /// Walking does not: what stops it, in words.
    Shut(String),
}

/// A point `(i, j)` cells from `me`, at a probed height, on the floor.
struct Grid<'a> {
    /// Metres a cell.
    cell: f32,
    w: &'a World,
    me: V3,
    lo: (i32, i32),
    n: (i32, i32),
    /// The highest step up, metres: the class's jump.
    climb: f32,
    /// The deepest step down, metres.
    fall: f32,
}

impl Grid<'_> {
    fn at(&self, i: i32, j: i32) -> (Fx, Fx) {
        (
            self.me
                .x
                .add(Fx::from_raw((i as f32 * self.cell * 65536.0) as i32)),
            self.me
                .z
                .add(Fx::from_raw((j as f32 * self.cell * 65536.0) as i32)),
        )
    }

    /// The top under the cell, found from `from` metres up the way a body
    /// there would meet it.
    fn height(&self, i: i32, j: i32, from: f32) -> f32 {
        let (x, z) = self.at(i, j);
        let y = Fx::from_raw((from * 65536.0) as i32);
        // **A point exactly on the joint of two tiles of rock is over neither**
        // (round 11): a terrace is a row of boxes, and a cell centre that lands
        // on the seam between two reads the land under them, a pit nobody
        // stands in. Asked again a centimetre either way, the seam is not
        // there; the top is the highest of them.
        let cm = Fx::from_raw(655);
        let ground = self.w.terrain();
        let at = |dx: Fx, dz: Fx| ground.ground_under(V3::new(x.add(dx), y, z.add(dz)));
        m(at(Fx::ZERO, Fx::ZERO)
            .max(at(cm, cm))
            .max(at(cm.neg(), cm.neg())))
    }

    /// How deep the water is over the cell for a body standing at `h`
    /// (metres): nought on dry ground, and nought on a top above the surface.
    /// The lake's depth is over the *land* (`Terrain::water_depth_at`); a roof
    /// of rock standing over it is dry, so the question is `sim::water::wet`
    /// at the feet's own height, the game's answer (the Shelf's roof, 190 m
    /// over a lake the land holds).
    fn water(&self, i: i32, j: i32, h: f32) -> f32 {
        let (x, z) = self.at(i, j);
        water_over(&self.w.terrain(), x, z, h)
    }

    /// Where a swimmer's feet are held over the cell, come at from `h`: `None`
    /// where the water is no swim, or something stands out of it.
    fn afloat(&self, i: i32, j: i32, h: f32) -> Option<f32> {
        let (x, z) = self.at(i, j);
        let ground = self.w.terrain();
        let at = V3::new(x, Fx::from_raw((h * 65536.0) as i32), z);
        let (surface, bed) = sim::water::column(&ground, at)?;
        let (surface, bed) = (m(surface), m(bed));
        let top = self.height(i, j, h.max(surface) + self.climb);
        (surface - bed >= deep() && top <= surface).then(|| surface - m(sim::tuning::water_float()))
    }

    fn inside(&self, i: i32, j: i32) -> bool {
        i >= self.lo.0 && j >= self.lo.1 && i < self.lo.0 + self.n.0 && j < self.lo.1 + self.n.1
    }

    fn index(&self, i: i32, j: i32) -> usize {
        ((j - self.lo.1) * self.n.0 + (i - self.lo.0)) as usize
    }
}

/// **The water over a place a body stands at height `y`**, metres. On the
/// land it is the lake's depth (`Terrain::water_depth_at`, the one question);
/// on a top of rock standing over the land (the Shelf's roof) the lake is
/// under it, and the water is what reaches the feet there (`sim::water::wet`).
fn water_over(t: &sim::arena::Terrain, x: Fx, z: Fx, y: f32) -> f32 {
    let at = V3::new(x, Fx::from_raw((y * 65536.0) as i32), z);
    let depth = t.water_depth_at(at).map_or(0.0, m);
    if depth <= 0.0 || y - m(t.relief_at(at)) <= 0.3 {
        return depth;
    }
    crate::path::feet_water(t, V3::new(x, Fx::from_raw((y * 65536.0) as i32), z))
}

/// Is `goal` (the world's coordinates) walkable from where the fighter stands?
pub(crate) fn can_walk(w: &World, goal: V3) -> Verdict {
    can_walk_near(w, goal, 3.0, true)
}

/// [`can_walk`] to within `near` metres of the goal (a landmark is a thing
/// to come up to, not a point to stand on).
///
/// `level` asks that the place be at a height a jump makes from the last cell
/// reached; a landmark is come up to at any height (the foot of a fall is a
/// lake bed, and the apron is the near end of it).
pub(crate) fn can_walk_near(w: &World, goal: V3, near: f32, level: bool) -> Verdict {
    can_walk_to(w, goal, near, level).0
}

/// [`can_walk_near`], and where the grid's search stood when it got there: the
/// place (the world's frame, a cell's middle at that cell's height) within `near`
/// of the goal that walking reaches. A goal in the water, or on a stone, is
/// walked toward by way of such a place, not at the straight distance to it.
pub(crate) fn can_walk_to(w: &World, goal: V3, near: f32, level: bool) -> (Verdict, Option<V3>) {
    let climb = climb(w);
    let me = w.players[0].pos;
    let (gx, gz) = (m(goal.x.sub(me.x)), m(goal.z.sub(me.z)));
    // The cell that makes the whole span, margins and all, fit in SIDE cells.
    let span = gx.abs().max(gz.abs()) + 2.0 * MARGIN;
    let cell = CELL.max(span / (SIDE - 4) as f32);
    if cell > COARSEST {
        return (Verdict::Open, None);
    }
    let lo = (
        ((gx.min(0.0) - MARGIN) / cell).floor() as i32,
        ((gz.min(0.0) - MARGIN) / cell).floor() as i32,
    );
    let hi = (
        ((gx.max(0.0) + MARGIN) / cell).ceil() as i32,
        ((gz.max(0.0) + MARGIN) / cell).ceil() as i32,
    );
    let n = (hi.0 - lo.0 + 1, hi.1 - lo.1 + 1);
    if n.0 > SIDE || n.1 > SIDE {
        return (Verdict::Open, None);
    }
    let g = Grid {
        cell,
        w,
        me,
        lo,
        n,
        climb,
        fall: FALL_LIMIT,
    };
    let gcell = ((gx / cell).round() as i32, (gz / cell).round() as i32);
    let gh = g.height(gcell.0, gcell.1, m(me.y) + 60.0);
    let afloat = g.water(gcell.0, gcell.1, m(goal.y)) >= deep();
    let mut height = vec![f32::NAN; (n.0 * n.1) as usize];
    let mut queue = std::collections::VecDeque::new();
    height[g.index(0, 0)] = m(me.y);
    queue.push_back((0, 0));
    // The cell nearest the goal that was reached: (flat metres, i, j).
    let mut nearest = (f32::MAX, 0, 0);
    let mut found = None;
    let mut best: Option<(f32, i32, i32, f32)> = None;
    while let Some((i, j)) = queue.pop_front() {
        let h = height[g.index(i, j)];
        let flat = ((i - gcell.0) as f32).hypot((j - gcell.1) as f32) * cell;
        if flat < nearest.0 {
            nearest = (flat, i, j);
        }
        if flat <= near.max(cell) && (!level || (h - gh).abs() <= climb) {
            if near <= 3.5 {
                found = Some((i, j, h));
                break;
            }
            // A place to come up to: the search goes on, for the driest cell
            // within it, nearest the goal (a shore, not a ford).
            let wet = if g.water(i, j, h) > crate::path::WADE {
                1000.0
            } else {
                0.0
            };
            // And, for what stands out in deep water, at a height that counts
            // as having come to it, which the walk asks as well: it made for
            // a boulder's top too high to arrive on, once the fall's near
            // shore was deep (2026-12-23). A crag is come to up its side.
            let high = if afloat && (h - m(goal.y)).abs() > crate::bot::LANDMARK_LEVEL {
                500.0
            } else {
                0.0
            };
            let score = flat + wet + high;
            if best.is_none_or(|(s, ..)| score < s) {
                best = Some((score, i, j, h));
            }
        }
        for (di, dj) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            let (ni, nj) = (i + di, j + dj);
            if !g.inside(ni, nj) || !height[g.index(ni, nj)].is_nan() {
                continue;
            }
            let hn = match step(&g, i, j, h, di, dj) {
                Some(hn) => hn,
                None if di == 0 || dj == 0 => match hop(&g, i, j, h, di, dj) {
                    Some((hi, hj, hn)) if g.inside(hi, hj) && height[g.index(hi, hj)].is_nan() => {
                        height[g.index(hi, hj)] = hn;
                        queue.push_back((hi, hj));
                        continue;
                    }
                    _ => continue,
                },
                None => continue,
            };
            height[g.index(ni, nj)] = hn;
            queue.push_back((ni, nj));
        }
    }
    if found.is_none() {
        found = best.map(|(_, i, j, h)| (i, j, h));
    }
    if let Some((i, j, h)) = found {
        let (x, z) = g.at(i, j);
        return (
            Verdict::Open,
            Some(V3::new(x, Fx::from_raw((h * 65536.0) as i32), z)),
        );
    }
    let (_, ri, rj) = nearest;
    let (rx, rz) = (ri as f32 * cell, rj as f32 * cell);
    let h = height[g.index(ri, rj)];
    // What the way from the nearest reached cell toward the goal runs into.
    let (dx, dz) = (gx - rx, gz - rz);
    let len = dx.hypot(dz).max(0.01);
    let (ux, uz) = (dx / len, dz / len);
    let mut said = None;
    let on_land = m(me.y.sub(w.terrain().relief_at(me))) <= 0.3;
    let mut last = h;
    let mut d = 1.0;
    while d <= len.min(40.0) && said.is_none() {
        let (x, z) = (rx + ux * d, rz + uz * d);
        let probe = V3::new(
            me.x.add(Fx::from_raw((x * 65536.0) as i32)),
            Fx::from_raw(((h + climb) * 65536.0) as i32),
            me.z.add(Fx::from_raw((z * 65536.0) as i32)),
        );
        let y = m(w.terrain().ground_under(probe));
        let wet = |y: f32| {
            let p = V3::new(probe.x, Fx::from_raw((y * 65536.0) as i32), probe.z);
            w.terrain().material_under(p) == sim::arena::Material::Water
        };
        // From the land the lake is read under whatever stands over it (a
        // face before the water is still the way to it); from a top of rock
        // over the land it is what reaches the feet there.
        let swim = if on_land {
            w.terrain().water_depth_at(probe).map_or(0.0, m)
        } else {
            water_over(&w.terrain(), probe.x, probe.z, y)
        };
        if swim >= deep() {
            said = Some(format!(
                "deep water ({swim:.1} m, over a head: it is swum, not walked, and goto does not swim)"
            ));
        } else if y - last > climb {
            let what = if wet(y) { "a fall of water" } else { "a face" };
            said = Some(format!("{what} {:.0} m high", y - last));
        } else if h - y > FALL_LIMIT {
            said = Some(format!("a drop of {:.0} m", h - y));
        }
        last = y;
        d += 1.0;
    }
    let blocker = said.unwrap_or_else(|| {
        // Nothing sheer on the straight line: the ground beside it.
        format!(
            "ground that steps {:.0} m up or {:.0} m down at its edge",
            climb, FALL_LIMIT
        )
    });
    let short = flat_gap(
        V3::new(
            me.x.add(Fx::from_raw((rx * 65536.0) as i32)),
            Fx::ZERO,
            me.z.add(Fx::from_raw((rz * 65536.0) as i32)),
        ),
        goal,
    );
    (
        Verdict::Shut(format!(
            "walking stops {short:.0} m short of that place: {blocker} lies across the way. \
         That is the limit of walking over this ground, which climbs no higher than a jump; \
         by hand, {}",
            crate::jump::words(w.players[0].class)
        )),
        None,
    )
}

/// How far along its way the next place planned to is, metres.
const AHEAD: f32 = 24.0;
/// How near a place on the way is passed, metres.
pub(crate) const PASSED: f32 = 4.0;

/// **A way over ground that has been on the tester's screen**, on the same grid: a guide the
/// planner is walked along a stretch at a time. It is never told of.
pub(crate) struct Way {
    /// Map coordinates, from the feet to the goal.
    points: Vec<V3>,
    /// The point last planned to.
    at: usize,
    /// No step down in it costs health.
    pub unhurt: bool,
    /// It may cross water over a head.
    swum: bool,
}

impl Way {
    /// A way through places the body has stood on (map coordinates): nothing in it costs
    /// health, going back.
    pub(crate) fn through(points: Vec<V3>) -> Way {
        Way {
            points,
            at: 0,
            unhurt: true,
            swum: false,
        }
    }

    /// The next place to plan to (map coordinates), or `None` when the goal itself is next.
    pub(crate) fn next(&mut self, w: &World) -> Option<V3> {
        let me = w.players[0].pos.add(w.map_origin());
        // Where the body is along it: the nearest point from the last one planned to,
        // never back.
        let from = self.at.saturating_sub(16);
        let near = (from..=self.at)
            .min_by(|&a, &b| {
                let d = |i: usize| {
                    let p = self.points[i];
                    flat_gap(p, me) + 3.0 * m(p.y.sub(me.y)).abs()
                };
                d(a).total_cmp(&d(b))
            })
            .unwrap_or(self.at);
        let mut length = 0.0;
        let mut i = near;
        while i + 1 < self.points.len() && (length < AHEAD || i <= self.at) {
            // Height counts: a way down a face is long, however short on the flat.
            let (a, b) = (self.points[i], self.points[i + 1]);
            length += flat_gap(a, b) + m(b.y.sub(a.y)).abs();
            i += 1;
        }
        if i + 1 >= self.points.len() {
            // The planner makes the last of a dry way for itself; a swim's it
            // cannot, so that one is followed to its end.
            let last = self.points.len().saturating_sub(1);
            if !self.swum || self.at >= last {
                return None;
            }
            self.at = last;
            return self.points.last().copied();
        }
        self.at = i;
        Some(self.points[i])
    }
}

/// The way from the feet to `goal` (the world's coordinates) over ground `seen` (asked in map
/// coordinates): by steps that cost no health where there is one, else by any a goto takes.
/// Dry, unless it may `swim`: then water over a head is crossed at its surface.
pub(crate) fn way(
    w: &World,
    goal: V3,
    near: f32,
    swim: bool,
    seen: &dyn Fn(f32, f32) -> bool,
) -> Option<Way> {
    [crate::path::FREE_DROP, FALL_LIMIT]
        .into_iter()
        .find_map(|fall| {
            let points = search_way(w, goal, near, fall, swim, seen)?;
            Some(Way {
                points,
                at: 0,
                unhurt: fall < FALL_LIMIT,
                swum: swim,
            })
        })
}

fn search_way(
    w: &World,
    goal: V3,
    near: f32,
    fall: f32,
    swim: bool,
    seen: &dyn Fn(f32, f32) -> bool,
) -> Option<Vec<V3>> {
    /// Further round than `MARGIN`: a way back off a crag goes wide of the two ends.
    const WIDE: f32 = 80.0;
    let me = w.players[0].pos;
    let o = w.map_origin();
    let (gx, gz) = (m(goal.x.sub(me.x)), m(goal.z.sub(me.z)));
    let span = gx.abs().max(gz.abs()) + 2.0 * WIDE;
    let cell = CELL.max(span / (SIDE - 4) as f32);
    if cell > COARSEST {
        return None;
    }
    let lo = (
        ((gx.min(0.0) - WIDE) / cell).floor() as i32,
        ((gz.min(0.0) - WIDE) / cell).floor() as i32,
    );
    let n = (
        ((gx.max(0.0) + WIDE) / cell).ceil() as i32 - lo.0 + 1,
        ((gz.max(0.0) + WIDE) / cell).ceil() as i32 - lo.1 + 1,
    );
    if n.0 > SIDE || n.1 > SIDE {
        return None;
    }
    let g = Grid {
        cell,
        w,
        me,
        lo,
        n,
        climb: climb(w),
        fall,
    };
    let gcell = ((gx / cell).round() as i32, (gz / cell).round() as i32);
    let gh = m(goal.y);
    let size = (n.0 * n.1) as usize;
    let mut height = vec![f32::NAN; size];
    let mut parent = vec![(0i32, 0i32); size];
    let mut queue = std::collections::VecDeque::from([(0, 0)]);
    height[g.index(0, 0)] = m(me.y);
    while let Some((i, j)) = queue.pop_front() {
        let h = height[g.index(i, j)];
        if ((i - gcell.0) as f32).hypot((j - gcell.1) as f32) * cell <= near.max(cell)
            && (h - gh).abs() <= g.climb
        {
            let mut out = Vec::new();
            let mut c = (i, j);
            while c != (0, 0) {
                let (x, z) = g.at(c.0, c.1);
                let y = Fx::from_raw((height[g.index(c.0, c.1)] * 65536.0) as i32);
                out.push(V3::new(x, y, z).add(o));
                c = parent[g.index(c.0, c.1)];
            }
            out.reverse();
            return Some(out);
        }
        for (di, dj) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            let (mut ni, mut nj) = (i + di, j + dj);
            if !g.inside(ni, nj) || !height[g.index(ni, nj)].is_nan() {
                continue;
            }
            if swim && let Some(afloat) = g.afloat(ni, nj, h) {
                // Held at the surface over the bed, wherever it is come at from.
                let (x, z) = g.at(ni, nj);
                if h - afloat <= g.fall && seen(m(x.add(o.x)), m(z.add(o.z))) {
                    height[g.index(ni, nj)] = afloat;
                    parent[g.index(ni, nj)] = (i, j);
                    queue.push_back((ni, nj));
                }
                continue;
            }
            // Out of the water only where a swimmer is hoisted.
            let swimming = swim && g.afloat(i, j, h).is_some();
            let out = m(sim::tuning::water_float().add(sim::tuning::water_climb_out()));
            let hn = match step(&g, i, j, h, di, dj) {
                Some(hn) if swimming && hn - h > out => continue,
                Some(hn) => hn,
                None if di == 0 || dj == 0 => match hop(&g, i, j, h, di, dj) {
                    Some((hi, hj, hn)) if g.inside(hi, hj) && height[g.index(hi, hj)].is_nan() => {
                        (ni, nj) = (hi, hj);
                        hn
                    }
                    _ => continue,
                },
                None => continue,
            };
            let (x, z) = g.at(ni, nj);
            // A way is dry: where only wading gets there, the planner's own search,
            // which weighs the water, is left to it.
            let wet = g.water(ni, nj, hn);
            if !seen(m(x.add(o.x)), m(z.add(o.z)))
                || (!swim && wet > crate::path::WADE && wet >= g.water(i, j, h))
            {
                continue;
            }
            height[g.index(ni, nj)] = hn;
            parent[g.index(ni, nj)] = (i, j);
            queue.push_back((ni, nj));
        }
    }
    None
}

/// **Ground one can walk away from** at `p` (the world's coordinates): in several of the
/// ways round it the ground runs on for twenty metres with no step in it.
pub(crate) fn open_ground(w: &World, p: V3) -> bool {
    let ground = w.terrain();
    let open = (0..16)
        .filter(|&k| {
            let dir = V3::from_turns(Fx::from_raw(65536 * k / 16));
            let mut y = p.y;
            (1..=10).all(|i| {
                let q = p.add(dir.scale(Fx::from_int(2 * i)));
                let next = ground.ground_under(V3::new(q.x, y.add(Fx::from_int(2)), q.z));
                let level = m(next.sub(y)).abs() <= 1.0;
                y = next;
                level
            })
        })
        .count();
    open >= 6
}

/// One step to a neighbour cell: its height, if a body walks or drops to it.
fn step(g: &Grid, i: i32, j: i32, h: f32, di: i32, dj: i32) -> Option<f32> {
    // The middle of the step as well, so a thin wall is not stepped across.
    let (mi, mj) = (i as f32 + di as f32 * 0.5, j as f32 + dj as f32 * 0.5);
    let (mx, mz) = (
        g.me.x.add(Fx::from_raw((mi * g.cell * 65536.0) as i32)),
        g.me.z.add(Fx::from_raw((mj * g.cell * 65536.0) as i32)),
    );
    let mid = m(g.w.terrain().ground_under(V3::new(
        mx,
        Fx::from_raw(((h + g.climb) * 65536.0) as i32),
        mz,
    )));
    // **Deep water is not a road** (`sim::water`): over a head a body swims,
    // slowly, at the surface, and the bed is not walked. A step into it is
    // refused unless it is no deeper than where the body already is, so a
    // swimmer can always be walked to the bank.
    let hn = g.height(i + di, j + dj, h + g.climb);
    let there = g.water(i + di, j + dj, hn);
    if there >= deep() && there > g.water(i, j, h) {
        return None;
    }
    let up = hn - h;
    ((-g.fall..=g.climb).contains(&up) && mid - h <= g.climb && h - mid <= g.fall).then_some(hn)
}

/// A short void crossed along an axis: where it lands, if it does.
fn hop(g: &Grid, i: i32, j: i32, h: f32, di: i32, dj: i32) -> Option<(i32, i32, f32)> {
    // Only over a void: the cell next to it is a fall, not a wall.
    if g.height(i + di, j + dj, h + 2.0) - h > -3.0 {
        return None;
    }
    // A void of about 7.5 m, in cells of this size (never fewer than two).
    for k in 2..=((HOP as f32 * CELL / g.cell).round() as i32).max(2) {
        let (ti, tj) = (i + di * k, j + dj * k);
        if !g.inside(ti, tj) {
            return None;
        }
        let hn = g.height(ti, tj, h + 2.0);
        if (-2.0..=1.5).contains(&(hn - h)) {
            return Some((ti, tj, hn));
        }
    }
    None
}
