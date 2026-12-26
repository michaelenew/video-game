//! **No creature stands in the rock** (the owner, 2026-12-23: "Some animals will
//! still walk into / through parts of the terrain or big stone outcroppings").
//!
//! Every kind of the Underfall is woken at its home on the real map and run as
//! the game runs it (`World::advance`), first with a fighter far off and then
//! hunting one who goes round and round its home, and every frame every one of its
//! parts' boxes ([`world::boxes`], the ones the picture is made of) is asked how
//! deep in a solid it is, and how far under the land.
//!
//! **What counts.** A box is asked at a lattice of points over four fifths of
//! it, and half as wide at its ends, because what is drawn inside a box is
//! rounder than the box; a point's
//! depth is how far it would have to go to be out, sideways or up. A frame is
//! *in the rock* when some point of the body -- trunk, neck, head, tail -- is
//! more than [`DEEP`] in, or is under the land by more than a tenth of how tall
//! the creature stands. Limbs are counted apart and not held to it: they stand on
//! the ground, swing over kerbs, and are thin.
//!
//! `cargo test --release -p sim --test in_the_rock -- --ignored --nocapture`
//! prints the whole table, and where animals pass close to big rocks.

use sim::arena::{Solid, Terrain};
use sim::beast::MAX_PARTS;
use sim::breed::build::MoveKind;
use sim::breed::place::Place;
use sim::breed::world::{self, KINDS, Live, PartBox};
use sim::{Class, Fx, Input, V3, World};
use std::collections::BTreeMap;

/// How far into a solid a part of the body may be, metres: the slack between a
/// box and the round thing drawn in it, and a frame's walk.
const DEEP: f64 = 0.15;

/// The share of its frames a kind may spend so, and the worst of them: what is
/// left is a frame or two of a drop landing, or of a sway the body at rest
/// does not have.
const SHARE: f64 = 1.0;
const WORST: f64 = 0.5;
/// The most of its frames a kind that splays its legs may have one in a solid
/// (row 2 had one so in 20% before its legs were given room, `BredLegRoom`).
const LEGS: f64 = 1.0;

fn m(v: Fx) -> f64 {
    v.raw() as f64 / 65536.0
}
fn f(v: f64) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

/// How far a point is inside a solid: the shortest way out, sideways or up.
fn inside(s: &Solid, p: V3) -> f64 {
    if p.y <= s.min.y || p.y >= s.max.y {
        return 0.0;
    }
    match s.side_push(p.x, p.z, Fx::ZERO, p.y, p.y) {
        Some(side) => m(side.depth).min(m(s.max.y.sub(p.y))),
        None => 0.0,
    }
}

fn limb(name: &str) -> bool {
    // `t0.l` is a leg of a body with a trunk of many pairs.
    let trunk_leg = name.starts_with('t') && name.as_bytes().get(1).is_some_and(u8::is_ascii_digit);
    trunk_leg || ["fore.", "hind.", "wing"].iter().any(|n| name.contains(n))
}

#[derive(Clone, Default)]
struct Worst {
    depth: f64,
    part: String,
    at: (f64, f64),
    doing: String,
}

impl Worst {
    fn take(&mut self, depth: f64, part: &str, at: V3, doing: &str) {
        if depth > self.depth {
            *self = Worst {
                depth,
                part: part.into(),
                at: (m(at.x), m(at.z)),
                doing: doing.into(),
            };
        }
    }
}

#[derive(Clone, Default)]
struct Tally {
    frames: u32,
    /// Frames the body is in a solid, and the land, and a limb in a solid.
    rock: u32,
    land: u32,
    limb: u32,
    worst: Worst,
    worst_land: Worst,
    worst_limb: Worst,
    by_act: BTreeMap<String, (u32, f64)>,
    /// Frames it meant to go somewhere and got less than a fifth of the way.
    going: u32,
    stopped: u32,
    /// Its turning changed sides from one frame to the next, stopped.
    jitter: u32,
    /// Frames its nearest box was in reach of the fighter, and health taken.
    near: u32,
    blows: u32,
    hurt: i32,
    chased: u32,
    /// Big rocks the body was clear of but within a metre and a half of: the
    /// frames, the least gap and the rock's size, by its middle on the map.
    beside: BTreeMap<(i32, i32), (u32, f64, String)>,
}

