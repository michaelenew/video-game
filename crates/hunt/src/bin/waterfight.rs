//! **Fights in the Underfall's water, against the same fight on dry ground**
//! (`tuning::water_fight` and the two water speeds;
//! `docs/world/water-bodies/fighting-in-water.md`).
//!
//!     cargo run --release -p hunt --bin waterfight
//!     cargo run --release -p hunt --bin waterfight -- --seeds 5 --rows
//!     cargo run --release -p hunt --bin waterfight -- --range reach
//!     cargo run --release -p hunt --bin waterfight -- --keep --seeds 10
//!
//! The existing hunters play (`hunt::bred::BredPlan` against the bred kinds,
//! the Brackenmaw's card against it); the only thing done to their hands is
//! that while the fighter is swimming with the knob on, an attack button
//! becomes the next of her class's presses that do something in water. The
//! fight is started by putting the creature and the fighter on the ground
//! asked for. A `bred` line is the three kinds that swim (4, 5, 20), `walk`
//! the one that does not (3). It is a measuring instrument, not a player: see the document
//! for what it cannot say.

use hunt::bred::BredPlan;
use hunt::{steer, turns_to_aim};
use sim::arena::ArenaId;
use sim::breed::world::{self, MAX_BALLS};
use sim::class::MOVERS;
use sim::fixed::Fx;
use sim::math::atan2_turns;
use sim::oven::{self, Scalar};
use sim::species::SpeciesId;
use sim::state::{Action, Phase};
use sim::{Class, Input, V3, World, water};

/// `--range`: shots at range.
#[path = "../water_range.rs"]
mod water_range;

/// `--keep`: can a swimmer keep the Brackenmaw at a distance?
#[path = "../water_keep.rs"]
mod water_keep;

#[derive(Clone, Copy, PartialEq)]
enum Ground {
    Dry,
    Shallows,
    Deep,
}

#[derive(Clone, Copy, PartialEq)]
enum Foe {
    Bred(usize),
    Maw,
}

#[derive(Clone, Copy)]
struct Setting {
    name: &'static str,
    fight: bool,
    /// Shares of a walk, in hundredths.
    wade: i32,
    swim: i32,
}

const SETTINGS: [Setting; 4] = [
    Setting {
        name: "a today",
        fight: false,
        wade: 60,
        swim: 30,
    },
    Setting {
        name: "b on",
        fight: true,
        wade: 60,
        swim: 30,
    },
    Setting {
        name: "c on 0.75/0.55",
        fight: true,
        wade: 75,
        swim: 55,
    },
    Setting {
        name: "d on 0.85/0.70",
        fight: true,
        wade: 85,
        swim: 70,
    },
];

#[derive(Default, Clone, Copy)]
struct Tally {
    fights: u32,
    won: u32,
    lost: u32,
    /// Frames, whole fights.
    frames: u64,
    /// Health taken off the creature, as a share of what it began with.
    dealt: f64,
    /// Health taken off the fighter, as a share of its own.
    taken: f64,
    free: u64,
    out: u64,
    swimming: u64,
    wading: u64,
}

impl Tally {
    fn add(&mut self, o: &Tally) {
        self.fights += o.fights;
        self.won += o.won;
        self.lost += o.lost;
        self.frames += o.frames;
        self.dealt += o.dealt;
        self.taken += o.taken;
        self.free += o.free;
        self.out += o.out;
        self.swimming += o.swimming;
        self.wading += o.wading;
    }

