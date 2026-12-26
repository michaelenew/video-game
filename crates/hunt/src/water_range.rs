//! **Shots at range in the Underfall's water** (`waterfight --range`,
//! `docs/world/water-bodies/fighting-in-water.md`, "Shots at range").
//!
//!     cargo run --release -p hunt --bin waterfight -- --range reach
//!     cargo run --release -p hunt --bin waterfight -- --range fights --pace 0.75 --seeds 20
//!
//! `reach`: every shot a mover can throw while swimming, at a creature held
//! `d` metres off, `water_shot_pace` 1, 0.85 and 0.75. `fights`: one caster,
//! one shot, one creature that fights back, the caster holding 60 to 100
//! percent of the shot's dry reach. Each throw in water is made twice from the
//! same snapshot, once with the shot at full pace, so that "it would have hit
//! in air" is asked and not guessed. `--pace dry` is the same on dry ground.
//! The knob is set here and nowhere else; nothing shipped is changed.

use super::{Foe, f, on_ground, spot};
use sim::arena::ArenaId;
use sim::breed::world::{self, MAX_BALLS};
use sim::fixed::Fx;
use sim::math::atan2_turns;
use sim::moves::{champion, dual, elementalist, reaver};
use sim::oven::{self, Scalar};
use sim::state::Phase;
use sim::{Class, Input, V3, World, water};

use hunt::{steer, turns_to_aim};

/// Every move `water::of_move` calls a shot that a swimming mover can begin.
const SHOTS: &[(Class, u8)] = &[
    (Class::Champion, champion::CRESCENT),
    (Class::Champion, champion::HEAVEN_PIERCER),
    (Class::ShadowReaver, reaver::FAN),
    (Class::ShadowReaver, reaver::WHIRL),
    (Class::Elementalist, elementalist::AIR_BOLT),
    (Class::Elementalist, elementalist::GALE),
    (Class::Elementalist, sim::state::SLOT_POKE),
    (Class::Elementalist, sim::state::SLOT_HEAVY),
    (Class::Elementalist, elementalist::FIRE_CARPET),
    (Class::BloodMage, sim::moves::blood::CAST),
    (Class::DualMage, dual::CHAIN),
    (Class::DualMage, dual::LANCE),
    (Class::DualMage, dual::FLURRY_DASH),
];

/// Frames a throw is watched before the next may be made.
const WATCH: u32 = 150;

/// Set the knob, only where it changes: every edit of the Oven has the bred
/// bodies built again.
fn pace(p: f32) {
    let raw = (p * 65536.0) as i32;
    if oven::scalar(Scalar::WaterShotPace) != raw {
        oven::set_scalar(Scalar::WaterShotPace, raw);
    }
}

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

/// `--reach 0`: how it was before a shot in water kept its reach.
fn reach_kept() {
    if let Some(kept) = super::arg("--reach") {
        let kept: f32 = kept.parse().expect("--reach 0 to 1");
        oven::set_scalar(Scalar::WaterShotReach, (kept * 65536.0) as i32);
    }
}

/// The creature's balls (a sphere a part), the biggest first.
fn balls(w: &World, foe: Foe) -> Vec<(V3, f32)> {
    let mut out: Vec<(V3, f32)> = match foe {
        Foe::Bred(kind) => w.bred.slot_of(kind).map_or(vec![], |s| {
            let mut b = [(V3::ZERO, Fx::ZERO); MAX_BALLS];
            let n = world::balls(&w.bred.live[s], w.frame as i32, w.map_origin(), &mut b);
            b[..n].iter().map(|(c, r)| (*c, f(*r))).collect()
        }),
        Foe::Maw => w.monsters[0].map_or(vec![], |m| {
            (0..m.sp().parts.len())
                .map(|i| {
                    let sh = m.sp().shape(i);
                    let half = f(sh.max.x.sub(sh.min.x).min(sh.max.z.sub(sh.min.z))) / 2.0;
                    (m.world_of(i, V3::ZERO), half)
                })
                .collect()
        }),
    };
    out.sort_by(|a, b| b.1.total_cmp(&a.1));
    out
}

