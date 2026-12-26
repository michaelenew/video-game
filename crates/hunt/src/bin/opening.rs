//! **What the Underfall's bred creatures do to a Novice at the opening**
//! (`docs/world/creatures/opening.md`). A measurement, not a test: nothing
//! here is asserted, and nothing is run by `cargo test`.
//!
//!     cargo run --release -p hunt --bin opening -- map
//!     cargo run --release -p hunt --bin opening -- density
//!     cargo run --release -p hunt --bin opening -- stand [--secs 60] [--at -37,88] [--no-maw]
//!     cargo run --release -p hunt --bin opening -- walk  [--secs 240] [--wait 0] [--via-wreck] [--no-maw]
//!
//!     cargo run --release -p hunt --bin opening -- ground [--off 28]
//!     cargo run --release -p hunt --bin opening -- way [--secs 20] [--west | --other] [--clear 0,10,20,30,45]
//!
//! `way` goes along the main way (`--west`: the west way; `--other`: the other way, down the east bank) from the foot of the
//! terraces to the fall and has a Novice stop every ten metres and do nothing:
//! who hurts them there, how much, and how far that creature's home is from
//! the way. Then the same with every **huge creature that fights at home**
//! (`ecology_place::keeps_off_the_ways`) whose home is within N metres of the
//! way left out, for each N of `--clear`: what a den rule of that size would
//! do. The rule stands at thirty since 2026-12-23, so up to there every line
//! is the same. No Brackenmaw. `map` prints every Underfall kind: where it sleeps, how far that is from
//! the wreck and from the main way, what it is, what its mind says and how it
//! hits. `density` prints how many homes are within wake distance of points
//! over the basin. `stand` puts a Novice (bare hands, no armour) at a point
//! and has it do nothing for a minute. Both take `--no-maw` (no Brackenmaw),
//! `--no-relicts` (the kinds the ecology run let die out are marked slain, so
//! they never wake), `--near M` and `--far M` (the pool's wake and rest
//! distances). `walk` has it walk the main way from
//! the wake spot to the fall's foot, holding forward and jumping now and
//! then (as `tests/underfall_land.rs` does), never swinging and never
//! dodging: the worst a walker who only runs can meet. Both report, per
//! creature, when it woke, how near it came, which moves it began, which
//! landed, and the damage it dealt (a blow is credited to a creature when its
//! `struck` bit for the Novice comes on; a drop in health with no such blow
//! is credited to the Brackenmaw if it is within 14 m, else to "other").

use sim::arena::ArenaId;
use sim::breed::bred::TABLE;
use sim::breed::ecology_place::keeps_off_the_ways;
use sim::breed::world::{self, KINDS, LIVE};
use sim::fixed::Fx;
use sim::replay::Start;
use sim::state::MAX_PLAYERS;
use sim::underfall::{layout, stops};
use sim::{Class, Input, V3, World};

/// The caravan's wagon, map metres (`wreck the caravan's wagon ... @-37.0,88.0`).
const WRECK: (f32, f32) = (-37.0, 88.0);

fn arg(flag: &str) -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == flag {
            return args.next();
        }
    }
    None
}

fn flag(f: &str) -> bool {
    std::env::args().any(|a| a == f)
}

fn metres(v: Fx) -> f32 {
    v.raw() as f32 / 65536.0
}

fn gap((ax, az): (f32, f32), (bx, bz): (f32, f32)) -> f32 {
    ((ax - bx).powi(2) + (az - bz).powi(2)).sqrt()
}

/// The distance from a map point (metres) to the main way, which is in map
/// centimetres.
fn from_way(line: &[(i32, i32)], p: (f32, f32)) -> f32 {
    let mut best = f32::MAX;
    for s in line.windows(2) {
        let (ax, az) = (s[0].0 as f32 / 100.0, s[0].1 as f32 / 100.0);
        let (bx, bz) = (s[1].0 as f32 / 100.0, s[1].1 as f32 / 100.0);
        let (dx, dz) = (bx - ax, bz - az);
        let len2 = (dx * dx + dz * dz).max(1e-6);
        let t = (((p.0 - ax) * dx + (p.1 - az) * dz) / len2).clamp(0.0, 1.0);
        best = best.min(gap(p, (ax + dx * t, az + dz * t)));
    }
    best
}

