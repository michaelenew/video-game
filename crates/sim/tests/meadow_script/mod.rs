//! SPIKE scaffolding shared by `meadow_spike.rs` (sim) and the net crate's
//! `meadow_spike.rs`: the Underfall world with its herd in the Meadow, the
//! scripted walker, and a no-network reference driver.
#![allow(dead_code)]

use sim::arena::ArenaId;
use sim::meadow::Meadow;
use sim::{Class, Fx, Input, V3, World};

pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub fn range(&mut self, lo: i32, hi: i32) -> i32 {
        lo + (self.next() % (hi - lo + 1) as u64) as i32
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Warp {
    Foot(i32, i32),
    /// Stand on the ground at map metres `(x, z)`, in the open.
    At(i32, i32),
    Lip,
}

pub struct Scenario {
    pub seed: u64,
    pub warps: Vec<(u32, Warp)>,
    pub seat0: Vec<Input>,
    pub seat1: Vec<Input>,
    pub lip: V3,
}

/// The Underfall, two seats on the Lip, its three herds in the Meadow: the
/// world as the game builds it, and the Meadow a driver opens for it.
///
/// **Both fighters are parked at the Lip's far back corners** (x +-130, z -60,
/// 226 m from the first herd): the dense start put that herd 101 m from the
/// spawn, inside the near line, so a world started at the spawn has it in the
/// world at once. A test that wants the herd near moves a fighter to it.
///
/// **Without the place's hunter**: the Brackenmaw the Underfall stocks may be
/// in a take from its first frames, and a hunting creature asks for the herd
/// round it (`Meadow::confirm`), which is a different question from the one
/// these scripts ask (a walker brings a herd in and it goes back). It is
/// taken out here, explicitly; [`world_hunted`] is the same place with it.
pub fn world() -> (World, Meadow) {
    let mut w = world_hunted().0;
    w.monsters = Default::default();
    let m = Meadow::open(&w);
    (w, m)
}

/// The same place as [`world`], with whatever hunter the Underfall stocks.
pub fn world_hunted() -> (World, Meadow) {
    let mut w = World::arrive(
        [Class::Champion, Class::Champion],
        sim::valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        2,
    );
    for (i, side) in [(0usize, 130), (1, -130)] {
        w.players[i].pos = V3::new(Fx::from_int(side), w.players[i].pos.y, Fx::from_int(-60));
    }
    let m = Meadow::open(&w);
    (w, m)
}

/// Today's world (decision 0007 before the Meadow): the first herd simulated
/// in full, as a pack in the world.
pub fn world_today() -> World {
    let mut w = world().0;
    w.meadow = sim::meadow::Link::OFF;
    sim::underfall::stock_whole(&mut w);
    w
}

/// The same place with no herd at all.
pub fn world_no_herd() -> World {
    let mut w = world().0;
    w.meadow = sim::meadow::Link::OFF;
    w
}

impl Scenario {
    pub fn new(seed: u64, frames: u32, w: &World) -> Scenario {
        let mut rng = Rng((0x9e37_79b9_7f4a_7c15 ^ seed.wrapping_mul(0x2545_f491_4f6c_dd1d)) | 1);
        for _ in 0..8 {
            rng.next();
        }
        let n = frames as usize + 64;
        let mut seat0 = vec![Input::new(0); n];
        let mut warps = Vec::new();
        let mut t = 40 + rng.range(0, 200) as u32;
        while (t as usize) < n {
            // A walk at one of the three herds: the first from the foot of
            // the way down, the others from a hundred metres short of them.
            let herd = if rng.next() % 3 == 0 {
                0
            } else {
                (rng.next() % 3) as usize
            };
            let (start, target) = match herd {
                0 => ((rng.range(30, 45), 80), (rng.range(-15, 15), 100)),
                h => {
                    let home = sim::meadow::herds_of(ArenaId::UNDERFALL)[h].home;
                    (
                        (home.0 + rng.range(-30, 30), home.1 - 220),
                        (home.0 + rng.range(-15, 15), home.1 - 30),
                    )
                }
            };
            warps.push((
                t,
                if herd == 0 {
                    Warp::Foot(start.0, start.1)
                } else {
                    Warp::At(start.0, start.1)
                },
            ));
            t += 2;
            let (x0, z0) = start;
            let (xt, zt) = target;
            let base =
                sim::math::atan2_turns(Fx::from_int(zt - z0), Fx::from_int(xt - x0)).raw() as u16;
            let walk = 700 + rng.range(0, 700) as u32;
            let mut wobble = 0i32;
            for k in 0..walk {
                if k % 25 == 0 {
                    wobble = rng.range(-1200, 1200);
                }
                let i = (t + k) as usize;
                if i < n {
                    seat0[i] = Input::looking_at(Input::W, (base as i32 + wobble) as u16, -1500);
                }
            }
            t += walk + 300 + rng.range(0, 500) as u32;
            // And back up to the Lip: far from the herd, at rest.
            warps.push((t, Warp::Lip));
            t += 600 + rng.range(0, 700) as u32;
        }
        let mut seat1 = vec![Input::new(0); n];
        let clicks = 0x1ffu16
            & !(Input::W
                | Input::A
                | Input::S
                | Input::D
                | Input::SPACE
                | Input::LEFT
                | Input::RIGHT);
        let mut last = Input::new(0);
        for (i, slot) in seat1.iter_mut().enumerate() {
            if i % 3 == 0 {
                let r = rng.next();
                last = Input::aimed((r as u16) & clicks, (r >> 16) as u16);
            }
            *slot = last;
        }
        Scenario {
            seed,
            warps,
            seat0,
            seat1,
            lip: w.players[0].pos,
        }
    }

    /// What seat `seat` presses on world frame `f` (the frame about to be made).
    pub fn input(&self, seat: usize, f: u32) -> Input {
        let v = if seat == 0 { &self.seat0 } else { &self.seat1 };
        v.get(f as usize).copied().unwrap_or(Input::new(0))
    }

    /// Deterministic scripted moves of the walker, keyed by the world's frame.
    pub fn warp(&self, w: &mut World) {
        if let Ok(i) = self.warps.binary_search_by_key(&w.frame, |e| e.0) {
            let at = match self.warps[i].1 {
                Warp::Lip => self.lip,
                Warp::Foot(x, z) | Warp::At(x, z) => {
                    let (x, z) = (Fx::from_int(x), Fx::from_int(z));
                    let y = w.terrain().floor_below(V3::new(x, Fx::from_int(1000), z));
                    V3::new(x, y, z)
                }
            };
            let p = &mut w.players[0];
            p.pos = at;
            p.vel = V3::ZERO;
            p.grounded = true;
            p.facing = V3::new(Fx::ZERO, Fx::ZERO, Fx::ONE);
            p.fall_over = at.y;
            p.ledge = sim::state::Ledge::NONE;
            p.health = p.health.max(1000);
        }
    }
}

#[derive(Default, Debug, Clone)]
pub struct Stats {
    pub promoted: u32,
    pub demoted: u32,
    pub late: u32,
    pub violations: u32,
    pub applied_promotions: u32,
    pub applied_demotions: u32,
    pub max_pop_m: f64,
    pub pops: Vec<f64>,
}

/// Flat distance in metres between a drawn middle position (map cm) and a
/// critter.
pub fn pop_m(drawn: (i32, i32), c: &sim::critter::Critter) -> f64 {
    let (cx, cz) = (
        ((c.pos.x.raw() as i64 * 100) >> 16) as i32,
        ((c.pos.z.raw() as i64 * 100) >> 16) as i32,
    );
    (((cx - drawn.0) as f64).powi(2) + ((cz - drawn.1) as f64).powi(2)).sqrt() / 100.0
}

/// **Make one frame the way every driver does**: the reports due, then the
/// frame, then the Meadow stepped over it. Confirmed is the head here.
pub fn make(
    w: &mut World,
    m: &mut Meadow,
    inputs: [Input; 2],
) -> ([sim::meadow::Report; sim::meadow::PER_DUE], usize) {
    let (items, n) = m.due(w.frame + 1);
    w.advance_fed(inputs, &[], &items[..n]);
    m.keep(w, w.frame);
    (items, n)
}

/// The no-network reference: confirmed == head. Returns the world's checksum
/// after every frame, the final world and Meadow, and counters.
pub fn reference(
    sc: &Scenario,
    frames: u32,
    mut on_frame: impl FnMut(&World, &Meadow),
) -> (Vec<u64>, World, Meadow, Stats) {
    let (mut w, mut m) = world();
    let mut sums = Vec::with_capacity(frames as usize);
    let mut st = Stats::default();
    for _ in 0..frames {
        let next = w.frame + 1;
        let (items, n) = m.due(next);
        // Where the middle animal was drawn the frame before.
        let mut before = [(0i32, 0i32); sim::meadow::PER_DUE];
        for (k, r) in items[..n].iter().enumerate() {
            if r.what == sim::meadow::PROMOTE {
                before[k] = m.drawn(slot_of(&m, r), w.frame);
            }
        }
        let inputs = [sc.input(0, w.frame), sc.input(1, w.frame)];
        w.advance_fed(inputs, &[], &items[..n]);
        for (k, r) in items[..n].iter().enumerate() {
            match r.what {
                sim::meadow::PROMOTE => {
                    st.applied_promotions += 1;
                    let d = pop_m(before[k], &w.critters[r.slot as usize]);
                    st.pops.push(d);
                    st.max_pop_m = st.max_pop_m.max(d);
                }
                sim::meadow::DEMOTE => st.applied_demotions += 1,
                _ => {}
            }
        }
        // The walker's script moves it at the end of the frame, before the
        // frame is confirmed: the confirmed world is the one it left.
        sc.warp(&mut w);
        sums.push(w.checksum());
        m.keep(&w, w.frame);
        on_frame(&w, &m);
    }
    st.promoted = m.promoted;
    st.demoted = m.demoted;
    st.late = m.late;
    st.violations = m.violations;
    (sums, w, m, st)
}

/// The index of the Meadow's animal a report is about.
pub fn slot_of(m: &Meadow, r: &sim::meadow::Report) -> usize {
    m.animals[..m.n]
        .iter()
        .position(|a| a.herd == r.herd && a.slot == r.slot)
        .expect("a report for an animal the Meadow does not hold")
}