impl Tally {
    fn add(&mut self, o: &Tally) {
        self.frames += o.frames;
        self.rock += o.rock;
        self.land += o.land;
        self.limb += o.limb;
        for (mine, theirs) in [
            (&mut self.worst, &o.worst),
            (&mut self.worst_land, &o.worst_land),
            (&mut self.worst_limb, &o.worst_limb),
        ] {
            if theirs.depth > mine.depth {
                *mine = theirs.clone();
            }
        }
        for (k, v) in &o.by_act {
            let e = self.by_act.entry(k.clone()).or_default();
            *e = (e.0 + v.0, e.1.max(v.1));
        }
        self.going += o.going;
        self.stopped += o.stopped;
        self.jitter += o.jitter;
        self.near += o.near;
        self.blows += o.blows;
        self.hurt += o.hurt;
        self.chased += o.chased;
        for (k, v) in &o.beside {
            let e = self.beside.entry(*k).or_insert((0, f64::MAX, v.2.clone()));
            e.0 += v.0;
            e.1 = e.1.min(v.1);
        }
    }
    fn share(&self, n: u32) -> f64 {
        100.0 * n as f64 / self.frames.max(1) as f64
    }
}

/// What the picture is made of, this frame, against what is solid: the body's
/// depth in rock and in the land, and the limbs'.
struct Depths {
    rock: Worst,
    land: Worst,
    limb: Worst,
}

/// Which big rocks a body passes close to, and how close.
fn passes(boxes: &[PartBox], t: &Terrain, map: V3, into: &mut Tally) {
    for s in t.around(boxes[0].centre, Fx::from_int(6)) {
        let (dx, dz) = (m(s.max.x.sub(s.min.x)), m(s.max.z.sub(s.min.z)));
        let tall = m(s.max.y.sub(s.min.y));
        if dx.min(dz) < 1.5 || tall < 1.5 {
            continue;
        }
        let gap = boxes
            .iter()
            .filter(|b| !limb(b.name) && !b.name.starts_with("look."))
            .filter(|b| b.centre.y < s.max.y && b.centre.y > s.min.y)
            .map(|b| {
                [-1, 0, 1]
                    .iter()
                    .map(|i| {
                        let p = b
                            .centre
                            .add(b.axes[0].scale(b.half.x.mul(Fx::from_int(*i))));
                        m(s.outside_at(p.x, p.z, p.y)) - m(b.half.y)
                    })
                    .fold(f64::MAX, f64::min)
            })
            .fold(f64::MAX, f64::min);
        if gap < 1.5 {
            let at = V3::new(s.middle().0, Fx::ZERO, s.middle().1).add(map);
            let e = into
                .beside
                .entry((at.x.to_int(), at.z.to_int()))
                .or_insert((
                    0,
                    f64::MAX,
                    format!("{dx:.0}x{dz:.0}x{tall:.0} m {:?}", s.material),
                ));
            e.0 += 1;
            e.1 = e.1.min(gap);
        }
    }
}

fn depths(
    boxes: &[PartBox],
    t: &Terrain,
    map: V3,
    stand: Fx,
    buried_is_fine: bool,
    doing: &str,
) -> Depths {
    let mut out = Depths {
        rock: Worst::default(),
        land: Worst::default(),
        limb: Worst::default(),
    };
    let r = Fx::ratio(4, 5);
    let (mut lo, mut hi) = (boxes[0].centre, boxes[0].centre);
    for b in boxes {
        let far = b.half.x.add(b.half.y).add(b.half.z);
        let far = V3::new(far, far, far);
        let (a, c) = (b.centre.sub(far), b.centre.add(far));
        lo = V3::new(lo.x.min(a.x), lo.y.min(a.y), lo.z.min(a.z));
        hi = V3::new(hi.x.max(c.x), hi.y.max(c.y), hi.z.max(c.z));
    }
    let near: Vec<Solid> = t.near_between(lo, hi).collect();
    for b in boxes {
        if b.name.starts_with("look.") {
            continue;
        }
        let is_limb = limb(b.name);
        for i in -2..=2i32 {
            // Rounder at its ends.
            let r2 = if i.abs() == 2 { Fx::ratio(1, 2) } else { r };
            for (j, k) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                let p = b
                    .centre
                    .add(b.axes[0].scale(b.half.x.mul(r).mul(Fx::ratio(i, 2))))
                    .add(b.axes[1].scale(b.half.y.mul(r2).mul(Fx::from_int(j))))
                    .add(b.axes[2].scale(b.half.z.mul(r2).mul(Fx::from_int(k))));
                let d = near.iter().map(|s| inside(s, p)).fold(0.0, f64::max);
                let at = p.add(map);
                if is_limb {
                    out.limb.take(d, b.name, at, doing);
                    continue;
                }
                out.rock.take(d, b.name, at, doing);
                if !buried_is_fine {
                    // What the land's rise over where it stands covers: a tail
                    // that hangs under its own feet on the flat is not the land's.
                    let floor = t.relief_at(sim::atlas::lower_land(p.x, p.z));
                    let sunk = m(floor.sub(p.y)).min(m(floor.sub(stand)));
                    out.land.take(sunk, b.name, at, doing);
                }
            }
        }
    }
    out
}

