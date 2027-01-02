//! **The lake's beast** (`breed::beast`, the owner 2027-01-02: "swimming
//! should be a nerve wracking moment, so perhaps there is something big and
//! nasty in the water that starts coming for you if you enter the water ...
//! a calculated choice where you have to judge the distance to the water
//! thing vs your swim speed, and if you fall from the waterfall climb it
//! becomes a real scary moment even though you don't die right away"; and
//! "The water beast wanders around the deep waterways and is faster than you,
//! tracking you any time you are in deep water").
//!
//! The spined charger of the lake's knot (kind 15), 5.5 m long, wanders a
//! closed loop through the lake's deep water (`beast::LOOP`). What is asked of
//! it, each a test:
//!
//! - the loop is deep water all round and one body of water, and it is seen
//!   from the apron, moving, with its back out, from the first frame;
//! - it is **faster than a swimmer** and goes for a swimmer **anywhere** in deep
//!   water, wherever it is on its loop: a table of the seconds a swimmer has;
//! - it **never goes for, or bites, a fighter in the shallows or on land**,
//!   and never leaves deep water (1.6 m), chasing the swimmer's real place;
//! - sent off its loop, it **swims back** to it (no jump a player can see);
//! - it is deterministic, and the world is no bigger for it.

use sim::arena::ArenaId;
use sim::breed::homes;
use sim::breed::world::{self, Live};
use sim::{Class, Fx, Input, V3, World, tuning, valley};

/// Where the swimmer makes for: the apron's nearest dry edge to the pool,
/// map metres (x, z).
const APRON_EDGE: (f32, f32) = (1.5, 550.0);
/// Somewhere dry and well inland on the apron, more than ten metres from any
/// water.
const APRON_MIDDLE: (i32, i32) = (3, 538);
/// Where a fighter stands on the apron's west edge to watch the pool.
const APRON_WATCH: (i32, i32) = (0, 542);

#[path = "clock/frame_clock.rs"]
mod frame_clock;