fn start() -> World {
    Start {
        classes: [Class::Champion; MAX_PLAYERS],
        hunt: None,
        arena: Some(ArenaId::UNDERFALL),
        temper: 0,
        seats: 1,
        draft: false,
        dev: false,
        scene: None,
    }
    .tidied()
    .world()
}

/// One kind's facts, as the pool reads them.
struct Facts {
    row: usize,
    name: String,
    home: (i32, i32),
    lives: bool,
    count: u32,
    length: f32,
    height: f32,
    health: i32,
    hunts: bool,
    ambush: bool,
    scavenger: bool,
    shy: bool,
    fear: String,
    den: f32,
    leash_m: f32,
    swarm: u8,
    eyes: String,
    reach: f32,
    damage: i32,
    startup: i32,
}

fn facts(k: usize) -> Facts {
    let g = world::genome_of(k);
    let (length, height) = world::size_of(k);
    let (moves, n) = world::moves_of(k);
    let mut reach = 0f32;
    let mut damage = 0;
    let mut startup = 0;
    for m in moves.iter().take(n).flatten() {
        if metres(m.reach) > reach {
            reach = metres(m.reach);
        }
        if m.damage > damage {
            damage = m.damage;
        }
        if startup == 0 || m.startup < startup {
            startup = m.startup;
        }
    }
    let c = &TABLE[k].cell;
    let p = &sim::breed::ecology_baked::PLACED[k];
    let den = metres(g.mind.den);
    Facts {
        row: k,
        name: format!("{:?}/{:?}/{:?}", c.band, c.feeding, c.mode).to_lowercase(),
        home: sim::breed::homes::home(k),
        lives: p.lives,
        count: p.count,
        length: metres(length),
        height: metres(height),
        health: world::health_of(k),
        hunts: g.mind.hunts(),
        ambush: g.mind.ambush,
        scavenger: g.mind.scavenger,
        shy: g.mind.shy,
        fear: format!("{:?}", g.mind.fear).to_lowercase(),
        den,
        leash_m: den * metres(length),
        swarm: g.mind.swarm.count,
        eyes: format!("{:?}", g.mind.senses.eyes).to_lowercase(),
        reach,
        damage,
        startup,
    }
}

fn tuning_line() {
    let t = sim::tuning::bred_pursuit();
    println!(
        "wake within {:.0} m (bred_near), rest beyond {:.0} m (bred_far); a chase: leash {:.0} m from home, stamina {} f, memory {} f, cooldown {} f, ceiling {} f; four awake at most",
        metres(sim::tuning::bred_near()),
        metres(sim::tuning::bred_far()),
        metres(t.leash),
        t.stamina,
        t.memory,
        t.cooldown,
        t.ceiling
    );
}