    fn line(&self) -> String {
        let n = self.fights.max(1) as f64;
        let f = self.frames.max(1) as f64;
        // Creature health a minute of fight: what compares fights that did
        // not end.
        let rate = 100.0 * self.dealt / (f / 3600.0);
        let kill = if rate > 0.05 {
            format!("{:.0}s", 100.0 / rate * 60.0)
        } else {
            "never".to_string()
        };
        format!(
            "won {:2}/{:<2} lost {:2} | kill {kill:>6} | taken {:4.0}% a min {:4.0}% | free {:3.0}% | out of reach {:3.0}% | swim {:3.0}% wade {:3.0}%",
            self.won,
            self.fights,
            self.lost,
            100.0 * self.taken / n,
            100.0 * self.taken / (f / 3600.0),
            100.0 * self.free as f64 / f,
            100.0 * self.out as f64 / f,
            100.0 * self.swimming as f64 / f,
            100.0 * self.wading as f64 / f,
        )
    }
}

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn flat(a: V3, b: V3) -> f32 {
    let (dx, dz) = (f(b.x) - f(a.x), f(b.z) - f(a.z));
    (dx * dx + dz * dz).sqrt()
}

/// The middle of a disc of the Underfall whose water is all `lo..hi` deep, the
/// nearest to `near`.
fn spot(lo: f32, hi: f32, radius: i32, near: (i32, i32)) -> Option<(i32, i32)> {
    let w = World::hunt_in([Class::Champion; 2], [None, None], ArenaId::UNDERFALL);
    let t = w.terrain();
    let depth = |x: i32, z: i32| {
        t.water_depth_at(sim::atlas::lower_land(Fx::from_int(x), Fx::from_int(z)))
            .map_or(0.0, f)
    };
    let mut best: Option<(i32, (i32, i32))> = None;
    for z in (60..780).step_by(2) {
        for x in (-90..90).step_by(2) {
            let ok = (-radius..=radius).step_by(2).all(|dx| {
                (-radius..=radius).step_by(2).all(|dz| {
                    let d = depth(x + dx, z + dz);
                    d >= lo && d <= hi
                })
            });
            let far = (x - near.0).pow(2) + (z - near.1).pow(2);
            if ok && best.is_none_or(|(b, _)| far < b) {
                best = Some((far, (x, z)));
            }
        }
    }
    best.map(|b| b.1)
}

/// A point put on its ground, a swimmer's on the surface's line.
fn on_ground(w: &World, x: Fx, z: Fx) -> V3 {
    let t = w.terrain();
    let y = t.ground_under(V3::new(x, Fx::from_int(60), z));
    let at = V3::new(x, y, z);
    match water::wet(&t, at) {
        Some(wet) if wet.depth >= sim::tuning::water_swim_from() => {
            V3::new(x, water::swim_line(&wet), z)
        }
        _ => at,
    }
}

/// The presses of a class that do something while she swims: what a player
/// would reach for.
/// **The Brackenmaw at every depth**: the fight a fighter, dry, at the edge of
/// what a walker will step into and out in 2, 4 and 8 m; then the same fighter
/// holding her place there and pressing her round at it for thirty seconds,
/// the creature ten metres off (`--maw-depths`).
fn maw_depths(seeds: u32, fighters: &[(Class, bool)], dry: (i32, i32)) {
    let deep = |lo: f32, hi: f32| {
        [8, 6, 4, 2, 0]
            .into_iter()
            .find_map(|r| spot(lo, hi, r, (0, 420)))
            .expect("water that deep")
    };
    let grounds = [
        ("dry", dry),
        ("edge", deep(1.6, 2.2)),
        ("2 m", deep(1.7, 2.5)),
        ("4 m", deep(3.5, 4.5)),
        ("8 m", deep(7.0, 9.0)),
    ];
    println!("grounds {grounds:?}");
    for (gname, at) in grounds {
        let mut all = Tally::default();
        for &(class, novice) in fighters {
            let mut one = Tally::default();
            for seed in 0..seeds {
                one.add(&play(Foe::Maw, class, novice, at, seed));
            }
            all.add(&one);
            let who = if novice { "Novice" } else { class.name() };
            println!("fight {gname:4} {who:14} {}", one.line());
        }
        println!("fight {gname:4} {:14} {}", "all", all.line());
    }
    // The place she holds still at: the pool, and the edge of it.
    for (gname, at) in &grounds {
        for off in [3, 6] {
            for &(class, novice) in fighters {
                stand(class, novice, gname, *at, off);
            }
        }
    }
}