fn health(w: &World, foe: Foe) -> Option<i32> {
    match foe {
        Foe::Bred(kind) => w.bred.slot_of(kind).map(|s| w.bred.live[s].health as i32),
        Foe::Maw => w.monsters[0].map(|m| m.health),
    }
}

fn v(p: V3) -> [f32; 3] {
    [f(p.x), f(p.y), f(p.z)]
}

/// How far along the ray from `from` along the unit `dir` the body is: the
/// first sphere entered, or the nearest one's near side where none is.
fn entry(balls: &[(V3, f32)], from: V3, dir: V3) -> f32 {
    let (o, d) = (v(from), v(dir));
    let mut hit = f32::MAX;
    let mut near = f32::MAX;
    for (c, r) in balls {
        let c = v(*c);
        let to = [c[0] - o[0], c[1] - o[1], c[2] - o[2]];
        let len2: f32 = to.iter().map(|x| x * x).sum();
        let along: f32 = (0..3).map(|i| to[i] * d[i]).sum();
        let off2 = len2 - along * along;
        if along > 0.0 && off2 <= r * r {
            hit = hit.min((along - (r * r - off2).sqrt()).max(0.0));
        }
        near = near.min((len2.sqrt() - r).max(0.0));
    }
    if hit < f32::MAX { hit } else { near }
}

fn aim_at(w: &World, at: V3) -> Input {
    let me = w.players[0];
    let d = at.sub(me.pos);
    let wire = turns_to_aim(atan2_turns(d.z, d.x).sub(me.carry_yaw));
    let pitch = sim::aim::look_onto_closely(me.pos, wire, me.aloft, me.clear, at);
    Input::looking_at(0, wire, pitch)
}

/// A world with the creature woken and put at `at`, seat two dead.
fn arena(foe: Foe, class: Class, at: (i32, i32), seed: u32) -> World {
    let classes = [class; 2];
    let (sx, sz) = (Fx::from_int(at.0), Fx::from_int(at.1));
    let mut w = match foe {
        Foe::Bred(kind) => World::bred_hunt(classes, kind, 16),
        Foe::Maw => {
            let mut w = World::arrive(
                classes,
                sim::valley::Journey::default(),
                ArenaId::UNDERFALL,
                None,
                1,
            );
            for beast in w.monsters.iter_mut().flatten() {
                beast.brain.rng = seed.wrapping_mul(2_654_435_761) | 1;
            }
            w
        }
    };
    w.players[1].health = 0;
    if let Foe::Bred(kind) = foe {
        for _ in 0..30 {
            w.advance([Input::default(), Input::default()]);
        }
        let s = w.bred.slot_of(kind).expect("woken");
        let p = on_ground(&w, sx, sz);
        let l = &mut w.bred.live[s];
        (l.x, l.y, l.z) = (p.x.raw(), p.y.raw(), p.z.raw());
    } else if let Some(m) = w.monsters[0].as_mut() {
        let y = m.pos.y;
        m.pos = V3::new(sx, y, sz);
        let y = w.terrain().ground_under(V3::new(sx, Fx::from_int(60), sz));
        w.monsters[0].as_mut().unwrap().pos.y = y;
    }
    w
}

/// Is `(x, z)` the ground asked for: over a swimmer's head, or dry?
fn suits(w: &World, x: f32, z: f32, wet: bool) -> bool {
    let d = w
        .terrain()
        .water_depth_at(sim::atlas::lower_land(fx(x), fx(z)))
        .map_or(0.0, f);
    if wet { d >= 1.7 } else { d <= 0.01 }
}

fn place(w: &mut World, x: f32, z: f32, wet: bool) {
    let at = on_ground(w, fx(x), fx(z));
    let p = &mut w.players[0];
    p.pos = at;
    p.vel = V3::ZERO;
    p.grounded = !wet;
}

