//! **Is the lake a safe refuge from the Underfall's land kinds?**
//! (`docs/world/water-bodies/README.md`). A measurement, not a test: it
//! asserts nothing and is ignored. Each land kind of the Underfall is woken at
//! its home, a fighter goes into the lake to the nearest water it will not
//! wade, and stays sixty seconds, hands off and then swinging back.
//!
//! ```
//! ./scripts/cargo.sh test --release -p sim --test water_refuge -- --ignored --nocapture
//! ```
//!
//! Two ways in: from the creature's home, on the shipped pursuit, and from
//! the shore with its leash and stamina lifted, which leaves only the water.
//! One `row` line a case. The fighter is carried to its spot (no path is found
//! for it) and put back if it is thrown more than a metre and a half off.

use sim::breed::Medium;
use sim::breed::actor::Actor;
use sim::breed::bred::TABLE;
use sim::breed::world::{self, MAX_BALLS};
use sim::fixed::Fx;
use sim::math::atan2_turns;
use sim::oven::{self, Scalar};
use sim::salvage::Carry;
use sim::{Class, Input, V3, World, tuning, water};

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

fn flat(a: V3, b: V3) -> f32 {
    f(a.x.sub(b.x)).hypot(f(a.z.sub(b.z)))
}

/// Every point of the lake with its depth, a metre apart.
fn lake(w: &World) -> Vec<(f32, f32, f32)> {
    let t = w.terrain();
    let o = w.map_origin();
    let mut out = Vec::new();
    for z in 60..680 {
        for x in -110..=110 {
            let (x, z) = (Fx::from_int(x).sub(o.x), Fx::from_int(z).sub(o.z));
            if let Some((s, b)) = water::column(&t, sim::atlas::lower_land(x, z))
                && s > b
            {
                out.push((f(x), f(z), f(s.sub(b))));
            }
        }
    }
    out
}

/// The nearest point to `home` deeper than `wade`, with `clear` metres of the
/// same all round it (nought: the edge itself).
fn spot(lake: &[(f32, f32, f32)], w: &World, home: V3, wade: f32, clear: i32) -> Option<V3> {
    let t = w.terrain();
    let deeper = |x: f32, z: f32| {
        water::column(&t, sim::atlas::lower_land(fx(x), fx(z)))
            .is_some_and(|(s, b)| f(s.sub(b)) > wade + 0.03)
    };
    let mut there: Vec<(f32, f32, f32)> = lake
        .iter()
        .filter(|p| p.2 > wade + 0.03)
        .map(|p| ((p.0 - f(home.x)).hypot(p.1 - f(home.z)), p.0, p.1))
        .collect();
    there.sort_by(|a, b| a.0.total_cmp(&b.0));
    there
        .into_iter()
        .find(|&(_, x, z)| {
            (-clear..=clear).all(|i| {
                (-clear..=clear)
                    .all(|j| i * i + j * j > clear * clear || deeper(x + i as f32, z + j as f32))
            })
        })
        .map(|(_, x, z)| V3::new(fx(x), Fx::ZERO, fx(z)))
}

/// Where a fighter is at a point: on the bed, or floating.
fn stood(w: &World, x: Fx, z: Fx) -> V3 {
    let t = w.terrain();
    match water::column(&t, sim::atlas::lower_land(x, z)) {
        Some((s, b)) if s.sub(b) >= tuning::water_swim_from() => {
            V3::new(x, s.sub(tuning::water_float()), z)
        }
        _ => V3::new(
            x,
            t.floor_below(V3::new(
                x,
                t.relief_at(sim::atlas::lower_land(x, z)).add(Fx::ONE),
                z,
            )),
            z,
        ),
    }
}

#[derive(Default)]
struct Out {
    hits: u32,
    damage: i64,
    dealt: i64,
    swings: u32,
    killed: Option<u32>,
    gave_up: Option<u32>,
    rested: Option<u32>,
    end_gap: f32,
    end_home: f32,
    moved_last: f32,
    nearest: f32,
    /// Frames it walked (its gait playing) without moving at all: running on
    /// the spot.
    tread: u32,
    /// The deepest water its middle was over.
    in_water: f32,
}

