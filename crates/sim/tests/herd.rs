//! **The herds of the Shelf's plain** (`sim::breed::herd`): what they do about
//! one who comes through and one who strikes them, on real input, and what of
//! them is on a walker's screen.
//! `cargo test --release -p sim --test herd -- --nocapture`

use sim::arena::ArenaId;
use sim::breed::{herd, world as bw};
use sim::shelf::open::run;
use sim::{Class, Fx, Input, V3, World, aim, underfall, valley};

fn m(v: i32) -> Fx {
    Fx::from_int(v)
}
fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn flat(a: V3, b: V3) -> f32 {
    f(sim::math::wide_flat_dist(a, b))
}

/// Three ways over the plain to the sinkhole, metres.
const WAYS: [(&str, &[(i32, i32)]); 3] = [
    ("from the thicket", &[(-190, 600), (-82, 32)]),
    ("from the climb-out", &[(-38, 572), (-50, 450), (-82, 32)]),
    (
        "down the west side",
        // Inside the mountain's foot, by the herd's ground, and round the west of
        // the hole.
        &[(-260, 480), (-240, 300), (-235, 130), (-200, 30), (-95, 26)],
    ),
];
const MOMENTS: i32 = 4;

struct Walk {
    w: World,
    look: Input,
}

/// What of an animal a walker has, this frame.
#[derive(Clone, Copy, Debug)]
struct Has {
    away: f32,
    on: bool,
}

impl Walk {
    fn at(at: (i32, i32), frame: i32) -> Walk {
        let c = [Class::Champion];
        let j = valley::Journey::default();
        let mut w = World::arrive(c, j, ArenaId::UNDERFALL, None, 1);
        w.frame = frame as u32;
        let p = V3::new(m(at.0), m(underfall::layout::SHELF_TOP), m(at.1)).sub(w.map_origin());
        w.players[0].pos = p;
        w.players[0].fall_over = p.y;
        Walk {
            w,
            look: Input::default(),
        }
    }

    fn me(&self) -> V3 {
        self.w.players[0].pos.add(self.w.map_origin())
    }

    fn yaw_to(&self, x: Fx, z: Fx) -> u16 {
        let at = self.me();
        sim::math::atan2_turns(z.sub(at.z), x.sub(at.x)).raw() as u16
    }

    fn step(&mut self, keys: u16, yaw: u16) {
        self.look = Input::looking_at(keys, yaw, 0);
        self.w.advance([self.look]);
    }

    /// After the nearest of them, swinging every so often, or standing.
    fn chase(&mut self, kind: usize, on: bool) {
        let mut at = [V3::ZERO; 255];
        let n = members(self, kind, &mut at);
        let him = self.w.players[0].pos;
        let near = at[..n]
            .iter()
            .min_by_key(|p| sim::math::wide_flat_dist(**p, him).raw());
        let near = near.copied().unwrap_or(him);
        let to = near.add(self.w.map_origin());
        let yaw = self.yaw_to(to.x, to.z);
        let far = flat(near, him) > 2.0;
        let mut keys = 0;
        if on && far {
            keys |= Input::W;
        }
        if on && self.w.frame % 40 < 4 {
            keys |= Input::LEFT;
        }
        self.step(keys, yaw);
    }

    fn body(&self, kind: usize) -> Option<bw::Live> {
        let (w, g) = (&self.w, self.w.terrain());
        w.bred
            .body_of(kind, w.frame as i32, w.map_origin(), &g, true)
    }

    fn has(&self, kind: usize) -> Option<Has> {
        let l = self.body(kind)?;
        let w = &self.w;
        let ground = w.terrain();
        let scene = aim::Scene {
            stones: &[None; sim::stones::MAX_STONES],
            players: &w.players,
            effects: &w.effects,
            quarry: &w.monsters,
            critters: &w.critters,
            bred: aim::BredView::NONE,
            arena: &ground,
        };
        let up = l.pos().add(V3::new(Fx::ZERO, m(2), Fx::ZERO));
        Some(Has {
            away: f(sim::math::wide_flat_dist(l.pos(), w.players[0].pos)),
            on: aim::in_view(0, self.look, up, sim::tuning::SCREEN_HALF_VIEW, &scene),
        })
    }
}

#[derive(Default, Debug)]
struct Tally {
    frames: i32,
    /// On his screen in the open, within 30, 50 and 80 m.
    on: [i32; 3],
    /// The longest unbroken within 50 m.
    long: i32,
    nearest: f32,
    hurt: i32,
    each: Vec<i32>,
}