fn map() {
    let line = stops::ways();
    tuning_line();
    println!(
        "wreck {:?}; the main way's first {} points run from the wake spot (-21,24) down the terraces to the foot; the apron is at ({}, {})",
        WRECK,
        line.len(),
        layout::APRON.x / 100,
        layout::APRON.z / 100
    );
    println!(
        "row  cell                         lives   count  home         d.wreck d.way  len  ht   hp    kind (mind)                                   eyes   leash  reach dmg start"
    );
    let mut rows: Vec<Facts> = (0..KINDS).map(facts).collect();
    rows.sort_by(|a, b| {
        gap((a.home.0 as f32, a.home.1 as f32), WRECK)
            .partial_cmp(&gap((b.home.0 as f32, b.home.1 as f32), WRECK))
            .unwrap()
    });
    for f in &rows {
        let h = (f.home.0 as f32, f.home.1 as f32);
        let mut mind = String::new();
        if f.hunts {
            mind += "hunter ";
        }
        if f.ambush {
            mind += "ambush ";
        }
        if f.scavenger {
            mind += "scavenger ";
        }
        if f.fear != "fight" {
            mind += &format!("prey({}) ", f.fear);
        }
        if f.shy {
            mind += "shy ";
        }
        if f.den > 0.0 {
            mind += "den ";
        }
        if f.swarm > 0 {
            mind += &format!("swarm{} ", f.swarm);
        }
        println!(
            "U{:02} {:28} {:5} {:7}  ({:4},{:4})  {:6.0} {:6.0} {:4.1} {:4.1} {:5}  {:45} {:6} {:6} {:5.1} {:3} {:5}",
            f.row,
            f.name,
            f.lives,
            f.count,
            f.home.0,
            f.home.1,
            gap(h, WRECK),
            from_way(&line, h),
            f.length,
            f.height,
            f.health,
            mind,
            f.eyes,
            if f.den > 0.0 {
                format!("{:.0} m", f.leash_m)
            } else {
                "-".into()
            },
            f.reach,
            f.damage,
            f.startup
        );
    }
    let near: Vec<&Facts> = rows
        .iter()
        .filter(|f| gap((f.home.0 as f32, f.home.1 as f32), WRECK) <= 45.0)
        .collect();
    println!(
        "\nhomes within the wake distance (45 m) of the wreck: {}  [{}]",
        near.len(),
        near.iter()
            .map(|f| format!("U{:02}", f.row))
            .collect::<Vec<_>>()
            .join(" ")
    );
    for r in [60.0, 90.0, 120.0] {
        let n = rows
            .iter()
            .filter(|f| gap((f.home.0 as f32, f.home.1 as f32), WRECK) <= r)
            .count();
        let hunters = rows
            .iter()
            .filter(|f| gap((f.home.0 as f32, f.home.1 as f32), WRECK) <= r && f.hunts && !f.ambush)
            .count();
        let alive = rows
            .iter()
            .filter(|f| gap((f.home.0 as f32, f.home.1 as f32), WRECK) <= r && f.lives)
            .count();
        println!(
            "within {r:.0} m of the wreck: {n} homes ({alive} of kinds the ecology kept, {} died out and still wake), {hunters} are open hunters (hunts, no ambush)",
            n - alive
        );
    }
}

fn density() {
    println!(
        "homes within 45 m (and how many of those are open hunters / ambushers) of a point, map metres"
    );
    let facts: Vec<Facts> = (0..KINDS).map(facts).collect();
    print!("  z\\x ");
    for x in (-120..=80).step_by(20) {
        print!("{x:>9}");
    }
    println!();
    for z in (70..=190).step_by(15) {
        print!("{z:>5} ");
        for x in (-120..=80).step_by(20) {
            let p = (x as f32, z as f32);
            let near: Vec<&Facts> = facts
                .iter()
                .filter(|f| gap((f.home.0 as f32, f.home.1 as f32), p) <= 45.0)
                .collect();
            let hunt = near.iter().filter(|f| f.hunts && !f.ambush).count();
            let amb = near.iter().filter(|f| f.ambush && f.hunts).count();
            print!("{:>9}", format!("{}/{}h/{}a", near.len(), hunt, amb));
        }
        println!();
    }
}

#[derive(Default, Clone)]
struct Seen {
    woke: Option<u32>,
    nearest: f32,
    moves_begun: u32,
    landed: u32,
    damage: i32,
    first_blow: Option<u32>,
    gave_chase: bool,
    last_act3: bool,
}

struct Run {
    w: World,
    o: V3,
    seen: Vec<Seen>,
    other: i32,
    maw: i32,
    from_bred: i32,
    died: Option<u32>,
    frames: u32,
    inside60: u32,
    path: Vec<(u32, (f32, f32), i32)>,
}