/// One fighter holding still at `at`, striking the Brackenmaw when it comes.
fn stand(class: Class, novice: bool, gname: &str, at: (i32, i32), off: i32) {
    let mut w = World::arrive(
        [class; 2],
        sim::valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    if novice {
        w.players[0].kit = sim::salvage::Carry::novice();
    }
    w.players[1].health = 0;
    let (sx, sz) = (Fx::from_int(at.0), Fx::from_int(at.1));
    let (mx, mz) = (sx, Fx::from_int(at.1 - 4 - off));
    let y = w.terrain().ground_under(V3::new(mx, Fx::from_int(60), mz));
    let m = w.monsters[0].as_mut().expect("the maw");
    m.pos = V3::new(mx, y, mz);
    let began = (m.health, w.players[0].health);
    let start = on_ground(&w, sx, sz);
    w.players[0].pos = start;
    w.players[0].grounded = false;
    let strikes = water_presses(class, novice);
    let (mut next, mut near, mut hunting, mut deepest) = (0, f32::MAX, 0u32, 0.0f32);
    let (mut last, mut turns, mut rising) = (None::<f32>, 0u32, false);
    for frame in 0..1800u32 {
        let me = w.players[0];
        let Some(m) = w.monsters[0] else { break };
        if m.health <= 0 || me.health <= 0 {
            break;
        }
        let to = m.world_of(0, V3::ZERO);
        let d = to.sub(me.pos);
        let wire = turns_to_aim(atan2_turns(d.z, d.x).sub(me.carry_yaw));
        let input = if frame % 24 == 0 {
            next += 1;
            let pitch = sim::aim::look_onto(me.pos, wire, me.aloft, me.clear, to);
            Input::looking_at(strikes[next % strikes.len()] as _, wire, pitch)
        } else {
            Input::aimed(0, wire)
        };
        w.advance([input, Input::default()]);
        let Some(m) = w.monsters[0] else { break };
        hunting += u32::from(sim::species::brackenmaw::hunting(&m));
        near = near.min(flat(m.pos, w.players[0].pos));
        deepest = deepest.max(w.terrain().water_depth_at(m.pos).map_or(0.0, f));
        let y = f(m.pos.y);
        if let Some(was) = last
            && (y - was).abs() > 0.001
        {
            turns += u32::from((y > was) != rising);
            rising = y > was;
        }
        last = Some(y);
    }
    let m = w.monsters[0].expect("the maw");
    let who = if novice { "Novice" } else { class.name() };
    let lost = began.1 - w.players[0].health.max(0);
    println!(
        "stand {gname:4} {off} m {who:14} maw lost {:4} of {}  she lost {lost:4} of {}  nearest {near:4.1} m  hunting {:3}%  deepest {deepest:.1} m  height turns {turns}{}",
        began.0 - m.health.max(0),
        began.0,
        began.1,
        hunting * 100 / 1800,
        if lost == 0 && m.health > 0 && began.0 > m.health {
            "  FREE HITS"
        } else {
            ""
        },
    );
}

fn water_presses(class: Class, novice: bool) -> &'static [u32] {
    const L: u32 = Input::LEFT as u32;
    const M: u32 = Input::MIDDLE as u32;
    const R: u32 = Input::RIGHT as u32;
    const Q: u32 = Input::SPECIAL as u32;
    const E: u32 = Input::MECHANIC as u32;
    if novice {
        return &[L];
    }
    match class {
        Class::Champion => &[L, L, M, L, R],
        // Left click there is Reave, and the Elementalist's the Air bolt.
        Class::ShadowReaver => &[L, M, L, R, E],
        Class::Elementalist => &[L, Q, L, R, E],
        Class::BloodMage => &[L, R, L, M],
        Class::DualMage => &[L, R],
        Class::Bulwark => &[L, Q],
        Class::Recruit => &[L],
    }
}

/// How far off she counts as in reach, metres, edge to edge.
fn reach(class: Class, novice: bool) -> f32 {
    if novice {
        return 2.0;
    }
    match class {
        Class::Champion | Class::Bulwark => 3.0,
        Class::Recruit => 2.0,
        Class::BloodMage => 5.0,
        Class::DualMage => 4.0,
        Class::ShadowReaver => 8.0,
        Class::Elementalist => 15.0,
    }
}

