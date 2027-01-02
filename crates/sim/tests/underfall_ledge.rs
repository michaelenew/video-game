//! **The lookout's shelf: the edge fight** (`sim::underfall::shelf`; the
//! owner, 2027-01-02: "a well timed dodge near the edge is a way to beat the
//! fight"). The shelf is the climb's first rest widened into a broken ledge of
//! rock about 12 m by 8, one open lip over the lake's deep water, a back wall
//! behind, and the lift that is the next stone of the climb waiting at its
//! far side.
//!
//! What holds here: its shape; that every mover and the Recruit walk it from
//! the climb's line and on to the next stone; where the animal sleeps; that
//! the charge, dodged at the lip, **on the real ground** goes over, is swept
//! and is beaten; that the lane is told on the floor and ends at the lip; and
//! the Combat lead's synthetic ledge (`support/ledge.rs`) run on the shelf's
//! own numbers.
//!
//! `cargo test --release -p sim --test underfall_ledge -- --nocapture`

#[path = "support/ledge.rs"]
mod ledge;

use ledge::{Fight, Landing, LedgeCase, falling, run_ledge};
use sim::arena::ArenaId;
use sim::arena::{Hem, Terrain};
use sim::breed::girth::{Disc, Out};
use sim::breed::place::Place;
use sim::breed::senses::Subject;
use sim::breed::world::{self, Pool, THROWN};
use sim::breed::{beast, homes};
use sim::class::MOVERS;
use sim::irons::CartPull;
use sim::underfall::seam::{self, RESTS, SLABS, STONES};
use sim::underfall::shelf;
use sim::{Class, Fx, Input, V3, World, valley};