/// What one throw does to a creature held `d` metres off: the damage.
fn held(class: Class, kind: u8, deep: (i32, i32), foe: Foe, sunk: f32, d: f32) -> i32 {
    // The creature north of (0, 420), she south of it, both on their lines.
    let mine = (deep.0 as f32, deep.1 as f32);
    let mut w = arena(foe, class, (deep.0, deep.1 + 8), 1);
    let s = match foe {
        Foe::Bred(k) => w.bred.slot_of(k).expect("woken"),
        Foe::Maw => 0,
    };
    let (hx, hz) = (fx(mine.0), fx(mine.1 + d));
    let mut held_at = on_ground(&w, hx, hz);
    held_at.y = held_at.y.sub(fx(sunk));
    let start = w.bred.live[s];
    let full = health(&w, foe).expect("alive");
    let pin = |w: &mut World| {
        place(w, mine.0, mine.1, true);
        if let Foe::Bred(k) = foe {
            let s = w.bred.slot_of(k).expect("woken");
            let mut l = start;
            (l.x, l.y, l.z) = (held_at.x.raw(), held_at.y.raw(), held_at.z.raw());
            l.health = w.bred.live[s].health;
            w.bred.live[s] = l;
        }
    };
    for _ in 0..3 {
        pin(&mut w);
        w.advance([Input::default(), Input::default()]);
    }
    pin(&mut w);
    let target = balls(&w, foe)[0].0;
    let aim = aim_at(&w, target);
    w.press(0, kind, aim);
    let mut did = 0;
    let mut was = health(&w, foe).unwrap_or(full);
    for _ in 0..WATCH {
        pin(&mut w);
        w.advance([aim, Input::default()]);
        let now = health(&w, foe).unwrap_or(was);
        did += (was - now).max(0);
        was = now;
    }
    did
}

/// The furthest a throw hurts, and what it does at 5, 10, 15 m and there.
fn measure(class: Class, kind: u8, deep: (i32, i32), foe: Foe, sunk: f32) -> (f32, [i32; 3], i32) {
    let at = |d: f32| held(class, kind, deep, foe, sunk, d);
    let mut last = (0.0, 0);
    let mut misses = 0;
    let mut d = 3.0;
    while d < 60.0 && misses < 24 {
        let got = at(d);
        if got > 0 {
            last = (d, got);
            misses = 0;
        } else {
            misses += 1;
        }
        d += 0.25;
    }
    (last.0, [at(5.0), at(10.0), at(15.0)], last.1)
}

fn reach_table(deep: (i32, i32)) {
    let foe = Foe::Bred(4);
    let w = arena(foe, Class::Champion, (deep.0, deep.1 + 8), 1);
    let t = w.terrain();
    let (x, z) = (Fx::from_int(deep.0), Fx::from_int(deep.1));
    let surface = f(t
        .water_surface_at(sim::atlas::lower_land(x, z))
        .expect("water"));
    let b = balls(&w, foe);
    let high = b.iter().map(|(c, r)| f(c.y) + r).fold(f32::MIN, f32::max);
    println!(
        "float {:.2} cast height {:.2} depth at (0,420) {:.1}; target kind 4: biggest ball {:.2} m under the surface (radius {:.2}), highest point {:.2} m over it",
        f(sim::tuning::water_float()),
        f(sim::tuning::cast_height()),
        f(t.water_depth_at(sim::atlas::lower_land(x, z))
            .expect("water")),
        surface - f(b[0].0.y),
        b[0].1,
        high - surface,
    );
    println!(
        "target | class | move | declared reach | pace | furthest hit | dmg 5 | 10 | 15 | at furthest"
    );
    for (target, sunk) in [("swimming", 0.0), ("2 m under", 2.0)] {
        for &(class, kind) in SHOTS {
            // "air": neither slower nor softer. The others as shipped but
            // for the pace.
            for (label, p) in [("air", 1.0), ("0.85", 0.85), ("0.75", 0.75)] {
                oven::reset_to_baked();
                if label == "air" {
                    oven::set_scalar(Scalar::WaterShotLeast, Fx::ONE.raw());
                    oven::set_scalar(Scalar::WaterFireShare, Fx::ONE.raw());
                }
                pace(p);
                let (far, at, last) = measure(class, kind, deep, foe, sunk);
                println!(
                    "{target} | {} | {} | {:.1} | {label} | {far:.2} | {} | {} | {} | {last}",
                    class.name(),
                    sim::moves::get(class, kind).name,
                    reach_of(class, kind),
                    at[0],
                    at[1],
                    at[2],
                );
            }
        }
    }
    // The two lines that hurt no body: how long they are drawn when thrown at
    // a point their own reach off and 2 m under.
    println!("crescent reach {:.1}", f(sim::tuning::crescent_reach()));
    for kind in [sim::state::SLOT_POKE, sim::state::SLOT_HEAVY] {
        let m = sim::moves::get(Class::Elementalist, kind);
        for sunk in [0.0, 2.0] {
            for p in [1.0, 0.85, 0.75] {
                pace(p);
                let mut w = arena(foe, Class::Elementalist, (deep.0, deep.1 + 40), 1);
                place(&mut w, deep.0 as f32, deep.1 as f32, true);
                let mine = w.players[0].pos;
                let at = V3::new(mine.x, fx(surface - sunk), mine.z.add(m.reach));
                let aim = aim_at(&w, at);
                w.press(0, kind, aim);
                for _ in 0..120 {
                    place(&mut w, deep.0 as f32, deep.1 as f32, true);
                    w.advance([aim, Input::default()]);
                    if let Some(h) = sim::state::hitbox(&w.players[0]) {
                        let span = h.to.sub(h.from);
                        println!(
                            "line | {} | {sunk:.0} m under | {p:.2} | {:.2}",
                            m.name,
                            f(span.len())
                        );
                        break;
                    }
                }
            }
        }
    }
    oven::reset_to_baked();
}