fn world() -> World {
    let mut w = World::arrive(
        [Class::Champion, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.recruited(0);
    w.players[1].health = 0;
    w
}

fn m(v: i32) -> Fx {
    Fx::from_int(v)
}

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

/// A swimmer at map `(x, z)`, feet at the surface's float line, `up` metres
/// higher if it is to fall.
fn swim_at(w: &mut World, at: (i32, i32), up: i32) {
    let o = w.map_origin();
    let t = w.terrain();
    let p = V3::new(m(at.0).sub(o.x), Fx::ZERO, m(at.1).sub(o.z));
    let (surface, _) = sim::water::column(&t, sim::atlas::lower_land(p.x, p.z)).expect("water");
    let p0 = &mut w.players[0];
    p0.pos = V3::new(p.x, surface.sub(tuning::water_float()).add(m(up)), p.z);
    p0.vel = V3::ZERO;
    p0.grounded = false;
    p0.health = 1000;
    p0.fall_over = p0.pos.y.sub(tuning::fall_free());
}

/// A fighter standing on dry ground at map `(x, z)`.
fn stand_at(w: &mut World, at: (i32, i32)) {
    let o = w.map_origin();
    let t = w.terrain();
    let (x, z) = (m(at.0).sub(o.x), m(at.1).sub(o.z));
    let y = t.ground_under(V3::new(x, m(40), z));
    let p0 = &mut w.players[0];
    p0.pos = V3::new(x, y, z);
    p0.vel = V3::ZERO;
    p0.grounded = true;
    p0.health = 1000;
}

fn beast(w: &World) -> Option<&Live> {
    w.bred
        .live
        .iter()
        .find(|l| l.here() && l.alive() && l.kind as usize == homes::BEAST)
}

/// Map metres, flat.
fn at_of(w: &World, v: V3) -> (f32, f32) {
    let v = v.add(w.map_origin());
    (f(v.x), f(v.z))
}

fn gap_to_beast(w: &World) -> Option<f32> {
    let l = beast(w)?;
    let (px, pz) = at_of(w, w.players[0].pos);
    let (bx, bz) = at_of(w, l.pos());
    Some(((bx - px).powi(2) + (bz - pz).powi(2)).sqrt())
}

fn swimming(w: &World) -> bool {
    sim::water::afloat(&w.players[0], &w.terrain())
}

/// Put the awake beast `s` centimetres along its loop (it is where the loop
/// has it at frame zero until then): what a test does to ask "what if it
/// were there".
fn put_beast(w: &mut World, s: i64) {
    let o = w.map_origin();
    let (x, z) = sim::breed::beast::point_at(s);
    let slot = w
        .bred
        .live
        .iter()
        .position(|l| l.here() && l.alive() && l.kind as usize == homes::BEAST)
        .expect("the beast is not awake");
    let l = &mut w.bred.live[slot];
    l.x = ((x * 65536 / 100) as i32) - o.x.raw();
    l.z = ((z * 65536 / 100) as i32) - o.z.raw();
}

/// Distance in map metres between two map points.
fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

/// The three places on its loop the table asks about for a swimmer at `at`:
/// the nearest, the middle (the median by straight distance) and the
/// farthest, as metres along the loop.
fn places(at: (i32, i32)) -> [(&'static str, i64); 3] {
    let len = sim::breed::beast::loop_cm();
    let mut all: Vec<(f32, i64)> = (0..len / 500)
        .map(|i| {
            let s = i * 500;
            let (x, z) = sim::breed::beast::point_at(s);
            (
                dist(
                    (x as f32 / 100.0, z as f32 / 100.0),
                    (at.0 as f32, at.1 as f32),
                ),
                s,
            )
        })
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    [
        ("nearest", all[0].1),
        ("middle", all[all.len() / 2].1),
        ("farthest", all[all.len() - 1].1),
    ]
}

/// What one swim came to.
#[derive(Debug, Clone)]
struct Swum {
    /// The nearest the beast came, metres.
    closest: f32,
    /// Health lost to it.
    lost: i32,
    /// Frames from landing in the water to being out of it (`None`: never).
    out_after: Option<i32>,
    /// Frames from landing in the water to the first bite (`None`: none).
    first_bite_at: Option<i32>,
    /// What the first bite took.
    first_bite: i32,
    /// Was the beast up at all.
    woke: bool,
    /// Frames from landing in the water to the beast being within 10 m of the
    /// swimmer (`None`: never): the seen, frightening moment, bitten or not.
    near10_at: Option<i32>,
    /// How far off the beast was when the swimmer first floated, and when he
    /// got out, metres: that it turns and comes shows in the two.
    gap_start: Option<f32>,
    gap_out: Option<f32>,
}

impl Swum {
    fn seconds(&self) -> String {
        match self.first_bite_at {
            Some(f) => format!("{:5.1} s", f as f32 / 60.0),
            None => "  none ".into(),
        }
    }
}

/// **A swim**: the swimmer starts at `start` (`up` metres high if it is to
/// fall), the beast is put `s` along its loop once it is awake (`None`: where
/// it wakes), and `goal` says, each frame since first floating and from where
/// the swimmer is, where to swim to (`None`: float). Ends 2 s after getting
/// out, 3 s after the first bite, or at `limit` frames after floating.
fn swim(
    start: (i32, i32),
    up: i32,
    s: Option<i64>,
    limit: i32,
    goal: &dyn Fn(i32, (f32, f32)) -> Option<(f32, f32)>,
) -> Swum {
    let mut w = world();
    swim_at(&mut w, start, up);
    let mut r = Swum {
        closest: f32::MAX,
        lost: 0,
        first_bite_at: None,
        first_bite: 0,
        out_after: None,
        woke: false,
        near10_at: None,
        gap_start: None,
        gap_out: None,
    };
    let mut floated: Option<i32> = None;
    for frame in 0..7200 {
        let (px, pz) = at_of(&w, w.players[0].pos);
        let since = floated.map_or(-1, |l| frame - l);
        let to = if since >= 0 {
            goal(since, (px, pz))
        } else {
            None
        };
        let input = match to {
            Some(g) => {
                let aim = sim::math::atan2_turns(
                    Fx::from_raw(((g.1 - pz) * 65536.0) as i32),
                    Fx::from_raw(((g.0 - px) * 65536.0) as i32),
                )
                .raw() as u16;
                Input::looking_at(Input::W, aim, 0)
            }
            None => Input::looking_at(0, 0, 0),
        };
        w.advance([input, Input::new(0)]);
        if frame == 0
            && let Some(s) = s
        {
            put_beast(&mut w, s);
        }
        let afloat = swimming(&w);
        if afloat && floated.is_none() {
            floated = Some(frame);
            r.gap_start = gap_to_beast(&w);
        }
        if let Some(l) = floated
            && !afloat
            && r.out_after.is_none()
        {
            r.out_after = Some(frame - l);
            r.gap_out = gap_to_beast(&w);
        }
        if let Some(g) = gap_to_beast(&w) {
            r.woke = true;
            r.closest = r.closest.min(g);
            if let Some(l) = floated
                && g <= 10.0
                && r.near10_at.is_none()
            {
                r.near10_at = Some(frame - l);
            }
        }
        let now_lost = 1000 - w.players[0].health;
        if r.first_bite == 0 && now_lost > 0 {
            r.first_bite = now_lost;
            r.first_bite_at = floated.map(|l| frame - l);
        }
        r.lost = r.lost.max(now_lost);
        let Some(l) = floated else { continue };
        if frame > l + limit
            || r.out_after.is_some_and(|o| frame > l + o + 120)
            || r.first_bite_at.is_some_and(|b| frame > l + b + 180)
        {
            break;
        }
    }
    r
}

/// Swim to a point and then on to the apron's edge; or float.
fn toward(goal: (f32, f32)) -> impl Fn(i32, (f32, f32)) -> Option<(f32, f32)> {
    move |_, _| Some(goal)
}

/// The first deep water off the apron's west end, where a fighter who steps
/// off the edge swims from (map metres).
const WAY_SWIM: (i32, i32) = (-7, 556);

/// **Seen once, plainly, before the first deep water** a player can reach:
/// from the apron's edge, in the first ten seconds and throughout the first
/// ten, the beast is awake, in deep water, moving, its back out, in view
/// (nothing solid between the eye and it) and not far; and it does nothing to
/// a fighter on land.
#[test]
fn it_is_seen_from_the_apron_from_the_first_frame_and_does_nothing_to_a_fighter_on_land() {
    let mut w = world();
    stand_at(&mut w, APRON_WATCH);
    assert!(!swimming(&w));
    let (mut shown, mut seen, mut in_view, mut travelled) = (0, 0, 0, 0.0f32);
    let mut last: Option<(f32, f32)> = None;
    let mut woke: Option<i32> = None;
    let mut farthest = 0.0f32;
    for frame in 0..3600 {
        w.advance([Input::new(0); 2]);
        let t = w.terrain();
        if let Some(l) = beast(&w) {
            woke.get_or_insert(frame);
            let (surface, bed) =
                sim::water::column(&t, sim::atlas::lower_land(l.pos().x, l.pos().z))
                    .expect("it is in water");
            assert!(
                surface.sub(bed).raw() >= tuning::water_swim_from().raw(),
                "left the deep at frame {frame}"
            );
            seen += 1;
            if world::back_under(l, &t).is_some_and(|d| d < Fx::ZERO) {
                shown += 1;
            }
            let at = at_of(&w, l.pos());
            farthest = farthest.max(dist(at, (APRON_WATCH.0 as f32, APRON_WATCH.1 as f32)));
            // In view: the eye a metre and a half up, the back a metre over the surface.
            let eye = w.players[0]
                .pos
                .add(V3::new(Fx::ZERO, Fx::ratio(3, 2), Fx::ZERO));
            let back = V3::new(l.pos().x, surface.add(Fx::ONE), l.pos().z);
            if sim::aim::terrain_sight(eye, back, &t) {
                in_view += 1;
            }
            if frame < 600 {
                assert!(
                    sim::aim::terrain_sight(eye, back, &t),
                    "out of sight of the apron at frame {frame}, at {at:?}"
                );
            }
            if let Some(p) = last {
                travelled += dist(at, p);
            }
            last = Some(at);
        }
        assert_eq!(w.players[0].health, 1000, "hurt on land at frame {frame}");
    }
    let woke = woke.expect("it never woke for a fighter on the apron");
    println!(
        "woke at {woke}; in 3600 frames: back out {shown} of {seen}, in view of the apron {in_view}, \
         {travelled:.0} m travelled, at most {farthest:.0} m off"
    );
    assert!(woke < 5, "it woke at frame {woke}");
    assert!(shown * 10 >= seen * 8, "back out {shown} of {seen} frames");
    assert!(in_view * 10 >= seen * 6, "in view only {in_view} of {seen}");
    // A minute of it: 3 m/s.
    assert!(travelled > 120.0, "it wandered only {travelled:.1} m");
}

/// **Its loop is deep water all round**, a body's width either side, is one
/// body of water with the fall's pool and the lake, and its length and period
/// are what the notes say.
#[test]
fn the_loop_is_deep_water_all_round_and_all_one_water() {
    let w = world();
    let (o, t) = (w.map_origin(), w.terrain());
    let depth = |xcm: i64, zcm: i64| -> f32 {
        let px = Fx::from_raw((xcm * 65536 / 100) as i32).sub(o.x);
        let pz = Fx::from_raw((zcm * 65536 / 100) as i32).sub(o.z);
        sim::water::column(&t, sim::atlas::lower_land(px, pz)).map_or(0.0, |(s, b)| f(s.sub(b)))
    };
    let len = sim::breed::beast::loop_cm();
    let (mut worst, mut s) = (f32::MAX, 0);
    while s < len {
        let (x, z) = sim::breed::beast::point_at(s);
        let mut here = depth(x, z);
        for k in 0..8 {
            let a = k as f32 * std::f32::consts::FRAC_PI_4;
            here = here.min(depth(
                x + (a.cos() * 400.0) as i64,
                z + (a.sin() * 400.0) as i64,
            ));
        }
        if here < 2.0 {
            println!("shallow {here:.1} m at ({}, {})", x / 100, z / 100);
        }
        // Nothing solid stands in the water at a body's height within its
        // reach (a pier, a pillar with its top just under).
        let c = |v: i64| Fx::from_raw((v * 65536 / 100) as i32);
        let (cx, cz) = (c(x).sub(o.x), c(z).sub(o.z));
        if let Some((surface, _)) = sim::water::column(&t, sim::atlas::lower_land(cx, cz)) {
            let (lo, hi) = (
                V3::new(cx.sub(m(3)), surface.sub(Fx::ratio(6, 5)), cz.sub(m(3))),
                V3::new(cx.add(m(3)), surface.add(Fx::ratio(3, 2)), cz.add(m(3))),
            );
            for b in t.near(lo, hi) {
                if b.min.x < hi.x
                    && b.max.x > lo.x
                    && b.min.y < hi.y
                    && b.max.y > lo.y
                    && b.min.z < hi.z
                    && b.max.z > lo.z
                {
                    println!(
                        "solid at ({}, {}): {:?}..{:?}",
                        x / 100,
                        z / 100,
                        b.min,
                        b.max
                    );
                    worst = worst.min(-1.0);
                }
            }
        }
        worst = worst.min(here);
        s += 100;
    }
    println!(
        "loop {} m, period {:.0} s at {:.1} m/s, shallowest within 4 m of it {worst:.2} m",
        len / 100,
        len as f32 / 100.0 / f(tuning::beast_cruise()),
        f(tuning::beast_cruise())
    );
    assert!(
        worst >= 2.0,
        "the loop passes within 4 m of {worst} m of water"
    );

    // Flood fill of every deep cell (4 m grid, 1.6 m and over, x -170..160,
    // z 390..700): the loop's water reaches the fall's pool and the lake.
    let (x0, z0, cols, rows) = (-170, 390, 83i32, 78i32);
    let deep = |c: i32, r: i32| depth((x0 + 4 * c) as i64 * 100, (z0 + 4 * r) as i64 * 100) >= 1.6;
    let (sx, sz) = sim::breed::beast::point_at(0);
    let start = (((sx / 100) as i32 - x0) / 4, ((sz / 100) as i32 - z0) / 4);
    let mut seen = vec![false; (cols * rows) as usize];
    let mut stack = vec![start];
    let mut got = 0;
    while let Some((c, r)) = stack.pop() {
        if c < 0 || r < 0 || c >= cols || r >= rows || seen[(r * cols + c) as usize] || !deep(c, r)
        {
            continue;
        }
        seen[(r * cols + c) as usize] = true;
        got += 1;
        stack.extend([(c + 1, r), (c - 1, r), (c, r + 1), (c, r - 1)]);
    }
    let all = (0..rows)
        .flat_map(|r| (0..cols).map(move |c| (c, r)))
        .filter(|&(c, r)| deep(c, r))
        .count();
    println!("deep water in the box: {all} cells of 16 m2, {got} joined to the loop's");
    // Every point of the loop is in the joined water, and so is the fall's pool.
    let mut s = 0;
    while s < len {
        let (x, z) = sim::breed::beast::point_at(s);
        let (c, r) = (((x / 100) as i32 - x0) / 4, ((z / 100) as i32 - z0) / 4);
        assert!(
            seen[(r * cols + c) as usize],
            "loop point ({}, {}) is apart",
            x / 100,
            z / 100
        );
        s += 500;
    }
    let pool = ((25 - x0) / 4, (640 - z0) / 4);
    assert!(
        seen[(pool.1 * cols + pool.0) as usize],
        "the fall's pool is apart"
    );
    assert!(got * 100 >= all * 90, "{got} of {all} deep cells joined");
}

/// **Faster than a swimmer**, 4.2 against 3.85 m/s.
#[test]
fn the_beast_is_faster_than_a_swimmer() {
    let pace = tuning::beast_pace();
    assert!(pace > Fx::ONE && pace <= Fx::from_int(2), "{}", f(pace));
    let swimmer = tuning::move_speed().mul(tuning::water_swim_speed());
    let beast = swimmer.mul(pace);
    println!(
        "player swims {:.2} m/s, the beast {:.2} m/s",
        f(swimmer),
        f(beast)
    );
    assert!(f(beast) >= 4.1 && f(beast) <= 4.3);
    assert!(
        f(tuning::beast_cruise()) < f(swimmer),
        "it wanders slower than it hunts"
    );
}

/// **The table**: the seconds a swimmer has before the first bite, by where
/// the beast is on its loop, for a swim of 20 m from a way out into the lake
/// (then floating, and turning back for the way), and for a fall from the
/// climb. Printed with `--nocapture`.
#[test]
fn the_seconds_a_swimmer_has_by_where_the_beast_is() {
    let edge = APRON_EDGE;
    let out = (WAY_SWIM.0 as f32, WAY_SWIM.1 as f32 + 20.0);
    println!("\nSeconds from first floating to the first bite (beast 4.2 m/s, swimmer 3.85 m/s):");
    println!(
        "{:<34} {:>9} {:>9} {:>9}",
        "", "nearest", "middle", "farthest"
    );
    // A swim of 20 m out from the way, then float.
    let mut float = [None; 3];
    let mut back = [None; 3];
    let mut row_far = Vec::new();
    for (i, (name, s)) in places(WAY_SWIM).into_iter().enumerate() {
        let r = swim(WAY_SWIM, 0, Some(s), 4200, &|_, at| {
            (dist(at, out) > 1.0).then_some(out)
        });
        assert!(r.woke, "{name}: {r:?}");
        float[i] = r.first_bite_at;
        row_far.push(r.seconds());
        // Out 20 m and straight back to the edge.
        let r = swim(WAY_SWIM, 0, Some(s), 1800, &|t, at| {
            let _ = at;
            if t < 320 { Some(out) } else { Some(edge) }
        });
        back[i] = r.first_bite_at;
    }
    println!(
        "{:<34} {:>9} {:>9} {:>9}",
        "20 m out from the apron, floats", row_far[0], row_far[1], row_far[2]
    );
    let secs = |v: Option<i32>| {
        v.map_or("  never".to_string(), |f| {
            format!("{:5.1} s", f as f32 / 60.0)
        })
    };
    println!(
        "{:<34} {:>9} {:>9} {:>9}",
        "20 m out, then back to the way",
        secs(back[0]),
        secs(back[1]),
        secs(back[2])
    );
    // A swimmer who floats is always found, wherever the beast is.
    for (i, v) in float.iter().enumerate() {
        assert!(v.is_some(), "floating swimmer was never bitten ({i})");
    }
    // The further away it is, the longer there is.
    assert!(float[0] <= float[1] && float[1] <= float[2], "{float:?}");
    // The nearest is a fright, not an instant: a second at least.
    assert!(float[0].unwrap() >= 20, "{float:?}");

    // A fall from the climb's landing, swimming at once for the apron. What
    // the owner asked is a scary moment even when it is survived: the beast
    // is seen to turn and come (within 10 m of the faller) before he is out,
    // wherever it was when he landed, except the far end of the lake.
    println!(
        "\nA fall from the climb (beast nearest / middle / farthest): seconds to within 10 m of the faller, gap at landing -> gap at getting out (m), health lost"
    );
    for x in [-24, -18, -12, -6] {
        let mut cells = Vec::new();
        for (name, s) in places((x, 574)) {
            let r = swim((x, 574), 20, Some(s), 1800, &toward(edge));
            println!(
                "  x {x:>4} {name:<9} first bite {}  within 10 m at {}  gap {:?} -> {:?}  out after {:?} s  lost {}",
                r.seconds(),
                r.near10_at
                    .map_or("never".to_string(), |f| format!("{:.1} s", f as f32 / 60.0)),
                r.gap_start.map(|g| g.round()),
                r.gap_out.map(|g| g.round()),
                r.out_after.map(|o| o as f32 / 60.0),
                r.lost
            );
            cells.push((name, r));
        }
        for (name, r) in &cells {
            // A fall is never a death sentence at once: at most two bites
            // (two of a third each, 622), wherever the beast was.
            assert!(r.lost <= 622, "x {x} {name}: {r:?}");
        }
        // (Where it lay in the middle of its loop it was 91 to 99 m off and the
        // way round to the pocket leads away first: not seen to come in the
        // seconds he is in the water -- printed above, a finding, not asserted.)
        // Where it lay nearest, it is within 10 m of him inside twenty seconds.
        let near = &cells[0].1;
        assert!(
            near.near10_at.is_some_and(|n| n <= 20 * 60),
            "x {x}: the nearest beast never came within 10 m: {near:?}"
        );
    }
}

/// **Every chord the beast may take is deep water all along and clear of
/// solids** (the loop's own test, asked of each chord every metre), and the
/// route it picks is never longer than going round the loop the shorter way.
#[test]
fn every_chord_is_deep_and_clear_and_the_route_is_never_longer_than_the_loop() {
    let w = world();
    let (o, t) = (w.map_origin(), w.terrain());
    let c = |v: i64| Fx::from_raw((v * 65536 / 100) as i32);
    let depth = |xcm: i64, zcm: i64| -> f32 {
        let (px, pz) = (c(xcm).sub(o.x), c(zcm).sub(o.z));
        sim::water::column(&t, sim::atlas::lower_land(px, pz)).map_or(0.0, |(s, b)| f(s.sub(b)))
    };
    for &(a, b) in sim::breed::beast::CHORDS.iter() {
        let (pa, pb) = (
            sim::breed::beast::LOOP[a as usize],
            sim::breed::beast::LOOP[b as usize],
        );
        let len = (((pb.0 - pa.0).pow(2) + (pb.1 - pa.1).pow(2)) as f32).sqrt();
        let mut k = 0.0f32;
        while k <= len {
            let (x, z) = (
                (pa.0 as f32 + (pb.0 - pa.0) as f32 * k / len) * 100.0,
                (pa.1 as f32 + (pb.1 - pa.1) as f32 * k / len) * 100.0,
            );
            let (x, z) = (x as i64, z as i64);
            let mut here = depth(x, z);
            for d in 0..8 {
                let an = d as f32 * std::f32::consts::FRAC_PI_4;
                here = here.min(depth(
                    x + (an.cos() * 400.0) as i64,
                    z + (an.sin() * 400.0) as i64,
                ));
            }
            assert!(
                here >= 2.0,
                "chord {a}-{b}: {here:.1} m of water at ({}, {})",
                x / 100,
                z / 100
            );
            let (cx, cz) = (c(x).sub(o.x), c(z).sub(o.z));
            let (surface, _) = sim::water::column(&t, sim::atlas::lower_land(cx, cz)).unwrap();
            let (lo, hi) = (
                V3::new(cx.sub(m(3)), surface.sub(Fx::ratio(6, 5)), cz.sub(m(3))),
                V3::new(cx.add(m(3)), surface.add(Fx::ratio(3, 2)), cz.add(m(3))),
            );
            for bx in t.near(lo, hi) {
                assert!(
                    !(bx.min.x < hi.x
                        && bx.max.x > lo.x
                        && bx.min.y < hi.y
                        && bx.max.y > lo.y
                        && bx.min.z < hi.z
                        && bx.max.z > lo.z),
                    "chord {a}-{b}: a solid at ({}, {})",
                    x / 100,
                    z / 100
                );
            }
            k += 1.0;
        }
    }
    // A route is never longer than the loop's shorter way between the points.
    let len = sim::breed::beast::loop_cm();
    for i in 0..40 {
        for j in 0..40 {
            let (sa, sb) = (i * len / 40, j * len / 40 + 137);
            let (p, n) = sim::breed::beast::route(
                sim::breed::beast::point_at(sa),
                sim::breed::beast::point_at(sb),
            );
            let r: f32 = (1..n)
                .map(|q| {
                    (((p[q].0 - p[q - 1].0).pow(2) + (p[q].1 - p[q - 1].1).pow(2)) as f32).sqrt()
                })
                .sum();
            let d = (sa - sb).rem_euclid(len);
            assert!(
                r <= d.min(len - d) as f32 + 200.0,
                "{sa} -> {sb}: {r} > ring"
            );
        }
    }
}

/// **The beast comes for a faller from wherever it lies**: for a fall pool
/// landing at x -24, -18, -12, -6 and the beast at the nearest, middle and
/// farthest place of its loop, the seconds until it is within 10 m of a faller
/// who floats (about the way's length at 4.2 m/s), and of one who swims at once
/// for the apron (from the nearest it closes within 6 s and he is not lost;
/// from the middle and the farthest he is out before it can close, 25 to 75 s
/// of swimming off). Printed with `--nocapture`.
#[test]
fn the_beast_closes_on_a_faller_by_the_way_it_has_to_come() {
    println!(
        "\nFaller into the fall pool: route length (m) from the beast's place, and seconds to within 10 m of a floating faller / of one swimming for the apron:"
    );
    let edge = APRON_EDGE;
    for x in [-24, -18, -12, -6] {
        for (name, s) in places((x, 574)) {
            let from = sim::breed::beast::point_at(s);
            let (p, n) = sim::breed::beast::route(from, (x as i64 * 100, 57_400));
            let way: f32 = (1..n)
                .map(|q| {
                    (((p[q].0 - p[q - 1].0).pow(2) + (p[q].1 - p[q - 1].1).pow(2)) as f32).sqrt()
                })
                .sum::<f32>()
                / 100.0;
            let float = swim((x, 574), 20, Some(s), 7200, &|_, _| None);
            let away = swim((x, 574), 20, Some(s), 1800, &toward(edge));
            let secs = |v: Option<i32>| v.map(|f| f as f32 / 60.0);
            println!(
                "  x {x:>4} {name:<9} route {way:>5.0} m (= {:>5.1} s at 4.2)  floating: within 10 m at {:?} s, bitten at {:?} s  swimming off: within 10 m {:?} s, lost {}, out after {:?} s",
                way / 4.2,
                secs(float.near10_at),
                secs(float.first_bite_at),
                secs(away.near10_at),
                away.lost,
                secs(away.out_after)
            );
            // Anywhere on the lake it comes: within 10 m of a floater in about
            // the time the way takes (the fall itself gives a second or two of it).
            let at = float
                .near10_at
                .unwrap_or_else(|| panic!("x {x} {name}: never came: {float:?}"));
            assert!(
                at as f32 / 60.0 <= (way - 10.0).max(0.0) / 4.2 * 1.25 + 3.0,
                "x {x} {name}: {at} frames for a way of {way} m"
            );
            assert!(away.lost <= 622, "x {x} {name}: {away:?}");
            match name {
                "nearest" => assert!(
                    away.near10_at.is_some_and(|f| f <= 6 * 60),
                    "x {x}: the nearest did not close in 6 s: {away:?}"
                ),
                // Out before it can close: a way of 40 m or more is ten seconds off.
                _ => assert!(
                    way < 100.0 || away.out_after.is_some() && away.first_bite_at.is_none(),
                    "x {x} {name}: {away:?}"
                ),
            }
        }
    }
}

/// **Tracked from anywhere, and from the far end of the lake**: a swimmer in
/// the fall's pool with the beast at the lake's other end is found.
#[test]
fn it_tracks_a_swimmer_from_the_far_side_of_the_lake() {
    let at = (25, 640);
    let farthest = places(at)[2];
    let r = swim(at, 0, Some(farthest.1), 7200, &|_, _| None);
    println!("far end: beast starts {:.0} m off: {r:?}", {
        let (x, z) = sim::breed::beast::point_at(farthest.1);
        dist(
            (x as f32 / 100.0, z as f32 / 100.0),
            (at.0 as f32, at.1 as f32),
        )
    });
    assert!(r.lost > 0, "{r:?}");
    // It has to go all the way round by the loop: about a minute and a half.
    assert!(r.first_bite_at.is_some_and(|f| f < 6000), "{r:?}");
}

/// **Never onto land, never into the shallows**: a fighter standing in the
/// shallows or on the apron's edge is not gone for, and the beast's centre
/// stays in water over a swimmer's head whatever it chases (a swimmer who
/// climbed out at the apron shore: the beast came to 1.35 m of water there).
#[test]
fn it_does_not_follow_into_the_shallows_or_onto_land() {
    // A fighter wading in the shallows off the apron stays unharmed.
    let mut w = world();
    let o = w.map_origin();
    let t = w.terrain();
    // The first shallows (0.4 to 1.4 m of water) east of the apron's south end.
    let mut wade = None;
    'find: for z in 545..560 {
        for x in -20..60 {
            let p = V3::new(m(x).sub(o.x), m(40), m(z).sub(o.z));
            let at = t.ground_under(p);
            if let Some((sf, bed)) = sim::water::column(&t, sim::atlas::lower_land(p.x, p.z))
                && f(sf.sub(bed)) > 0.5
                && f(sf.sub(bed)) < 1.2
                && at.raw() <= bed.raw() + 1000
            {
                wade = Some((x, z));
                break 'find;
            }
        }
    }
    let wade = wade.expect("no shallows off the apron");
    stand_at(&mut w, wade);
    println!("wading at {wade:?}");
    assert!(!swimming(&w));
    for frame in 0..1800 {
        w.advance([Input::new(0); 2]);
        assert!(!swimming(&w));
        assert_eq!(
            w.players[0].health, 1000,
            "bitten in the shallows at frame {frame}"
        );
    }

    // Swum out, chased, then stood well inland for twenty seconds: the beast's
    // centre never leaves water over a swimmer's head, and nobody is bitten on land.
    let mut w = world();
    swim_at(&mut w, WAY_SWIM, 0);
    let mut out = None;
    let mut shallowest = f32::MAX;
    for frame in 0..3000 {
        let (px, pz) = at_of(&w, w.players[0].pos);
        let to = if out.is_some() {
            (APRON_MIDDLE.0 as f32, APRON_MIDDLE.1 as f32)
        } else {
            // Out into the lake first (a short swim, so that it arrives), then home.
            if frame < 120 {
                (-4.0, 590.0)
            } else if pz > 553.0 {
                // Round the lookout's shelf (a cliff over the lake), not into it.
                (-8.0, 553.0)
            } else {
                APRON_EDGE
            }
        };
        let aim = sim::math::atan2_turns(
            Fx::from_raw(((to.1 - pz) * 65536.0) as i32),
            Fx::from_raw(((to.0 - px) * 65536.0) as i32),
        )
        .raw() as u16;
        w.advance([Input::looking_at(Input::W, aim, 0), Input::new(0)]);
        if frame == 0 {
            put_beast(&mut w, places(WAY_SWIM)[0].1);
        }
        if out.is_none() && frame > 5 && !swimming(&w) {
            out = Some(frame);
        }
        let t = w.terrain();
        if let Some(l) = beast(&w) {
            let (s, b) = sim::water::column(&t, sim::atlas::lower_land(l.pos().x, l.pos().z))
                .expect("it is in water");
            shallowest = shallowest.min(f(s.sub(b)));
        }
        if let Some(o) = out
            && frame > o + 200
        {
            let before = w.players[0].health;
            assert!(sim::water::wet(&t, w.players[0].pos).is_none());
            for _ in 0..1200 {
                w.advance([Input::new(0); 2]);
                let t = w.terrain();
                let l = beast(&w).expect("awake");
                let (s, b) = sim::water::column(&t, sim::atlas::lower_land(l.pos().x, l.pos().z))
                    .expect("it is in water");
                shallowest = shallowest.min(f(s.sub(b)));
                assert_eq!(w.players[0].health, before, "bitten on land");
            }
            break;
        }
    }
    assert!(out.is_some(), "never got out");
    println!("shallowest water under the beast's centre in the chase: {shallowest:.2} m");
    assert!(
        shallowest >= f(tuning::water_swim_from()) - 0.01,
        "its centre reached {shallowest} m of water"
    );
}

/// **It swims back**: chased to the apron shore, left by a swimmer who climbs
/// out, it returns to its loop by swimming (never a step a player could not
/// see it swim: a frame's move no more than its top pace), and is on the
/// loop again, at its wander, within a minute.
#[test]
fn sent_off_its_loop_it_swims_back_to_it() {
    let mut w = world();
    swim_at(&mut w, WAY_SWIM, 0);
    let mut out = None;
    let mut last: Option<(f32, f32)> = None;
    let mut biggest = 0.0f32;
    let mut back_on: Option<i32> = None;
    let top = f(tuning::move_speed()
        .mul(tuning::water_swim_speed())
        .mul(tuning::beast_pace()));
    for frame in 0..4200 {
        let (px, pz) = at_of(&w, w.players[0].pos);
        let to = if out.is_some() {
            (APRON_MIDDLE.0 as f32, APRON_MIDDLE.1 as f32)
        } else {
            APRON_EDGE
        };
        let aim = sim::math::atan2_turns(
            Fx::from_raw(((to.1 - pz) * 65536.0) as i32),
            Fx::from_raw(((to.0 - px) * 65536.0) as i32),
        )
        .raw() as u16;
        let going = out.is_some() || frame > 300;
        w.advance([
            Input::looking_at(if going { Input::W } else { 0 }, aim, 0),
            Input::new(0),
        ]);
        if frame == 0 {
            put_beast(&mut w, places(WAY_SWIM)[0].1);
        }
        if out.is_none() && frame > 300 && !swimming(&w) {
            out = Some(frame);
        }
        if let Some(l) = beast(&w) {
            let at = at_of(&w, l.pos());
            // (Its own blows are its own moves: the lunge is a kit move, and
            // is over by the time it has nobody to go for.)
            if let Some(p) = last
                && out.is_some_and(|o| frame > o + 600)
            {
                biggest = biggest.max(dist(at, p));
            }
            last = Some(at);
            let (_, off) =
                sim::breed::beast::nearest(((at.0 * 100.0) as i64, (at.1 * 100.0) as i64));
            if let Some(o) = out
                && frame > o
                && off < 600
                && back_on.is_none()
            {
                back_on = Some(frame - o);
            }
        }
    }
    let o = out.expect("never got out");
    println!(
        "out at frame {o}; back on its loop {:?} s later; biggest step {:.3} m a frame (top {:.3})",
        back_on.map(|f| f as f32 / 60.0),
        biggest,
        top / 60.0
    );
    assert!(biggest <= top / 60.0 * 1.5, "a step of {biggest} m");
    assert!(back_on.is_some_and(|b| b < 3600), "{back_on:?}");
}

/// Two runs of the same swim agree to the bit, and the beast adds nothing to
/// the snapshot.
#[test]
fn it_is_deterministic_and_the_world_is_no_bigger() {
    let run = || {
        let mut w = world();
        swim_at(&mut w, (-24, 566), 0);
        for _ in 0..600 {
            w.advance([Input::looking_at(Input::W, 0, 0), Input::new(0)]);
        }
        w.checksum()
    };
    assert_eq!(run(), run());
    assert!(std::mem::size_of::<sim::breed::world::Pool>() <= 1024);
    assert!(std::mem::size_of::<World>() <= 27 * 1024);
}

/// **What a bite is**: about a third of a fighter's health, so that two
/// leave one in the water able to get out and three leave almost nothing. The
/// beast's lesser blow (a lash) is a share of that, never more.
#[test]
fn a_bite_is_a_third_of_a_fighters_health() {
    let mut w = world();
    swim_at(&mut w, (-34, 566), 0);
    w.advance([Input::new(0); 2]);
    put_beast(&mut w, places((-34, 566))[0].1);
    let (mut last, mut blows) = (1000, Vec::new());
    for _ in 0..1500 {
        w.advance([Input::new(0); 2]);
        let h = w.players[0].health;
        if h < last {
            blows.push(last - h);
        }
        last = h;
        if h < 400 {
            w.players[0].health = 1000;
            last = 1000;
        }
    }
    println!("blows: {blows:?}");
    let most = *blows.iter().max().expect("never bitten");
    assert!((290..=330).contains(&most), "{blows:?}");
    assert!(blows.iter().all(|b| *b <= most), "{blows:?}");
    assert!(3 * most < 1000);
}

/// **A cold thread and a warm one agree** (the rollback rule: the derived
/// half is scratch): a fresh thread, with nothing warmed, steps the same
/// swim to the same bits as this one, which has run it before.
#[test]
fn a_cold_thread_and_a_warm_one_agree() {
    let run = || {
        let mut w = world();
        swim_at(&mut w, (-24, 566), 0);
        let mut sums = Vec::new();
        for _ in 0..900 {
            w.advance([Input::looking_at(Input::W, 0, 0), Input::new(0)]);
            sums.push(w.checksum());
        }
        sums
    };
    let warm = run();
    let again = run();
    let cold = std::thread::spawn(run).join().unwrap();
    assert_eq!(warm, again);
    assert_eq!(warm, cold);
}

/// Where the beast's body is drawn, map-frame flat (the mean of its balls):
/// a move carries the body (`Actor::root`) before it is committed to the record.
fn drawn(w: &World) -> Option<V3> {
    let l = beast(w)?;
    let mut balls = [(V3::ZERO, Fx::ZERO); world::MAX_BALLS];
    let n = world::balls(l, w.frame as i32, w.map_origin(), &mut balls);
    if n == 0 {
        return None;
    }
    let (mut x, mut z) = (0i64, 0i64);
    for b in &balls[..n] {
        x += i64::from(b.0.x.raw());
        z += i64::from(b.0.z.raw());
    }
    Some(V3::new(
        Fx::from_raw((x / n as i64) as i32),
        Fx::ZERO,
        Fx::from_raw((z / n as i64) as i32),
    ))
}

/// Put the awake beast at map metres `(x, z)`.
fn put_beast_at(w: &mut World, at: (f32, f32)) {
    let o = w.map_origin();
    let slot = w
        .bred
        .live
        .iter()
        .position(|l| l.here() && l.alive() && l.kind as usize == homes::BEAST)
        .expect("the beast is not awake");
    let l = &mut w.bred.live[slot];
    l.x = ((at.0 * 65536.0) as i32) - o.x.raw();
    l.z = ((at.1 * 65536.0) as i32) - o.z.raw();
}

/// **No teleport** (the owner: "judge the distance to the water thing vs
/// your swim speed"): its strike carries it `BeastLunge` metres after a
/// `BeastWind` windup, spread over its active frames. Every frame of a chase
/// and a lunge, the drawn body moves at most a metre; out of a strike, no
/// more than its pace.
#[test]
fn it_never_moves_more_than_a_metre_in_a_frame_and_only_its_pace_out_of_a_strike() {
    let (kit, n) = sim::breed::world::moves_of(homes::BEAST);
    let rush = kit[..n]
        .iter()
        .flatten()
        .find(|s| s.kind == sim::breed::build::MoveKind::Rush)
        .expect("a rush");
    assert!(rush.startup >= 20, "the windup is seen: {}", rush.startup);
    assert!(rush.active >= 4, "the lunge is spread: {}", rush.active);
    assert!(f(rush.reach) <= 4.0, "a short lunge: {}", f(rush.reach));
    let pace = f(tuning::beast_pace().mul(Fx::from_raw(252_559))) / 60.0; // 3.85 m/s swimmer
    let mut widest = 0.0f32;
    let mut outside = 0.0f32;
    let mut strikes = 0;
    // A chase from far, and a lunge at a floating swimmer with it near.
    for (start, s) in [
        ((-7, 556), Some(places((-7, 556))[0].1)),
        ((-7, 556), Some(places((-7, 556))[2].1)),
        ((-24, 574), None),
    ] {
        let mut w = world();
        swim_at(&mut w, start, 0);
        let mut last: Option<V3> = None;
        let mut last_rec = V3::ZERO;
        let mut was_striking = false;
        for frame in 0..1800 {
            w.advance([Input::looking_at(0, 0, 0), Input::new(0)]);
            if frame == 0
                && let Some(s) = s
            {
                put_beast(&mut w, s);
            }
            let Some(l) = beast(&w) else { continue };
            let p = drawn(&w).expect("drawn");
            let rec = l.pos();
            let striking = l.act == 3 && l.index as usize == 4;
            if striking {
                strikes += 1;
            }
            if let Some(q) = last
                && frame > 2
            {
                let d = f(p.sub(q).flat_len());
                widest = widest.max(d);
                // (Its record is where its feet are; the drawn mean of its
                // balls sways with the gait by a tenth of a metre.)
                if !striking && !was_striking {
                    outside = outside.max(f(rec.sub(last_rec).flat_len()));
                }
            }
            was_striking = striking;
            last = Some(p);
            last_rec = rec;
        }
    }
    println!(
        "strike frames {strikes}; widest frame {widest:.2} m; out of a strike {outside:.3} m (pace {pace:.3})"
    );
    assert!(strikes > 0, "no strike was seen");
    assert!(widest <= 1.0, "a frame moved {widest} m");
    assert!(
        outside <= pace + 0.02,
        "out of a strike {outside} m in a frame"
    );
}

/// One run for the shallows: the swimmer at the apron's pocket makes for
/// the edge with the beast `centre` metres (its middle) straight behind him.
/// Returns (health lost, frames to be out, gap at the shore, gap 2 s later,
/// did it strike again after 2 s).
fn for_the_shallows(centre: f32) -> (i32, Option<i32>, f32, f32, bool) {
    let mut w = world();
    let start = (-7, 556);
    swim_at(&mut w, start, 0);
    let goal = APRON_EDGE;
    let (dx, dz) = (goal.0 - start.0 as f32, goal.1 - start.1 as f32);
    let len = (dx * dx + dz * dz).sqrt();
    let behind = (
        start.0 as f32 - dx / len * centre,
        start.1 as f32 - dz / len * centre,
    );
    let mut out_at: Option<i32> = None;
    let (mut gap_out, mut gap_after) = (0.0, 0.0);
    let mut striking_after = false;
    for frame in 0..900 {
        let (px, pz) = at_of(&w, w.players[0].pos);
        let aim = sim::math::atan2_turns(
            Fx::from_raw(((goal.1 - pz) * 65536.0) as i32),
            Fx::from_raw(((goal.0 - px) * 65536.0) as i32),
        )
        .raw() as u16;
        w.advance([Input::looking_at(Input::W, aim, 0), Input::new(0)]);
        if frame == 0 {
            put_beast_at(&mut w, behind);
        }
        if out_at.is_none() && frame > 0 && !swimming(&w) {
            out_at = Some(frame);
            gap_out = gap_to_beast(&w).unwrap();
        }
        if let Some(o) = out_at {
            if let Some(l) = beast(&w)
                && frame > o + 120
                && l.act == 3
            {
                striking_after = true;
            }
            if frame == o + 120 {
                gap_after = gap_to_beast(&w).unwrap();
            }
            if frame > o + 150 {
                break;
            }
        }
    }
    (
        1000 - w.players[0].health,
        out_at,
        gap_out,
        gap_after,
        striking_after,
    )
}

/// **A swimmer who makes the shallows with it a body's length behind is not
/// bitten**, and it turns back to its loop within two seconds. "A body's
/// length behind" is its nose 5.5 m off his feet (its middle 5.5 + 2.75 m);
/// it commits to a strike from about 6.5 m of its middle, and from there a
/// swimmer cannot outswim the 0.57 s windup and lunge, which is printed.
#[test]
fn a_swimmer_who_reaches_the_shallows_with_it_a_body_behind_is_not_bitten() {
    let (lost, out_at, gap_out, gap_after, striking_after) = for_the_shallows(8.25);
    println!(
        "a body behind (nose 5.5 m, middle 8.25 m): out after {out_at:?} frames, health lost {lost}, gap at the shore {gap_out:.1} m, 2 s later {gap_after:.1} m"
    );
    assert!(out_at.is_some(), "never out of the water");
    assert_eq!(lost, 0, "bitten on the way out");
    assert!(!striking_after, "still striking at the shore after 2 s");
    assert!(gap_after >= gap_out, "it came on: {gap_out} -> {gap_after}");
    // For the record: its middle only 5.5 m behind (its nose 2.8 m off).
    let close = for_the_shallows(5.5);
    println!(
        "its middle 5.5 m behind (nose 2.8 m): health lost {}, out after {:?}",
        close.0, close.1
    );
}

/// **Bites are a second apart at the least**, so a swimmer bitten near a
/// shore can still get out. Print the times.
#[test]
fn two_bites_are_at_least_a_second_apart() {
    let mut w = world();
    swim_at(&mut w, (-7, 556), 0);
    let mut seen = 0;
    let mut bites: Vec<i32> = Vec::new();
    let mut health = 1000;
    for frame in 0..3000 {
        w.advance([Input::looking_at(0, 0, 0), Input::new(0)]);
        if frame == 0 {
            put_beast(&mut w, places((-7, 556))[0].1);
            w.players[0].health = 30000;
            health = 30000;
        }
        let h = w.players[0].health;
        if h < health {
            bites.push(frame);
            seen += 1;
        }
        health = h;
        if seen >= 6 {
            break;
        }
    }
    let gaps: Vec<i32> = bites.windows(2).map(|p| p[1] - p[0]).collect();
    println!(
        "bites at frames {bites:?}; between them {gaps:?} frames ({:?} s)",
        gaps.iter().map(|g| *g as f32 / 60.0).collect::<Vec<_>>()
    );
    assert!(bites.len() >= 3, "too few bites: {bites:?}");
    assert!(gaps.iter().all(|g| *g >= 60), "{gaps:?}");
}

/// A second fighter (player 1) swimming at map `(x, z)`, health `hp`.
fn swim_as_second(w: &mut World, at: (i32, i32), hp: i32) {
    let o = w.map_origin();
    let t = w.terrain();
    let p = V3::new(m(at.0).sub(o.x), Fx::ZERO, m(at.1).sub(o.z));
    let (surface, _) = sim::water::column(&t, sim::atlas::lower_land(p.x, p.z)).expect("water");
    w.seats = 2;
    let p1 = &mut w.players[1];
    p1.pos = V3::new(p.x, surface.sub(tuning::water_float()), p.z);
    p1.vel = V3::ZERO;
    p1.grounded = false;
    p1.health = hp;
}

/// How many creatures are awake.
fn awake(w: &World) -> usize {
    w.bred.live.iter().filter(|l| l.here() && l.alive()).count()
}

/// **The pool's full swap never rests the beast while anybody is on its
/// lake** (`Pool::tend`: a beast detouring toward a far swimmer is the
/// farthest thing from every fighter and unseen, and was the one sent home and
/// woken again on its loop, a teleport that dropped the chase). Eight awake:
/// the beast and what stands round a fighter on land at a knot's edge, a
/// sleeper's home within reach of him; a second fighter swims far off.
#[test]
fn the_pool_never_rests_the_beast_while_it_is_after_a_swimmer() {
    let mut w = world();
    let knot = (-40, 205);
    stand_at(&mut w, knot);
    // The swimmer, in the fall's pool; the beast is at the far end of its loop.
    let swimmer = (25, 640);
    swim_as_second(&mut w, swimmer, 30_000);
    for _ in 0..240 {
        w.advance([Input::new(0); 2]);
        w.players[0].health = 30_000;
        w.players[1].health = 30_000;
    }
    assert!(beast(&w).is_some(), "the beast is not awake");
    // Round the fighter on land: the knot's own, then a sleeper's home within
    // reach of where he goes to (kind 13, at (-66, 138)).
    stand_at(&mut w, (-62, 150));
    let template = *w
        .bred
        .live
        .iter()
        .find(|l| l.here() && l.alive() && l.kind as usize != homes::BEAST)
        .expect("nothing woke at the knot");
    let (py, px, pz) = (w.players[0].pos.y, w.players[0].pos.x, w.players[0].pos.z);
    let mut fillers = [1u8, 2, 3, 5, 9, 11, 14].into_iter();
    for slot in 0..w.bred.live.len() {
        if !w.bred.live[slot].here() {
            let mut l = template;
            l.kind = fillers.next().expect("more free slots than fillers");
            l.x = px.raw();
            l.y = py.raw();
            l.z = pz.raw();
            l.surface = 0;
            l.act = 0;
            l.struck = 0;
            w.bred.live[slot] = l;
        }
    }
    assert_eq!(awake(&w), 8, "the pool is not full");
    // Put the beast where its way to the swimmer is the longest.
    put_beast(&mut w, places(swimmer)[2].1);
    let mut near13 = false;
    let mut bitten = false;
    let mut worst = 0usize;
    for frame in 0..5400 {
        w.advance([Input::new(0); 2]);
        w.players[0].health = 30_000;
        if w.players[1].health < 30_000 {
            bitten = true;
            w.players[1].health = 30_000;
        }
        assert!(
            beast(&w).is_some(),
            "the beast was rested at frame {frame} (the swimmer unbitten: {})",
            !bitten
        );
        near13 |= w
            .bred
            .live
            .iter()
            .any(|l| l.here() && l.alive() && l.kind == 13);
        worst = worst.max(awake(&w));
        if bitten && near13 {
            break;
        }
    }
    println!("eight awake: bitten {bitten}, the sleeper (13) woke {near13}, most awake {worst}");
    assert!(bitten, "the beast never reached the swimmer");
    // Nobody starves: the sleeper took the slot of an awake one farther from
    // the fighter than it, never the beast's.
    assert!(near13, "the sleeper near the fighter never woke");
    assert!(worst <= 8);
}

/// Dry ground (no water over it) at map `(x, z)`, and the deep water (over a
/// swimmer's head) nowhere under it.
fn dry_and_deep(
    w: &World,
) -> (
    impl Fn(i32, i32) -> bool + '_,
    impl Fn(i32, i32) -> bool + '_,
) {
    let o = w.map_origin();
    let t = w.terrain();
    let t2 = w.terrain();
    let at = move |x: i32, z: i32| V3::new(m(x).sub(o.x), m(40), m(z).sub(o.z));
    let dry = move |x: i32, z: i32| {
        let p = at(x, z);
        let g = t.ground_under(p);
        sim::water::wet(&t, V3::new(p.x, g, p.z)).is_none()
    };
    let deep = move |x: i32, z: i32| {
        let p = at(x, z);
        sim::water::column(&t2, sim::atlas::lower_land(p.x, p.z))
            .is_some_and(|(s, b)| s.sub(b).raw() >= tuning::water_swim_from().raw())
    };
    (dry, deep)
}

/// **The nearest dry footing to the beast's loop** that is (a) a bank: deep
/// water within 3 m, or (b) a bridge: deep water within 5 m on both sides of
/// it. Returns the footing and the loop's nearest point to it (map metres),
/// where a swimmer is put.
fn footing_by_the_loop(bridge: bool) -> ((i32, i32), (i32, i32)) {
    let w = world();
    let (dry, deep) = dry_and_deep(&w);
    type Best = Option<(i64, (i32, i32), (i32, i32))>;
    let mut best: Best = None;
    let len = sim::breed::beast::loop_cm();
    for s in (0..len).step_by(500) {
        let (lx, lz) = sim::breed::beast::point_at(s);
        let (lx, lz) = ((lx / 100) as i32, (lz / 100) as i32);
        for dx in -18..=18 {
            for dz in -18..=18 {
                let (x, z) = (lx + dx, lz + dz);
                // (Not the lookout's shelf: 5 m up, a cliff, its own fight.)
                if !dry(x, z) || sim::underfall::shelf::near((x * 100, z * 100), 200) {
                    continue;
                }
                let both = [(5, 0), (0, 5)]
                    .iter()
                    .any(|&(ax, az)| deep(x + ax, z + az) && deep(x - ax, z - az));
                let ok = if bridge {
                    both
                } else {
                    !both
                        && [(3, 0), (-3, 0), (0, 3), (0, -3)]
                            .iter()
                            .any(|&(ax, az)| deep(x + ax, z + az))
                };
                let d = (dx * dx + dz * dz) as i64;
                if ok && best.is_none_or(|(b, _, _)| d < b) {
                    // The swimmer goes in the deep water nearest the footing.
                    let mut near: Option<(i64, (i32, i32))> = None;
                    for ex in -6..=6 {
                        for ez in -6..=6 {
                            let e = (ex * ex + ez * ez) as i64;
                            if deep(x + ex, z + ez) && near.is_none_or(|(b, _)| e < b) {
                                near = Some((e, (x + ex, z + ez)));
                            }
                        }
                    }
                    if let Some((_, swim)) = near {
                        best = Some((d, (x, z), swim));
                    }
                }
            }
        }
    }
    let (_, q, l) = best.expect("no such footing by the loop");
    (q, l)
}

/// **The beast strikes a swimmer and nobody else**: a fighter standing on a
/// bridge at the lake's narrowest, or on a bank at the deep edge, within the
/// reach of its 5.5 m body and its lunge, takes nothing from it across a full
/// chase of a second fighter swimming 6 m off; the swimmer is bitten as any
/// swimmer is.
#[test]
fn it_strikes_a_swimmer_and_nobody_on_a_bridge_or_a_bank() {
    for (name, bridge) in [("bank", false), ("bridge", true)] {
        let (foot, loop_pt) = footing_by_the_loop(bridge);
        let mut w = world();
        stand_at(&mut w, foot);
        assert!(!swimming(&w), "{name} {foot:?}: he is swimming");
        assert!(
            sim::water::wet(&w.terrain(), w.players[0].pos).is_none(),
            "{name} {foot:?}: not dry"
        );
        // The swimmer is where the loop passes, as near the footing as that
        // is (and within 8 m of it, a swimmer 6 m off the loop's edge).
        swim_as_second(&mut w, loop_pt, 30_000);
        let gap = dist(
            (foot.0 as f32, foot.1 as f32),
            (loop_pt.0 as f32, loop_pt.1 as f32),
        );
        let s = {
            let (mut best, mut at) = (f32::MAX, 0);
            for s in (0..sim::breed::beast::loop_cm()).step_by(100) {
                let (x, z) = sim::breed::beast::point_at(s);
                let d = dist(
                    (x as f32 / 100.0, z as f32 / 100.0),
                    (loop_pt.0 as f32, loop_pt.1 as f32),
                );
                if d < best {
                    (best, at) = (d, s);
                }
            }
            at
        };
        w.advance([Input::new(0); 2]);
        // It starts well along its way, so it has to come.
        put_beast(&mut w, s - 4000);
        let (mut bitten, mut closest, mut lost) = (0, f32::MAX, 0);
        let start = w.players[0].health;
        for _ in 0..3600 {
            w.advance([Input::new(0); 2]);
            if w.players[1].health < 30_000 {
                bitten += 1;
                w.players[1].health = 30_000;
            }
            if let Some(l) = beast(&w) {
                let (bx, bz) = at_of(&w, l.pos());
                let (px, pz) = at_of(&w, w.players[0].pos);
                closest = closest.min(dist((bx, bz), (px, pz)));
            }
            lost = lost.max(start - w.players[0].health);
            assert!(!swimming(&w));
        }
        println!(
            "{name} at {foot:?} ({gap:.1} m from the swimmer at {loop_pt:?}): beast came to {closest:.1} m of him, he lost {lost}, the swimmer was bitten {bitten} times"
        );
        assert!(
            closest < 9.0,
            "{name}: it never came within reach ({closest})"
        );
        assert!(bitten > 0, "{name}: the swimmer was never bitten");
        assert_eq!(lost, 0, "{name}: the man on the footing was struck");
    }
}

/// **No kind 15 outside the Underfall**: the beast's 5.5 m body
/// (`world::BEAST_GENOME`) and its short lunge are by kind, so it is enough
/// that the only places the pool lays kind 15 are the Underfall's arenas
/// (`kinds_of`), and not the first hunt's kinds nor the Great Wood's.
#[test]
fn kind_15_is_laid_nowhere_but_the_underfall() {
    for a in sim::arena::all() {
        let laid = world::kinds_of(a.id).contains(&homes::BEAST);
        assert_eq!(
            laid,
            sim::underfall::is(a.id),
            "arena {:?}: kind 15 is laid outside the Underfall",
            a.id
        );
    }
    assert!(!homes::is_first_hunt_kind(homes::BEAST));
    const { assert!(homes::BEAST < sim::breed::world::KINDS) };
    // On the Shelf's lid nobody sleeps as kind 15 any more.
    assert!(
        sim::shelf::open::fauna::HOMES
            .iter()
            .all(|h| h.kind != homes::BEAST)
    );
}

/// **A chasing frame costs what the budget allows** (`tests/budget.rs`: one
/// `advance` gets a forty-eighth of a frame, 347 us): the beast going round by
/// its loop to a far swimmer, and then straight at a near one, asked of the
/// lake every frame. Timed against the same frames with nobody swimming, so
/// the line printed is what the beast itself costs. Wall clock, printed
/// on a `TIMING:` line, on a loose bound (a machine's timing is not a pin).
#[test]
fn a_chasing_frame_fits_its_share() {
    // Thread CPU time where there is one (another thread on the core is not
    // counted), the least of four runs of 1800 frames for the mean and for
    // the worst frame: what the code costs, not what the machine was doing.
    let run = |swimmer: bool| {
        let mut w = world();
        swim_at(&mut w, (25, 640), 0);
        if !swimmer {
            // On the apron's dry middle instead: the lake's beast cruises.
            stand_at(&mut w, APRON_MIDDLE);
        }
        w.advance([Input::new(0); 2]);
        put_beast(&mut w, places((25, 640))[2].1);
        let (mut worst, mut all) = (0u128, 0u128);
        for _ in 0..1800 {
            let t = frame_clock::now();
            w.advance([Input::new(0); 2]);
            let ns = t.elapsed_ns();
            worst = worst.max(ns);
            all += ns;
            w.players[0].health = 30_000;
        }
        (all / 1800, worst)
    };
    run(true);
    let best = |swimmer: bool| {
        (0..4)
            .map(|_| run(swimmer))
            .fold((u128::MAX, u128::MAX), |a, b| (a.0.min(b.0), a.1.min(b.1)))
    };
    let (chase, worst) = best(true);
    let (calm, calm_worst) = best(false);
    println!(
        "TIMING: chasing frame {} us mean, {} us worst; beast cruising {} us mean, {} us worst; \
         the beast's own share {} us (budget 347 us)",
        chase / 1000,
        worst / 1000,
        calm / 1000,
        calm_worst / 1000,
        chase.saturating_sub(calm) / 1000
    );
    let chase = std::time::Duration::from_nanos(chase as u64);
    assert!(chase.as_micros() < 3470, "{chase:?}");
}