impl Run {
    fn new(no_maw: bool) -> Run {
        // What-ifs on the pool's own knobs, set before the world is made.
        if let Some(m) = arg("--teach-from").and_then(|v| v.parse::<i32>().ok()) {
            sim::oven::set_scalar(sim::oven::Scalar::TeachFrom, m * 65536);
        }
        if let Some(m) = arg("--near").and_then(|v| v.parse::<i32>().ok()) {
            sim::oven::set_scalar(sim::oven::Scalar::BredNear, m * 65536);
        }
        if let Some(m) = arg("--far").and_then(|v| v.parse::<i32>().ok()) {
            sim::oven::set_scalar(sim::oven::Scalar::BredFar, m * 65536);
        }
        let mut w = start();
        // `--no-relicts`: the kinds the ecology run let die out (their rows stay
        // in the table and still wake) are marked slain, which is exactly what
        // a pool that skipped them would do.
        if flag("--no-relicts") {
            for k in 0..KINDS {
                if !sim::breed::ecology_baked::PLACED[k].lives {
                    w.bred.slain |= 1u64 << k;
                }
            }
        }
        if no_maw {
            for m in w.monsters.iter_mut() {
                *m = None;
            }
        }
        // The first frame wakes the Novice, as `play`'s does.
        let mut first = Input::new(0);
        first.travel = sim::input::Travel::NOVICE;
        w.advance([first, Input::new(0)]);
        let o = w.map_origin();
        Run {
            w,
            o,
            seen: vec![
                Seen {
                    nearest: f32::MAX,
                    ..Seen::default()
                };
                KINDS
            ],
            other: 0,
            maw: 0,
            from_bred: 0,
            died: None,
            frames: 0,
            inside60: 0,
            path: Vec::new(),
        }
    }

    fn here(&self) -> (f32, f32) {
        let p = self.w.players[0].pos;
        (metres(p.x.add(self.o.x)), metres(p.z.add(self.o.z)))
    }

    fn step(&mut self, input: Input) {
        let before: Vec<(u8, u8)> = self
            .w
            .bred
            .live
            .iter()
            .map(|l| (l.kind, l.struck))
            .collect();
        let hp = self.w.players[0].health;
        self.w.advance([input, Input::new(0)]);
        self.frames += 1;
        let hp_after = self.w.players[0].health;
        let me = self.here();
        if gap(me, WRECK) <= 60.0 {
            self.inside60 += 1;
        }
        // Who landed.
        let mut credited = Vec::new();
        for (s, l) in self.w.bred.live.iter().enumerate() {
            if !l.here() {
                continue;
            }
            let k = l.kind as usize;
            if k >= KINDS {
                continue;
            }
            let at = (
                metres(l.pos().x.add(self.o.x)),
                metres(l.pos().z.add(self.o.z)),
            );
            let d = gap(at, me);
            let sn = &mut self.seen[k];
            if sn.woke.is_none() {
                sn.woke = Some(self.frames);
            }
            sn.nearest = sn.nearest.min(d);
            let was = before[s];
            let act3 = l.act == 3;
            if act3 && !sn.last_act3 && l.alive() {
                sn.moves_begun += 1;
                if d < 20.0 {
                    sn.gave_chase = true;
                }
            }
            sn.last_act3 = act3;
            let new_hit = was.0 == l.kind && was.1 & 1 == 0 && l.struck & 1 != 0;
            if new_hit {
                sn.landed += 1;
                if sn.first_blow.is_none() {
                    sn.first_blow = Some(self.frames);
                }
                credited.push(k);
            }
        }
        let lost = hp - hp_after;
        if lost > 0 {
            if credited.is_empty() {
                let maw_near = self.w.monsters.iter().flatten().any(|m| {
                    let at = (metres(m.pos.x.add(self.o.x)), metres(m.pos.z.add(self.o.z)));
                    gap(at, me) <= 14.0
                });
                if maw_near {
                    self.maw += lost;
                } else {
                    self.other += lost;
                }
            } else {
                let share = lost / credited.len() as i32;
                for k in credited {
                    self.seen[k].damage += share;
                    self.from_bred += share;
                }
            }
        }
        // A death stands the Novice back on the wake spot, whole: health jumps up.
        if (hp_after <= 0 || hp_after > hp + 100) && self.died.is_none() {
            self.died = Some(self.frames);
        }
        if self.frames % 300 == 0 {
            self.path.push((self.frames, me, hp_after));
        }
    }

