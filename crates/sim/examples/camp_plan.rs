//! **The camp-before-the-hunt plan's two tools**
//! (`docs/design/plans/camp-before-the-hunt.md`).
//!
//! ```text
//! cargo run --release -p sim --example camp_plan -- dump   # the map's tables as JSON
//! cargo run --release -p sim --example camp_plan -- walk   # a Recruit walks the proposed road, timed
//! ```
//!
//! `dump` is what `scripts/camp-plan-picture.py` draws from (metres, the
//! yard's frame). `walk` puts a Recruit on the yard's map at the proposed
//! arrival and walks the proposed road leg by leg with the same steering as
//! `tests/harrow.rs`, printing the frames (60 to the second) each leg takes,
//! so the plan's walking times are measured, not computed.

use sim::harrow::{self, camp, fence, land, wall};
use sim::{Class, Fx, Input, V3, World};

type P = (f64, f64);

fn f(v: Fx) -> f64 {
    v.raw() as f64 / 65536.0
}
fn q(v: f64) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}
fn far(a: P, b: P) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
fn feet(w: &World) -> P {
    let p = w.players[0].pos;
    (f(p.x), f(p.z))
}
fn heading(from: P, to: P) -> u16 {
    sim::math::atan2_turns(q(to.1 - from.1), q(to.0 - from.0)).raw() as u16
}
fn put(w: &mut World, at: P) {
    let mut pos = V3::new(q(at.0), Fx::from_int(60), q(at.1));
    pos.y = w.terrain().ground_under(pos);
    let p = &mut w.players[0];
    p.pos = pos;
    p.vel = V3::ZERO;
    p.grounded = true;
    p.falling_from(pos.y);
}

/// Walk to each point in turn: the frames taken, or where it was held.
fn walk(w: &mut World, line: &[P]) -> Result<u32, String> {
    let (mut frame, mut aside, mut last) = (0u32, 0u32, feet(w));
    for &goal in line {
        let began = frame;
        while far(feet(w), goal) > 1.5 {
            let here = feet(w);
            let mut keys = Input::W;
            if frame % 60 == 59 {
                if far(here, last) < 1.0 {
                    aside = 50;
                }
                last = here;
            }
            if aside > 0 {
                aside -= 1;
                keys |= if (frame / 600) % 2 == 0 {
                    Input::A
                } else {
                    Input::D
                };
                if aside % 25 == 0 {
                    keys |= Input::SPACE;
                }
            }
            w.advance([
                Input::looking_at(keys, heading(here, goal), 0),
                Input::new(0),
            ]);
            frame += 1;
            if frame - began > 60 * 90 {
                return Err(format!("held at {:?} short of {goal:?}", feet(w)));
            }
        }
    }
    Ok(frame)
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("dump") => dump(),
        Some("walk") => measure(),
        Some("grid") => grid(),
        Some("line") => {
            // The Start lines the camp's pictures are taken from (`--camp-save`).
            println!(
                "arrival {}",
                harrow::start::recruit_arrival_start().to_line()
            );
            println!("bend    {}", harrow::start::recruit_camp_start().to_line());
        }
        _ => eprintln!("camp_plan dump | walk | line | grid x0 x1 z0 z1 step"),
    }
}

/// The ground's height in metres over a rectangle of the map: `grid x0 x1 z0 z1 step`.
fn grid() {
    let a: Vec<f64> = std::env::args()
        .skip(2)
        .filter_map(|v| v.parse().ok())
        .collect();
    let [x0, x1, z0, z1, step] = a[..] else {
        return eprintln!("grid x0 x1 z0 z1 step");
    };
    let w = World::yard([Class::Recruit], 0);
    let mut z = z0;
    while z <= z1 {
        let mut row = format!("{z:6.0} |");
        let mut x = x0;
        while x <= x1 {
            let p = V3::new(q(x), Fx::from_int(80), q(z));
            row.push_str(&format!("{:5.1}", f(w.terrain().ground_under(p))));
            x += step;
        }
        println!("{row}");
        z += step;
    }
}

fn measure() {
    let mut w = World::yard([Class::Recruit], 0);
    for c in w.critters.iter_mut() {
        *c = sim::critter::Critter::EMPTY;
    }
    // The road as the map has it (`harrow::land::road`), from the arrival.
    // ... as far as the saddle's crest, where the lit way ends.
    let crest = sim::breed::homes::HARROW_HUNT_GATE;
    let mut line: Vec<P> = land::road()
        .take_while(|&(x, _)| x as f64 / 100.0 > crest.0 as f64 + 20.0)
        .map(|(x, z)| (x as f64 / 100.0, z as f64 / 100.0))
        .collect();
    line.push((crest.0 as f64, crest.1 as f64));
    put(&mut w, line[0]);
    println!("ground at the arrival: y = {:.2}", f(w.players[0].pos.y));
    let (mut total, mut metres) = (0, 0.0);
    for pair in line.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let frames = walk(&mut w, &[to]).unwrap_or_else(|e| panic!("{from:?} -> {to:?}: {e}"));
        let d = far(from, to);
        total += frames;
        metres += d;
        println!(
            "({:7.1},{:6.1}) -> ({:7.1},{:6.1}) {:6.1} m {:5.1} s  (so far {:6.1} m {:5.1} s) ground {:.1} m",
            from.0,
            from.1,
            to.0,
            to.1,
            d,
            frames as f64 / 60.0,
            metres,
            total as f64 / 60.0,
            f(w.players[0].pos.y)
        );
    }
    // Today's walk, for the comparison: the arrival to the crest.
    let mut v = World::yard([Class::Recruit], 0);
    for c in v.critters.iter_mut() {
        *c = sim::critter::Critter::EMPTY;
    }
    let now = (harrow::ROAD.x as f64 / 100.0, harrow::ROAD.z as f64 / 100.0);
    put(&mut v, now);
    let frames =
        walk(&mut v, &[(-96.0, 42.0), (-130.0, 52.0), (-177.0, 58.0)]).expect("today's road");
    println!("today: arrival to the crest {:.1} s", frames as f64 / 60.0);
}