fn cross(way: &[(i32, i32)], frame: i32, kind: usize) -> Tally {
    let mut k = Walk::at(way[0], frame);
    let mut t = Tally {
        nearest: f32::MAX,
        ..Default::default()
    };
    let mut run = 0;
    let (mut was, mut aside, mut tries) = (k.me(), 0, 0);
    for &(x, z) in &way[1..] {
        for held in 1..9000 {
            let at = k.me();
            if f(sim::math::wide_flat_dist(at, V3::new(m(x), at.y, m(z)))) < 2.0 {
                break;
            }
            assert!(held < 8999, "stuck at {at:?}");
            let hop = if held % 90 > 80 { Input::SPACE } else { 0 };
            t.hurt += 1000.min(k.w.players[0].health.max(0)) - 1000;
            k.w.players[0].health = 1000;
            let mut yaw = k.yaw_to(m(x), m(z));
            // Round a rock he is held up by.
            if held % 60 == 0 {
                aside = if flat(at, was) < 3.0 { 45 } else { 0 };
                tries = if aside > 0 { tries + 1 } else { 0 };
                // (A pocket of the mountain's tumble: ten metres on.)
                if tries > 3 {
                    let to = V3::new(m(x), at.y, m(z)).sub(at);
                    let on = sim::math::wide_normalized(to).scale(m(10));
                    let p = &mut k.w.players[0].pos;
                    *p = p.add(V3::new(on.x, Fx::ZERO, on.z));
                    p.y = m(underfall::layout::SHELF_TOP);
                }
                was = at;
            }
            if aside > 0 {
                aside -= 1;
                yaw = yaw.wrapping_add(16384);
            }
            k.step(Input::W | hop, yaw);
            t.frames += 1;
            let Some(h) = k.has(kind) else { continue };
            t.nearest = t.nearest.min(h.away);
            for (o, far) in t.on.iter_mut().zip([30.0, 50.0, 80.0]) {
                *o += (h.on && h.away <= far) as i32;
            }
            run = if h.on && h.away <= 50.0 { run + 1 } else { 0 };
            t.long = t.long.max(run);
            if t.frames % 300 == 0 {
                t.each.push(h.away as i32 * if h.on { 1 } else { -1 });
            }
        }
    }
    t
}

/// **What a walker has of it** along one of the ways, from a few moments.
fn measure(kind: usize, (name, way): (&str, &[(i32, i32)])) -> i32 {
    let seen;
    {
        let (mut three, mut longs, mut secs) = (0, Vec::new(), [0; 3]);
        for k in 0..MOMENTS {
            let t = cross(way, k * run::CYCLE / MOMENTS, kind);
            three += (t.long >= 180) as i32;
            longs.push(t.long);
            for (s, o) in secs.iter_mut().zip(t.on) {
                *s += o;
            }
            if k == 0 {
                println!(
                    "  {name} {k}: {} s, on {:?} s, longest {} s, nearest {:.0} m, hurt {}\n    every 5 s (minus: off the screen): {:?}",
                    t.frames / 60,
                    t.on.map(|o| o / 60),
                    t.long / 60,
                    t.nearest,
                    t.hurt,
                    t.each
                );
            }
        }
        seen = three;
        longs.sort();
        println!(
            "{name}: {three} of {MOMENTS} have it within 50 m on the screen for 3 s unbroken; \
             the longest {} to {} s, middle {}; mean seconds within 30/50/80 m {:?}",
            longs[0] / 60,
            longs[longs.len() - 1] / 60,
            longs[longs.len() / 2] / 60,
            secs.map(|s| s / 60 / MOMENTS)
        );
    }
    seen
}

/// The members of a herd now, and which way he is.
fn members(k: &Walk, kind: usize, out: &mut [V3; 255]) -> usize {
    let l = k.body(kind).unwrap();
    bw::swarm_members(&l, k.w.frame as i32, &k.w.terrain(), out)
}

const HERDS: [usize; 2] = [herd::CLIMB_OUT, herd::MOUNTAIN];

fn home(kind: usize) -> (i32, i32) {
    sim::shelf::open::fauna::home(kind).expect("a herd of the plain")
}