fn doing(l: &Live, kit: &[Option<sim::breed::build::MoveSpec>]) -> (String, bool) {
    let on = match l.surface & 3 {
        1 => " (wall)",
        2 => " (roof)",
        _ => "",
    };
    let (what, under) = match l.act {
        1 => ("walk".to_string(), false),
        2 => ("under".to_string(), true),
        3 => match kit[l.index as usize] {
            Some(s) => (
                format!("{:?}", s.kind).to_lowercase(),
                matches!(s.kind, MoveKind::Burrow | MoveKind::Erupt),
            ),
            None => ("?".into(), false),
        },
        _ => ("rest".into(), false),
    };
    (what + on, under)
}

/// The `n`th nearest big rock to a home, flat: its middle and how far a walk
/// round it is from that. None where there are not so many within thirty metres.
fn rock_by(t: &Terrain, home: V3, n: usize) -> Option<(V3, i32)> {
    let mut found: Vec<(i32, V3, i32)> = t
        .around(home, Fx::from_int(30))
        .filter(|s| {
            let floor = t.relief_at(sim::atlas::lower_land(s.middle().0, s.middle().1));
            let wide = s.max.x.sub(s.min.x).min(s.max.z.sub(s.min.z));
            let broad = s.max.x.sub(s.min.x).max(s.max.z.sub(s.min.z));
            m(s.max.y.sub(floor)) > 1.5
                && m(s.min.y.sub(floor)) < 0.5
                && (1.5..14.0).contains(&m(wide))
                && m(broad) < 20.0
        })
        .map(|s| {
            let c = V3::new(s.middle().0, home.y, s.middle().1);
            let broad = m(s.max.x.sub(s.min.x).max(s.max.z.sub(s.min.z))) / 2.0;
            let far = m(sim::math::wide_flat_dist(c, home));
            ((far * 100.0) as i32, c, broad as i32 + 3)
        })
        .filter(|(far, _, _)| *far < 3000)
        .collect();
    found.sort_by_key(|(far, c, _)| (*far, c.x.raw(), c.z.raw()));
    let mut apart: Vec<(V3, i32)> = Vec::new();
    for (_, c, r) in found {
        if apart
            .iter()
            .all(|(o, _)| m(sim::math::wide_flat_dist(*o, c)) > 5.0)
        {
            apart.push((c, r));
        }
    }
    apart.get(n).copied()
}

/// Where the fighter goes.
#[derive(Clone, Copy)]
enum Way {
    /// Stands far off.
    Far,
    /// Round the home at so many metres.
    Home(i32),
    /// Round the nth nearest big rock.
    Rock(usize),
}

/// Where the fighter is `frame`s into a chase: round a point at `ring`
/// metres, in and out, one way or the other.
fn round(home: V3, ring: i32, seed: i32, frame: i32) -> (Fx, Fx) {
    let speed = 5.0; // metres a second
    let r = ring as f64 + 4.0 * (frame as f64 / 170.0).sin();
    let a = seed as f64 * 2.4
        + if seed % 2 == 0 { 1.0 } else { -1.0 } * speed * frame as f64 / 60.0 / ring as f64;
    (home.x.add(f(r * a.cos())), home.z.add(f(r * a.sin())))
}

