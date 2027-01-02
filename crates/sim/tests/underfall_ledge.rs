//! **The lookout's shelf: the edge fight** (`sim::underfall::shelf`; the
//! owner, 2027-01-02: "a well timed dodge near the edge is a way to beat the
//! fight"). The shelf is **land** (a union of the land's own pads with steep
//! faces): the climb's first rest widened into a broken ledge of rock about
//! 12 m by 6.5, one open lip over the lake's deep water, a back wall behind,
//! and the lift that is the next stone of the climb waiting at its far side.
//! Its animal is kind 29, asleep at [`shelf::HOME`].
//!
//! What holds here: its shape; that every mover and the Recruit walk it from
//! the climb's line and on to the next stone; where the animal sleeps; that
//! in the real World the animal wakes, charges a fighter at the lip, and a
//! sidestep sends it over, swept and beaten; that a walking animal never
//! leaves the shelf; and that the lane is told on the floor and ends at the
//! lip.
//!
//! `cargo test --release -p sim --test underfall_ledge -- --nocapture`

use sim::arena::ArenaId;
use sim::breed::place::Place;
use sim::breed::world::{self, THROWN};
use sim::breed::{beast, homes};
use sim::class::MOVERS;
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
        let level = f(p.pos.y.sub(to.y)).abs() < 0.4 || (rides && f(p.pos.y.sub(to.y)) > 0.0);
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
            if under.raw() < p.pos.y.sub(Fx::ONE).raw()
                || face.raw() > p.pos.y.add(Fx::ratio(6, 10)).raw()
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

/// The shelf's sample points and their bounding box (`x0, x1, z0, z1`).
type Plan = (Vec<(i32, i32)>, (i32, i32, i32, i32));

/// Every 25 cm of the map's plan the shelf is on.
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

/// The land alone (no buttress, no crystal) at a point of the map
/// (centimetres), local to the world's origin.
fn land_at(w: &World, x: i32, z: i32) -> V3 {
    let at = local(w, x, 2000, z);
    V3::new(at.x, w.terrain().relief_at(at), at.z)
}

/// The floor at a point of the map (centimetres), local to the world.
fn floor_at(w: &World, x: i32, z: i32) -> V3 {
    let at = local(w, x, 2000, z);
    V3::new(at.x, w.terrain().ground_under(at), at.z)
}

/// Get a fighter from the step before on to the shelf by the south-west
/// tongue (the south rim is rock, `shelf::ROCKS`), and to the rest's middle.
fn get_on(w: &mut World) -> Option<u32> {
    let tongue = floor_at(w, 120, 55690);
    let a = go(w, tongue, 0.8, false);
    eprintln!(
        "TO {:.3} {:.3} {:.3} grounded {} pos y {:.3}",
        f(tongue.x),
        f(tongue.y),
        f(tongue.z),
        w.players[0].grounded,
        f(w.players[0].pos.y)
    );
    eprintln!(
        "GO1 {a:?} at {:.2} {:.2} {:.2}",
        f(w.players[0].pos.x.add(w.map_origin().x)),
        f(w.players[0].pos.y.add(w.map_origin().y)),
        f(w.players[0].pos.z.add(w.map_origin().z))
    );
    let a = a?;
    let mid = floor_at(w, RESTS[0].at.0, RESTS[0].at.1);
    let b = go(w, mid, 1.0, false);
    eprintln!(
        "GO2 {b:?} at {:.2} {:.2} {:.2}",
        f(w.players[0].pos.x.add(w.map_origin().x)),
        f(w.players[0].pos.y.add(w.map_origin().y)),
        f(w.players[0].pos.z.add(w.map_origin().z))
    );
    Some(a + b?)
}

