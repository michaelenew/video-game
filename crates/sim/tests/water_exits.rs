//! **A swimmer gets out wherever a wader could step** (2026-12-21, water10
//! README "For the Engine lead", round 12's pockets at the pillar's foot).
//!
//! A swimmer pressed against a stone or a bank is hoisted onto it where she
//! is stopped (`water::hoist`), whether its top is under the surface, over it
//! or on a stone that flares; a body wading past its knees is as well; a
//! ledge hold with no way up lets go of a walker pressing into it; and a body
//! dropped round the first pillar's foot gets out.
use sim::arena::{ArenaId, Material, Solid};
use sim::class::MOVERS;
use sim::{Class, Fx, Input, V3, World, valley, water};

fn world(class: Class) -> World {
    World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}
fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}
fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}
fn aim_at(dx: f32, dz: f32) -> u16 {
    sim::math::atan2_turns(fx(dz), fx(dx)).raw() as u16
}

/// Put player 0 at a point, in the air, hold W toward a direction for
/// `frames`; the highest her feet were while standing on something.
fn push(class: Class, at: (f32, f32, f32), dir: (f32, f32), frames: u32) -> f32 {
    let mut w = world(class);
    let p = &mut w.players[0];
    p.pos = V3::new(fx(at.0), fx(at.1), fx(at.2));
    p.vel = V3::ZERO;
    p.grounded = false;
    let mut best = f32::MIN;
    for _ in 0..frames {
        w.advance([
            Input::looking_at(Input::W, aim_at(dir.0, dir.1), 0),
            Input::new(0),
        ]);
        let p = &w.players[0];
        if p.grounded {
            best = best.max(f(p.pos.y));
        }
    }
    best
}

/// Find the course's submerged stone and a clear approach from deep water.
/// The first low solid in the map can be one step of a rising bank. A
/// swimmer pressing on for 120 frames walks up that bank past its top.
fn sunk_stone(w: &World) -> (f32, (f32, f32, f32), (f32, f32)) {
    let t = w.terrain();
    let (lo, hi) = sim::underfall::course::SUNK;
    let stone = Solid::cm(lo, hi, Material::Rock);
    for s in t.solids().filter(|s| *s == stone) {
        let top = f(s.max.y);
        let (hx, hz) = (
            (f(s.max.x) - f(s.min.x)) / 2.0,
            (f(s.max.z) - f(s.min.z)) / 2.0,
        );
        if !(-0.8..=-0.05).contains(&top) || hx.min(hz) < 0.5 || hx.max(hz) > 12.0 {
            continue;
        }
        let (cx, cz) = (f(s.min.x) + hx, f(s.min.z) + hz);
        for (dx, dz) in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            let (x, z) = (cx - dx * (hx + 1.0), cz - dz * (hz + 1.0));
            let deep = t
                .water_depth_at(sim::atlas::lower_land(fx(x), fx(z)))
                .is_some_and(|d| f(d) >= 1.6);
            let at = V3::new(fx(x), fx(-1.3), fx(z));
            let r = t.resolve(at, V3::ZERO, false);
            // Nothing else stands on it: what is under a body there is its top.
            let bare = (f(t.ground_under(V3::new(fx(cx), fx(5.0), fx(cz)))) - top).abs() < 0.02;
            if deep && bare && flat(at, r.pos) < 0.02 {
                return (top, (x, -1.3, z), (dx, dz));
            }
        }
    }
    panic!(
        "no stone with a top just under the surface is left in the lake: keep one (water_exits a1)"
    );
}

#[test]
fn a_swimmer_climbs_a_stone_whose_top_is_under_the_surface() {
    for class in MOVERS {
        let (cap, at, dir) = sunk_stone(&world(class));
        let top = push(class, at, dir, 120);
        eprintln!("{class:?} a1: from {at:?} at a top of {cap:.2}, stood at {top:.2}");
        assert!(
            (top - cap).abs() < 0.05,
            "{class:?} never stood on the stone: {top}, its top {cap}"
        );
        let top = push(class, (-40.4, -1.3, 574.5), (1.0, 0.0), 120);
        eprintln!("{class:?} a2: stood at {top:.2}");
        assert!(
            top > -1.25,
            "{class:?} never stood on the wall's stone: {top}"
        );
    }
}