// One on the stack a fight: the size of the larger is nothing.
#[allow(clippy::large_enum_variant)]
enum Bot {
    Bred(BredPlan),
    Maw(MawBot),
}

/// **The Brackenmaw's fighter here**: walk at its nearest part, swing when in
/// reach, step aside as a move it has begun is about to land. Not the card's
/// hunter (`plans/brackenmaw.rs`), which is written for its own ground and
/// walks away from it on this one.
struct MawBot {
    cooldown: u16,
    /// The round of presses it goes through, the same on every ground.
    strikes: &'static [u32],
    next: usize,
}

impl MawBot {
    fn act(&mut self, w: &World, reach: f32) -> Input {
        self.cooldown = self.cooldown.saturating_sub(1);
        let me = w.players[0];
        let Some(m) = w.monsters[0] else {
            return Input::default();
        };
        let (mut aimed, mut near) = (m.pos, 10_000.0f32);
        for i in 0..m.sp().parts.len() {
            let c = m.world_of(i, V3::ZERO);
            let sh = m.sp().shape(i);
            let half = f(sh.max.x.sub(sh.min.x).min(sh.max.z.sub(sh.min.z))) / 2.0;
            let d = flat(c, me.pos) - half;
            if d < near {
                (aimed, near) = (c, d);
            }
        }
        let d = V3::new(aimed.x.sub(me.pos.x), Fx::ZERO, aimed.z.sub(me.pos.z));
        let aim = atan2_turns(d.z, d.x);
        let wire = turns_to_aim(aim.sub(me.carry_yaw));
        let coming = m.doing.attacking().map(|k| m.sp().attack(k));
        // 1 is a startup.
        if m.doing.tag() == 1
            && m.doing.frames_left() <= 3
            && coming.is_some_and(|a| a.damage > 0)
            && near < 4.0
            && me.action.actionable()
        {
            return Input::aimed(Input::D | Input::SHIFT, wire);
        }
        if near <= reach.min(12.0) && self.cooldown == 0 && me.action.actionable() {
            self.cooldown = 24;
            let pitch = sim::aim::look_onto(me.pos, wire, me.aloft, me.clear, aimed);
            self.next += 1;
            let strike = self.strikes[self.next % self.strikes.len()];
            return Input::looking_at(strike as _, wire, pitch);
        }
        let walk = if near > reach * 0.6 {
            steer(aim, d.normalized())
        } else {
            0
        };
        Input::aimed(walk, wire)
    }
}