fn run(kind: usize, way: Way, seed: i32, frames: i32) -> Tally {
    let mut w = World::bred_hunt([Class::Champion], kind, 40);
    let map = w.map_origin();
    let (kit, _) = world::moves_of(kind);
    let t0 = w.terrain();
    let home = world::home_in(kind, map, &t0);
    let height = m(world::size_of(kind).1);
    let mut out = Tally::default();
    let ring = match way {
        Way::Far => None,
        Way::Home(r) => Some((home, r)),
        Way::Rock(n) => match rock_by(&t0, home, n) {
            Some(r) => Some(r),
            None => return out,
        },
    };
    let mut boxes = [PartBox {
        centre: V3::ZERO,
        axes: [V3::ZERO; 3],
        half: V3::ZERO,
        name: "",
    }; MAX_PARTS];
    let mut swarm = vec![V3::ZERO; world::SWARM_TOTAL.max(1)];
    let mut last: Option<Live> = None;
    let mut pacer = sim::breed::actor::Actor::new(world::genome_of(kind), V3::ZERO, Fx::ZERO);
    for n in 0..frames {
        if let Some((middle, ring)) = ring {
            // From beside it, till it is awake and after them; and prodded now
            // and then, so it does not lose interest.
            let (x, z) = if n < 90 {
                (home.x.add(Fx::from_int(6)), home.z)
            } else {
                round(middle, ring, seed, n)
            };
            if n % 60 == 59
                && let Some(slot) = w.bred.slot_of(kind)
            {
                w.bred.live[slot].brain.strike();
            }
            let y = w
                .terrain()
                .floor_below(V3::new(x, home.y.add(Fx::from_int(3)), z));
            w.players[0].pos = V3::new(x, y, z);
            w.players[0].vel = V3::new(Fx::from_int(5), Fx::ZERO, Fx::ZERO);
        }
        w.players[0].health = sim::state::max_health();
        let full = w.players[0].health;
        w.advance([Input::new(0)]);
        out.hurt += full as i32 - w.players[0].health as i32;
        let Some(slot) = w.bred.slot_of(kind) else {
            last = None;
            continue;
        };
        let l = w.bred.live[slot];
        out.frames += 1;
        let t = w.terrain();
        let (what, mut under) = doing(&l, &kit);
        // A swimmer dived is over the bed, not under the land.
        under |= l.surface & 0x80 != 0 && l.act == 2;
        let now = w.frame as i32;
        if let Some(r) = world::swarm_of(&l) {
            let k = world::swarm_members(&l, now, &t, &mut swarm);
            assert_eq!(k, r.count as usize);
            let mut bad = false;
            for p in &swarm[..k] {
                if Place::buried(&t, *p) {
                    bad = true;
                    out.worst.take(1.0, "member", p.add(map), &what);
                }
            }
            if bad {
                out.rock += 1;
                let e = out.by_act.entry(what.clone()).or_default();
                *e = (e.0 + 1, 1.0);
            }
        } else {
            let k = world::boxes(&l, now, map, &mut boxes);
            passes(&boxes[..k], &t, map, &mut out);
            let d = depths(&boxes[..k], &t, map, world::stands(&l).y, under, &what);
            if d.rock.depth > DEEP {
                // What holds a wall lies against it: told, and not counted.
                out.rock += (l.surface & 3 != 1) as u32;
                let e = out.by_act.entry(what.clone()).or_default();
                *e = (e.0 + 1, e.1.max(d.rock.depth));
                if std::env::var("ROCK_TRACE").is_ok_and(|k| k == kind.to_string()) {
                    println!(
                        "  {n} {what} {} {:.2} at {:.2},{:.2},{:.2} turn {:.3} depth {:.2} {} @{:.2},{:.2}",
                        l.act_a,
                        l.age,
                        m(world::stands(&l).add(map).x),
                        m(world::stands(&l).y),
                        m(world::stands(&l).add(map).z),
                        m(l.facing()),
                        d.rock.depth,
                        d.rock.part,
                        d.rock.at.0,
                        d.rock.at.1
                    );
                }
            }
            if d.land.depth > height / 10.0 {
                out.land += 1;
                let e = out.by_act.entry(what.clone() + "/land").or_default();
                *e = (e.0 + 1, e.1.max(d.land.depth));
            }
            out.limb += (d.limb.depth > DEEP) as u32;
            if d.rock.depth > out.worst.depth && l.surface & 3 != 1 {
                out.worst = d.rock;
            }
            if d.land.depth > out.worst_land.depth {
                out.worst_land = d.land;
            }
            if d.limb.depth > out.worst_limb.depth {
                out.worst_limb = d.limb;
            }
        }
        // Whether it gets where it is going, and to whom it is after.
        if let Some(p) = last {
            let moved = m(l.pos().sub(p.pos()).flat_len());
            if l.act == 1 && p.act == 1 && l.surface & 3 == 0 {
                pacer.in_water = l.surface & 0x80 != 0;
                let meant = m(pacer.gait_for(Fx::from_raw(l.share as i32 * 2)).speed) / 60.0;
                if meant > 0.004 {
                    out.going += 1;
                    // Against rock: the water's edge stops them too, and is
                    // another rule's.
                    let by = V3::new(Fx::ONE, Fx::ZERO, Fx::ONE).scale(world::bound_of(kind));
                    let feet = l.pos().y.add(Fx::ratio(1, 3));
                    let rocky = t
                        .near_between(
                            l.pos()
                                .sub(by)
                                .add(V3::new(Fx::ZERO, Fx::ratio(1, 3), Fx::ZERO)),
                            l.pos()
                                .add(by)
                                .add(V3::new(Fx::ZERO, Fx::from_int(2), Fx::ZERO)),
                        )
                        .any(|s| s.max.y > feet && s.outside_at(l.pos().x, l.pos().z, feet) < by.x);
                    let stuck = rocky && moved < 0.2 * meant;
                    out.stopped += stuck as u32;
                    if stuck && std::env::var("ROCK_STOPS").is_ok() {
                        println!(
                            "  stop {n} at {:.2},{:.2},{:.2} turn {:.3} by {:.2} quarry {:.1},{:.1}",
                            m(l.pos().add(map).x),
                            m(l.pos().y),
                            m(l.pos().add(map).z),
                            m(l.facing()),
                            l.act_b as f64 / 127.0,
                            m(w.players[0].pos.add(map).x),
                            m(w.players[0].pos.add(map).z)
                        );
                    }
                    out.jitter += (stuck && l.act_b.signum() * p.act_b.signum() < 0) as u32;
                }
            }
            out.blows += (l.act == 3 && (p.act != 3 || l.act_a < p.act_a)) as u32;
        }
        out.chased += (l.brain.pursuit.chase > 0) as u32;
        let stand = world::stands(&l);
        let gap = m(sim::math::wide_flat_dist(stand, w.players[0].pos));
        out.near += (gap < m(world::size_of(kind).0) + 2.0) as u32;
        last = Some(l);
    }
    out
}