/// **Out of the water is a move with a clock, not a jump of the picture**
/// (2026-12-24, the owner: "you just appear on the land"): from where she was
/// stopped straight up to the top and then on to it, over as many frames as
/// the bank is high, never far in one of them; and a blow part way puts her
/// back in the water.
#[test]
fn the_climb_out_of_the_water_is_carried_frame_by_frame() {
    use sim::state::Grip;
    for class in MOVERS {
        let mut lengths = Vec::new();
        let sunk = sunk_stone(&world(class));
        let spots = [
            (sunk.1, sunk.2),
            ((13.84, -1.3, 492.53), (0.0, 1.0)), // the boulder that flares
        ];
        for (at, dir) in spots {
            for struck in [false, true] {
                let mut w = world(class);
                let p = &mut w.players[0];
                p.pos = V3::new(fx(at.0), fx(at.1), fx(at.2));
                p.vel = V3::ZERO;
                p.grounded = false;
                let push = Input::looking_at(Input::W, aim_at(dir.0, dir.1), 0);
                let mut frames = 0;
                while w.players[0].ledge.grip != Grip::Out {
                    w.advance([push, Input::new(0)]);
                    frames += 1;
                    assert!(frames < 120, "{class:?} never began to climb at {at:?}");
                }
                let held = w.players[0].ledge;
                let total = held.out_frames();
                let mut taken = 0;
                let mut over = false;
                while w.players[0].ledge.is_some() {
                    let was = w.players[0].pos;
                    if struck && taken == total / 2 {
                        w.players[0].action = sim::state::Action::HitStun { left: 20 };
                    }
                    w.advance([push, Input::new(0)]);
                    taken += 1;
                    let p = &w.players[0];
                    let across = flat(was, p.pos);
                    let up = f(p.pos.y) - f(was.y);
                    if !struck {
                        // Up first, then over.
                        over |= across > 0.001;
                        assert!(
                            !over || up < 0.001,
                            "{class:?}: rose {up} after she was over the top"
                        );
                        assert!(
                            up < 0.5 && across < 0.45,
                            "{class:?} at {at:?}: {up} up and {across} across in one frame"
                        );
                    }
                    assert!(taken <= total + 1);
                }
                let p = &w.players[0];
                if struck {
                    assert!(!p.grounded, "{class:?} was struck and stood on the bank");
                } else {
                    assert_eq!(taken, total, "{class:?} at {at:?}");
                    assert!(p.grounded && flat(p.pos, held.edge.at) < 0.02);
                    lengths.push(total);
                }
            }
        }
        eprintln!("{class:?}: {lengths:?} frames");
        assert!(lengths[0] < lengths[1], "a higher bank takes longer");
        assert!(lengths.iter().all(|l| *l <= 40), "painful: {lengths:?}");
    }
}

/// **A jump leaves the climb from half-way** (2026-12-24): space pressed at any
/// frame of it is a jump, on that frame or at half-way if that is later, and
/// she comes down on the bank. The second is a boulder that leans out over her:
/// there it waits till she is over the lip.
#[test]
fn a_jump_leaves_the_climb_from_half_way() {
    use sim::state::Grip;
    for class in MOVERS {
        let sunk = sunk_stone(&world(class));
        for (at, dir) in [(sunk.1, sunk.2), ((13.84, -1.3, 492.53), (0.0, 1.0))] {
            for share in [0, 25, 50, 75, 100] {
                let mut w = world(class);
                let p = &mut w.players[0];
                p.pos = V3::new(fx(at.0), fx(at.1), fx(at.2));
                p.vel = V3::ZERO;
                p.grounded = false;
                let aim = aim_at(dir.0, dir.1);
                let push = Input::looking_at(Input::W, aim, 0);
                while w.players[0].ledge.grip != Grip::Out {
                    w.advance([push, Input::new(0)]);
                }
                let held = w.players[0].ledge;
                let total = held.out_frames();
                // Include the last frame, even on a very short climb.
                let press = ((total as u32 * share / 100) as u8).min(total - 1);
                let mut frame = 0;
                while w.players[0].ledge.is_some() {
                    // A tap of six frames, let go again before half-way.
                    let down = (press..press + 6).contains(&frame);
                    let space = if down {
                        Input::W | Input::SPACE
                    } else {
                        Input::W
                    };
                    w.advance([Input::looking_at(space, aim, 0), Input::new(0)]);
                    frame += 1;
                }
                let p = w.players[0];
                let half = total.div_ceil(2);
                let lip = (total as u32 * 65 / 100) as u8 + 2;
                let latest = if at == sunk.1 { half } else { lip };
                assert!(
                    (half.max(press + 1)..=latest.max(press + 1)).contains(&frame),
                    "{class:?} pressed at {press} of {total}: left at {frame}"
                );
                assert!(
                    !p.grounded && f(p.vel.y) > 5.0,
                    "{class:?} pressed at {press} of {total} at {at:?}: {:?}",
                    p.vel
                );
                let (from, mut top) = (f(held.edge.at.y), f(p.pos.y));
                // On over the bank: past where the climb would have stood
                // her, higher than it.
                let mut cleared = false;
                for _ in 0..60 {
                    w.advance([push, Input::new(0)]);
                    let p = &w.players[0];
                    top = top.max(f(p.pos.y));
                    cleared |= f(p.pos.y) > from - 0.05 && flat(p.pos, held.edge.at) < 0.3;
                }
                assert!(top > from + 0.6, "{class:?} rose to {top} over {from}");
                assert!(cleared, "{class:?} never got over the bank at {from}");
            }
        }
    }
}

