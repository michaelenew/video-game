//! **No bred body is first drawn, vanishes or jumps in front of a player**
//! (`sim::breed::world`; the owner, playing: "I'm still seeing animals kind of
//! pop into existence sometimes").
//!
//! A fighter is walked with real input along the Underfall's three ways and
//! through the Great Wood, and over the Shelf's roof (the worn way, the seep,
//! the crossing to the sinkhole; the run's three among what is there), looking ahead, to either side and back, and every
//! frame each kind's drawn body (`Pool::body_of`: awake or resting) is held
//! against the one drawn a frame before. Counted, inside the screen's cone and
//! nearer than `world::SEEN_FROM`: a body drawn that was not there, one gone
//! that is not dead, and one that has moved or turned further than a body does
//! in a frame. The answer is none.
//!
//! Printed with it: how many resting bodies are in sight at once, and how long
//! a sleeper is left asleep beside a fighter because the four slots are busy.
//! `cargo test --release -p sim --test no_pops -- --nocapture`

use sim::arena::ArenaId;
use sim::breed::world::{self, ALL, Live};
use sim::fixed::Fx;
use sim::tuning::SCREEN_HALF_VIEW;
use sim::underfall::{growth, layout, stops};
use sim::{Class, Input, V3, World, aim};

/// Which way the walker looks, off the way they walk: ahead, right, back, left.
const LOOKS: [(&str, i32, u16); 4] = [
    ("ahead", 0, Input::W),
    ("right", 16384, Input::A),
    ("back", 32768, Input::S),
    ("left", 49152, Input::D),
];

/// How near a fighter is to a sleeper that ought to have woken, metres.
const BESIDE: f32 = 12.0;

fn m(cm: i32) -> Fx {
    Fx::ratio(cm, 100)
}