/// A hunter can reach the straggler midway up the bank at the
/// climb-out. Every member has a target on its own ground, even while
/// parting and leaping. The middle stands several metres below some.
#[test]
fn shelf_contacts_follow_the_drawn_members_up_the_bank() {
    let kind = herd::CLIMB_OUT;
    let mut k = beside(kind);
    let mut feet = [V3::ZERO; 255];
    let mut balls = [(V3::ZERO, Fx::ZERO); bw::MAX_BALLS];
    let mut shot = false;
    for _ in 0..120 {
        let l = k.body(kind).unwrap();
        let n = members(&k, kind, &mut feet);
        let hits = bw::balls_in(
            &l,
            k.w.frame as i32,
            k.w.map_origin(),
            &k.w.terrain(),
            &mut balls,
        );
        assert_eq!(hits, n);
        for (&foot, &(centre, radius)) in feet[..n].iter().zip(&balls[..n]) {
            assert_eq!(centre.sub(foot), V3::Y.scale(radius.mul(Fx::ratio(1, 2))));
            if !shot && foot.y.sub(l.pos().y) > sim::tuning::herd_long_each() {
                // A shot from above aimed straight at the visible animal
                // must meet it without continuing down to the herd centre.
                let path = aim::Path {
                    from: centre.add(V3::Y.scale(radius.add(radius))),
                    to: centre,
                };
                let ground = k.w.terrain();
                let stones = sim::stones::gather(&k.w.players);
                let scene = k.w.scene(&stones, &ground);
                let targets = aim::Targets::none().quarry(true);
                let met = aim::first_along(path, Fx::ZERO, 0, &scene, targets);
                assert!(
                    matches!(met, Some(aim::Contact::Bred { slot, .. })
                    if Some(slot) == k.w.bred.slot_of(kind)),
                    "met {met:?}"
                );
                shot = true;
            }
        }
        k.chase(kind, true);
    }
    assert!(shot, "expected an uphill straggler");
}

/// **A herd parts and closes**: run through it, few of its members are ever
/// within reach of him and none jumps, he takes no harm, and behind him they stand
/// where they stood.
#[test]
fn a_herd_parts_for_a_walker_and_closes_behind_him() {
    for kind in HERDS {
        let (x, z) = home(kind);
        let mut k = Walk::at((x + 3, z + 60), 0);
        k.w.bred.slain = !(1 << kind);
        let (mut was, mut at) = ([V3::ZERO; 255], [V3::ZERO; 255]);
        let (mut jump, mut most, mut close, mut brush) = (0.0f32, 0, f32::MAX, 0);
        for t in 0..1200 {
            let yaw = k.yaw_to(m(x), m(z - 60));
            let keys = if k.me().z > m(z - 55) { Input::W } else { 0 };
            k.step(keys, yaw);
            let n = members(&k, kind, &mut at);
            let him = k.w.players[0].pos;
            let within = |r: f32| (0..n).filter(|&i| flat(at[i], him) < r).count();
            brush = brush.max(within(2.0));
            most = most.max(within(12.0));
            if t > 0 {
                jump = (0..n).fold(jump, |j, i| j.max(flat(at[i], was[i])));
            }
            close = close.min(flat(k.body(kind).unwrap().pos(), him));
            was = at;
        }
        println!(
            "{kind}: {brush} at once within 2 m, middle {close:.1} m, most within 12 m {most}, furthest step {jump:.2} m"
        );
        assert!(
            close < 4.0 && most * 2 > herd::many() as usize,
            "he did not go through them"
        );
        assert!(brush <= 6 && jump < 0.9, "{brush} {jump}");
        assert_eq!(k.w.players[0].health, 1000, "a herd starts no fight");
    }
}