/// **A swimmer is on the ground to the camera, and a stroke is a metre count
/// of its own**: over eleven metres of water the framing stays the walker's,
/// and one cycle of the arms carries her `water_stroke`.
#[test]
fn a_swimmer_is_framed_as_a_walker_and_strokes_slowly() {
    let mut w = world(Class::Champion);
    let (_, at, dir) = sunk_stone(&w);
    let p = &mut w.players[0];
    p.pos = V3::new(fx(at.0), fx(at.1), fx(at.2));
    p.vel = V3::ZERO;
    p.grounded = false;
    // Away from the stone, into the lake.
    let away = Input::looking_at(Input::W, aim_at(-dir.0, -dir.1), 0);
    for _ in 0..40 {
        w.advance([away, Input::new(0)]);
    }
    let (mut turned, mut swum) = (0u32, 0.0);
    for _ in 0..60 {
        let was = w.players[0];
        w.advance([away, Input::new(0)]);
        let p = &w.players[0];
        assert!(water::afloat(p, &w.terrain()), "left the water");
        assert_eq!(p.aloft, Fx::ZERO, "the camera thinks she is in the air");
        turned += p.stride.wrapping_sub(was.stride) as u32;
        swum += flat(was.pos, p.pos);
    }
    let strokes = turned as f32 / 65536.0;
    let each = swum / strokes;
    let want = f(sim::tuning::water_stroke());
    eprintln!("{swum:.2} m in {strokes:.2} strokes");
    assert!((each - want).abs() < 0.1, "{each} m a stroke, not {want}");
}

#[test]
fn a_swimmer_climbs_a_stone_that_flares() {
    for class in MOVERS {
        let top = push(class, (13.84, -1.3, 492.53), (0.0, 1.0), 120);
        eprintln!("{class:?} b: stood at {top:.2}");
        assert!(top > 0.5, "{class:?} never stood on the boulder: {top}");
        let _ = water::afloat;
    }
}

/// Drop a body beside a rim, in the air, and press it into the wall (toward -z)
/// for `frames`; the world at the end.
fn press_into_rim(class: Class, at: (f32, f32, f32), frames: u32) -> World {
    let mut w = world(class);
    let p = &mut w.players[0];
    p.pos = V3::new(fx(at.0), fx(at.1), fx(at.2));
    p.vel = V3::ZERO;
    p.grounded = false;
    p.health = p.health.max(1000);
    for _ in 0..frames {
        // Into the wall of whatever edge it holds, else toward -z.
        let aim = match w.players[0].ledge.is_some() {
            true => {
                let n = w.players[0].ledge.edge.normal;
                sim::math::atan2_turns(n.z.neg(), n.x.neg()).raw() as u16
            }
            false => aim_at(0.0, -1.0),
        };
        w.advance([Input::looking_at(Input::W, aim, 0), Input::new(0)]);
    }
    w
}