    fn report(&self, title: &str) {
        let hp = self.w.players[0].health;
        println!("\n== {title}");
        println!(
            "{} frames ({:.0} s); health {} of 1000{}; from bred creatures {}, from the Brackenmaw {}, other (fall, herd, ...) {}; within 60 m of the wreck {:.0} s",
            self.frames,
            self.frames as f32 / 60.0,
            hp,
            match self.died {
                Some(f) => format!(" (DIED at frame {f}, {:.0} s)", f as f32 / 60.0),
                None => String::new(),
            },
            self.from_bred,
            self.maw,
            self.other,
            self.inside60 as f32 / 60.0
        );
        println!("every 5 s: frame (x,z) hp   {:?}", self.path);
        println!("row  woke(s)  nearest  moves begun  landed  damage   first blow(s)  lives  home");
        let mut woke = 0;
        let mut engaged = 0;
        let mut hit = 0;
        for (k, s) in self.seen.iter().enumerate() {
            if let Some(f) = s.woke {
                woke += 1;
                if s.gave_chase {
                    engaged += 1;
                }
                if s.landed > 0 {
                    hit += 1;
                }
                println!(
                    "U{:02} {:8.1} {:8.1} {:11} {:7} {:7} {:>13} {:6} {:?}",
                    k,
                    f as f32 / 60.0,
                    s.nearest,
                    s.moves_begun,
                    s.landed,
                    s.damage,
                    s.first_blow
                        .map(|f| format!("{:.1}", f as f32 / 60.0))
                        .unwrap_or_else(|| "-".into()),
                    sim::breed::ecology_baked::PLACED[k].lives,
                    sim::breed::homes::home(k),
                );
            }
        }
        println!(
            "kinds that woke {woke}; began a move with the Novice within 20 m: {engaged}; landed a blow: {hit} (the pool holds {LIVE} at once)"
        );
        // **What a walker had to look at**: the kinds that came within sight
        // range of the Novice (SIGHT m, flat; walls are not asked), split by
        // whether the ecology says they live, and the bodies they are (a swarm
        // is its count): the coordinator's "do not leave the place empty".
        const SIGHT: f32 = 40.0;
        let (mut kinds, mut bodies, mut relict_kinds, mut relict_bodies) = (0, 0, 0, 0);
        for (k, s) in self.seen.iter().enumerate() {
            if s.woke.is_none() || s.nearest > SIGHT {
                continue;
            }
            let n = TABLE[k].genome.mind.swarm.count.max(1) as u32;
            if sim::breed::ecology_baked::PLACED[k].lives {
                kinds += 1;
                bodies += n;
            } else {
                relict_kinds += 1;
                relict_bodies += n;
            }
        }
        println!(
            "within {SIGHT} m of the Novice: {kinds} living kinds ({bodies} bodies), {relict_kinds} relict kinds ({relict_bodies} bodies)"
        );
    }
}

fn stand() {
    let secs: u32 = arg("--secs").and_then(|s| s.parse().ok()).unwrap_or(60);
    let (x, z) = arg("--at")
        .and_then(|s| {
            let mut it = s.split(',');
            Some((
                it.next()?.parse::<i32>().ok()?,
                it.next()?.parse::<i32>().ok()?,
            ))
        })
        .unwrap_or((-37, 88));
    let mut r = Run::new(flag("--no-maw"));
    let o = r.o;
    let ground =
        r.w.terrain()
            .ground_under(V3::new(Fx::from_int(x), Fx::from_int(100), Fx::from_int(z)).sub(o));
    {
        let p = &mut r.w.players[0];
        p.pos = V3::new(Fx::from_int(x).sub(o.x), ground, Fx::from_int(z).sub(o.z));
        p.vel = V3::ZERO;
        p.grounded = true;
    }
    for _ in 0..secs * 60 {
        r.step(Input::new(0));
        if r.died.is_some() {
            break;
        }
    }
    r.report(&format!(
        "a Novice stands still at ({x}, {z}) for {secs} s{}",
        if flag("--no-maw") {
            " (no Brackenmaw)"
        } else {
            ""
        }
    ));
}