/// The nearest point to `to` where the water is no deeper than `wade`
/// (nought: dry ground), and six metres further from it if that is still so:
/// where a creature that has followed somebody stands.
fn shore(w: &World, to: V3, wade: f32) -> V3 {
    let t = w.terrain();
    let fine = |x: Fx, z: Fx| {
        water::column(&t, sim::atlas::lower_land(x, z)).is_none_or(|(s, b)| f(s.sub(b)) <= wade)
    };
    let mut best: Option<(i32, V3, V3)> = None;
    for turn in 0..32 {
        let a = turn as f32 / 32.0 * std::f32::consts::TAU;
        let dir = V3::new(fx(a.cos()), Fx::ZERO, fx(a.sin()));
        for d in 1..200 {
            let p = to.add(dir.scale(Fx::from_int(d)));
            if fine(p.x, p.z) {
                if best.is_none_or(|(b, _, _)| d < b) {
                    best = Some((d, p, dir));
                }
                break;
            }
        }
    }
    let (_, p, dir) = best.expect("a shore");
    let on = p.add(dir.scale(Fx::from_int(6)));
    if fine(on.x, on.z) { on } else { p }
}

#[derive(Clone, Copy, PartialEq)]
enum From {
    /// The creature where it sleeps, on the shipped pursuit: the fighter goes
    /// up to it, lets it have four seconds, and goes into the lake.
    Home,
    /// The creature already by the fighter, in the deepest water it wades or
    /// less, its leash and stamina lifted: nothing but the water between them.
    /// (Its glances are kept within 327 m of its home.)
    Shore,
}