/// **A hold with no room on top and open sky lets go** (water10 README, item
/// 3): a walker pressing into the wall is let down, for every mover, where it
/// used to hang for ever. A cavern's lid is open sky to somebody on a rim: the
/// last spot has nothing over it for 125 m, and was held on to for the lid's
/// sake. (Under a vault she can touch the hold is kept: `ledge.rs`,
/// `an_edge_with_no_room_over_it_is_hung_from_and_not_climbed`.)
#[test]
fn a_hold_with_no_way_up_and_open_sky_is_let_go() {
    for class in MOVERS {
        for at in [
            (-30.70, 34.1, 37.75),
            (88.9, 7.1, 70.5),
            (-96.40, 7.1, 66.75),
        ] {
            let w = press_into_rim(class, at, 1500);
            let p = &w.players[0];
            assert!(
                !p.ledge.is_some() && p.grounded,
                "{class:?} from {at:?}: still hanging at {:?} edge {:?} room {} grip {:?}",
                (f(p.pos.x), f(p.pos.y), f(p.pos.z)),
                (
                    f(p.ledge.edge.at.x),
                    f(p.ledge.edge.at.y),
                    f(p.ledge.edge.at.z),
                    f(p.ledge.edge.normal.x),
                    f(p.ledge.edge.normal.z)
                ),
                w.terrain().room_on_top(p.ledge.edge),
                p.ledge.clock
            );
        }
    }
}

/// **A walker that knows the way out**: a field over a lattice of half
/// metres, the number of cells to the nearest place to stand (water no deeper
/// than the knee over it, or a stone whose top is within the swimmer's climb
/// of the surface), through cells a body can be in. A body follows it down,
/// aiming at the cell a few steps along, as a person aims at the exit.
struct Way {
    x0: f32,
    z0: f32,
    nx: usize,
    nz: usize,
    cost: Vec<i32>,
}

const CELL: f32 = 0.5;

impl Way {
    fn new(w: &World, x0: f32, z0: f32, nx: usize, nz: usize) -> Way {
        let t = w.terrain();
        let surface = 0.0;
        let climb = f(sim::tuning::water_climb_out());
        let knee = f(sim::tuning::water_knee());
        let mut open = vec![false; nx * nz];
        let mut exit = vec![false; nx * nz];
        for iz in 0..nz {
            for ix in 0..nx {
                let (x, z) = (x0 + ix as f32 * CELL, z0 + iz as f32 * CELL);
                let top = f(t.ground_under(V3::new(fx(x), fx(5.0), fx(z))));
                // A body put at the water line (or on the land if that is
                // higher): is it pushed?
                let y = top.clamp(-1.3, 0.0);
                let at = V3::new(fx(x), fx(y), fx(z));
                let r = t.resolve(at, V3::ZERO, false);
                let clear = (f(r.pos.x) - x).abs() < 0.02
                    && (f(r.pos.z) - z).abs() < 0.02
                    && (f(r.pos.y) - y).abs() < 0.02;
                let stand = V3::new(fx(x), fx(top), fx(z));
                let rs = t.resolve(stand, V3::ZERO, true);
                let can_stand = (f(rs.pos.x) - x).abs() < 0.02
                    && (f(rs.pos.z) - z).abs() < 0.02
                    && (f(rs.pos.y) - top).abs() < 0.02;
                let i = iz * nx + ix;
                open[i] = clear || can_stand;
                exit[i] = can_stand && top <= surface + climb && top >= surface - knee;
            }
        }
        let mut cost = vec![i32::MAX; nx * nz];
        let mut queue = std::collections::VecDeque::new();
        for i in 0..nx * nz {
            if exit[i] {
                cost[i] = 0;
                queue.push_back(i);
            }
        }
        while let Some(i) = queue.pop_front() {
            let (ix, iz) = ((i % nx) as i32, (i / nx) as i32);
            for (dx, dz) in [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (1, -1),
                (-1, 1),
                (-1, -1),
            ] {
                let (jx, jz) = (ix + dx, iz + dz);
                if jx < 0 || jz < 0 || jx >= nx as i32 || jz >= nz as i32 {
                    continue;
                }
                let j = jz as usize * nx + jx as usize;
                // A diagonal needs both its sides open: a body is a metre wide.
                let sides = dx == 0
                    || dz == 0
                    || (open[(iz + dz) as usize * nx + ix as usize]
                        && open[iz as usize * nx + (ix + dx) as usize]);
                if open[j] && sides && cost[j] == i32::MAX {
                    cost[j] = cost[i] + 1;
                    queue.push_back(j);
                }
            }
        }
        Way {
            x0,
            z0,
            nx,
            nz,
            cost,
        }
    }