#[derive(Default)]
struct Cell {
    fights: u32,
    won: u32,
    lost: u32,
    taken: f64,
    dealt: f64,
    throws: u32,
    /// Throws that hurt at this pace.
    hit: u32,
    /// Throws whose twin, at full pace, hurt.
    air: u32,
    /// Of those: missed here with the water shot too short, and the metres.
    short: Vec<f32>,
    /// Of those: missed here though long enough (slower).
    late: u32,
    /// Missed by the twin and hurt here.
    gained: u32,
    swimming: u64,
    frames: u64,
    /// Of the throws the twin hurt with: those whose path to the body was
    /// mostly under the surface, and how far off the body was, summed.
    under: u32,
    off: f32,
}

impl Cell {
    fn line(&self) -> String {
        let mut s = self.short.clone();
        s.sort_by(f32::total_cmp);
        format!(
            "fights {} won {} lost {} taken {:.1} dealt {:.1} throws {} hit {} airhit {} short {} late {} gained {} median {:.1} worst {:.1} swim {:.0} under {} off {:.1} metres {}",
            self.fights,
            self.won,
            self.lost,
            100.0 * self.taken / self.fights.max(1) as f64,
            100.0 * self.dealt / self.fights.max(1) as f64,
            self.throws,
            self.hit,
            self.air,
            s.len(),
            self.late,
            self.gained,
            s.get(s.len() / 2).copied().unwrap_or(0.0),
            s.last().copied().unwrap_or(0.0),
            100.0 * self.swimming as f64 / self.frames.max(1) as f64,
            self.under,
            self.off / self.air.max(1) as f32,
            s.iter()
                .map(|x| format!("{x:.2}"))
                .collect::<Vec<_>>()
                .join(","),
        )
    }
}

/// Damage a throw did, watched over its frames.
struct Throw {
    until: u32,
    here: i32,
    /// The snapshot it was thrown from, and what the hands did after.
    from: Option<World>,
    aim: Input,
    inputs: Vec<Input>,
    there: i32,
    /// Where it left and which way, and, at the twin's first hurt, how far
    /// off the body was along that.
    line: Option<(V3, V3)>,
    needed: Option<f32>,
}