/// Every kind, chased round its home both ways for eight seconds: nobody's
/// trunk, neck, head or tail is in the rock, and it gets about.
#[test]
fn no_kind_stands_in_the_rock() {
    without_the_rule_they_do();
    nor_on_the_lid();
    let mut all = Tally::default();
    let mut bad = Vec::new();
    for kind in 0..KINDS {
        let mut t = Tally::default();
        for (way, seed) in [(Way::Rock(0), 3), (Way::Rock(1), 4), (Way::Home(16), 2)] {
            t.add(&run(kind, way, seed, 480));
        }
        // A swarm's members are each placed out of rock, rush or no; and a
        // body that splays its legs keeps its feet out of it too.
        if world::is_swarm(kind) && t.rock > 0 {
            bad.push(format!(
                "kind {kind}: a member in the rock in {} frames",
                t.rock
            ));
        }
        if world::genome_of(kind).stance == sim::breed::Stance::Lowslung && t.share(t.limb) > LEGS {
            bad.push(format!(
                "kind {kind}: legs in rock {:.1}% of frames",
                t.share(t.limb)
            ));
        }
        if t.share(t.rock) > SHARE || t.worst.depth > WORST {
            bad.push(format!(
                "kind {kind}: {:.1}% of frames, worst {:.2} m, its {} at map {:.0},{:.0} in a {}",
                t.share(t.rock),
                t.worst.depth,
                t.worst.part,
                t.worst.at.0,
                t.worst.at.1,
                t.worst.doing
            ));
        }
        all.add(&t);
    }
    println!(
        "{} frames, {:.2}% in rock, {:.2}% of walking frames stopped, {} blows, {} health taken",
        all.frames,
        all.share(all.rock),
        100.0 * all.stopped as f64 / all.going.max(1) as f64,
        all.blows,
        all.hurt
    );
    assert!(bad.is_empty(), "in the rock:\n{}", bad.join("\n"));
}