    fn cell(&self, x: f32, z: f32) -> Option<(i32, i32)> {
        let (ix, iz) = (
            ((x - self.x0) / CELL).round() as i32,
            ((z - self.z0) / CELL).round() as i32,
        );
        (ix >= 0 && iz >= 0 && ix < self.nx as i32 && iz < self.nz as i32).then_some((ix, iz))
    }

    /// Cells to the exit from here, if the field has it.
    fn from(&self, x: f32, z: f32) -> Option<i32> {
        let (ix, iz) = self.cell(x, z)?;
        Some(self.cost[iz as usize * self.nx + ix as usize]).filter(|&c| c != i32::MAX)
    }

    /// Where to aim from here: the cell `ahead` steps down the field.
    fn aim(&self, x: f32, z: f32, ahead: usize) -> Option<(f32, f32)> {
        let (mut ix, mut iz) = self.cell(x, z)?;
        // Between cells the field does not hold (a squeeze tighter than its
        // lattice): the nearest one that it does, within two.
        if self.cost[iz as usize * self.nx + ix as usize] == i32::MAX {
            let mut best: Option<(i32, i32, i32)> = None;
            for dz in -3..=3i32 {
                for dx in -3..=3i32 {
                    let (jx, jz) = (ix + dx, iz + dz);
                    if jx < 0 || jz < 0 || jx >= self.nx as i32 || jz >= self.nz as i32 {
                        continue;
                    }
                    let c = self.cost[jz as usize * self.nx + jx as usize];
                    if c != i32::MAX && best.is_none_or(|b| c + dx.abs().max(dz.abs()) < b.0) {
                        best = Some((c + dx.abs().max(dz.abs()), jx, jz));
                    }
                }
            }
            let b = best?;
            ix = b.1;
            iz = b.2;
        }
        for _ in 0..ahead {
            let here = self.cost[iz as usize * self.nx + ix as usize];
            if here == 0 || here == i32::MAX {
                break;
            }
            let mut best = (here, ix, iz);
            for (dx, dz) in [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (1, -1),
                (-1, 1),
                (-1, -1),
            ] {
                let (jx, jz) = (ix + dx, iz + dz);
                if jx < 0 || jz < 0 || jx >= self.nx as i32 || jz >= self.nz as i32 {
                    continue;
                }
                let c = self.cost[jz as usize * self.nx + jx as usize];
                if c < best.0 {
                    best = (c, jx, jz);
                }
            }
            ix = best.1;
            iz = best.2;
        }
        Some((self.x0 + ix as f32 * CELL, self.z0 + iz as f32 * CELL))
    }
}

/// Drop a body at (x, z) from `high` and hold W toward the way out; the
/// frames until it stands on something dry-footed (grounded, not afloat, not
/// wading deeper than the knee), or None.
fn gets_out(class: Class, way: &Way, at: (f32, f32), high: f32, frames: u32) -> (Option<u32>, V3) {
    let mut w = world(class);
    let p = &mut w.players[0];
    p.pos = V3::new(fx(at.0), fx(high), fx(at.1));
    p.vel = V3::ZERO;
    p.grounded = false;
    p.health = 100000;
    for frame in 0..frames {
        let p = &w.players[0];
        let aim = match way.aim(f(p.pos.x), f(p.pos.z), 6) {
            Some((gx, gz)) if (gx - f(p.pos.x)).hypot(gz - f(p.pos.z)) > 0.05 => {
                aim_at(gx - f(p.pos.x), gz - f(p.pos.z))
            }
            _ => aim_at(0.0, 1.0),
        };
        w.advance([Input::looking_at(Input::W, aim, 0), Input::new(0)]);
        let tt = w.terrain();
        let p = &w.players[0];
        if p.grounded && !water::afloat(p, &tt) && water::wading(p, &tt).is_none() {
            return (Some(frame), p.pos);
        }
    }
    (None, w.players[0].pos)
}