fn play(foe: Foe, class: Class, novice: bool, at: (i32, i32), seed: u32) -> Tally {
    let (sx, sz) = (Fx::from_int(at.0), Fx::from_int(at.1));
    let classes = [class; 2];
    let (mut w, mut bot) = match foe {
        Foe::Bred(kind) => {
            let w = World::bred_hunt(classes, kind, 16);
            (w, Bot::Bred(BredPlan::new(0, kind, seed)))
        }
        Foe::Maw => {
            // The valley's own Underfall, with its water and its Brackenmaw.
            let mut w = World::arrive(
                classes,
                sim::valley::Journey::default(),
                ArenaId::UNDERFALL,
                None,
                1,
            );
            assert!(w.monsters[0].is_some_and(|m| m.species == SpeciesId::BRACKENMAW));
            for beast in w.monsters.iter_mut().flatten() {
                beast.brain.rng = seed | 1;
            }
            // The same round of presses on every ground, so dry and deep
            // differ in what the buttons do and not in which are pressed.
            let strikes = water_presses(class, novice);
            (
                w,
                Bot::Maw(MawBot {
                    cooldown: 0,
                    strikes,
                    next: 0,
                }),
            )
        }
    };
    if novice {
        w.players[0].kit = sim::salvage::Carry::novice();
    }
    w.players[1].health = 0;
    // Wake a bred one where it sleeps, then carry the fight to the ground.
    if let Foe::Bred(kind) = foe {
        for _ in 0..30 {
            w.advance([Input::default(), Input::default()]);
        }
        let s = w.bred.slot_of(kind).expect("woken");
        let p = on_ground(&w, sx, sz);
        let l = &mut w.bred.live[s];
        (l.x, l.y, l.z) = (p.x.raw(), p.y.raw(), p.z.raw());
    } else if let Some(m) = w.monsters[0].as_mut() {
        m.pos = V3::new(sx, m.pos.y, sz);
        let y = w.terrain().ground_under(V3::new(sx, Fx::from_int(60), sz));
        w.monsters[0].as_mut().unwrap().pos.y = y;
    }
    // Ten metres off, a little to the side for the seed.
    let start = on_ground(
        &w,
        sx.add(Fx::from_int((seed % 3) as i32 - 1)),
        sz.sub(Fx::from_int(10)),
    );
    let p = &mut w.players[0];
    p.pos = start;
    p.vel = V3::ZERO;
    p.facing = V3::new(Fx::ZERO, Fx::ZERO, Fx::ONE);
    p.grounded = false;
    let health = |w: &World| match foe {
        Foe::Bred(kind) => w.bred.slot_of(kind).map(|s| w.bred.live[s].health as i32),
        Foe::Maw => w.monsters[0].map(|m| m.health),
    };
    let began = (health(&w).unwrap_or(1).max(1), w.players[0].health);
    let mut last = began.0;
    let mine = water_presses(class, novice);
    let mut next = 0usize;
    let mut was_asking = false;
    let limit = if foe == Foe::Maw { 18_000 } else { 7_200 };
    let mut t = Tally {
        fights: 1,
        ..Tally::default()
    };
    let from = w.frame;
    let buttons = (Input::LEFT
        | Input::RIGHT
        | Input::MIDDLE
        | Input::SPECIAL
        | Input::MECHANIC
        | Input::KEY_F
        | Input::KEY_R
        | Input::SIDE_A
        | Input::SIDE_B) as u32;
    while w.frame - from < limit && matches!(w.phase, Phase::Fighting) {
        let mut input = match &mut bot {
            Bot::Bred(plan) => {
                plan.watch(&w);
                plan.act(&w)
            }
            Bot::Maw(m) => m.act(&w, reach(class, novice)),
        };
        // A swimmer's hands: what she can throw here, in place of what she
        // would have.
        let asking = input.bits as u32 & buttons != 0;
        if water::fighting(&w.players[0], &w.terrain()) && asking {
            if !was_asking {
                next += 1;
            }
            input.bits = (input.bits as u32 & !buttons | mine[next % mine.len()]) as _;
        }
        was_asking = asking;
        let before_me = w.players[0];
        let before_hp = health(&w);
        let before_maw = w.monsters[0];
        w.advance([input, Input::default()]);
        let me = w.players[0];
        if let Ok(path) = std::env::var("WF_TRACE") {
            use std::io::Write;
            let mut out = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap();
            let name = |a: &Action| {
                a.attack_kind()
                    .map_or("", |k| sim::moves::get(class, k).name)
            };
            let started = (matches!(me.action, Action::Startup { .. } | Action::Channel { .. })
                && name(&before_me.action) != name(&me.action))
            .then(|| name(&me.action));
            let m = w.monsters[0];
            writeln!(
                out,
                "{} start={} act={} hurt={} marks={} hp={} me=({:.1},{:.2},{:.1}) gr={} stalls={} dodged={} maw=({:.1},{:.2},{:.1}) mawdoing={} mawhurt={}",
                w.frame - from,
                started.unwrap_or(""),
                name(&me.action),
                before_hp.unwrap_or(0) - health(&w).unwrap_or(0),
                me.marks,
                me.health,
                f(me.pos.x),
                f(me.pos.y),
                f(me.pos.z),
                me.grounded as u8,
                me.air_stalls,
                me.air_dodged as u8,
                m.map_or(0.0, |m| f(m.pos.x)),
                m.map_or(0.0, |m| f(m.pos.y)),
                m.map_or(0.0, |m| f(m.pos.z)),
                m.map_or(0, |m| m.doing.tag()),
                before_maw.map_or(0, |_| before_me.health - me.health),
            )
            .unwrap();
        }
        let ground_now = w.terrain();
        let swimming = water::afloat(&me, &ground_now);
        let deaf = swimming && !sim::tuning::water_fight();
        t.swimming += swimming as u64;
        t.wading += (!swimming && water::wading(&me, &ground_now).is_some()) as u64;
        t.free +=
            (!deaf && !me.action.stunned() && !matches!(me.action, Action::Held { .. })) as u64;
        // How far to the nearest of it.
        let edge = match foe {
            Foe::Bred(kind) => w.bred.slot_of(kind).map_or(1000.0, |s| {
                let mut balls = [(V3::ZERO, Fx::ZERO); MAX_BALLS];
                let n = world::balls(&w.bred.live[s], w.frame as i32, w.map_origin(), &mut balls);
                balls[..n]
                    .iter()
                    .map(|(c, r)| flat(*c, me.pos) - f(*r))
                    .fold(1000.0f32, f32::min)
            }),
            Foe::Maw => w.monsters[0].map_or(1000.0, |m| {
                (0..m.sp().parts.len())
                    .map(|i| {
                        let sh = m.sp().shape(i);
                        let half = f(sh.max.x.sub(sh.min.x).min(sh.max.z.sub(sh.min.z))) / 2.0;
                        flat(m.world_of(i, V3::ZERO), me.pos) - half
                    })
                    .fold(1000.0f32, f32::min)
            }),
        };
        t.out += (edge > reach(class, novice)) as u64;
        t.frames += 1;
        if let Some(h) = health(&w) {
            last = h;
        }
        if me.health <= 0 || hunt::bred::stood_up(&before_me, &me) {
            t.lost = 1;
            break;
        }
        if last <= 0 {
            break;
        }
    }
    t.won = (last <= 0 && t.lost == 0) as u32;
    t.dealt = f64::from(began.0 - last.max(0)) / f64::from(began.0);
    // (One who has died is on their feet again, whole.)
    let left = if t.lost == 1 {
        0
    } else {
        w.players[0].health.max(0)
    };
    t.taken = f64::from(began.1 - left) / f64::from(began.1.max(1));
    t
}