/// `to` is where the fighter goes, or `None`: it stays on dry ground.
fn run(
    kind: usize,
    to: Option<V3>,
    (at_shore, at_dry_toward): (V3, V3),
    how: From,
    novice: bool,
    swing: bool,
) -> Out {
    let mut w = World::bred_hunt([Class::Champion], kind, 8);
    let home = world::home_in(kind, w.map_origin(), &w.terrain());
    if novice {
        w.players[0].kit = Carry::novice();
    }
    let full = w.players[0].health;
    let mut idle = |w: &mut World, at: Option<V3>| {
        if let Some(p) = at {
            w.players[0].pos = p;
            w.players[0].fall_over = p.y.sub(tuning::fall_free());
        }
        w.advance([Input::default()]);
        w.players[0].health = full;
    };
    idle(&mut w, None);
    // Carried somewhere at a run, so the creature sees it go.
    let carry = |w: &mut World, idle: &mut dyn FnMut(&mut World, Option<V3>), to: V3| {
        let from = w.players[0].pos;
        let steps = (flat(from, to) / 5.0 * 60.0).ceil().max(1.0) as i32;
        for i in 1..=steps {
            let s = Fx::ratio(i, steps);
            let p = stood(
                w,
                from.x.add(to.x.sub(from.x).mul(s)),
                from.z.add(to.z.sub(from.z).mul(s)),
            );
            w.players[0].vel = V3::new(to.x.sub(from.x), Fx::ZERO, to.z.sub(from.z))
                .normalized()
                .scale(Fx::from_int(5));
            idle(w, Some(p));
        }
        w.players[0].vel = V3::ZERO;
    };
    let dry_stand = match how {
        From::Home => {
            let p = w.players[0].pos;
            let near = home.add(
                V3::new(p.x.sub(home.x), Fx::ZERO, p.z.sub(home.z))
                    .normalized()
                    .scale(fx(2.5)),
            );
            carry(&mut w, &mut idle, near);
            for _ in 0..240 {
                idle(&mut w, None);
            }
            stood(&w, near.x, near.z)
        }
        From::Shore => {
            let slot = w.bred.slot_of(kind).expect("awake");
            let y = w
                .terrain()
                .floor_below(V3::new(at_shore.x, Fx::from_int(3), at_shore.z));
            let l = &mut w.bred.live[slot];
            l.x = at_shore.x.raw();
            l.y = y.raw();
            l.z = at_shore.z.raw();
            l.surface = 0;
            // The fighter between it and the spot, or left dry beside it.
            let toward = to.unwrap_or(at_dry_toward);
            let dir =
                V3::new(toward.x.sub(at_shore.x), Fx::ZERO, toward.z.sub(at_shore.z)).normalized();
            // Three metres toward the lake: dry either way.
            let beside = at_shore.add(dir.scale(Fx::from_int(3)));
            let p = stood(&w, beside.x, beside.z);
            w.players[0].pos = p;
            w.players[0].fall_over = p.y.sub(tuning::fall_free());
            p
        }
    };
    if let Some(to) = to {
        carry(&mut w, &mut idle, to);
    }
    let mut out = Out {
        nearest: f32::MAX,
        ..Out::default()
    };
    let mut was_at = None;
    let mut last = None;
    for frame in 0..3600u32 {
        let me = w.players[0];
        let mut input = Input::default();
        let slot = w.bred.slot_of(kind);
        if swing
            && !me.swimming()
            && frame % 24 == 0
            && let Some(s) = slot
        {
            let mut balls = [(V3::ZERO, Fx::ZERO); MAX_BALLS];
            let n = world::balls(&w.bred.live[s], w.frame as i32, w.map_origin(), &mut balls);
            let chest = V3::new(me.pos.x, me.pos.y.add(Fx::ONE), me.pos.z);
            let near = balls[..n]
                .iter()
                .min_by_key(|b| fx((flat(b.0, chest)).hypot(f(b.0.y.sub(chest.y))) - f(b.1)).raw());
            if let Some(&(at, r)) = near
                && flat(at, me.pos) - f(r) < 4.0
            {
                let yaw = atan2_turns(at.z.sub(me.pos.z), at.x.sub(me.pos.x));
                let yaw = (yaw.sub(me.carry_yaw).raw() as u32 & 0xFFFF) as u16;
                let pitch = sim::aim::look_onto(me.pos, yaw, me.aloft, me.clear, at);
                input = Input::looking_at(Input::LEFT, yaw, pitch);
                out.swings += 1;
            }
        }
        let before = slot.map(|s| w.bred.live[s].health);
        let mut inputs = [Input::default(); 1];
        inputs[0] = input;
        w.advance(inputs);
        let me = w.players[0];
        let lost = full - me.health;
        if lost > 0 {
            out.hits += 1;
            out.damage += i64::from(lost);
            w.players[0].health = full;
        }
        let keep = to.unwrap_or(dry_stand);
        if flat(me.pos, keep) > 1.5 {
            w.players[0].pos = stood(&w, keep.x, keep.z);
            w.players[0].vel = V3::ZERO;
        }
        match w.bred.slot_of(kind) {
            Some(s) => {
                let l = w.bred.live[s];
                if let Some(b) = before {
                    out.dealt += i64::from((b - l.health).max(0));
                }
                if !l.alive() {
                    out.killed = Some(frame);
                    break;
                }
                let at = l.pos();
                if l.brain.pursuit.cooling() && out.gave_up.is_none() {
                    out.gave_up = Some(frame);
                }
                out.tread += u32::from(l.act == 1 && last == Some(at));
                last = Some(at);
                out.nearest = out.nearest.min(flat(at, w.players[0].pos));
                out.in_water = out.in_water.max(
                    water::column(&w.terrain(), sim::atlas::lower_land(at.x, at.z))
                        .map_or(0.0, |(s, b)| f(s.sub(b)).max(0.0)),
                );
                out.end_gap = flat(at, w.players[0].pos);
                out.end_home = flat(at, home);
                if frame >= 3000 {
                    if let Some(p) = was_at {
                        out.moved_last += flat(at, p);
                    }
                    was_at = Some(at);
                }
            }
            None => {
                if w.bred.slain >> kind & 1 != 0 {
                    out.killed = Some(frame);
                    break;
                }
                out.rested.get_or_insert(frame);
            }
        }
    }
    out
}

/// For the shore runs the chase has no end of its own.
fn lift(how: From) {
    if how == From::Shore {
        oven::set_scalar(Scalar::BredLeash, fx(1000.0).raw());
        oven::set_scalar(Scalar::BredStamina, 36000);
    }
}