#[allow(clippy::too_many_arguments)]
fn fight(
    foe: Foe,
    class: Class,
    kind: u8,
    wet: bool,
    here: f32,
    home: (i32, i32),
    far: f32,
    seed: u32,
    cell: &mut Cell,
) {
    pace(here);
    let mut w = arena(foe, class, home, seed);
    // Where she starts: in the band, on the first bearing that suits.
    let start = far * (0.75 + 0.05 * (seed % 5) as f32);
    let turn = seed as f32 * 0.7;
    let at = (0..48)
        .map(|i| {
            let a = turn + i as f32 * std::f32::consts::TAU / 48.0;
            (
                home.0 as f32 + start * a.sin(),
                home.1 as f32 - start * a.cos(),
            )
        })
        .find(|(x, z)| suits(&w, *x, *z, wet));
    let Some((x, z)) = at else {
        return;
    };
    place(&mut w, x, z, wet);
    let began = (health(&w, foe).unwrap_or(1).max(1), w.players[0].health);
    let mut last = began.0;
    let mut out: Option<Throw> = None;
    let close = |mut t: Throw, cell: &mut Cell, w: &World| {
        // The same throw at full pace, replayed with the same hands.
        let wet_twin = t.from.take();
        if let Some(mut twin) = wet_twin {
            pace(1.0);
            twin.press(0, kind, t.aim);
            for &input in &t.inputs {
                let was = health(&twin, foe).unwrap_or(0);
                let body = balls(&twin, foe);
                twin.advance([input, Input::default()]);
                let lost = (was - health(&twin, foe).unwrap_or(was)).max(0);
                if lost > 0 && t.needed.is_none() {
                    t.needed = t.line.map(|(from, dir)| entry(&body, from, dir));
                }
                t.there += lost;
            }
            pace(here);
            t.from = Some(twin);
        }
        cell.throws += 1;
        cell.hit += u32::from(t.here > 0);
        if t.from.is_some() {
            cell.air += u32::from(t.there > 0);
            cell.gained += u32::from(t.there == 0 && t.here > 0);
            if t.there > 0
                && let Some(((from, dir), need)) = t.line.zip(t.needed)
            {
                let far = from.add(dir.scale(fx(need)));
                let wet = f(water::under(&w.terrain(), from, far));
                cell.under += u32::from(wet > need * 0.5);
                cell.off += need;
            }
            if t.there > 0 && t.here == 0 {
                let short = t.line.zip(t.needed).map(|((from, dir), need)| {
                    let reach = fx(reach_of(class, kind));
                    let got = f(water::run(&w.terrain(), from, dir, reach).dist);
                    need - got
                });
                match short {
                    Some(s) if s > 0.0 => cell.short.push(s),
                    _ => cell.late += 1,
                }
            }
        }
    };
    let from = w.frame;
    // Two minutes.
    while w.frame - from < 7_200 && matches!(w.phase, Phase::Fighting) {
        let me = w.players[0];
        let body = balls(&w, foe);
        let Some(&(centre, _)) = body.first() else {
            break;
        };
        // How far off its near side is, from her hand.
        let hand = V3::new(me.pos.x, me.pos.y.add(sim::tuning::cast_height()), me.pos.z);
        let d = entry(&body, hand, centre.sub(hand).normalized());
        let aim = aim_at(&w, centre);
        // Hold the band: back off inside it, close in outside it, never off
        // the ground the fight is meant to be on.
        let away = (f(me.pos.x) - f(centre.x)).atan2(f(me.pos.z) - f(centre.z));
        let want = if d < far * 0.65 {
            Some((away, [0.0, 0.8, -0.8, 1.5, -1.5, 2.2, -2.2]))
        } else if d > far * 0.95 {
            Some((
                away + std::f32::consts::PI,
                [0.0, 0.8, -0.8, 1.5, -1.5, 2.2, -2.2],
            ))
        } else {
            None
        };
        let mut walk = 0;
        if let Some((a, turns)) = want
            && let Some(a) = turns.iter().map(|t| a + t).find(|a| {
                suits(
                    &w,
                    f(me.pos.x) + 3.0 * a.sin(),
                    f(me.pos.z) + 3.0 * a.cos(),
                    wet,
                )
            })
        {
            let dir = V3::new(fx(a.sin()), Fx::ZERO, fx(a.cos()));
            let look = atan2_turns(centre.z.sub(me.pos.z), centre.x.sub(me.pos.x));
            walk = steer(look, dir);
        }
        let mut input = aim;
        input.bits = walk as _;
        let in_band = d >= far * 0.6 && d <= far;
        let swimming = water::afloat(&me, &w.terrain());
        if out.is_none() && in_band && me.action.actionable() && swimming == wet {
            let from = (wet && here < 1.0).then(|| w.clone());
            w.press(0, kind, aim);
            let p = w.players[0];
            let dir = p.aim_path.to.sub(p.aim_path.from);
            let line = (dir != V3::ZERO).then(|| (p.aim_path.from, dir.normalized()));
            out = Some(Throw {
                until: w.frame + WATCH,
                here: 0,
                from,
                aim,
                inputs: Vec::new(),
                there: 0,
                line,
                needed: None,
            });
        }
        if let Some(t) = out.as_mut() {
            t.inputs.push(input);
        }
        let was = health(&w, foe).unwrap_or(last);
        w.advance([input, Input::default()]);
        if let Some(h) = health(&w, foe) {
            last = h;
        }
        cell.frames += 1;
        cell.swimming += u64::from(water::afloat(&w.players[0], &w.terrain()));
        if let Some(t) = out.as_mut() {
            t.here += (was - last).max(0);
        }
        if out.as_ref().is_some_and(|t| w.frame >= t.until) {
            close(out.take().unwrap(), cell, &w);
        }
        if w.players[0].health <= 0 || last <= 0 {
            break;
        }
    }
    if let Some(t) = out.take() {
        // A throw the fight ended on: counted if it had already told.
        // A replay only runs as long as the throw did.
        if t.here > 0 {
            close(t, cell, &w);
        }
    }
    let me = w.players[0];
    cell.fights += 1;
    cell.lost += u32::from(me.health <= 0);
    cell.won += u32::from(me.health > 0 && last <= 0);
    cell.taken += f64::from(began.1 - me.health.max(0)) / f64::from(began.1.max(1));
    cell.dealt += f64::from(began.0 - last.max(0)) / f64::from(began.0);
}