fn arg(flag: &str) -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == flag {
            return args.next();
        }
    }
    None
}

/// **The game as it is built**, dry against over a head, a row a fighter:
/// no knob is touched.
fn shipped(seeds: u32, grounds: &[(Ground, &str, (i32, i32)); 3], fighters: &[(Class, bool)]) {
    println!(
        "water_fight {}, swim {:.2}, waist {:.2}",
        sim::tuning::water_fight(),
        f(sim::tuning::water_swim_speed()),
        f(sim::tuning::water_waist_slow())
    );
    for (name, foes) in [
        ("bred", &[Foe::Bred(4), Foe::Bred(5), Foe::Bred(20)][..]),
        ("maw", &[Foe::Maw][..]),
    ] {
        for &(g, gname, at) in grounds {
            if g == Ground::Shallows {
                continue;
            }
            let mut all = Tally::default();
            for &(class, novice) in fighters {
                let mut one = Tally::default();
                for &foe in foes {
                    for seed in 0..seeds {
                        one.add(&play(foe, class, novice, at, seed));
                    }
                }
                all.add(&one);
                let who = if novice { "Novice" } else { class.name() };
                println!("{name:5} {gname:5} {who:14} {}", one.line());
            }
            println!("{name:5} {gname:5} {:14} {}", "all", all.line());
        }
    }
}

