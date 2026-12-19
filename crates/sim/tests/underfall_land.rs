//! **The crossing is land** (round 9, `docs/world/land9/README.md`): the
//! owner's "this isn't a game about swimming". The way from the foot of the
//! terraces to the fall is walked on dry ground, more than one way, and ends
//! on the apron the course's first step rises from.

use sim::underfall::layout::{self, APRON};

fn cm(v: sim::Fx) -> i32 {
    (v.raw() as i64 * 100 / 65536) as i32
}

fn ground(land: &sim::valley::land::Land, x: i32, z: i32) -> i32 {
    cm(land.height(sim::arena::cm(x), sim::arena::cm(z)))
}

/// **The apron is dry, round and at the height it says** (the contract with
/// the course): inside its radius the ground is 50 to 160 cm over the lake's
/// surface, its middle at `top`, and it is at least 14 m across.
#[test]
fn the_apron_is_dry_and_as_it_says() {
    let land = layout::land();
    assert!(APRON.radius >= 700, "an apron is 14 m across at the least");
    assert!((50..=150).contains(&APRON.top), "top {}", APRON.top);
    let (mut lo, mut hi) = (i32::MAX, i32::MIN);
    for ring in 0..=APRON.radius / 100 {
        let r = ring * 100;
        for k in 0..24 {
            let a = k as f32 * std::f32::consts::TAU / 24.0;
            let (x, z) = (
                APRON.x + (r as f32 * a.cos()) as i32,
                APRON.z + (r as f32 * a.sin()) as i32,
            );
            let y = ground(&land, x, z);
            lo = lo.min(y);
            hi = hi.max(y);
        }
    }
    let mid = ground(&land, APRON.x, APRON.z);
    println!("apron: middle {mid}, over its disc {lo}..{hi}");
    assert!((mid - APRON.top).abs() <= 20, "the middle is {mid}");
    assert!(lo >= 50 && hi <= 160, "the apron's ground is {lo}..{hi}");
}

use sim::arena::ArenaId;
use sim::underfall::{growth, stops};
use sim::{Class, Fx, Input, V3, World, valley};

fn novice() -> World {
    let mut w = World::arrive(
        [Class::Champion, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.players[0].kit = sim::salvage::Carry::novice();
    w
}

fn m(cm: i32) -> Fx {
    Fx::ratio(cm, 100)
}

/// **The least a dry way's ground is over the lake's surface**, centimetres:
/// ground that is 30 cm over the water is not wading.
const DRY: i32 = 30;

/// Walk the Novice along `line` from its first point, straight from point to
/// point (holding forward, jumping now and then as the stops' test does), and
/// return the lowest ground (map `y`, cm) its feet stood on and the farthest
/// it was from the end of the line, or what held it up.
fn walk(line: &[(i32, i32)]) -> Result<i32, String> {
    let mut w = novice();
    let o = w.map_origin();
    let at = |p: (i32, i32)| V3::new(m(growth::height(p.0, p.1)), m(0), m(p.1)).sub(o);
    let at = |p: (i32, i32)| {
        let a = at(p);
        V3::new(m(p.0).sub(o.x), m(growth::height(p.0, p.1)).sub(o.y), a.z)
    };
    {
        let p = &mut w.players[0];
        p.pos = at(line[0]);
        p.vel = V3::ZERO;
        p.grounded = true;
        p.health = p.health.max(1000);
    }
    let mut lowest = i32::MAX;
    for goal in &line[1..] {
        let want = at(*goal);
        let (mut best, mut since) = (i64::MAX, 0);
        for f in 0..3000 {
            let here = w.players[0].pos;
            let feet = cm(here.y.add(o.y));
            lowest = lowest.min(feet);
            if feet < DRY {
                return Err(format!(
                    "wading: feet at {feet} cm on the way to {goal:?}, at ({}, {})",
                    cm(here.x.add(o.x)),
                    cm(here.z.add(o.z))
                ));
            }
            let (dx, dz) = (want.x.sub(here.x), want.z.sub(here.z));
            let d = (sim::math::wide_len(V3::new(dx, Fx::ZERO, dz)).raw() as i64) * 100 / 65536;
            if d < 150 {
                break;
            }
            if d < best - 20 {
                best = d;
                since = f;
            }
            if f - since > 240 {
                return Err(format!(
                    "held up at ({}, {}) on the way to {goal:?}",
                    cm(here.x.add(o.x)),
                    cm(here.z.add(o.z))
                ));
            }
            let aim = sim::math::atan2_turns(dz, dx).raw() as u16;
            let jump = if f % 90 == 89 { Input::SPACE } else { 0 };
            w.advance([Input::looking_at(Input::W | jump, aim, 0), Input::new(0)]);
        }
    }
    Ok(lowest)
}

/// **A dry way, on paper**: the land's own height along every metre of the
/// line is over [`DRY`] (the stair's and the plain's ground included).
fn paper(line: &[(i32, i32)], name: &str) {
    let (mut least, mut where_) = (i32::MAX, (0, 0));
    for w in line.windows(2) {
        let len =
            (((w[1].0 - w[0].0) as i64).pow(2) + ((w[1].1 - w[0].1) as i64).pow(2)).isqrt() as i32;
        for k in 0..=len / 100 {
            let (x, z) = (
                w[0].0 + (w[1].0 - w[0].0) * k * 100 / len.max(1),
                w[0].1 + (w[1].1 - w[0].1) * k * 100 / len.max(1),
            );
            let h = growth::height(x, z);
            if h < least {
                (least, where_) = (h, (x, z));
            }
        }
    }
    println!("{name}: the lowest ground on the line is {least} cm over the lake, at {where_:?}");
    assert!(
        least >= 50,
        "{name}: ground {least} cm over the lake on the line"
    );
}

/// **The Novice walks from the foot of the terraces to the apron, dry**: the
/// main way (`stops::ways`, from where the stair ends) never has its feet
/// under 30 cm over the lake's surface, and ends on the apron.
#[test]
fn the_novice_walks_the_main_way_dry_to_the_apron() {
    let line = stops::ways();
    let mut from: Vec<(i32, i32)> = vec![(-2400, 7700)];
    from.extend(&line[5..]);
    // `stops::ways` ends short of the apron, where the stops end: the walk
    // goes on to its middle.
    from.push((layout::APRON.x, layout::APRON.z));
    paper(&from, "main way");
    let lowest = walk(&from).unwrap();
    println!("the Novice's lowest footing on the main way: {lowest} cm over the lake");
    assert!(lowest >= DRY);
}

/// **A second way**, down the east bank and over the lake by the other bridge:
/// the pit is crossable more than one way and both lead on to the apron.
#[test]
fn there_is_another_dry_way_to_the_apron() {
    let mut line: Vec<(i32, i32)> = vec![(1500, 7500), (5600, 10500), (9000, 14000)];
    line.extend(layout::OTHER_WAY);
    paper(&line, "other way");
    let lowest = walk(&line).unwrap();
    println!("the Novice's lowest footing on the other way: {lowest} cm over the lake");
    assert!(lowest >= DRY);
    // The two ways are not one: they stand apart for most of the lake.
    let far = |p: (i32, i32)| {
        layout::MAIN_WAY
            .iter()
            .map(|q| (((p.0 - q.0) as i64).pow(2) + ((p.1 - q.1) as i64).pow(2)).isqrt())
            .min()
            .unwrap()
    };
    let apart = layout::OTHER_WAY.iter().filter(|&&p| far(p) > 1500).count();
    assert!(
        apart >= 8,
        "the second way is {apart} points from the first"
    );
}