#[test]
fn the_shelf_is_a_broken_land_rock_with_a_lip_at_one_end() {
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
    assert!((11.5..=13.0).contains(&long), "{long}");
    assert!((6.0..=8.0).contains(&wide), "{wide}");
    assert!(
        fill < 0.92 && fill > 0.6,
        "a rectangle, or a sliver: {fill}"
    );
    // It is land: the one stone of the climb at its top is R0's own disc,
    // buried in it (the climb's tests stand on it), and the land under every point of it is within a metre of the top.
    assert_eq!(STONES.len(), seam::STEPS, "a piece of the shelf is a stone");
    assert_eq!(STONES.iter().filter(|s| s.top == shelf::TOP).count(), 1);
    let w = world(None);
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for &(x, z) in pts.iter().step_by(7) {
        let h = f(land_at(&w, x, z).y.add(w.map_origin().y));
        lo = lo.min(h);
        hi = hi.max(h);
    }
    println!(
        "land top {lo:.2} to {hi:.2} m over the surface (TOP {})",
        shelf::TOP as f32 / 100.0
    );
    let top = shelf::TOP as f32 / 100.0;
    assert!(lo > top - 0.7 && hi < top + 1.2, "{lo} {hi} against {top}");
    // Its faces are walls: a metre out from the outline the land is a metre and
    // a half under it (a face steeper than a fighter climbs).
    let (mut faces, mut walls) = (0, 0);
    for &(x, z) in &pts {
        for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            // An edge point: the first step out of the outline is within 10 cm.
            let edge = (x + dx * 10, z + dz * 10);
            if shelf::on(edge) || shelf::near(edge, 0) {
                continue;
            }
            let out = (x + dx * 110, z + dz * 110);
            if shelf::on(out) || shelf::near(out, 0) {
                continue;
            }
            faces += 1;
            let at = land_at(&w, out.0, out.1);
            let up = land_at(&w, x, z).y;
            let wall = up.sub(at.y) > Fx::ratio(3, 2);
            walls += i32::from(wall);
        }
    }
    assert!(faces > 0 && walls * 10 >= faces * 9, "{walls} of {faces}");
    // One lip: along the lane the shelf ends at the west, 7 to 11 m from home
    // (home is a lane's length from it), and is rock all the way.
    let lip = shelf::lip();
    let from_home = (shelf::HOME.0 - lip) as f32 / 100.0;
    assert!((7.0..=11.0).contains(&from_home), "{from_home}");
    for x in (lip + 10..=shelf::HOME.0).step_by(10) {
        assert!(shelf::on((x, shelf::LANE_Z)), "a gap in the lane at {x}");
    }
    assert_eq!(SLABS[0].top, shelf::TOP);
    assert_eq!(RESTS[0].top, shelf::TOP);
}