fn walk() {
    let secs: u32 = arg("--secs").and_then(|s| s.parse().ok()).unwrap_or(240);
    let mut r = Run::new(flag("--no-maw"));
    let mut line = stops::ways();
    if flag("--via-wreck") {
        // The walkers' habit: down the terraces, west to the mail coat, then on.
        let at = line.iter().position(|&p| p == (0, 9000)).unwrap_or(6);
        line.insert(at + 1, (-2900, 9200));
    }
    // `--wait N`: stand N seconds on the lip first (the herd and the Brackenmaw
    // move on in the meantime, so the walk meets another moment of the place).
    let wait: u32 = arg("--wait").and_then(|s| s.parse().ok()).unwrap_or(0);
    for _ in 0..wait * 60 {
        r.step(Input::new(0));
    }
    let o = r.o;
    let mut leg = 1;
    let mut best = i64::MAX;
    let mut since = 0u32;
    let mut done = false;
    let mut stuck = None;
    let end = *line.last().unwrap();
    let mut f = 0u32;
    while f < secs * 60 && r.died.is_none() {
        let p = r.w.players[0].pos;
        let goal = line[leg];
        let want = V3::new(
            Fx::ratio(goal.0, 100).sub(o.x),
            Fx::ZERO,
            Fx::ratio(goal.1, 100).sub(o.z),
        );
        let (dx, dz) = (want.x.sub(p.x), want.z.sub(p.z));
        let d = (sim::math::wide_len(V3::new(dx, Fx::ZERO, dz)).raw() as i64) * 100 / 65536;
        if d < 150 {
            if leg + 1 == line.len() {
                done = true;
                break;
            }
            leg += 1;
            best = i64::MAX;
            since = f;
            continue;
        }
        if d < best - 20 {
            best = d;
            since = f;
        }
        if f - since > 600 {
            stuck = Some((goal, r.here()));
            break;
        }
        let aim = sim::math::atan2_turns(dz, dx).raw() as u16;
        let jump = if f % 90 == 89 { Input::SPACE } else { 0 };
        r.step(Input::looking_at(Input::W | jump, aim, 0));
        f += 1;
    }
    r.report(&format!(
        "a Novice walks the main way to ({}, {}){}",
        end.0 / 100,
        end.1 / 100,
        if flag("--no-maw") {
            " (no Brackenmaw)"
        } else {
            ""
        }
    ));
    println!(
        "reached the end: {done}; leg {leg} of {}; stuck: {stuck:?}; ended at {:?}",
        line.len() - 1,
        r.here()
    );
}

/// What stopping at a point costs: health lost, the frame of the death if it
/// came to that, and each kind's part.
fn stop_at(p: (f32, f32), secs: u32, out: u64) -> (i32, Option<u32>, Vec<(usize, i32)>) {
    let mut r = Run::new(true);
    r.w.bred.slain |= out;
    let o = r.o;
    let c = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let at = V3::new(c(p.0), Fx::from_int(60), c(p.1)).sub(o);
    let ground = r.w.terrain().ground_under(at);
    let me = &mut r.w.players[0];
    (me.pos, me.vel, me.grounded) = (V3::new(at.x, ground, at.z), V3::ZERO, true);
    me.fall_over = ground;
    for _ in 0..secs * 60 {
        r.step(Input::new(0));
        if r.died.is_some() {
            break;
        }
    }
    let mut by: Vec<(usize, i32)> = (0..KINDS)
        .map(|k| (k, r.seen[k].damage))
        .filter(|b| b.1 > 0)
        .collect();
    by.sort_by_key(|b| -b.1);
    (r.from_bred, r.died, by)
}