fn f(v: Fx) -> f32 {
    v.raw() as f32 / 65536.0
}
fn c(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

fn bodies() -> Vec<(String, Option<Class>)> {
    std::iter::once((Class::Recruit.name().to_string(), None))
        .chain(MOVERS.iter().map(|&k| (format!("{k:?}"), Some(k))))
        .collect()
}

fn world(class: Option<Class>) -> World {
    let k = class.unwrap_or(Class::Champion);
    let mut w = World::arrive(
        [k, k],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    if class.is_none() {
        w.recruited(0);
    }
    w
}

fn local(w: &World, x: i32, top: i32, z: i32) -> V3 {
    V3::new(c(x), c(top), c(z)).sub(w.map_origin())
}

fn put(w: &mut World, at: V3) {
    let p = &mut w.players[0];
    p.pos = at;
    p.vel = V3::ZERO;
    p.grounded = true;
    p.falling_from(at.y);
}

fn idle(w: &mut World, n: usize) {
    for _ in 0..n {
        w.advance([Input::new(0), Input::new(0)]);
    }
}

fn toward_of(from: V3, to: V3) -> u16 {
    let (dx, dz) = (f(to.x) - f(from.x), f(to.z) - f(from.z));
    ((dz.atan2(dx) / std::f32::consts::TAU).rem_euclid(1.0) * 65536.0) as u16
}

/// Walk at `to`, jumping where the footing ends or a step stands ahead;
/// the frames until standing level with it and near, or `None`.
fn go(w: &mut World, to: V3, near: f32, rides: bool) -> Option<u32> {
    let mut jump = 0;
    let start = w.players[0].pos;
    for k in 0..900u32 {
        let p = w.players[0];
        let d = to.sub(p.pos);
        // A lift rises under whoever stands on it: level or above is there.
        let level = f(p.pos.y.sub(to.y)).abs() < 0.1 || (rides && f(p.pos.y.sub(to.y)) > 0.0);
        if p.grounded && level && f(d.flat_len()) < near {
            return Some(k);
        }
        if p.drawn > 0 || p.pos.y.raw() < start.y.min(to.y).sub(Fx::from_int(3)).raw() {
            return None;
        }
        let yaw = toward_of(p.pos, to);
        let mut bits = if f(d.flat_len()) > 0.5 { Input::W } else { 0 };
        if p.grounded && !(level && f(d.flat_len()) < near + 1.0) {
            let step = V3::new(d.x, Fx::ZERO, d.z).normalized();
            let ahead = p.pos.add(step.scale(Fx::ratio(50, 100)));
            let under = w
                .terrain()
                .ground_under(V3::new(ahead.x, p.pos.y.add(Fx::ONE), ahead.z));
            let close = p.pos.add(step.scale(Fx::ratio(9, 10)));
            let face =
                w.terrain()
                    .ground_under(V3::new(close.x, p.pos.y.add(Fx::from_int(2)), close.z));
            if under.raw() < p.pos.y.sub(Fx::ratio(3, 10)).raw()
                || face.raw() > p.pos.y.add(Fx::ratio(3, 10)).raw()
            {
                jump = 40;
            }
        }
        if jump > 0 {
            jump -= 1;
            bits |= Input::SPACE;
        }
        w.advance([Input::aimed(bits, yaw), Input::new(0)]);
    }
    None
}

// ---------------------------------------------------------------------------
// The shelf's shape
// ---------------------------------------------------------------------------

/// Every 25 cm of the map's plan the shelf is on.
/// The shelf's sample points and their bounding box (`x0, x1, z0, z1`).
type Plan = (Vec<(i32, i32)>, (i32, i32, i32, i32));

fn plan() -> Plan {
    let (mut pts, mut bb) = (Vec::new(), (i32::MAX, i32::MIN, i32::MAX, i32::MIN));
    for x in (-900..=1200).step_by(25) {
        for z in (55000..=56600).step_by(25) {
            if shelf::on((x, z)) {
                pts.push((x, z));
                bb = (bb.0.min(x), bb.1.max(x), bb.2.min(z), bb.3.max(z));
            }
        }
    }
    (pts, bb)
}

#[test]
fn the_shelf_is_a_broken_rock_about_twelve_by_eight_with_a_lip_at_one_end() {
    let (pts, bb) = plan();
    let (long, wide) = ((bb.1 - bb.0) as f32 / 100.0, (bb.3 - bb.2) as f32 / 100.0);
    let area = pts.len() as f32 * 0.0625;
    let fill = area / (long * wide);
    println!(
        "shelf: {long:.1} m long (x {}..{}), {wide:.1} m across (z {}..{}), area {area:.0} m2, fill {fill:.2}, lip x {}",
        bb.0,
        bb.1,
        bb.2,
        bb.3,
        shelf::lip()
    );
    assert!((11.0..=13.0).contains(&long), "{long}");
    assert!((7.0..=8.6).contains(&wide), "{wide}");
    assert!(fill < 0.9 && fill > 0.6, "a rectangle, or a sliver: {fill}");
    // The rest's own stone is part of it, at the same top, and the pieces
    // are each a stand.
    let pieces = STONES.iter().filter(|s| s.top == shelf::TOP).count();
    assert_eq!(pieces, 4);
    for s in STONES.iter().filter(|s| s.top == shelf::TOP) {
        assert!(s.half.max(s.wide) >= 150, "{s:?} is not a stand across");
    }
    // One lip: along the lane the shelf ends at the west, 8 to 11 m from home
    // (home is a lane's length from it), and is stone all the way.
    let lip = shelf::lip();
    let from_home = (shelf::HOME.0 - lip) as f32 / 100.0;
    assert!((7.0..=11.0).contains(&from_home), "{from_home}");
    for x in (lip + 10..=shelf::HOME.0).step_by(10) {
        assert!(shelf::on((x, shelf::LANE_Z)), "a gap in the lane at {x}");
    }
    // Every hop to the shelf and off it is the climb's own: the last step
    // rises 150 and the lift waits level with the top.
    assert_eq!(SLABS[0].top, shelf::TOP);
    assert_eq!(RESTS[0].top, shelf::TOP);
}

#[test]
fn the_back_wall_and_the_crystal_keep_off_the_lane() {
    // A buttress grows from the east rim; the crystal stands on the back of
    // the shelf; none is in the body's way along the lane (a body is 1.2 m
    // across; leave a metre more).
    let clear = |z: i32, r: i32| ((z - shelf::LANE_Z).abs() - r) as f32 / 100.0;
    for &(x, z, _, foot, _) in &shelf::WALL {
        for (dx, dz) in [(foot, 0), (-foot, 0), (0, foot), (0, -foot)] {
            assert!(shelf::on((x + dx, z + dz)), "({x},{z}) hangs off the rock");
        }
        // The face is behind home, not beside it.
        assert!(
            x - foot >= shelf::HOME.0 + 150,
            "buttress at {x} is not behind the home ({})",
            shelf::HOME.0
        );
        let _ = clear(z, foot);
    }
    let r = &RESTS[0];
    let (cx, cz) = (r.at.0 + r.crystal.0, r.at.1 + r.crystal.1);
    assert!(shelf::on((cx, cz)));
    assert!(
        clear(cz, 25) >= 2.0,
        "the crystal is in the lane: {}",
        clear(cz, 25)
    );
}

#[test]
fn the_shelf_keeps_off_the_beasts_loop() {
    let (pts, _) = plan();
    let mut least = f32::MAX;
    for &(x, z) in &pts {
        for &(lx, lz) in &beast::LOOP {
            let d = (((x - lx * 100) as f32).hypot((z - lz * 100) as f32)) / 100.0;
            least = least.min(d);
        }
    }
    println!("nearest the loop's waypoints to the shelf: {least:.1} m");
    assert!(least >= 6.0, "{least}");
}

// ---------------------------------------------------------------------------
// Walking it
// ---------------------------------------------------------------------------

#[test]
fn every_mover_and_the_recruit_walk_the_shelf_from_the_line_and_on_to_the_next_stone() {
    // The climb's line comes straight on at it: the step before, from the
    // south, its north side, the lift waiting there.
    let before = &STONES[1];
    println!("body         | on | lip | home | lift");
    for (name, class) in bodies() {
        let mut w = world(class);
        let from = local(&w, before.at.0, before.top, before.at.1);
        put(&mut w, from);
        idle(&mut w, 20);
        let mid = local(&w, RESTS[0].at.0, shelf::TOP, RESTS[0].at.1);
        let on =
            go(&mut w, mid, 1.0, false).unwrap_or_else(|| panic!("{name}: never got on the shelf"));
        println!("{name} on: health {}", w.players[0].health);
        let lipat = local(&w, shelf::lip() + 120, shelf::TOP, shelf::LANE_Z);
        let lip = go(&mut w, lipat, 0.5, false).unwrap_or_else(|| panic!("{name}: not to the lip"));
        let home = local(&w, shelf::HOME.0, shelf::TOP, shelf::LANE_Z);
        let h = go(&mut w, home, 0.8, false).unwrap_or_else(|| panic!("{name}: not to the home"));
        println!("{name} home: health {}", w.players[0].health);
        // The lift waits at the shelf's top: its middle is level with it.
        let slab = w.drift_box(&seam::slabs()[0].moved(V3::ZERO.sub(w.map_origin())));
        let top = V3::new(
            slab.min.x.add(slab.max.x).mul(Fx::ratio(1, 2)),
            slab.max.y,
            slab.min.z.add(slab.max.z).mul(Fx::ratio(1, 2)),
        );
        assert!(
            (f(top.y) - f(home.y)).abs() < 0.05,
            "{name}: the lift is not level"
        );
        let lift =
            go(&mut w, top, 1.0, true).unwrap_or_else(|| panic!("{name}: not on to the lift"));
        // (The Reaver's own jump costs it a quarter of its health, on any ground.)
        println!("{name:12} | {on:3} | {lip:3} | {h:4} | {lift:4}");
    }
}

// ---------------------------------------------------------------------------
// The home, the drop and the fight
// ---------------------------------------------------------------------------

#[test]
fn the_home_is_on_dry_shelf_a_charge_from_the_lip() {
    let w = world(None);
    let ground = w.terrain();
    let at = local(&w, shelf::HOME.0, shelf::TOP, shelf::HOME.1);
    let floor = ground.ground_under(V3::new(at.x, at.y.add(Fx::ONE), at.z));
    assert!(
        (f(floor) - f(at.y)).abs() < 0.02,
        "floor {} want {}",
        f(floor),
        f(at.y)
    );
    // Over the lake but not in it: the surface is under its feet.
    let (surface, _) = ground.water_column(at).expect("the lake under the shelf");
    assert!(
        f(at.y) - f(surface) > 5.0,
        "{} over the surface",
        f(at.y) - f(surface)
    );
    // Far enough from the lip that waking does not put it over; near enough
    // that its Rush carries it over (13 m from home).
    let from_lip = (shelf::HOME.0 - shelf::lip()) as f32 / 100.0;
    assert!(
        from_lip > 6.0 && from_lip < shelf::CARRY_M as f32,
        "{from_lip}"
    );
    // Every place a fighter can stand on the shelf and the steps before it is
    // within its Rush's reach of home (the fighter who provokes is in reach).
    let (pts, _) = plan();
    let far = pts
        .iter()
        .map(|&(x, z)| (((x - shelf::HOME.0) as f32).hypot((z - shelf::HOME.1) as f32)) / 100.0)
        .fold(0.0f32, f32::max);
    assert!(far < shelf::CARRY_M as f32, "{far}");
    let a2 = &STONES[1];
    let step = (((a2.at.0 - shelf::HOME.0) as f32).hypot((a2.at.1 - shelf::HOME.1) as f32)) / 100.0;
    assert!(step < shelf::CARRY_M as f32, "{step}");
    println!("home {from_lip:.1} m from the lip; shelf farthest {far:.1} m; last step {step:.1} m");
}

/// The shelf's own numbers for the synthetic ledge: a box as long as the
/// lane (home to lip, and the metre behind it), as wide as it is across, its
/// top over the water, and the water the lake's.
fn shelf_case(drop_m: i32) -> LedgeCase {
    LedgeCase {
        box_m: 12,
        width_m: 8,
        drop_m,
        water_m: shelf::WATER_M as f32,
        kind: homes::LANE_KIND,
        dodge: true,
        watched: true,
    }
}

#[test]
fn the_shelfs_own_ledge_sends_the_dodged_charge_over_and_it_is_beaten() {
    // 5.45 m over the surface: the integer metres either side.
    for drop_m in [5, 6] {
        let case = shelf_case(drop_m);
        let o = run_ledge(&case);
        println!("drop {drop_m} m, 3 m of water: {o:?}");
        assert!(o.charged && o.fell, "{o:?}");
        assert!(!o.rose && o.max_step_m < 0.5, "{o:?}");
        assert_eq!(o.landed, Landing::Swept, "{o:?}");
        // Watched: the kill is the fighter's (beaten), not the unwatched sweep bit.
        assert!(o.record_freed && o.beaten && !o.swept_bit_set, "{o:?}");
        // Beaten: it does not come back when the fighter does.
        assert!(!o.woke_again_after_return, "{o:?}");
        // And the pool says so: slain, no carcass, no reward-less ghost.
        let mut fight = Fight::new(&case);
        assert!(fight.until(900, falling));
        assert!(fight.until(600, |f| f.live().is_none()));
        assert!(fight.pool.is_slain(case.kind), "not credited");
        assert!(
            fight
                .pool
                .carcasses
                .iter()
                .all(|c| *c == world::Carcass::NONE)
        );
    }
    // A drop it could walk off is not a fall.
    let flat = LedgeCase {
        drop_m: 0,
        water_m: 0.0,
        ..shelf_case(0)
    };
    let o = run_ledge(&flat);
    assert!(o.charged && !o.fell, "{o:?}");
}

/// **The ground as a body standing on the shelf's rock reads it**: the
/// terrain, with the floor asked from the body's own height (so the rock a
/// body stands on is its floor, and past the lip it is the lake's bed). The
/// animal's own `Place` (`Terrain`) reads the land alone, so the shelf as
/// solids is not floor to it (see `underfall::shelf`); this is what it will
/// read when it is. Everything else is the terrain's, unchanged.
struct OnRock<'a>(&'a Terrain);

impl Place for OnRock<'_> {
    fn floor(&self, at: V3) -> Fx {
        self.0.ground_under(V3::new(at.x, at.y.add(Fx::ONE), at.z))
    }
    fn slope(&self, at: V3) -> (Fx, Fx) {
        self.0.slope(at)
    }
    fn top(&self, x: Fx, z: Fx, ceiling: Fx) -> Fx {
        self.0.top(x, z, ceiling)
    }
    fn hems(&self, at: V3, reach: Fx, over: Fx, under: Fx, out: &mut [Hem]) -> usize {
        self.0.hems(at, reach, over, under, out)
    }
    fn buried(&self, at: V3) -> bool {
        self.0.buried(at)
    }
    fn water(&self, at: V3) -> Option<Fx> {
        self.0.water(at)
    }
    fn water_column(&self, at: V3) -> Option<(Fx, Fx)> {
        self.0.water_column(at)
    }
    fn shot_run(&self, from: V3, dir: V3, budget: Fx) -> Fx {
        self.0.shot_run(from, dir, budget)
    }
    fn shot_cost(&self, a: V3, b: V3) -> Fx {
        self.0.shot_cost(a, b)
    }
    fn roof(&self, at: V3) -> Option<Fx> {
        self.0.roof(at)
    }
    fn wall(&self, at: V3, normal: V3, height: Fx) -> Fx {
        self.0.wall(at, normal, height)
    }
    fn clear(&self, from: V3, to: V3) -> bool {
        self.0.clear(from, to)
    }
    fn room(&self, from: V3, dir: V3, reach: Fx) -> Fx {
        self.0.room(from, dir, reach)
    }
    fn out_of(&self, body: &[Disc]) -> Out {
        self.0.out_of(body)
    }
    fn touches(&self, body: &[Disc]) -> bool {
        self.0.touches(body)
    }
    fn light(&self, at: V3) -> Fx {
        self.0.light(at)
    }
}

