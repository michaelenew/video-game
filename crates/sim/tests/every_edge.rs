//! **Every edge of the climb up the waterfall is a hold** (the owner, playing
//! it, 2026-12-23: "every ledge needs to be grabbable ... a ledge can be
//! grabbed because it's a ledge"). A body is dropped past the rim of every
//! stone of the course from sixteen sides, holding forward: it catches the
//! edge or lands on a stone beside it, and holding on gets it up. Before
//! `Terrain::ledge_near` stopped asking for a hanging body's room, 1128 of
//! these 1964 rims were caught and 974 climbed.

use sim::arena::{Edge, Shape, Solid};
use sim::state::Grip;
use sim::underfall::course::{Sort, course};
use sim::{Class, Fx, Input, V3, World, tuning as t, valley};

const BEARINGS: i32 = 16;

fn cm(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn climb(class: Class) -> World {
    let mut w = World::arrive(
        [class; 2],
        valley::Journey::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        1,
    );
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    w.bred.slain = u64::MAX;
    w
}

/// How far the top round `at` goes along `way`.
fn rim(w: &World, at: V3, way: V3) -> Option<Fx> {
    let ground = w.terrain();
    let mut last = Fx::ZERO;
    for k in 1..400 {
        let r = cm(5 * k);
        let p = at.add(way.scale(r));
        let there = ground.ground_under(V3::new(p.x, at.y.add(cm(30)), p.z));
        if there.raw() < at.y.sub(cm(30)).raw() {
            return Some(last);
        }
        last = r;
    }
    None
}

/// Is a body standing or falling at `at` in rock, by more than a hand?
fn in_rock(w: &World, at: V3) -> bool {
    let r = t::body_radius().sub(cm(10));
    let (lo, hi) = (at.y.add(cm(10)), at.y.add(t::body_height()).sub(cm(10)));
    w.terrain().around(at, r).any(|s| {
        s.min.y.raw() < hi.raw()
            && s.max.y.raw() > lo.raw()
            && s.side_push(at.x, at.z, r, lo, hi).is_some()
    })
}

#[derive(Default)]
struct Count {
    edges: u32,
    caught: u32,
    up: u32,
    beside: u32,
    leaned: u32,
    against: u32,
    /// Rims with a rock standing on them: no room.
    no_room: u32,
    bad: Vec<String>,
}

fn sweep(base: &World) -> Count {
    let mut c = Count::default();
    let o = base.map_origin();
    for (i, s) in course().stands.iter().enumerate() {
        // The pillar's top is under the lookout, which stands on it.
        if s.sort == Sort::Pillar {
            continue;
        }
        // The first rest's shelf is land now (`underfall::shelf`), with R0's own
        // disc buried in its top: its rim is the shelf's steep face, not a stone's edge.
        if sim::underfall::shelf::on(s.at) {
            continue;
        }
        let at = V3::new(cm(s.at.0), cm(s.top), cm(s.at.1)).sub(o);
        for b in 0..BEARINGS {
            let way = V3::from_turns(Fx::from_raw(b * 65536 / BEARINGS));
            let Some(r) = rim(base, at, way) else {
                continue;
            };
            c.edges += 1;
            let mut w = base.clone();
            let p = &mut w.players[0];
            p.pos = at.add(way.scale(r.add(t::body_radius()).add(cm(8))));
            p.pos.y = at.y.sub(cm(80));
            p.vel = V3::ZERO;
            p.grounded = false;
            p.fall_over = p.pos.y;
            p.health = 1000;
            let start = p.pos;
            // Against a rest, a slab stands a hand off its rim, level with it:
            // there is no room there for a body to be falling at all.
            if in_rock(&w, start) {
                c.beside += 1;
                continue;
            }
            let toward = |v: V3| sim::math::atan2_turns(v.z.neg(), v.x.neg()).raw() as u16;
            let name = format!("stone {i} {:?} top {} bearing {b}", s.sort, s.top);
            for _ in 0..60 {
                w.advance([
                    Input::looking_at(Input::W, toward(way), 0),
                    Input::default(),
                ]);
                if w.players[0].ledge.is_some() || w.players[0].grounded {
                    break;
                }
            }
            let p = &w.players[0];
            if !p.ledge.is_some() {
                // On a stone beside it, near enough to step or hop from.
                if p.grounded && p.pos.y.raw() > at.y.sub(cm(190)).raw() {
                    c.beside += 1;
                } else {
                    c.bad.push(format!(
                        "{name}: fell past, now {:.1} under it",
                        f(at.y.sub(p.pos.y))
                    ));
                }
                continue;
            }
            c.caught += 1;
            let held: Edge = p.ledge.edge;
            let depth = t::ledge_depth();
            c.leaned += u32::from(held.out.raw() > 0);
            c.against += u32::from(!w.terrain().hangs_clear(held, depth));
            let room = w.terrain().room_on_top(held);

            // Up, pressing into the face she holds.
            let mut up = w.clone();
            for _ in 0..120 {
                let into = toward(up.players[0].ledge.edge.normal);
                up.advance([Input::looking_at(Input::W, into, 0), Input::default()]);
                if !up.players[0].ledge.is_some() {
                    break;
                }
            }
            let p = &up.players[0];
            if !room {
                c.no_room += 1;
            } else if !p.grounded || p.pos.y.raw() < held.at.y.sub(cm(5)).raw() {
                c.bad.push(format!("{name}: held and not climbed"));
            } else if in_rock(&up, p.pos) {
                c.bad.push(format!("{name}: climbed into rock"));
            } else {
                c.up += 1;
            }

            // A climb out of the water is carried through, not let go of: she
            // has been asked whether it got her up.
            if w.players[0].ledge.grip == Grip::Out {
                continue;
            }
            // And let go of: into the air, never into a stone or up on to one.
            for _ in 0..t::ledge_catch() + 2 {
                w.advance([Input::default(); 2]);
            }
            let from = w.players[0].pos.y;
            for _ in 0..4 {
                let away = toward(held.normal).wrapping_add(1 << 15);
                w.advance([Input::looking_at(Input::W, away, 0), Input::default()]);
            }
            let p = &w.players[0];
            if in_rock(&w, p.pos) || p.pos.y.raw() > from.add(cm(5)).raw() {
                c.bad
                    .push(format!("{name}: let go into rock at {:?}", p.pos));
            }
        }
    }
    c
}

#[test]
fn every_edge_of_the_climb_is_a_hold() {
    let mut bad = Vec::new();
    let movers = sim::class::MOVERS.map(|c| (c.name(), climb(c)));
    let recruit = (Class::Recruit.name(), climb(Class::Recruit));
    for (name, w) in movers.iter().chain([&recruit]) {
        let c = sweep(w);
        println!(
            "{name}: {} rims, {} caught ({} held out by the rock, {} against it), {} climbed, \
             {} with a rock standing on them, {} on a stone beside",
            c.edges, c.caught, c.leaned, c.against, c.up, c.no_room, c.beside
        );
        // The one-minute climb (`underfall::seam`) has a third of the stones.
        let least = if sim::underfall::seam::LAID {
            350
        } else {
            1500
        };
        assert!(c.caught > least, "{name}: only {} caught", c.caught);
        assert!(c.no_room <= 12, "{name}: {} with no room", c.no_room);
        bad.extend(c.bad.iter().map(|b| format!("{name}: {b}")));
    }
    assert!(
        bad.is_empty(),
        "{}:\n{}",
        bad.len(),
        bad[..bad.len().min(20)].join("\n")
    );
}

/// **The stone three of the owner's grabs are asked of, with the one-minute
/// climb laid** (`docs/world/climb27/README.md`): the boulders they were made
/// on are gone (they were a finished stair to a dead end), so they are asked
/// of a flared stone that still stands, up on the lid at map (-98, 550): 3.8 m
/// across the top and 4.8 at its foot, where theirs were 3.97 and 6.51, and
/// 3.79 and 5.02. Each body is put at the same gap off the rim, the same
/// depth under the top and on the same bearing, with its own speed and
/// presses. With the rule before 2026-12-23 (no hanging out from rock that
/// comes out under a rim) none of the three holds on it.
const STAND_IN: (i32, i32, i32) = (-9800, 55000, 20030);

/// The old stone each of those grabs was made on: grab, and where it stood.
const THEIRS: [(usize, (i32, i32)); 3] = [(3, (-83, 56313)), (4, (-83, 56313)), (5, (1801, 56490))];

/// Where grab `i`, made at `at` (map), is made now: the place, and the top a
/// hand must close on there. `None` where its own stone still stands, or it
/// has none to be asked of.
fn moved(base: &World, i: usize, at: V3) -> Option<(V3, Fx)> {
    if !sim::underfall::seam::LAID {
        return None;
    }
    let was = THEIRS.iter().find(|t| t.0 == i)?.1;
    let old = sim::underfall::course::old();
    let theirs = old
        .stands
        .iter()
        .find(|s| s.at == was)
        .expect("their stone");
    let theirs = theirs.solid();
    let o = base.map_origin();
    let (x, z) = (cm(STAND_IN.0).sub(o.x), cm(STAND_IN.1).sub(o.z));
    let now = base
        .terrain()
        .solids()
        .find(|s| {
            let (mx, mz) = s.middle();
            f(mx.sub(x)).abs() < 0.1
                && f(mz.sub(z)).abs() < 0.1
                && f(s.max.y.sub(cm(STAND_IN.2))).abs() < 0.1
        })
        .expect("the stand-in stands where it did");
    let rim = |s: &Solid| match s.shape {
        Shape::Round { top, .. } => top,
        _ => panic!("a round stone"),
    };
    let (mx, mz) = theirs.middle();
    let from = V3::new(at.x.sub(mx), Fx::ZERO, at.z.sub(mz));
    let far = from.flat_len();
    let out = from.scale(rim(&now).add(far.sub(rim(&theirs))).div(far));
    let (nx, nz) = now.middle();
    let under = theirs.max.y.sub(at.y);
    let place = V3::new(nx.add(out.x), now.max.y.sub(under), nz.add(out.z)).add(o);
    Some((place, now.max.y))
}

/// **The owner's own seven grabs that failed** (their replay of 2026-12-23):
/// where they were, how fast, and what they pressed. Three were refused for
/// being a hair inside the rim, four because the boulder held them 22 to 42 cm
/// off it (Underfall's table, `docs/world/ledges21/replay_945483d.tsv`).
#[test]
fn the_owners_failed_grabs_hold() {
    let base = climb(Class::Champion);
    let raw = |v: &str| Fx::from_raw(v.parse().expect("a number"));
    let mut held = Vec::new();
    let mut w = base.clone();
    // The top a hand must close on, where the grab has been moved.
    let mut on = None;
    for line in include_str!("data/owner_ledges.txt").lines() {
        let v: Vec<&str> = line.split(' ').collect();
        match v[0] {
            "#" => {}
            "at" => {
                w = base.clone();
                let mut at = V3::new(raw(v[2]), raw(v[3]), raw(v[4]));
                on = None;
                if let Some((place, top)) = moved(&base, held.len(), at) {
                    (at, on) = (place, Some(top));
                }
                let p = &mut w.players[0];
                p.pos = at.sub(base.map_origin());
                p.vel = V3::new(raw(v[5]), raw(v[6]), raw(v[7]));
                p.grounded = false;
                p.fall_over = p.pos.y;
                held.push((v[1], false));
            }
            _ => {
                let n = |k: usize| v[k].parse::<i32>().expect("a press");
                let press = Input::looking_at(n(0) as u16, n(1) as u16, n(2) as i16);
                w.advance([press, Input::default()]);
                let l = w.players[0].ledge;
                held.last_mut().expect("a start").1 |=
                    l.is_some() && on.is_none_or(|top: Fx| f(l.edge.at.y.sub(top)).abs() < 0.1);
            }
        }
    }
    assert_eq!(held.len(), 7);
    // With the one-minute climb laid the first three have nothing to hold
    // (stones of the old line), nor the last (a crystal that stood on the
    // lookout); the three made on the foot's boulders are asked of
    // [`STAND_IN`].
    let gone = |i: usize| sim::underfall::seam::LAID && !(3..6).contains(&i);
    assert!(
        held.iter().enumerate().all(|(i, h)| gone(i) || h.1),
        "{held:?}"
    );
}