/// The reach a player learns on land: what the move's table says, and for
/// the Crescent, whose move is a swing, what it throws.
fn reach_of(class: Class, kind: u8) -> f32 {
    if (class, kind) == (Class::Champion, champion::CRESCENT) {
        f(sim::tuning::crescent_reach())
    } else {
        f(sim::moves::get(class, kind).reach)
    }
}

pub fn run(what: &str) {
    let deep = (0, 420);
    reach_kept();
    if what == "reach" {
        reach_table(deep);
        return;
    }
    let how = super::arg("--pace").unwrap_or_else(|| "0.75".into());
    let (wet, here) = match how.as_str() {
        "dry" => (false, 1.0),
        n => (true, n.parse().expect("--pace dry|1|0.85|0.75")),
    };
    let seeds: u32 = super::arg("--seeds")
        .and_then(|n| n.parse().ok())
        .unwrap_or(20);
    let home = if wet {
        deep
    } else {
        spot(0.0, 0.0, 10, (0, 260)).expect("dry ground")
    };
    for &(class, kind) in SHOTS {
        // These hurt no body by themselves: nothing to count.
        if class == Class::Elementalist
            && ![elementalist::AIR_BOLT, elementalist::GALE].contains(&kind)
        {
            continue;
        }
        let name = sim::moves::get(class, kind).name;
        if super::arg("--only").is_some_and(|n| n != name) {
            continue;
        }
        let far = reach_of(class, kind);
        for foe in [Foe::Bred(4), Foe::Bred(5), Foe::Bred(20), Foe::Maw] {
            let mut cell = Cell::default();
            for seed in 0..seeds {
                fight(foe, class, kind, wet, here, home, far, seed, &mut cell);
            }
            let foe = match foe {
                Foe::Bred(k) => format!("kind{k}"),
                Foe::Maw => "maw".into(),
            };
            println!(
                "CELL|{how}|{}|{name}|{foe}|{far:.2}|{}",
                class.name(),
                cell.line()
            );
        }
    }
    oven::reset_to_baked();
}