/// **Nor on the Underfall's lid** (`shelf::open::fauna`), whose animals walk on
/// a place that wraps the ground they stand on (`world::Lid`): each left to walk
/// its ring for a minute, and then with a fighter going round its home. And
/// that this sees the fault: with the rule off, some of them are in the rock.
fn on_the_lid() -> (Tally, Vec<String>) {
    use sim::shelf::open::fauna::{HOMES, Home};
    let run = |h: &Home, chased: bool| {
        let mut w = World::bred_hunt([Class::Champion], h.kind, 40);
        let map = w.map_origin();
        let top = Fx::from_int(sim::underfall::layout::SHELF_TOP).sub(map.y);
        let home = V3::new(
            Fx::from_int(h.x).sub(map.x),
            top,
            Fx::from_int(h.z).sub(map.z),
        );
        let mut out = Tally::default();
        let mut boxes = [PartBox {
            centre: V3::ZERO,
            axes: [V3::ZERO; 3],
            half: V3::ZERO,
            name: "",
        }; MAX_PARTS];
        let mut swarm = vec![V3::ZERO; world::SWARM_TOTAL.max(1)];
        let (kit, _) = world::moves_of(h.kind);
        let mut last: Option<Live> = None;
        for n in 0..if chased { 1200 } else { 3600 } {
            let (x, z) = if chased {
                round(home, 12, h.kind as i32, n)
            } else {
                (home.x.add(Fx::from_int(25)), home.z)
            };
            w.players[0].pos = V3::new(x, top, z);
            w.players[0].vel = V3::ZERO;
            w.players[0].health = sim::state::max_health();
            w.advance([Input::new(0)]);
            let Some(slot) = w.bred.slot_of(h.kind) else {
                continue;
            };
            let l = w.bred.live[slot];
            let t = w.terrain();
            // The ground up there is the bowl's land, asked where the animal
            // stands: in a rush its record's x and z are where that began, and
            // its height is the ground it is over now.
            let here = world::stands(&l);
            let ground = t.relief_at(V3::new(here.x, top.add(Fx::from_int(30)), here.z));
            assert!(
                here.y >= ground.sub(Fx::ratio(1, 100)),
                "{}: under the lid: {:?} on {}, frame {n}",
                h.name,
                here,
                ground.to_f32_for_render()
            );
            let (what, under) = doing(&l, &kit);
            let now = w.frame as i32;
            out.frames += 1;
            let deepest = if world::swarm_of(&l).is_some() {
                let k = world::swarm_members(&l, now, &t, &mut swarm);
                let mut d = Worst::default();
                for p in swarm[..k].iter().filter(|p| Place::buried(&t, **p)) {
                    d.take(1.0, "member", p.add(map), &what);
                }
                d
            } else {
                let k = world::boxes(&l, now, map, &mut boxes);
                depths(&boxes[..k], &t, map, world::stands(&l).y, under, &what).rock
            };
            out.rock += (deepest.depth > DEEP) as u32;
            if deepest.depth > out.worst.depth {
                out.worst = deepest;
            }
            if let Some(p) = last
                && l.act == 1
                && p.act == 1
                && l.share as i32 * 2 > 65536 / 4
            {
                out.going += 1;
                let feet = l.pos().add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO));
                let by = world::bound_of(h.kind);
                let rocky = t
                    .around(feet, by)
                    .any(|s| s.outside_at(feet.x, feet.z, feet.y) < by);
                let still = m(l.pos().sub(p.pos()).flat_len()) < 0.002;
                out.stopped += (rocky && still) as u32;
            }
            last = Some(l);
        }
        out
    };
    let mut all = Tally::default();
    let mut lines = Vec::new();
    for h in &HOMES {
        for chased in [false, true] {
            let t = run(h, chased);
            assert!(t.frames > 300, "{}: never woke", h.name);
            lines.push(format!(
                "{} ({}{}): {:.1}% of {} frames in rock, worst {:.2} its {} at {:.0},{:.0} in a {}; stopped {} of {}",
                h.name,
                h.kind,
                if chased { ", chased" } else { "" },
                t.share(t.rock),
                t.frames,
                t.worst.depth,
                t.worst.part,
                t.worst.at.0,
                t.worst.at.1,
                t.worst.doing,
                t.stopped,
                t.going
            ));
            all.add(&t);
        }
    }
    (all, lines)
}

/// Asked by the test above, which holds the Oven's `BredGirth`.
fn nor_on_the_lid() {
    let (on, lines) = on_the_lid();
    println!("on the lid:\n{}", lines.join("\n"));
    let girth = sim::tuning::bred_girth();
    sim::oven::set_scalar(sim::oven::Scalar::BredGirth, 0);
    let (off, was) = on_the_lid();
    sim::oven::set_scalar(sim::oven::Scalar::BredGirth, girth.raw());
    println!("with the rule off:\n{}", was.join("\n"));
    println!(
        "lid: {:.2}% -> {:.2}% in rock, {} of {} -> {} of {} stopped",
        off.share(off.rock),
        on.share(on.rock),
        off.stopped,
        off.going,
        on.stopped,
        on.going
    );
    assert!(off.share(off.rock) > 1.0, "nothing to see up there");
    assert!(on.share(on.rock) <= SHARE, "{}", lines.join("\n"));
}