/// **Can the Brackenmaw answer a fighter who stays out over the deep?** It is
/// put 4 m on the shallow side of where the water passes what it will step
/// into (`water_roam_deep`), she `off` metres on the deep side, and she does
/// not move: she presses her round at it for thirty seconds. It is left to do
/// what it does.
fn edge(fighters: &[(Class, bool)]) {
    // The same stand, on dry ground: what it does to a fighter it can walk to.
    for (off, dry) in [(3, false), (6, false), (3, true), (6, true)] {
        for &(class, novice) in fighters {
            let classes = [class; 2];
            let mut w = World::arrive(
                classes,
                sim::valley::Journey::default(),
                ArenaId::UNDERFALL,
                None,
                1,
            );
            let deep_at = |w: &World, z: i32| {
                w.terrain()
                    .water_depth_at(sim::atlas::lower_land(Fx::ZERO, Fx::from_int(z)))
                    .map_or(0.0, f)
            };
            let line = f(sim::tuning::water_roam_deep());
            let z = (340..420)
                .find(|z| (0..16).all(|d| deep_at(&w, z + d) > line))
                .expect("an edge");
            let z = if dry { 254 } else { z };
            if novice {
                w.players[0].kit = sim::salvage::Carry::novice();
            }
            w.players[1].health = 0;
            let (mx, mz) = (Fx::ZERO, Fx::from_int(z - 4));
            let y = w.terrain().ground_under(V3::new(mx, Fx::from_int(60), mz));
            let m = w.monsters[0].as_mut().expect("the maw");
            m.pos = V3::new(mx, y, mz);
            let began = (m.health, w.players[0].health);
            let start = on_ground(&w, Fx::ZERO, Fx::from_int(z + off));
            w.players[0].pos = start;
            w.players[0].grounded = false;
            let strikes = water_presses(class, novice);
            let mut next = 0;
            let (mut attacks, mut deepest, mut last_tag) = (0u32, 0.0f32, 0);
            for frame in 0..1800u32 {
                let me = w.players[0];
                let Some(m) = w.monsters[0] else { break };
                if m.health <= 0 || me.health <= 0 {
                    break;
                }
                let at = m.world_of(0, V3::ZERO);
                let d = at.sub(me.pos);
                let wire = turns_to_aim(atan2_turns(d.z, d.x).sub(me.carry_yaw));
                let input = if frame % 24 == 0 {
                    next += 1;
                    let pitch = sim::aim::look_onto(me.pos, wire, me.aloft, me.clear, at);
                    Input::looking_at(strikes[next % strikes.len()] as _, wire, pitch)
                } else {
                    Input::aimed(0, wire)
                };
                w.advance([input, Input::default()]);
                if let Some(m) = w.monsters[0] {
                    let tag = m.doing.tag();
                    attacks += u32::from(tag == 1 && last_tag != 1);
                    last_tag = tag;
                    deepest = deepest.max(w.terrain().water_depth_at(m.pos).map_or(0.0, f));
                }
            }
            let m = w.monsters[0].expect("the maw");
            let who = if novice { "Novice" } else { class.name() };
            println!(
                "{} she {off:2} m out  {who:14} maw lost {:4} of {}  she lost {:4} of {}  maw attacks {attacks:2}  deepest it stood {deepest:.2} m  ends {:.1} m from her",
                if dry { "dry " } else { "edge" },
                began.0 - m.health,
                began.0,
                began.1 - w.players[0].health.max(0),
                began.1,
                flat(m.pos, w.players[0].pos),
            );
        }
    }
}