/// Every stone of the lake whose top is within a swimmer's reach of the
/// surface -- under it by no more than the float, over it by no more than
/// the climb -- approached from eight sides; the (stone, side)s that are
/// swum at and never stood on, and how many sides were tried.
fn sweep(class: Class, only: Option<usize>) -> (usize, usize, Vec<String>) {
    let w0 = world(class);
    let t = w0.terrain();
    let float = f(sim::tuning::water_float());
    let climb = f(sim::tuning::water_climb_out());
    let (mut tried, mut stones, mut failed) = (0, 0, Vec::new());
    for (n, s) in t.solids().enumerate() {
        let top = f(s.max.y);
        let (lx, lz) = (f(s.max.x) - f(s.min.x), f(s.max.z) - f(s.min.z));
        if top < -float || top > climb || f(s.min.y) > 0.0 || lx > 25.0 || lz > 25.0 {
            continue;
        }
        let (cx, cz) = (
            (f(s.max.x) + f(s.min.x)) / 2.0,
            (f(s.max.z) + f(s.min.z)) / 2.0,
        );
        // In the lake: water over the ground round it.
        if t.water_depth_at(sim::atlas::lower_land(fx(cx), fx(cz)))
            .is_none()
            || cz < 400.0
        {
            continue;
        }
        if only.is_some_and(|o| o != n) {
            continue;
        }
        stones += 1;
        let half = lx.max(lz) / 2.0;
        for k in 0..24 {
            let ang = (k % 8) as f32 * std::f32::consts::FRAC_PI_4 + 0.2;
            let ring = [1.8f32, 3.0, 4.5][k / 8];
            let (dx, dz) = (ang.cos(), ang.sin());
            let (sx, sz) = (cx + dx * (half + ring), cz + dz * (half + ring));
            let deep = t
                .water_depth_at(sim::atlas::lower_land(fx(sx), fx(sz)))
                .is_some_and(|d| f(d) >= 1.8);
            let at = V3::new(fx(sx), fx(-1.3), fx(sz));
            let r = t.resolve(at, V3::ZERO, false);
            let clear = (f(r.pos.x) - sx).abs() < 0.02 && (f(r.pos.z) - sz).abs() < 0.02;
            if !deep || !clear {
                continue;
            }
            tried += 1;
            let mut w = world(class);
            let p = &mut w.players[0];
            p.pos = at;
            p.grounded = false;
            let mut on = false;
            for _ in 0..(((half + 4.0) / 1.5 * 60.0) as u32 + 120) {
                let p = &w.players[0];
                let aim = aim_at(cx - f(p.pos.x), cz - f(p.pos.z));
                w.advance([Input::looking_at(Input::W, aim, 0), Input::new(0)]);
                let p = &w.players[0];
                if p.grounded
                    && (f(p.pos.y) - top).abs() < 0.05
                    && s.over(p.pos.x, p.pos.z, Fx::ZERO)
                {
                    on = true;
                    break;
                }
            }
            if !on {
                let p = &w.players[0];
                failed.push(format!(
                    "stone #{n} ({cx:.1},{cz:.1}) top {top:.2} {:?} from side {k} ({sx:.1},{sz:.1}) ended {:.2},{:.2},{:.2}",
                    s.shape, f(p.pos.x), f(p.pos.y), f(p.pos.z)
                ));
            }
        }
    }
    (stones, tried, failed)
}

/// **A swimmer under the great fall is not held** (water10 README: "swam on
/// under the fall, where the falling water held it"). Nothing holds her: the
/// Underfall has no sheet of falling water in its table, and the cliff is a
/// face a hundred and ninety metres high, which is a wall. Pressed into it she
/// stays where the face stops her, and let go she swims off, from anywhere
/// along the foot, for every mover.
#[test]
fn a_swimmer_under_the_fall_is_pressed_by_the_cliff_and_not_held() {
    for class in MOVERS {
        for x in [-8.0f32, -0.3, 6.0, 12.0] {
            let mut w = world(class);
            let p = &mut w.players[0];
            p.pos = V3::new(fx(x), fx(-1.3), fx(585.0));
            p.grounded = false;
            // Into the cliff: stopped, not carried anywhere, nothing climbed.
            for _ in 0..240 {
                w.advance([
                    Input::looking_at(Input::W, aim_at(0.0, 1.0), 0),
                    Input::new(0),
                ]);
            }
            let p = &w.players[0];
            assert!(
                f(p.pos.y) < -1.0,
                "{class:?} x {x}: lifted to {}",
                f(p.pos.y)
            );
            assert!(
                f(p.pos.z) < 587.5,
                "{class:?} x {x}: through the face at {}",
                f(p.pos.z)
            );
            // And away from it.
            let at = p.pos;
            for _ in 0..120 {
                w.advance([
                    Input::looking_at(Input::W, aim_at(0.0, -1.0), 0),
                    Input::new(0),
                ]);
            }
            let p = &w.players[0];
            assert!(
                flat(at, p.pos) > 3.0,
                "{class:?} x {x}: held, moved {} in two seconds",
                flat(at, p.pos)
            );
        }
    }
}