/// **The test can see the fault**: with the rule off (`BredGirth` nought, the
/// walk there was before it) the kinds that live by the cliffs are in them.
/// Asked by the test itself, before it asks with the rule on: the Oven is
/// the whole program's, so the two may not run side by side.
fn without_the_rule_they_do() {
    let girth = sim::tuning::bred_girth();
    sim::oven::set_scalar(sim::oven::Scalar::BredGirth, 0);
    for kind in [3, 24] {
        let mut t = Tally::default();
        for (way, seed) in [(Way::Rock(0), 3), (Way::Rock(1), 4), (Way::Home(16), 2)] {
            t.add(&run(kind, way, seed, 480));
        }
        assert!(
            t.share(t.rock) > 10.0,
            "kind {kind}: {:.1}%",
            t.share(t.rock)
        );
    }
    sim::oven::set_scalar(sim::oven::Scalar::BredGirth, girth.raw());
}

/// The places a kind is asked: a fighter far off, two chases round its home and
/// three round the big rocks nearest it.
const RUNS: [(Way, i32); 6] = [
    (Way::Far, 0),
    (Way::Home(9), 1),
    (Way::Home(16), 2),
    (Way::Rock(0), 3),
    (Way::Rock(1), 4),
    (Way::Rock(2), 5),
];