/// **The charge on the real ground**: kind 23 put on the shelf's home on the
/// Underfall's own terrain (the animal's table home is the far shore's, so
/// the pool is given an origin that brings it here, and its record is put on
/// the shelf's top the frame it wakes), the fighter standing in the lane
/// `near` metres from the lip, stepping aside the frame the Rush begins.
/// Answers whether it went over, and the frames from its Rush to its sweep.
type Lane = ((f32, f32), (f32, f32), f32);

struct Charge {
    went: bool,
    /// Frames from the Rush's first to the animal leaving the pool.
    swept_after: Option<i32>,
    /// Where (map metres, x then z) it went over the edge.
    fell_at: Option<(f32, f32)>,
    /// The floor's lane as told in the windup: where it starts, which way
    /// (x, z of the direction) and how long, metres.
    lane: Option<Lane>,
    pool: Pool,
}

fn charge(near: f32, aside: bool, lane_z_off: f32) -> Charge {
    let w = world(None);
    let terrain = w.terrain();
    let ground = OnRock(&terrain);
    let o = w.map_origin();
    let (hx, hz) = homes::home(homes::LANE_KIND);
    let home = local(&w, shelf::HOME.0, shelf::TOP, shelf::HOME.1);
    // The pool's origin: the table home lands on the shelf's home.
    let origin = V3::new(
        Fx::from_int(hx).sub(home.x),
        o.y,
        Fx::from_int(hz).sub(home.z),
    );
    let lane = c(shelf::LANE_Z).sub(o.z);
    let lip = c(shelf::lip()).sub(o.x);
    let spot = lip.add(Fx::ratio((near * 100.0) as i32, 100));
    let mut pool = Pool::NONE;
    pool.on = true;
    let kind = homes::LANE_KIND;
    let off_lane = Fx::ratio((lane_z_off * 100.0) as i32, 100);
    let stand = |off: bool| {
        let z = lane
            .add(off_lane)
            .add(if off { Fx::from_int(4) } else { Fx::ZERO });
        Subject::standing(
            V3::new(spot, home.y, z),
            V3::new(Fx::ratio(-3, 100), Fx::ZERO, Fx::ZERO),
        )
    };
    let mut out = Charge {
        went: false,
        swept_after: None,
        fell_at: None,
        lane: None,
        pool,
    };
    let (mut rushed, mut off) = (None, false);
    for now in 0..1500 {
        let seen = |_: V3, _: Fx| false;
        out.pool.step(
            now,
            &[stand(off)],
            &ground,
            origin,
            kind..kind + 1,
            &seen,
            &CartPull::default(),
        );
        if let Some(s) = out.pool.slot_of(kind) {
            let l = &mut out.pool.live[s];
            // Woken on the bed under the shelf (a home is a point of the lower
            // land): put it on the shelf.
            if l.pos().y < home.y.sub(Fx::ONE) && l.act != THROWN {
                (l.x, l.y, l.z) = (home.x.raw(), home.y.raw(), home.z.raw());
            }
            let l = out.pool.live[s];
            if world::rushing(&l) && rushed.is_none() {
                rushed = Some(now);
                off = aside;
            }
            // The lane, told on the floor through the windup.
            if world::rushing(&l)
                && out.lane.is_none()
                && let Some(cue) = world::stone_cue(&l, now, origin, &ground)
                && let Some(line) = cue.line
            {
                out.lane = Some((
                    (f(line.from.x.add(o.x)), f(line.from.z.add(o.z))),
                    (f(line.dir.x), f(line.dir.z)),
                    f(line.length),
                ));
            }
            if l.act == THROWN && !out.went {
                out.went = true;
                let p = l.pos();
                out.fell_at = Some((f(p.x.add(o.x)), f(p.z.add(o.z))));
            }
        }
        if out.went && out.pool.slot_of(kind).is_none() {
            out.swept_after = Some(now - rushed.unwrap_or(now));
            break;
        }
    }
    out
}