fn flat(a: V3, b: V3) -> f32 {
    (f(b.x) - f(a.x)).hypot(f(b.z) - f(a.z))
}

/// **A wader past her knees climbs out too**: in 1.4 m of water, under the
/// swim's 1.6, a body walks the bed, and a stone whose cap is 0.6 over the
/// surface stood a body's height over her feet: round 12's pockets at the
/// pillar's foot held bodies against it. She is hoisted onto the cap.
#[test]
fn a_wader_in_the_band_below_a_swim_climbs_out_onto_a_cap() {
    for class in MOVERS {
        let mut w = world(class);
        let p = &mut w.players[0];
        // The cap at (18.05, 553.98) top 0.69, its west side at x 14.4.
        p.pos = V3::new(fx(13.2), fx(-1.38), fx(555.6));
        p.grounded = true;
        let mut best = f32::MIN;
        for _ in 0..240 {
            w.advance([
                Input::looking_at(Input::W, aim_at(1.0, -0.3), 0),
                Input::new(0),
            ]);
            let p = &w.players[0];
            if p.grounded {
                best = best.max(f(p.pos.y));
            }
        }
        assert!(
            best > 0.6,
            "{class:?}: never stood on the cap, highest {best}"
        );
    }
}

/// **Round 12's pockets**: bodies dropped from 6 m onto the lake's bed round
/// the first pillar's flared foot (the lattice of whole metres over x -12 to
/// 8, z 544 to 566 where the water is 1.2 m deep or more), every mover, each
/// walks the way a person aims -- at the nearest place to stand through water
/// a body can be in (a field over half metres, `Way`) -- holding W only. Each
/// is on its feet and out of the water in 1,800 frames.
#[test]
fn a_body_dropped_round_the_pillars_foot_gets_out() {
    let w0 = world(Class::Champion);
    let t = w0.terrain();
    let way = Way::new(&w0, -20.0, 536.0, 100, 90);
    let mut starts = Vec::new();
    for xi in -12..=8 {
        for zi in 544..=566 {
            let (x, z) = (xi as f32 + 0.3, zi as f32 + 0.3);
            let d = t
                .water_depth_at(sim::atlas::lower_land(fx(x), fx(z)))
                .map_or(0.0, f);
            let top = f(t.ground_under(V3::new(fx(x), fx(5.0), fx(z))));
            if d >= 1.2 && top <= -0.9 && way.from(x, z).is_some() {
                starts.push((x, z));
            }
        }
    }
    assert!(starts.len() > 30, "{} starts", starts.len());
    for class in MOVERS {
        let mut stuck = Vec::new();
        for &at in &starts {
            let (out, end) = gets_out(class, &way, at, 6.0, 1800);
            if out.is_none() {
                stuck.push((at, (f(end.x), f(end.y), f(end.z))));
            }
        }
        assert!(
            stuck.is_empty(),
            "{class:?}: {} of {} left in the water: {stuck:?}",
            stuck.len(),
            starts.len()
        );
    }
}

/// **Every stone of the lake whose top is within a swimmer's reach of the
/// surface is climbed**, from three rings and eight sides (the lake's stones
/// are in `Terrain::solids()`: tops from the float under the surface to the
/// climb over it, in the water at z 400 and on). Before: 3 stones, 60 of 261
/// approaches, never stood on.
#[test]
fn every_stone_in_the_lake_within_a_swimmers_reach_is_climbed_from_every_side() {
    for class in MOVERS {
        let (stones, tried, failed) = sweep(class, None);
        assert!(
            stones > 100 && tried > 200,
            "{stones} stones, {tried} approaches"
        );
        assert!(
            failed.is_empty(),
            "{class:?}: {} of {tried} approaches never stood on the stone:\n{}",
            failed.len(),
            failed.join("\n")
        );
    }
}