fn dump() {
    let m = |v: i32| v as f64 / 100.0;
    let mut o = String::from("{\n");
    let rows = |name: &str, body: Vec<String>, o: &mut String| {
        o.push_str(&format!("\"{name}\": [{}],\n", body.join(",")));
    };
    rows(
        "walls",
        wall::RUNS
            .iter()
            .map(|r| {
                format!(
                    "[{},{},{},{},{}]",
                    m(r.from.0),
                    m(r.from.1),
                    m(r.to.0),
                    m(r.to.1),
                    m(r.top)
                )
            })
            .collect(),
        &mut o,
    );
    rows(
        "towers",
        wall::TOWERS
            .iter()
            .map(|t| {
                let r = &wall::RUNS[t.run];
                // Along the run to the tower's x: its face point.
                let k = (t.x - r.from.0) as f64 / (r.to.0 - r.from.0) as f64;
                let z = r.from.1 as f64 + k * (r.to.1 - r.from.1) as f64;
                format!(
                    "[{},{},{},{},{}]",
                    m(t.x),
                    z / 100.0,
                    m(t.half),
                    m(t.proud),
                    m(t.top)
                )
            })
            .collect(),
        &mut o,
    );
    rows(
        "tents",
        camp::TENTS
            .iter()
            .map(|t| {
                format!(
                    "[{},{},{},{},{}]",
                    m(t.x),
                    m(t.z),
                    m(t.half),
                    m(t.wide),
                    t.yaw
                )
            })
            .collect(),
        &mut o,
    );
    rows(
        "things",
        camp::THINGS
            .iter()
            .map(|t| {
                format!(
                    "[\"{:?}\",{},{},{},{},{},{}]",
                    t.kind,
                    m(t.x),
                    m(t.z),
                    m(t.half),
                    m(t.wide),
                    t.yaw,
                    m(t.y.1)
                )
            })
            .collect(),
        &mut o,
    );
    rows(
        "hunters",
        camp::HUNTERS
            .iter()
            .map(|h| {
                format!(
                    "[\"{:?}\",{},{},{},{},{}]",
                    h.class,
                    m(h.mark.x),
                    m(h.mark.z),
                    h.mark.facing,
                    m(h.body.0),
                    m(h.body.1)
                )
            })
            .collect(),
        &mut o,
    );
    rows(
        "camp_rows",
        camp::ROWS
            .iter()
            .map(|r| {
                format!(
                    "[\"{:?}\",{},{},{},{},{}]",
                    r.kind,
                    m(r.min[0]),
                    m(r.min[2]),
                    m(r.max[0]),
                    m(r.max[2]),
                    m(r.max[1])
                )
            })
            .collect(),
        &mut o,
    );
    rows(
        "yard_rows",
        sim::arena::yard::ROWS
            .iter()
            .map(|r| {
                format!(
                    "[\"{:?}\",{},{},{},{},{}]",
                    r.kind,
                    m(r.min[0]),
                    m(r.min[2]),
                    m(r.max[0]),
                    m(r.max[2]),
                    m(r.max[1])
                )
            })
            .collect(),
        &mut o,
    );
    rows(
        "fence",
        fence::RUNS
            .iter()
            .map(|r| format!("[{},{},{},{}]", m(r.0), m(r.1), m(r.2), m(r.3)))
            .collect(),
        &mut o,
    );
    rows(
        "road",
        land::road()
            .map(|(x, z)| format!("[{},{}]", m(x), m(z)))
            .collect(),
        &mut o,
    );
    rows(
        "stream",
        land::STREAM
            .iter()
            .map(|s| format!("[{},{}]", m(s.0), m(s.1)))
            .collect(),
        &mut o,
    );
    rows(
        "ridges",
        wall::RIDGES
            .iter()
            .map(|s| format!("[{},{}]", m(s.0), m(s.1)))
            .collect(),
        &mut o,
    );
    let (hx, hz) = sim::breed::homes::HARROW_HUNT_MARK;
    let (gx, gz) = sim::breed::homes::HARROW_HUNT_GATE;
    let spot = |s: harrow::Spot| format!("[{},{},{}]", m(s.x), m(s.z), s.facing);
    o.push_str(&format!(
        "\"arrival\": {}, \"teacher\": {}, \"by_fire\": {}, \"watch\": {},\n\"quarry\": [{hx},{hz}], \"crest\": [{gx},{gz}],\n\"level\": [{},{},{},{}]\n}}\n",
        spot(harrow::ARRIVAL),
        // (the bend, for the picture)
        spot(harrow::TEACHER),
        spot(harrow::BY_FIRE),
        spot(harrow::proof::WATCH),
        m(land::LEVEL.0), m(land::LEVEL.1), m(land::LEVEL.2), m(land::LEVEL.3),
    ));
    print!("{o}");
}