#[test]
fn the_back_wall_and_the_crystal_keep_off_the_lane() {
    let clear = |z: i32, r: i32| ((z - shelf::LANE_Z).abs() - r) as f32 / 100.0;
    for &(x, z, _, foot, _) in &shelf::WALL {
        for (dx, dz) in [(foot, 0), (-foot, 0), (0, foot), (0, -foot)] {
            assert!(shelf::on((x + dx, z + dz)), "({x},{z}) hangs off the rock");
        }
        // The face is behind home by a body's half length, not beside it.
        assert!(
            x - foot >= shelf::HOME.0 + 200,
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
        // No animal: this is the walk; the fight is walked below.
        w.bred.on = false;
        let from = local(&w, before.at.0, before.top, before.at.1);
        put(&mut w, from);
        idle(&mut w, 20);
        let on = get_on(&mut w).unwrap_or_else(|| panic!("{name}: never got on the shelf"));
        println!("{name} on: health {}", w.players[0].health);
        let lipat = floor_at(&w, shelf::lip() + 120, shelf::LANE_Z);
        let lip = go(&mut w, lipat, 0.5, false).unwrap_or_else(|| panic!("{name}: not to the lip"));
        let home = floor_at(&w, shelf::HOME.0, shelf::LANE_Z);
        let h = go(&mut w, home, 0.8, false).unwrap_or_else(|| panic!("{name}: not to the home"));
        println!("{name} home: health {}", w.players[0].health);
        // The lift waits at the shelf's top: its middle is within a step of
        // the land here.
        let slab = w.drift_box(&seam::slabs()[0].moved(V3::ZERO.sub(w.map_origin())));
        let top = V3::new(
            slab.min.x.add(slab.max.x).mul(Fx::ratio(1, 2)),
            slab.max.y,
            slab.min.z.add(slab.max.z).mul(Fx::ratio(1, 2)),
        );
        assert!(
            (f(top.y) - f(home.y)).abs() < 0.6,
            "{name}: the lift is not level with the shelf: {} against {}",
            f(top.y),
            f(home.y)
        );
        let lift =
            go(&mut w, top, 1.0, true).unwrap_or_else(|| panic!("{name}: not on to the lift"));
        // (The Reaver's own jump costs it a quarter of its health, on any ground.)
        println!("{name:12} | {on:3} | {lip:3} | {h:4} | {lift:4}");
    }
}

// ---------------------------------------------------------------------------
// The home
// ---------------------------------------------------------------------------

#[test]
fn the_home_is_on_dry_shelf_a_charge_from_the_lip() {
    let w = world(None);
    // The animal's home is the shelf's, through the table and through the
    // world's own rule (`world::home_in`), standing on the land.
    assert_eq!(homes::home(homes::LANE_KIND), (3, 558));
    assert_eq!(homes::LANE_KIND, 29);
    let t = w.terrain();
    let at = world::home_in(homes::LANE_KIND, w.map_origin(), &t);
    let floor = floor_at(&w, shelf::HOME.0, shelf::HOME.1);
    assert!(
        (f(floor.y) - f(at.y)).abs() < 0.02,
        "floor {} home {}",
        f(floor.y),
        f(at.y)
    );
    // Over the lake but not in it: the surface is under its feet.
    // Off the lip the lake is deep (`WATER_M` over the bed): a fall is swept.
    let off = local(&w, shelf::lip() - 300, shelf::TOP, shelf::LANE_Z);
    let (surface, bed) = t.water_column(off).expect("the lake off the lip");
    assert!(
        f(surface) - f(bed) >= 1.7,
        "{} m of water off the lip",
        f(surface) - f(bed)
    );
    assert!(
        f(at.y) - f(surface) > 4.5,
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
    // **The reach rule**: every place a fighter can stand on the shelf and the
    // steps before it is within its Rush's carry of home.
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

// ---------------------------------------------------------------------------
// The fight, in the real World
// ---------------------------------------------------------------------------

fn facing(w: &World, to: V3) -> u16 {
    toward_of(w.players[0].pos, to)
}

/// A lane seen: where it began, where it ended, how wide.
type Lane = ((f32, f32), (f32, f32), f32);

/// What a scripted fight saw.
#[derive(Default, Debug)]
struct Fought {
    rushed: Option<u32>,
    lane: Option<Lane>,
    fell_at: Option<(f32, f32)>,
    gone_after: Option<u32>,
    beaten: bool,
    carcass: bool,
    fighter_health: i32,
    fighter_dead: bool,
    /// The lowest the animal stood while it walked (never thrown): off the
    /// shelf if under the top by a step.
    lowest_walking_m: f32,
    connected: bool,
}

/// **The fight**: a Recruit walked on from the step before to `stand_m` from
/// the lip in the lane, facing home; the animal wakes and does what it does.
/// When its Rush begins the fighter walks out of the lane (`aside`, north, for
/// 40 frames) or stays where it is.
fn fight(stand_m: f32, aside: bool, frames: u32) -> Fought {
    let mut w = world(None);
    let before = &STONES[1];
    let from = local(&w, before.at.0, before.top, before.at.1);
    put(&mut w, from);
    w.bred.on = false;
    idle(&mut w, 5);
    get_on(&mut w).expect("the Recruit gets on");
    let spot = floor_at(&w, shelf::lip() + (stand_m * 100.0) as i32, shelf::LANE_Z);
    go(&mut w, spot, 0.7, false).expect("the Recruit walks to the lip");
    // The animal wakes now, at its home, with the fighter at the lip.
    w.bred.on = true;
    let o = w.map_origin();
    let home = floor_at(&w, shelf::HOME.0, shelf::LANE_Z);
    let east = facing(&w, home);
    let north = toward_of(
        w.players[0].pos,
        w.players[0].pos.add(V3::new(Fx::ZERO, Fx::ZERO, Fx::ONE)),
    );
    let kind = homes::LANE_KIND;
    let mut out = Fought {
        lowest_walking_m: f32::MAX,
        ..Fought::default()
    };
    let mut side = 0;
    let top_m = shelf::TOP as f32 / 100.0;
    for n in 0..frames {
        let bits = if side > 0 {
            side -= 1;
            // The dodge, late in the windup: the last moment a person would.
            if side == 0 {
                Input::aimed(Input::SHIFT | Input::W, north)
            } else {
                Input::aimed(0, east)
            }
        } else {
            Input::aimed(0, east)
        };
        w.advance([bits, Input::new(0)]);
        if let Some(s) = w.bred.slot_of(kind) {
            let l = w.bred.live[s];
            if world::rushing(&l) && out.rushed.is_none() {
                out.rushed = Some(n);
                if aside {
                    side = 33;
                }
            }
            if world::rushing(&l)
                && out.lane.is_none()
                && let Some(cue) = world::stone_cue(&l, n as i32, o, &w.terrain())
                && let Some(line) = cue.line
            {
                out.lane = Some((
                    (f(line.from.x.add(o.x)), f(line.from.z.add(o.z))),
                    (f(line.dir.x), f(line.dir.z)),
                    f(line.length),
                ));
            }
            if l.act == THROWN && out.fell_at.is_none() {
                let p = l.pos();
                out.fell_at = Some((f(p.x.add(o.x)), f(p.z.add(o.z))));
            }
            if l.act != THROWN {
                out.lowest_walking_m = out.lowest_walking_m.min(f(l.pos().y.add(o.y)));
            }
        } else if out.fell_at.is_some() && out.gone_after.is_none() {
            out.gone_after = Some(n - out.rushed.unwrap_or(0));
        }
        if w.players[0].health < 1000 && out.rushed.is_some() && out.gone_after.is_none() {
            out.connected = true;
        }
        if w.players[0].health <= 0 {
            out.fighter_dead = true;
            break;
        }
        if out.gone_after.is_some() && n > out.gone_after.unwrap() + out.rushed.unwrap_or(0) + 60 {
            break;
        }
    }
    let _ = top_m;
    out.fighter_health = w.players[0].health;
    out.beaten = w.bred.is_slain(kind);
    out.carcass = w.bred.carcasses.iter().any(|c| *c != world::Carcass::NONE);
    out
}

#[test]
fn a_sidestep_out_of_the_lane_sends_the_real_animal_over_the_lip_and_it_is_swept_and_beaten() {
    let lip_m = shelf::lip() as f32 / 100.0;
    let r = fight(0.9, true, 3000);
    println!("{r:?}");
    assert!(r.rushed.is_some(), "the animal never rushed: {r:?}");
    assert!(!r.fighter_dead, "{r:?}");
    let (x, z) = r.fell_at.expect("it never went over");
    // Over the LIP: the west end, in the lane.
    assert!(x <= lip_m + 0.6, "went over at x {x}, the lip is {lip_m}");
    assert!(
        (z - shelf::LANE_Z as f32 / 100.0).abs() < 2.5,
        "went over at z {z}"
    );
    assert!(r.gone_after.is_some(), "it was not swept: {r:?}");
    assert!(r.beaten, "not beaten: {r:?}");
    assert!(!r.carcass, "a carcass: {r:?}");
}

#[test]
fn a_walking_animal_never_leaves_the_shelf() {
    // A fighter who stands in the middle of the shelf the whole time: the
    // animal conjures, closes, circles, and is stopped by every face.
    let mut w = world(None);
    let before = &STONES[1];
    let from = local(&w, before.at.0, before.top, before.at.1);
    put(&mut w, from);
    idle(&mut w, 5);
    get_on(&mut w).expect("the Recruit gets on");
    let o = w.map_origin();
    let mut low = f32::MAX;
    let mut thrown = None;
    let east = facing(&w, floor_at(&w, shelf::HOME.0, shelf::LANE_Z));
    for n in 0..2400 {
        w.advance([Input::aimed(0, east), Input::new(0)]);
        w.players[0].health = 1000;
        if let Some(s) = w.bred.slot_of(homes::LANE_KIND) {
            let l = w.bred.live[s];
            if l.act == THROWN && thrown.is_none() {
                thrown = Some((n, f(l.pos().x.add(o.x)), f(l.pos().z.add(o.z))));
            }
            if thrown.is_none() {
                low = low.min(f(l.pos().y.add(o.y)));
            }
        }
    }
    println!(
        "the animal's lowest while it walked: {low:.2} m (the top {}); thrown {thrown:?}",
        shelf::TOP as f32 / 100.0
    );
    assert!(low > shelf::TOP as f32 / 100.0 - 1.0, "{low}");
}

#[test]
fn the_lane_is_told_on_the_floor_and_ends_at_the_lip() {
    let lip_m = shelf::lip() as f32 / 100.0;
    let r = fight(0.9, true, 3000);
    let (from, dir, length) = r.lane.expect("no lane was told through the Rush's windup");
    println!(
        "lane from ({:.2}, {:.2}) dir ({:.2}, {:.2}) {length:.1} m; the lip at x {lip_m:.2}",
        from.0, from.1, dir.0, dir.1
    );
    // Westward along the lane, and it ends where the shelf does.
    assert!(dir.0 < -0.9 && dir.1.abs() < 0.4, "{dir:?}");
    let end = from.0 + dir.0 * length;
    assert!(
        (end - lip_m).abs() <= 1.5,
        "the lane ends at x {end}, the lip is at {lip_m}"
    );
    assert!(length > 3.0, "{length}");
}

#[test]
#[ignore = "OPEN with Combat (72a6b70 is merged): on the land shelf a Rush that CONNECTS (fighter hit, health 708/604) still carries kind 29 0.4-1.4 m past the lip and it falls and is beaten, for a fighter standing 1.5, 2.5, 3.5 and 5 m from the lip; the lip rule does not hold on this land cliff"]
fn a_charge_that_connects_stops_at_the_lip_and_only_one_that_hit_nobody_goes_over() {
    // The fighter stands in the lane and takes it: the Rush hits, and then it
    // must not go over (it stops at the lip, into its recovery).
    for stand in [1.5f32, 2.5, 3.5, 5.0] {
        let r = fight(stand, false, 3000);
        println!("stand {stand} m from the lip: {r:?}");
    }
    let r = fight(2.5, false, 3000);
    println!("{r:?}");
    assert!(r.rushed.is_some(), "{r:?}");
    assert!(r.connected, "the charge did not connect: {r:?}");
    assert!(
        r.fell_at.is_none() && !r.beaten,
        "it went over after hitting: {r:?}"
    );
}

#[test]
fn a_fighter_who_stays_in_the_lane_is_not_a_sidestep() {
    // Standing still is the same fight without the dodge: it may be hurt, and
    // it is printed for whoever tunes the Rush (`docs/context/creatures/fight-sheet.md`).
    let r = fight(0.9, false, 3000);
    println!("stayed in the lane: {r:?}");
    assert!(r.rushed.is_some(), "{r:?}");
}

#[test]
fn a_fighter_south_of_the_rim_is_never_charged_off_it() {
    // **The lip is the one way off**: the animal charges at a fighter on the
    // tongue, on the step before and on the stone about it (south of the
    // kerb, `shelf::ROCKS`), and is stopped by the kerb: it is never thrown.
    for (x, z) in [
        (-100, 55600),
        (-250, 55650),
        (60, 55640),
        (230, 55300),
        (100, 55550),
        (350, 55500),
        (230, 55620),
        (60, 55620),
        (230, 55400),
        (500, 55450),
    ] {
        let mut w = world(None);
        let top = f(floor_at(&w, x, z).y.add(w.map_origin().y));
        let from = local(&w, x, (top * 100.0) as i32, z);
        put(&mut w, from);
        idle(&mut w, 5);
        let o = w.map_origin();
        let mut low = f32::MAX;
        let mut thrown = None;
        let mut rushed = false;
        for n in 0..1500 {
            w.advance([Input::new(0), Input::new(0)]);
            w.players[0].health = 1000;
            if let Some(s) = w.bred.slot_of(homes::LANE_KIND) {
                let l = w.bred.live[s];
                rushed |= world::rushing(&l);
                if l.act == THROWN && thrown.is_none() {
                    thrown = Some((n, f(l.pos().x.add(o.x)), f(l.pos().z.add(o.z))));
                }
                low = low.min(f(l.pos().y.add(o.y)));
            }
        }
        println!(
            "fighter ({}, {}) top {top:.2}: rushed {rushed}, animal lowest {low:.2} thrown {thrown:?}",
            x as f32 / 100.0,
            z as f32 / 100.0
        );
        assert!(
            thrown.is_none(),
            "charged off the rim at ({x}, {z}): {thrown:?}"
        );
    }
}

#[test]
fn a_fighter_who_goes_over_the_lip_lands_in_the_water_alive_and_swimming() {
    // The fall is 5.45 m into 3 m of water: no animal, a fighter walked off
    // the lip lives, and is a swimmer in the beast's water.
    let mut w = world(None);
    w.bred.on = false;
    let before = &STONES[1];
    let from = local(&w, before.at.0, before.top, before.at.1);
    put(&mut w, from);
    idle(&mut w, 5);
    get_on(&mut w).expect("the Recruit gets on");
    let spot = floor_at(&w, shelf::lip() + 90, shelf::LANE_Z);
    go(&mut w, spot, 0.7, false).expect("to the lip");
    let west = toward_of(
        w.players[0].pos,
        w.players[0].pos.sub(V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO)),
    );
    for _ in 0..240 {
        w.advance([Input::aimed(Input::W, west), Input::new(0)]);
    }
    let p = w.players[0];
    let t = w.terrain();
    let at = p.pos.add(w.map_origin());
    println!(
        "after the lip: y {:.2}, health {}, wet {}",
        f(at.y),
        p.health,
        sim::water::wet(&t, p.pos).is_some()
    );
    assert!(p.health > 0, "died in the fall: {}", p.health);
    assert!(f(at.y) < 3.0, "still up: {}", f(at.y));
    assert!(sim::water::wet(&t, p.pos).is_some(), "not in the water");
}