#[test]
#[ignore = "prints the whole table; a couple of minutes"]
fn report() {
    if std::env::var("ROCK_OFF").is_ok() {
        sim::oven::set_scalar(sim::oven::Scalar::BredGirth, 0);
    }
    // The plan's tubes, to set the flesh against (`breed::build::flesh`).
    if std::env::var("ROCK_TUBES").is_ok() {
        sim::oven::set_scalar(sim::oven::Scalar::BredFlesh, 0);
    }
    if let Some(v) = std::env::var("ROCK_GIRTH")
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
    {
        sim::oven::set_scalar(sim::oven::Scalar::BredGirth, f(v).raw());
    }
    let frames = std::env::var("ROCK_FRAMES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1500);
    let mut all = Tally::default();
    let head = "kind size  h   |frames rock% land% limb%| worst m part @map doing | stop% jit% | near% chase% blows hurt | by act";
    println!("{head}");
    let only: Option<usize> = std::env::var("ROCK_KIND").ok().and_then(|s| s.parse().ok());
    for kind in (0..KINDS).filter(|k| only.is_none_or(|o| o == *k)) {
        let mut t = Tally::default();
        for (way, seed) in RUNS {
            t.add(&run(kind, way, seed, frames));
        }
        let (len, tall) = world::size_of(kind);
        let g = world::genome_of(kind);
        let acts: Vec<String> = t
            .by_act
            .iter()
            .map(|(k, v)| format!("{k} {} ({:.2})", v.0, v.1))
            .collect();
        let w = |w: &Worst| {
            format!(
                "{:.2} {} @{:.0},{:.0} {}",
                w.depth, w.part, w.at.0, w.at.1, w.doing
            )
        };
        println!(
            "{kind:2}{} {:4.1} {:3.1} |{:5} {:5.1} {:5.1} {:5.1}| R {} L {} l {} | {:4.1} {:4.1} | {:4.1} {:4.1} {:3} {:4} | {}",
            if g.mind.swarm.count > 0 { "s" } else { " " },
            m(len),
            m(tall),
            t.frames,
            t.share(t.rock),
            t.share(t.land),
            t.share(t.limb),
            w(&t.worst),
            w(&t.worst_land),
            w(&t.worst_limb),
            100.0 * t.stopped as f64 / t.going.max(1) as f64,
            100.0 * t.jitter as f64 / t.going.max(1) as f64,
            t.share(t.near),
            t.share(t.chased),
            t.blows,
            t.hurt,
            acts.join(", ")
        );
        all.add(&t);
    }
    let mut close: Vec<_> = all.beside.iter().collect();
    close.sort_by_key(|(_, v)| std::cmp::Reverse(v.0));
    println!("big rocks passed within 1.5 m: map x,z, frames, least gap, size");
    for (k, v) in close.iter().take(30) {
        println!("  {},{}  {}  {:.2}  {}", k.0, k.1, v.0, v.1, v.2);
    }
    println!(
        "ALL frames {} rock {:.2}% land {:.2}% limb {:.2}% stopped {:.2}% ({} of {}) jitter {:.2}% near {:.2}% chased {:.2}% blows {} hurt {}",
        all.frames,
        all.share(all.rock),
        all.share(all.land),
        all.share(all.limb),
        100.0 * all.stopped as f64 / all.going.max(1) as f64,
        all.stopped,
        all.going,
        100.0 * all.jitter as f64 / all.going.max(1) as f64,
        all.share(all.near),
        all.share(all.chased),
        all.blows,
        all.hurt
    );
}

/// The parts' names, so the split into limbs and body can be checked.
#[test]
#[ignore = "a list"]
fn names() {
    let mut seen: BTreeMap<&str, (bool, u32)> = BTreeMap::new();
    for kind in 0..KINDS {
        let a = sim::breed::actor::Actor::new(world::genome_of(kind), V3::ZERO, Fx::ZERO);
        let b = sim::breed::build::body_in(&a.genome, &a.posture);
        for p in b.parts() {
            seen.entry(p.name).or_insert((limb(p.name), 0)).1 += 1;
        }
    }
    println!("{seen:?}");
}

/// **The hunter and the herd**: the Brackenmaw on its loop and its stalk with
/// a fighter far, then chasing one who goes round the shore, and the herd in
/// both.
#[test]
#[ignore = "prints"]
fn the_hunter_and_the_herd() {
    for (name, near) in [("far", false), ("chased", true)] {
        let mut w = sim::replay::Start {
            classes: [Class::Champion; sim::state::MAX_PLAYERS],
            hunt: None,
            arena: Some(sim::arena::ArenaId::UNDERFALL),
            temper: 0,
            seats: 1,
            draft: false,
            dev: false,
            scene: None,
        }
        .tidied()
        .world();
        w.meadow = sim::meadow::Link::OFF;
        sim::underfall::stock_whole(&mut w);
        w.bred.on = false;
        let map = w.map_origin();
        let mut hist: BTreeMap<String, (u32, f64, String)> = BTreeMap::new();
        let (mut frames, mut bad, mut beasts, mut herd) = (0, 0, 0, 0);
        let mut worst = 0.0;
        for n in 0..12000 {
            if near && let Some(b) = w.monsters[0] {
                // Fifteen metres off it, on a ring round the shore.
                let a = n as f64 / 900.0;
                let at = V3::new(
                    f(70.0 * a.cos()).sub(map.x),
                    Fx::ZERO,
                    f(100.0 + 40.0 * a.sin()).sub(map.z),
                );
                let _ = b;
                let y = w
                    .terrain()
                    .floor_below(V3::new(at.x, Fx::from_int(4), at.z));
                w.players[0].pos = V3::new(at.x, y, at.z);
                w.players[0].health = sim::state::max_health();
            }
            w.advance([Input::new(0); 2]);
            let t = w.terrain();
            if let Some(b) = w.monsters[0].filter(|b| b.alive()) {
                frames += 1;
                let sp = b.sp();
                let rig = b.rig();
                let mut at_worst = (0.0, String::new());
                for p in 0..sp.parts.len() {
                    let sh = sp.shape(p);
                    for k in 0..27 {
                        let c = |lo: Fx, hi: Fx, i: i32| {
                            let mid = lo.add(hi).mul(Fx::ratio(1, 2));
                            mid.add(hi.sub(lo).mul(Fx::ratio(2 * (i - 1), 5)))
                        };
                        let q = rig.part_to_world(
                            p,
                            V3::new(
                                c(sh.min.x, sh.max.x, k % 3),
                                c(sh.min.y, sh.max.y, k / 3 % 3),
                                c(sh.min.z, sh.max.z, k / 9),
                            ),
                        );
                        let d = t.near(q, q).map(|s| inside(&s, q)).fold(0.0, f64::max);
                        if d > at_worst.0 {
                            let at = q.add(map);
                            at_worst = (
                                d,
                                format!(
                                    "{} @{:.0},{:.0} {:?}",
                                    sp.parts[p].name,
                                    m(at.x),
                                    m(at.z),
                                    b.doing
                                ),
                            );
                        }
                    }
                }
                if at_worst.0 > DEEP {
                    bad += 1;
                    let part = at_worst.1.split('@').next().unwrap_or("").to_string();
                    let e = hist.entry(part).or_default();
                    e.0 += 1;
                    if at_worst.0 > e.1 {
                        (e.1, e.2) = at_worst.clone();
                    }
                }
                worst = f64::max(worst, at_worst.0);
            }
            for c in w.critters.iter().filter(|c| c.alive()) {
                beasts += 1;
                let p = c.pos.add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO));
                herd += (t.near(p, p).any(|s| inside(&s, p) > DEEP)) as u32;
            }
        }
        println!(
            "{name}: Brackenmaw {bad} of {frames} frames, worst {worst:.2}; herd {herd} of {beasts}"
        );
        for (k, v) in &hist {
            println!("   {k}: {} worst {:.2} {}", v.0, v.1, v.2);
        }
    }
}