fn main() {
    if let Some(what) = arg("--range") {
        water_range::run(&what);
        return;
    }
    let seeds: u32 = arg("--seeds").and_then(|n| n.parse().ok()).unwrap_or(3);
    let rows = std::env::args().any(|a| a == "--rows");
    let dry = spot(0.0, 0.0, 10, (0, 260)).expect("dry ground");
    let shallows = [8, 6, 4, 2]
        .into_iter()
        .find_map(|r| spot(0.7, 0.9, r, (0, 330)).map(|s| (s, r)))
        .expect("shallows");
    let deep = [10, 8, 6]
        .into_iter()
        .find_map(|r| spot(1.7, 6.0, r, (0, 420)).map(|s| (s, r)))
        .expect("deep");
    println!("dry {dry:?}; shallows {shallows:?}; deep {deep:?} (middle, half width)");
    if std::env::args().any(|a| a == "--keep") {
        let calm = std::env::args().any(|a| a == "--calm");
        water_keep::run(seeds, deep.0, calm);
        return;
    }
    let grounds = [
        (Ground::Dry, "dry", dry),
        (Ground::Shallows, "shallows", shallows.0),
        (Ground::Deep, "deep", deep.0),
    ];
    // Three of the kinds that swim, one that walks, and the Brackenmaw.
    let foes = [
        Foe::Bred(4),
        Foe::Bred(5),
        Foe::Bred(20),
        Foe::Bred(3),
        Foe::Maw,
    ];
    let only_maw = std::env::args().any(|a| a == "--maw");
    let fighters: Vec<(Class, bool)> = MOVERS
        .iter()
        .map(|c| (*c, false))
        .chain([(Class::Champion, true)])
        .collect();
    // One Brackenmaw fight, a line a frame into `$WF_TRACE`.
    if let Some(name) = arg("--trace") {
        let class = *MOVERS
            .iter()
            .find(|c| c.name().to_lowercase().contains(&name.to_lowercase()))
            .expect("a mover");
        let at = if arg("--ground").as_deref() == Some("dry") {
            dry
        } else {
            deep.0
        };
        let seed = arg("--seed").and_then(|n| n.parse().ok()).unwrap_or(0);
        println!("{}", play(Foe::Maw, class, false, at, seed).line());
        return;
    }
    if std::env::args().any(|a| a == "--maw-depths") {
        maw_depths(seeds, &fighters, dry);
        return;
    }
    // The Brackenmaw at the edge of the deep and a fighter who holds her
    // place out over it.
    if std::env::args().any(|a| a == "--edge") {
        edge(&fighters);
        return;
    }
    if std::env::args().any(|a| a == "--shipped") {
        shipped(seeds, &grounds, &fighters);
        return;
    }
    for s in SETTINGS {
        oven::set_scalar(Scalar::WaterFight, s.fight as i32);
        oven::set_scalar(Scalar::WaterWaistSlow, Fx::ratio(s.wade, 100).raw());
        oven::set_scalar(Scalar::WaterSwimSpeed, Fx::ratio(s.swim, 100).raw());
        for (g, gname, at) in grounds {
            // Dry ground is the same under every setting.
            if g == Ground::Dry && s.name != SETTINGS[0].name {
                continue;
            }
            let mut all = Tally::default();
            let mut maw = Tally::default();
            // The walker is kept apart: it cannot follow over a head, so the
            // `bred` line is the same three creatures on all three grounds.
            let mut walker = Tally::default();
            let mut by_class = Vec::new();
            for &(class, novice) in &fighters {
                let mut one = Tally::default();
                for foe in foes {
                    // The walker cannot follow over a head.
                    if only_maw && foe != Foe::Maw {
                        continue;
                    }
                    if g == Ground::Deep && foe == Foe::Bred(3) {
                        continue;
                    }
                    let mut each = Tally::default();
                    for seed in 0..seeds {
                        each.add(&play(foe, class, novice, at, seed));
                    }
                    if rows {
                        let name = match foe {
                            Foe::Bred(k) => format!("kind {k}"),
                            Foe::Maw => "maw".to_string(),
                        };
                        println!(
                            "    {name:8} {:14} {}",
                            if novice { "Novice" } else { class.name() },
                            each.line()
                        );
                    }
                    match foe {
                        Foe::Maw => maw.add(&each),
                        Foe::Bred(3) => walker.add(&each),
                        Foe::Bred(_) => one.add(&each),
                    }
                }
                all.add(&one);
                by_class.push((if novice { "Novice" } else { class.name() }, one));
            }
            println!("{:15} {gname:8} bred  {}", s.name, all.line());
            println!("{:15} {gname:8} maw   {}", s.name, maw.line());
            if g != Ground::Deep {
                println!("{:15} {gname:8} walk  {}", s.name, walker.line());
            }
            for (name, t) in by_class {
                println!("    {name:14} {}", t.line());
            }
        }
    }
}
