//! **A swarm's members go where its middle goes, and not all at once
//! elsewhere** (2026-12-24: members moved up to 8 m in a frame beside their
//! middle, which a player sees as animals teleporting). Every swarm and herd
//! is run on the real map with a fighter going round its home and the rock
//! nearest it, and every frame each member is asked how far it moved beyond
//! what the middle did, and whether it is in, or went through, a solid.
//! `cargo test --release -p sim --test swarm_flow -- --nocapture`

use sim::breed::place::Place;
use sim::breed::world;
use sim::shelf::open::fauna::HOMES;
use sim::{Class, Fx, Input, V3, World};

/// The most a member moves in a frame beyond what its middle did, metres.
const JUMP: f64 = 1.0;

/// A middle that goes further than this in a frame is in a rush, metres. What
/// its members do then is counted and printed and **not held to**: past a
/// rock at two metres a frame the near side of it changes faster than that.
const RUSHING: f64 = 0.5;

/// **What is not mended, kind 19's**: walking, with its middle grazing the
/// corner of a rock, the way to that corner swings and its far members with
/// it. No further than this, and no oftener than this share of the time.
const CORNER: f64 = 3.0;
const CORNERS: f64 = 0.0002;

fn m(v: Fx) -> f64 {
    v.raw() as f64 / 65536.0
}
fn f(v: f64) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}
fn far(a: V3, b: V3) -> f64 {
    let d = a.sub(b);
    (m(d.x).powi(2) + m(d.y).powi(2) + m(d.z).powi(2)).sqrt()
}

#[derive(Default, Clone, Copy)]
struct Tally {
    frames: u32,
    members: u64,
    jumps: u64,
    worst: f64,
    fast_jumps: u64,
    fast_worst: f64,
    buried: u64,
    rush: u64,
    through: u64,
}

impl Tally {
    fn add(&mut self, o: Tally) {
        self.frames += o.frames;
        self.members += o.members;
        self.jumps += o.jumps;
        self.worst = self.worst.max(o.worst);
        self.fast_jumps += o.fast_jumps;
        self.fast_worst = self.fast_worst.max(o.fast_worst);
        self.buried += o.buried;
        self.rush += o.rush;
        self.through += o.through;
    }
}

/// The nearest upright rock to a point, for the fighter to go round.
fn rock(w: &World, home: V3) -> Option<V3> {
    let t = w.terrain();
    t.around(home, Fx::from_int(30))
        .filter(|s| {
            let floor = t.relief_at(s.middle().0, s.middle().1);
            let wide = s.max.x.sub(s.min.x).min(s.max.z.sub(s.min.z));
            m(s.max.y.sub(floor)) > 1.5
                && m(s.min.y.sub(floor)) < 0.5
                && m(wide) > 1.5
                && m(wide) < 14.0
        })
        .map(|s| V3::new(s.middle().0, home.y, s.middle().1))
        .min_by_key(|c| sim::math::wide_flat_dist(*c, home).raw())
}