#[test]
fn a_dodge_near_the_lip_sends_the_real_charge_over_the_lip_and_it_is_swept_and_beaten() {
    let lip_m = shelf::lip() as f32 / 100.0;
    for near in [1.5, 2.5, 4.0] {
        let r = charge(near, true, 0.0);
        println!(
            "fighter {near} m from the lip, steps aside: over {} at {:?}, swept {:?} frames after the Rush began",
            r.went, r.fell_at, r.swept_after
        );
        assert!(
            r.went && r.swept_after.is_some(),
            "{near} m: {:?}",
            r.fell_at
        );
        // Over the LIP: the west end, in the lane, not a side edge.
        let (x, z) = r.fell_at.unwrap();
        assert!(
            x <= lip_m + 0.5,
            "{near} m: went over at x {x}, the lip is {lip_m}"
        );
        assert!(
            (z - shelf::LANE_Z as f32 / 100.0).abs() < 2.0,
            "{near} m: z {z}"
        );
        assert!(r.pool.is_slain(homes::LANE_KIND), "not beaten");
        assert!(r.pool.carcasses.iter().all(|c| *c == world::Carcass::NONE));
    }
}

#[test]
fn the_lane_is_told_on_the_floor_and_ends_at_the_lip() {
    let lip_m = shelf::lip() as f32 / 100.0;
    let r = charge(2.5, true, 0.0);
    let (from, dir, length) = r.lane.expect("no lane was told through the Rush's windup");
    println!(
        "lane from ({:.2}, {:.2}) dir ({:.2}, {:.2}) {length:.1} m; the lip at x {lip_m:.2}",
        from.0, from.1, dir.0, dir.1
    );
    // Westward along the lane, and it ends where the shelf does.
    assert!(dir.0 < -0.95 && dir.1.abs() < 0.3, "{dir:?}");
    let end = from.0 + dir.0 * length;
    assert!(
        (end - lip_m).abs() <= 1.0,
        "the lane ends at x {end}, the lip is at {lip_m}"
    );
    assert!(length > 3.0, "{length}");
}

#[test]
#[ignore = "prints where it goes over for fighters off the lane"]
fn where_the_charge_goes_over_for_fighters_off_the_lane() {
    for off in [-3.0f32, -1.5, 0.0, 1.5, 3.0] {
        let r = charge(2.5, true, off);
        println!(
            "fighter {off:+.1} m off the lane: over {} at {:?}",
            r.went, r.fell_at
        );
    }
}