/// **Struck, it scatters and comes together**: he walks into it, strikes it once
/// and stands. Those round him burst away and none jumps, it never fights back,
/// and it stands as close about its middle at the end as it did before.
#[test]
fn a_struck_herd_scatters_and_comes_together_again() {
    for kind in HERDS {
        let mut k = beside(kind);
        let n = members(&k, kind, &mut [V3::ZERO; 255]);
        let (mut was, mut at) = ([V3::ZERO; 255], [V3::ZERO; 255]);
        let about = |k: &Walk, at: &[V3]| {
            let mid = k.body(kind).unwrap().pos();
            at.iter().map(|p| flat(*p, mid)).sum::<f32>() / at.len() as f32
        };
        members(&k, kind, &mut was);
        let before = about(&k, &was[..n]);
        let full = k.body(kind).unwrap().health;
        let (mut struck, mut jump, mut round, mut left) = (None, 0.0f32, 0, usize::MAX);
        let mut inside = false;
        for t in 0..700 {
            // In among them first: a straggler struck alone has nobody round it.
            let mid = k.body(kind).unwrap().pos();
            inside |= flat(mid, k.w.players[0].pos) < 4.0;
            if inside {
                k.chase(kind, struck.is_none());
            } else {
                let to = mid.add(k.w.map_origin());
                let yaw = k.yaw_to(to.x, to.z);
                k.step(Input::W, yaw);
            }
            members(&k, kind, &mut at);
            jump = (0..n).fold(jump, |j, i| j.max(flat(at[i], was[i])));
            let him = k.w.players[0].pos;
            let by = (0..n).filter(|&i| flat(at[i], him) < 8.0).count();
            if struck.is_none() && k.body(kind).unwrap().health < full {
                (struck, round) = (Some(t), by);
            }
            if struck.is_some_and(|s| t <= s + 60) {
                left = left.min(by);
            }
            was = at;
        }
        let after = about(&k, &at[..n]);
        println!(
            "{kind}: struck at {struck:?}; within 8 m of him {round}, then {left}; about its middle \
             {before:.1} m, at the end {after:.1}; furthest step {jump:.2} m"
        );
        assert!(struck.is_some(), "never struck");
        assert!(
            round >= 4 && left * 2 <= round,
            "it did not scatter: {round} {left}"
        );
        assert!(jump < 0.9, "one jumped {jump}");
        assert!((after - before).abs() < 0.8, "still apart");
        assert_eq!(k.w.players[0].health, 1000, "it fought back");
    }
}

/// **It is not finished in a moment**: chased through and struck at every chance
/// by a Champion's sword, it lasts some seconds, and it does not fight.
#[test]
fn a_herd_takes_some_killing() {
    for kind in HERDS {
        let mut k = beside(kind);
        let mut first = None;
        let full = k.body(kind).unwrap().health;
        let mut was = [V3::ZERO; 255];
        let dead = (0..3600).find(|&t| {
            members(&k, kind, &mut was);
            k.chase(kind, true);
            let l = k.body(kind).unwrap();
            if first.is_none() && l.health < full {
                first = Some(t);
            }
            l.health <= 0
        });
        // Killed scattered, they lie where they were.
        k.step(0, 0);
        k.step(0, 0);
        let mut lie = [V3::ZERO; 255];
        let l = k.body(kind).unwrap();
        let n = bw::swarm_fallen(&l, &k.w.terrain(), &mut lie);
        assert_eq!(n, herd::many() as usize, "lie there");
        let moved = (0..n).fold(0.0f32, |f, i| f.max(flat(lie[i], was[i])));
        println!(
            "{kind}: struck at {first:?}, dead at {dead:?}; one lies {moved:.2} m from where it was"
        );
        assert!(moved < 0.9, "one lies {moved} m from where it was");
        let (first, dead) = (first.unwrap(), dead.expect("it can be killed"));
        assert!(dead - first > 240, "{}", dead - first);
        assert_eq!(k.w.players[0].health, 1000, "it fought back");
    }
}

/// A Champion two dozen metres from a herd, with nothing else awake.
fn beside(kind: usize) -> Walk {
    let (x, z) = home(kind);
    let mut k = Walk::at((x, z + 24), 0);
    k.w.bred.slain = !(1 << kind);
    k.step(0, 0);
    k
}

/// **Each is on the screen of whoever goes the way it is by**, within 50 m and for
/// three seconds unbroken, whenever they set out.
#[test]
fn a_walker_has_the_herds() {
    assert_eq!(measure(herd::CLIMB_OUT, WAYS[1]), MOMENTS);
    assert_eq!(measure(herd::MOUNTAIN, WAYS[2]), MOMENTS);
}

/// **A herd stands loose**: no two in one another, and some well outside the rest.
#[test]
fn a_herd_stands_loose_with_stragglers() {
    for kind in HERDS {
        let k = beside(kind);
        let mut at = [V3::ZERO; 255];
        let n = members(&k, kind, &mut at);
        let mid = k.body(kind).unwrap().pos();
        let mut close = f32::MAX;
        for i in 0..n {
            for j in 0..i {
                close = close.min(flat(at[i], at[j]));
            }
        }
        let mut far: Vec<f32> = at[..n].iter().map(|p| flat(*p, mid)).collect();
        far.sort_by(f32::total_cmp);
        println!("{kind}: nearest two {close:.1} m; out from the middle {far:.0?}");
        assert!(close > 1.6, "two stand in one another: {close}");
        assert!(far[n - 3] > 1.6 * far[n / 2], "no stragglers: {far:?}");
    }
}