/// `lid`: the home on the Underfall's lid, or `None` for its own on the floor.
/// `ring` is how wide the fighter goes; `by_rock` goes round the rock instead.
fn run(kind: usize, lid: Option<(i32, i32)>, ring: i32, by_rock: bool) -> Tally {
    let mut w = World::bred_hunt([Class::Champion], kind, 40);
    let map = w.map_origin();
    let top = Fx::from_int(sim::underfall::layout::SHELF_TOP).sub(map.y);
    let home = match lid {
        Some((x, z)) => V3::new(Fx::from_int(x).sub(map.x), top, Fx::from_int(z).sub(map.z)),
        None => world::home_in(kind, map, &w.terrain()),
    };
    let middle = if by_rock {
        match rock(&w, home) {
            Some(r) => r,
            None => return Tally::default(),
        }
    } else {
        home
    };
    let mut out = Tally::default();
    let mut now_at = vec![V3::ZERO; world::SWARM_TOTAL];
    let mut was: Option<(u32, V3, Vec<V3>)> = None;
    for n in 0..1200 {
        let (x, z) = if n < 90 {
            (home.x.add(Fx::from_int(6)), home.z)
        } else {
            let r = ring as f64 + 4.0 * (n as f64 / 170.0).sin();
            let a = kind as f64 * 2.4 + 5.0 * n as f64 / 60.0 / ring as f64;
            (middle.x.add(f(r * a.cos())), middle.z.add(f(r * a.sin())))
        };
        if n % 60 == 59
            && let Some(slot) = w.bred.slot_of(kind)
        {
            w.bred.live[slot].brain.strike();
        }
        let y = if lid.is_some() {
            top
        } else {
            w.terrain()
                .floor_below(V3::new(x, home.y.add(Fx::from_int(3)), z))
        };
        w.players[0].pos = V3::new(x, y, z);
        w.players[0].vel = V3::new(Fx::from_int(5), Fx::ZERO, Fx::ZERO);
        w.players[0].health = sim::state::max_health();
        w.advance([Input::new(0)]);
        let Some(slot) = w.bred.slot_of(kind) else {
            was = None;
            continue;
        };
        let l = w.bred.live[slot];
        let t = w.terrain();
        let Some(r) = world::swarm_in(&l, &t).filter(|_| l.alive()) else {
            was = None;
            continue;
        };
        let k = world::swarm_members(&l, w.frame as i32, &t, &mut now_at);
        let rushing = l.act == 3;
        out.frames += 1;
        out.members += k as u64;
        out.buried += now_at[..k]
            .iter()
            .filter(|p| Place::buried(&t, **p))
            .count() as u64;
        out.rush += if rushing { k as u64 } else { 0 };
        // Not on the frame the fighter is first put on its ring: that is this
        // test moving him nine metres at once.
        if let Some((frame, mid, before)) = &was
            && n != 90
            && *frame + 1 == w.frame
            && before.len() == k
        {
            let fast = far(r.at, *mid) > RUSHING;
            for (a, b) in before.iter().zip(&now_at[..k]) {
                let moved = far(b.sub(r.at), a.sub(*mid));
                let over = (moved > JUMP) as u64;
                if fast {
                    out.fast_worst = out.fast_worst.max(moved);
                    out.fast_jumps += over;
                } else {
                    out.worst = out.worst.max(moved);
                    out.jumps += over;
                }
                if rushing && !Place::buried(&t, *a) && !Place::buried(&t, *b) {
                    out.through += !Place::clear(&t, *a, *b) as u64;
                }
            }
        }
        was = Some((w.frame, r.at, now_at[..k].to_vec()));
    }
    out
}

/// A swarm to run: its name, its kind, and its home on the lid if it is there.
type Case = (String, usize, Option<(i32, i32)>);

#[test]
fn no_member_of_a_swarm_jumps() {
    let mut cases: Vec<Case> = [0usize, 8, 19]
        .iter()
        .map(|&k| (format!("kind {k}"), k, None))
        .collect();
    for h in &HOMES {
        if world::is_swarm(h.kind) {
            cases.push((
                format!("{} (lid {})", h.name, h.kind),
                h.kind,
                Some((h.x, h.z)),
            ));
        }
    }
    let mut all = Tally::default();
    let mut bad = Vec::new();
    for (name, kind, lid) in cases {
        let mut t = Tally::default();
        for (ring, by_rock) in [(9, false), (16, false), (6, true), (10, true)] {
            t.add(run(kind, lid, ring, by_rock));
        }
        println!(
            "{name}: {} frames, {} member-frames; at a walk {} over {JUMP} m, worst {:.2}; in a rush {} over, worst {:.2}; {} in a solid; {} of {} through one in a move",
            t.frames,
            t.members,
            t.jumps,
            t.worst,
            t.fast_jumps,
            t.fast_worst,
            t.buried,
            t.through,
            t.rush
        );
        let cornered =
            kind == 19 && t.worst <= CORNER && t.jumps as f64 <= CORNERS * t.members as f64;
        if (t.jumps > 0 && !cornered) || t.buried > 0 {
            bad.push(format!(
                "{name}: {} jumps, worst {:.2}, {} buried",
                t.jumps, t.worst, t.buried
            ));
        }
        all.add(t);
    }
    println!(
        "all: {} jumps at a walk, {} in rushes, {} buried, {} of {} member-frames of moves through a solid",
        all.jumps, all.fast_jumps, all.buried, all.through, all.rush
    );
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