#[allow(clippy::too_many_arguments)]
fn line(
    kind: usize,
    how: &str,
    chosen: &str,
    name: &str,
    share: &str,
    who: &str,
    depth: f32,
    from_home: f32,
    still: &Out,
    fight: &Out,
) {
    println!(
        "row,{kind},{how},{chosen},{name},{share},{who},depth={depth:.2},from_home={from_home:.0},\
         swims={},hits={},damage={},nearest={:.1},end_gap={:.1},end_home={:.1},moved={:.1},\
         gave_up={},rested={},wet={:.2},tread={},swings={},dealt={},killed={},took={}",
        u8::from(depth >= f(tuning::water_swim_from())),
        still.hits,
        still.damage,
        still.nearest,
        still.end_gap,
        still.end_home,
        still.moved_last,
        still.gave_up.map_or(-1, i64::from),
        still.rested.map_or(-1, i64::from),
        still.in_water,
        still.tread,
        fight.swings,
        fight.dealt,
        fight.killed.map_or(-1, i64::from),
        fight.damage,
    );
}

#[test]
#[ignore = "a measurement: prints a table, asserts nothing"]
fn is_the_lake_a_refuge() {
    let w = World::bred_hunt([Class::Champion], 0, 8);
    let lake = lake(&w);
    let deepest = lake.iter().fold(0.0f32, |a, p| a.max(p.2));
    println!(
        "lake: {} points, deepest {deepest:.2} m, swims from {:.2} m",
        lake.len(),
        f(tuning::water_swim_from())
    );
    println!("pursuit: {:?}", tuning::bred_pursuit());
    let kinds: Vec<usize> = (0..world::KINDS)
        .filter(|&k| TABLE[k].genome.form.medium == Medium::Land)
        .filter(|&k| {
            std::env::var("KINDS_ONLY")
                .map(|v| v.split(',').any(|n| n.parse() == Ok(k)))
                .unwrap_or(true)
        })
        .collect();
    let shipped = oven::scalar(Scalar::BreedWadeShare);
    for &kind in &kinds {
        let a = Actor::new(&TABLE[kind].genome, V3::ZERO, Fx::ZERO);
        let height = f(a.height());
        let home = world::home_in(kind, w.map_origin(), &w.terrain());
        println!(
            "kind {kind}: {height:.2} m tall, home {:.0},{:.0}, health {}",
            f(home.x),
            f(home.z),
            world::health_of(kind)
        );
        for how in [From::Home, From::Shore] {
            let h = if how == From::Home { "home" } else { "shore" };
            lift(how);
            // The control: the same fighter left on dry ground.
            let lakeward = spot(&lake, &w, home, height * 0.6, 0).unwrap_or(home);
            let dry_at = (shore(&w, lakeward, 0.0), lakeward);
            for novice in [true, false] {
                let who = if novice { "novice" } else { "champion" };
                let still = run(kind, None, dry_at, how, novice, false);
                let fight = run(kind, None, dry_at, how, novice, true);
                line(kind, h, "dry", "dry", "-", who, 0.0, 0.0, &still, &fight);
            }
            // The share the spot is chosen for, and the share it is fought at.
            for (chosen, shares) in [(0.6, &[3.0, 0.6][..]), (0.8, &[0.8][..]), (1.0, &[1.0][..])] {
                for (name, clear) in [("edge", 0), ("in", 4), ("far", 10)] {
                    let Some(to) = spot(&lake, &w, home, height * chosen, clear) else {
                        println!("row {kind} {h} {chosen} {name}: no water that deep");
                        continue;
                    };
                    let depth = water::column(&w.terrain(), sim::atlas::lower_land(to.x, to.z))
                        .map_or(0.0, |(s, b)| f(s.sub(b)));
                    let at_shore = (shore(&w, to, height * chosen), to);
                    for &share in shares {
                        oven::set_scalar(Scalar::BreedWadeShare, fx(share).raw());
                        for novice in [true, false] {
                            let who = if novice { "novice" } else { "champion" };
                            let still = run(kind, Some(to), at_shore, how, novice, false);
                            let fight = run(kind, Some(to), at_shore, how, novice, true);
                            line(
                                kind,
                                h,
                                &chosen.to_string(),
                                name,
                                &share.to_string(),
                                who,
                                depth,
                                flat(home, to),
                                &still,
                                &fight,
                            );
                        }
                        oven::set_scalar(Scalar::BreedWadeShare, shipped);
                    }
                }
            }
            oven::reset_to_baked();
        }
    }
}