fn way() {
    let secs: u32 = arg("--secs").and_then(|s| s.parse().ok()).unwrap_or(20);
    let line: Vec<(i32, i32)> = if flag("--west") {
        layout::WEST_WAY.to_vec()
    } else if flag("--other") {
        layout::OTHER_WAY.to_vec()
    } else {
        // From the foot of the terraces: nothing is met on them.
        stops::ways().into_iter().filter(|p| p.1 >= 7500).collect()
    };
    let long = stops::length(&line);
    let points: Vec<(i32, (f32, f32))> = (0..=long / 1000)
        .map(|i| {
            let ((x, z), _) = stops::at_arc(&line, i * 1000);
            (i * 10, (x as f32 / 100.0, z as f32 / 100.0))
        })
        .collect();
    let kinds: Vec<Facts> = (0..KINDS).map(facts).collect();
    let far = |f: &Facts| from_way(&line, (f.home.0 as f32, f.home.1 as f32));
    // The placement's own question, so this and the rule cannot disagree.
    let huge = |f: &Facts| keeps_off_the_ways(world::genome_of(f.row));
    println!("stopping {secs} s, every 10 m of {} m", long / 100);
    println!(
        "  at m     x    z   lost  died at   by (kind, its share; its home's distance from the way)"
    );
    for (m, p) in &points {
        let (lost, died, by) = stop_at(*p, secs, 0);
        if lost == 0 {
            continue;
        }
        let by: Vec<String> = by
            .iter()
            .map(|(k, d)| format!("U{k:02} {d} ({:.0} m)", far(&kinds[*k])))
            .collect();
        println!(
            "  {m:4}  {:4.0} {:4.0}  {lost:5}  {:>7}   {}",
            p.0,
            p.1,
            died.map_or("-".into(), |f| format!("{:.0} s", f as f32 / 60.0)),
            by.join(", ")
        );
    }
    println!(
        "\nhomes within 60 m of the way, nearest first (H: huge and fights at home, what the den rule moves)"
    );
    let mut near: Vec<&Facts> = kinds.iter().filter(|f| far(f) <= 60.0).collect();
    near.sort_by(|a, b| far(a).total_cmp(&far(b)));
    for f in near {
        println!(
            "  {} U{:02} {:28} {:3.0} m  home {:?}  {:.1} m long, hits {} from {:.0} m{}{}",
            if huge(f) { "H" } else { " " },
            f.row,
            f.name,
            far(f),
            f.home,
            f.length,
            f.damage,
            f.reach,
            if f.hunts { ", hunts" } else { "" },
            if f.swarm > 0 {
                format!(", a swarm of {}", f.swarm)
            } else {
                String::new()
            }
        );
    }
    println!("\nwith nothing huge that fights at home within N m of the way:");
    println!("     N  left out                    stops hurt  stops killed  mean lost");
    let clear = arg("--clear").unwrap_or("0,10,20,30,45".into());
    for n in clear.split(',').filter_map(|v| v.parse::<f32>().ok()) {
        let gone: Vec<&Facts> = kinds.iter().filter(|f| huge(f) && far(f) < n).collect();
        let out = gone.iter().fold(0u64, |b, f| b | 1 << f.row);
        let (mut hurt, mut killed, mut lost) = (0, 0, 0i64);
        for (_, p) in &points {
            let (l, d, _) = stop_at(*p, secs, out);
            hurt += u32::from(l > 0);
            killed += u32::from(d.is_some());
            lost += i64::from(l);
        }
        let names: Vec<String> = gone.iter().map(|f| format!("U{:02}", f.row)).collect();
        println!(
            "  {n:4.0}  {:26}  {hurt:3} of {:3}  {killed:12}  {:9.0}",
            names.join(" "),
            points.len(),
            lost as f64 / points.len() as f64
        );
    }
}

/// The ground beside the main way a lair could lie on: `x,z:metres off it`,
/// `~` where it is wet, `t` where something stands close by.
fn ground() {
    let far = arg("--off").and_then(|s| s.parse().ok()).unwrap_or(28);
    let mut row = i32::MIN;
    for (s, off) in sim::breed::ecology_place::Ground::wayside(far) {
        if s.z != row {
            row = s.z;
            print!("\nz {row:>3} ");
        }
        let (wet, tight) = (["", "~"][s.wet as usize], ["", "t"][s.tight as usize]);
        print!(" {}:{off}{wet}{tight}", s.x);
    }
    println!();
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_default();
    match mode.as_str() {
        "map" => map(),
        "density" => density(),
        "stand" => stand(),
        "walk" => walk(),
        "way" => way(),
        "ground" => ground(),
        _ => {
            eprintln!("opening map | density | stand | walk | way | ground (see the file's header)")
        }
    }
}