fn met(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn body(w: &World, kind: usize, ground: &sim::arena::Terrain) -> Option<Live> {
    let high = world::on_the_lid(w);
    w.bred
        .body_of(kind, w.frame as i32, w.map_origin(), ground, high)
}

#[derive(Clone, Copy)]
struct Was {
    live: Live,
    /// Where it stands on the map, and whether that is on a screen.
    at: V3,
    seen: bool,
}

#[derive(Default, Debug)]
struct Tally {
    frames: usize,
    appeared: usize,
    vanished: usize,
    jumped: usize,
    /// Kinds that stood within `BESIDE` of the walker asleep, and the longest
    /// run of frames of it.
    beside: usize,
    longest: usize,
    resting: usize,
    most_resting: usize,
    said: usize,
}

impl Tally {
    fn pops(&self) -> usize {
        self.appeared + self.vanished + self.jumped
    }

    fn say(&mut self, what: std::fmt::Arguments) {
        self.said += 1;
        if self.said <= 6 {
            println!("      {what}");
        }
    }
}

struct Watch {
    was: [Option<Was>; ALL],
    asleep: [usize; ALL],
    counted: [bool; ALL],
    fresh: bool,
}

impl Watch {
    fn new() -> Watch {
        Watch {
            was: [None; ALL],
            asleep: [0; ALL],
            counted: [false; ALL],
            fresh: true,
        }
    }

    fn look(&mut self, w: &World, looks: &[Input], t: &mut Tally) {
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
        let origin = w.map_origin();
        let screens: Vec<_> = (looks.iter().enumerate())
            .map(|(i, look)| aim::on_screen_all(i, *look, &scene))
            .collect();
        let on = |at: V3| {
            screens.iter().enumerate().any(|(i, on_screen)| {
                let away = sim::math::wide_len(at.sub(w.players[i].pos));
                away < Fx::from_int(599) && on_screen(at, SCREEN_HALF_VIEW)
            })
        };
        t.frames += 1;
        let mut resting = 0;
        for kind in world::drawn_in(w.arena) {
            let now = body(w, kind, &ground).map(|live| {
                let at = world::stands(&live);
                Was {
                    live,
                    at: at.add(origin),
                    seen: on(at),
                }
            });
            let slot = w.bred.slot_of(kind);
            let dead = w.bred.slain >> kind & 1 != 0;
            if let Some(n) = now
                && slot.is_none()
            {
                resting += n.seen as usize;
                let near = looks
                    .iter()
                    .enumerate()
                    .any(|(i, _)| met(w.players[i].pos.add(origin).sub(n.at).len()) < BESIDE);
                self.asleep[kind] = if near { self.asleep[kind] + 1 } else { 0 };
                // Two frames: the walker steps after the creatures do.
                if self.asleep[kind] > 2 {
                    t.beside += !self.counted[kind] as usize;
                    self.counted[kind] = true;
                    t.longest = t.longest.max(self.asleep[kind]);
                }
            }
            if !self.fresh {
                match (self.was[kind], now) {
                    (None, Some(n)) if n.seen => {
                        t.appeared += 1;
                        let d = met(n.at.sub(w.players[0].pos.add(origin)).len());
                        t.say(format_args!(
                            "frame {}: kind {kind} appeared {d:.0} m off",
                            w.frame
                        ));
                    }
                    (Some(b), None) if on(b.at.sub(origin)) && !dead => {
                        t.vanished += 1;
                        let d = met(b.at.sub(w.players[0].pos.add(origin)).len());
                        t.say(format_args!(
                            "frame {}: kind {kind} vanished {d:.0} m off",
                            w.frame
                        ));
                    }
                    // On the picture as it is now: a look that has swung off
                    // where it stood shows nobody that it is gone.
                    (Some(b), Some(n)) if (on(b.at.sub(origin)) || n.seen) && n.live.alive() => {
                        // The same record stepped on a frame, or another body
                        // put in its place?
                        let same = n.live.age == b.live.age + 1;
                        let moved = met(sim::math::wide_len(n.at.sub(b.at)));
                        let turned = met(n.live.facing().sub(b.live.facing()));
                        let turned = (turned - turned.round()).abs();
                        let striking = n.live.act == 3 || b.live.act == 3;
                        let jump = if same {
                            !striking && moved > 1.0
                        } else {
                            moved > 0.25 || turned > 0.02
                        };
                        if jump {
                            t.jumped += 1;
                            t.say(format_args!(
                                "frame {}: kind {kind} jumped {moved:.2} m, {:.0} degrees ({}, act {} to {}, on {} to {})",
                                w.frame,
                                turned * 360.0,
                                if same { "stepped" } else { "swapped" },
                                b.live.act,
                                n.live.act,
                                b.live.surface,
                                n.live.surface
                            ));
                        }
                    }
                    _ => {}
                }
            }
            self.was[kind] = now;
        }
        self.fresh = false;
        t.resting += resting;
        t.most_resting = t.most_resting.max(resting);
    }
}

fn arrive(arena: ArenaId) -> World {
    let checkpoint = (arena == ArenaId::WOOD).then_some(0);
    World::arrive(
        [Class::Champion],
        sim::valley::Journey::default(),
        arena,
        checkpoint,
        1,
    )
}

/// Stand the walker at a map point, centimetres, on the ground.
fn put(w: &mut World, at: (i32, i32)) {
    let o = w.map_origin();
    let (x, z) = (m(at.0).sub(o.x), m(at.1).sub(o.z));
    let y = if sim::underfall::is(w.arena) {
        m(growth::height(at.0, at.1)).sub(o.y)
    } else {
        w.terrain().floor_below(V3::new(x, Fx::from_int(500), z))
    };
    let p = &mut w.players[0];
    p.pos = V3::new(x, y, z);
    p.vel = V3::ZERO;
    p.grounded = true;
}

/// Stand the walker on the Shelf's roof at a map point, centimetres.
fn put_up(w: &mut World, at: (i32, i32)) {
    put(w, at);
    let p = &mut w.players[0];
    p.pos.y = Fx::from_int(layout::SHELF_TOP);
    p.fall_over = p.pos.y;
}

/// Walk a line with the look turned `off` the way walked, watching.
fn walk(mut w: World, line: &[(i32, i32)], (off, key): (i32, u16), roof: bool) -> Tally {
    let put = if roof { put_up } else { put };
    let mut t = Tally::default();
    let mut watch = Watch::new();
    put(&mut w, line[0]);
    for goal in &line[1..] {
        let (mut best, mut since) = (f32::MAX, 0);
        for f in 0..3000 {
            let here = w.players[0].pos.add(w.map_origin());
            let (dx, dz) = (m(goal.0).sub(here.x), m(goal.1).sub(here.z));
            let d = met(V3::new(dx, Fx::ZERO, dz).len());
            if d < 1.5 {
                break;
            }
            if d < best - 0.2 {
                (best, since) = (d, f);
            }
            // Held up, or thrown off the way: put on it at the next point,
            // which is a cut and not watched.
            if f - since > 240 || f == 2999 {
                put(&mut w, *goal);
                watch.fresh = true;
                break;
            }
            w.players[0].health = w.players[0].health.max(1000);
            let yaw = (sim::math::atan2_turns(dz, dx).raw() + off) as u16;
            let jump = if f % 90 == 89 { Input::SPACE } else { 0 };
            let input = Input::looking_at(key | jump, yaw, 0);
            w.advance([input]);
            watch.look(&w, &[input], &mut t);
        }
    }
    t
}

fn walks(name: &str, arena: ArenaId, line: &[(i32, i32)]) -> usize {
    walks_from(name, arena, line, None)
}

/// Over the roof, from a frame of the world's clock (the run's score).
fn walks_roof(name: &str, line: &[(i32, i32)], frame: u32) -> usize {
    walks_from(name, ArenaId::UNDERFALL, line, Some(frame))
}

fn walks_from(name: &str, arena: ArenaId, line: &[(i32, i32)], roof: Option<u32>) -> usize {
    let mut pops = 0;
    for (look, off, key) in LOOKS {
        println!("  {name}, looking {look}:");
        let mut w = arrive(arena);
        w.frame = roof.unwrap_or(w.frame);
        let t = walk(w, line, (off, key), roof.is_some());
        println!(
            "    {} frames: {} appeared, {} vanished, {} jumped; resting in sight {} at most, {:.1} mean; \
             {} kinds slept beside the walker, {} frames at the longest",
            t.frames,
            t.appeared,
            t.vanished,
            t.jumped,
            t.most_resting,
            t.resting as f64 / t.frames.max(1) as f64,
            t.beside,
            t.longest,
        );
        assert!(t.frames > 1000, "{name}: hardly walked");
        pops += t.pops();
    }
    println!("{name}: {pops} pops");
    pops
}

#[test]
fn nothing_pops_on_the_main_way() {
    let line = stops::ways();
    assert_eq!(walks("the main way", ArenaId::UNDERFALL, &line), 0);
}

#[test]
fn nothing_pops_on_the_west_way() {
    assert_eq!(
        walks("the west way", ArenaId::UNDERFALL, &layout::WEST_WAY),
        0
    );
}

#[test]
fn nothing_pops_on_the_other_way() {
    assert_eq!(
        walks("the other way", ArenaId::UNDERFALL, &layout::OTHER_WAY),
        0
    );
}

/// From the climb-out along the worn way to the mountain's foot, past the
/// run, at four moments of its round.
#[test]
fn nothing_pops_on_the_roofs_way() {
    use sim::shelf::way;
    let line = [&way::FIRST_LEG[..], &way::TO_MOUNTAIN[1..]].concat();
    let round = sim::shelf::open::run::CYCLE as u32;
    let pops: usize = (0..4)
        .map(|k| walks_roof("the roof's way", &line, k * round / 4))
        .sum();
    assert_eq!(pops, 0);
}

/// From the climb-out to the seep, through the middle of the run, and back up
/// to the way.
#[test]
fn nothing_pops_on_the_way_to_the_seep() {
    let line = [
        (-3820, 57220),
        (-6200, 57350),
        (-13600, 57400),
        (-14500, 53000),
        (-11900, 47000),
        (-15000, 49000),
        (-20600, 50500),
        (-24000, 52500),
        (-26000, 57800),
    ];
    assert_eq!(walks_roof("to the seep", &line, 900), 0);
}

/// Over the plain to the sinkhole, from the climb-out and back by the
/// mountain's side.
#[test]
fn nothing_pops_on_the_crossing_to_the_sinkhole() {
    let line = [
        (-3820, 57220),
        (-5000, 45000),
        (-5200, 30000),
        (-5600, 19500),
        (-8000, 9000),
        (-11200, 8600),
        (-15000, 15000),
        (-19000, 24000),
        (-23000, 34000),
        (-25000, 46000),
        (-26000, 57800),
    ];
    assert_eq!(walks_roof("the crossing", &line, 0), 0);
}

/// From the mountain's thicket down the middle of the plain to the sinkhole,
/// through the quarrel, at four moments of its round.
#[test]
fn nothing_pops_on_the_way_south() {
    let line = [
        (-19000, 60000),
        (-15500, 45000),
        (-13000, 28000),
        (-10800, 11000),
        (-9200, 5000),
    ];
    let round = sim::shelf::open::run::CYCLE as u32;
    let pops: usize = (0..4)
        .map(|k| walks_roof("the way south", &line, k * round / 4))
        .sum();
    assert_eq!(pops, 0);
}

/// In from the Needle, through the homes, and out again: across the seam.
#[test]
fn nothing_pops_in_the_great_wood() {
    let line = [
        (1300, -15_000),
        (-200, -23_000),
        (-5000, -29_600),
        (-10_400, -38_000),
        (-3200, -41_600),
        (11_200, -37_400),
        (9400, -25_400),
        (1600, -25_400),
        (1300, -15_000),
        (1300, -10_000),
    ];
    assert_eq!(walks("the Great Wood", ArenaId::WOOD, &line), 0);
}

/// **Left behind in plain sight, it walks home and lies as it lay**: each of
/// the Underfall's walkers, stood eight metres off its home with the only
/// fighter past `bred_far` and looking at it, keeps its slot until it is back
/// where it rests, and gives it up there with nothing to see.
#[test]
fn a_creature_watched_from_far_off_walks_home_and_lies_as_it_lay() {
    use sim::breed::{Medium, homes};
    let (mut home, mut out) = (0, Vec::new());
    let mut slowest = 0;
    let mut t = Tally::default();
    for kind in 0..world::KINDS {
        let g = world::genome_of(kind);
        // Kind 29 lives on the lookout's land shelf, ten metres across in the lake:
        // eight metres off its home is water, and nothing to walk home across.
        if g.form.medium != Medium::Land || homes::perch(kind).is_some() || kind == homes::LANE_KIND
        {
            continue;
        }
        let mut w = arrive(ArenaId::UNDERFALL);
        w.monsters = Default::default();
        w.meadow = sim::meadow::Link::OFF;
        w.bred.slain = !(1 << kind) & ((1 << world::KINDS) - 1);
        let (x, z) = homes::home(kind);
        put(&mut w, (x * 100, z * 100 - 1000));
        w.advance([Input::default()]);
        let slot = w.bred.slot_of(kind).expect("it woke");
        // Off its home, calm, and the fighter gone to the south of it.
        let lay = w.bred.live[slot];
        // To whichever side it can stand on: a land animal is stopped at water.
        let dry = |off: i32| {
            let ground = w.terrain();
            (0..=4).all(|k| {
                let x = lay.pos().x.add(Fx::ratio(off * k, 4));
                ground
                    .water_depth_at(sim::atlas::lower_land(x, lay.pos().z))
                    .is_none()
            })
        };
        let off = if dry(8) { 8 } else { -8 };
        w.bred.live[slot].x += Fx::from_int(off).raw();
        w.bred.live[slot].brain = Default::default();
        w.bred.live[slot].brain.last = sim::breed::brain::Lean::NO_MOVE;
        w.bred.live[slot].brain.rng = lay.brain.rng;
        put(&mut w, (x * 100, z * 100 - 7600));
        let mut watch = Watch::new();
        let mut done = None;
        for f in 0..60 * 60 {
            let d = lay.pos().sub(w.players[0].pos);
            let look = Input::looking_at(0, sim::math::atan2_turns(d.z, d.x).raw() as u16, 0);
            w.advance([look]);
            watch.look(&w, &[look], &mut t);
            if w.bred.slot_of(kind).is_none() {
                done = Some(f);
                break;
            }
        }
        match done {
            Some(f) => {
                assert!(f > 30, "kind {kind} was put back at once, in sight");
                home += 1;
                slowest = slowest.max(f);
            }
            None => {
                let l = w.bred.live[slot];
                out.push(format!(
                    "kind {kind}, {:.2} m off, act {}, {:?}",
                    met(l.pos().sub(lay.pos()).len()),
                    l.act,
                    l.brain.pursuit
                ));
            }
        }
    }
    println!(
        "{home} walked home and lay down, the slowest in {slowest} frames; still out: {out:?}"
    );
    assert_eq!(t.pops(), 0, "seen going back to rest");
    assert!(home > 20 && out.is_empty(), "still out: {out:?}");
}
