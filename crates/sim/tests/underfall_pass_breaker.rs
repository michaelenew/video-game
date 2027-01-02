//! **The pass breaker in the pit**: the quarry itself (`breed::quarry`), laid
//! into the Underfall's basin, kept awake, and driven by a clock that is a
//! function of the Recruit's time in the pit (`sim::underfall::clock`).
//!
//! What is judged here, in order: the real animal lives in the pit (awake,
//! over the basin and over the lake, leaving the floor as it was, leaving the
//! world as big as it was); the clock (three passes that shrink, then the
//! hunt; never shown as a timer; never a blow before the hunt); what a
//! Recruit can do about it, as numbers (`fairness_*`, printed, with the
//! bounds they hold to).

use sim::arena::ArenaId;
use sim::breed::quarry::{self, Doing, Tail};
use sim::math::{atan2_turns, wide_flat_dist};
use sim::underfall::clock::{self, PASSES};
use sim::{Class, Fx, Input, V3, World, valley};

fn world() -> World {
    let mut w = World::arrive(
        [Class::Champion, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.recruited(0);
    // Only the pass breaker is in the pit: the herd and the hunter are not
    // what is being judged.
    w.bred.on = true;
    w.bred.slain = u64::MAX;
    w
}

/// A point of the map, as this world's own frame has it, on the pit's floor
/// (the lower land: from a thousand metres up it is the bowl's).
fn at_map(w: &World, x: i32, z: i32) -> V3 {
    let o = w.map_origin();
    let t = w.terrain();
    let (x, z) = (Fx::from_int(x).sub(o.x), Fx::from_int(z).sub(o.z));
    V3::new(x, t.floor_below(t.over_the_lower(x, z)), z)
}

fn toward(from: V3, to: V3) -> u16 {
    atan2_turns(to.z.sub(from.z), to.x.sub(from.x)).raw() as u16
}

fn metres(v: Fx) -> f32 {
    v.to_f32_for_render()
}

/// Has the Recruit fallen this frame: dead, or woken again at the wake (the
/// pit's own death gives them their health back on the Lip).
fn fell(hp: i32, w: &World) -> bool {
    w.players[0].health <= 0 || w.players[0].health > hp
}

fn the_quarry(w: &World) -> Option<usize> {
    w.bred.live.iter().position(|l| quarry::is(l) && l.alive())
}

/// The floor, sampled over the pit, as it is now.
fn floor_sample(w: &World) -> Vec<Fx> {
    let t = w.terrain();
    let mut out = Vec::new();
    for x in (-150..=150).step_by(30) {
        for z in (90..=540).step_by(30) {
            let p = at_map(w, x, z);
            out.push(t.still_at(p));
            out.push(t.relief_at(p));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 1. The real animal, laid into the pit
// ---------------------------------------------------------------------------

/// Laid in the basin and left, with the Recruit a long way off: it is not
/// rested by the pool, it goes after the Recruit, surfaces, and the floor and
/// the world are what they were.
#[test]
fn it_stays_awake_swims_surfaces_and_leaves_the_floor_alone() {
    let mut w = world();
    let floor = floor_sample(&w);
    let size = std::mem::size_of::<World>();
    let root = at_map(&w, 53, 330);
    w.players[0].pos = at_map(&w, 53, 230);
    w.bred.live[0] = quarry::born(root, 7, 1);
    assert!(
        !w.roof_intact(),
        "a quarry that is not baited does not lift the roof"
    );
    let mut doings = Vec::new();
    let mut nearest = Fx::MAX;
    for _ in 0..60 * 60 {
        let hp = w.players[0].health;
        w.advance([Input::default()]);
        if fell(hp, &w) {
            // Nobody left in the pit: it goes under for good (`clock`).
            break;
        }
        let l = w.bred.live[0];
        assert!(
            quarry::is(&l) && l.alive(),
            "the pool rested the quarry at frame {} ({:?}, age {:?}, kind {}, health {})",
            w.frame,
            doings,
            w.heave.pit_age(),
            l.kind,
            l.health
        );
        let d = Tail::of(&l).doing();
        if doings.last() != Some(&d) {
            doings.push(d);
        }
        nearest = nearest.min(wide_flat_dist(l.pos(), w.players[0].pos));
        assert!(!w.roof_intact());
    }
    println!(
        "doings {doings:?}, nearest {:.1} m, world {size} bytes",
        metres(nearest)
    );
    assert!(doings.contains(&Doing::Burst), "it never came up");
    assert!(
        nearest < Fx::from_int(25),
        "it did not swim after the Recruit"
    );
    assert_eq!(size, std::mem::size_of::<World>());
    assert!(size <= 27 * 1024, "the world is over its ceiling");
    // Its breaking out is the quarry's, not the ground's: the pit's floor is
    // what it was.
    assert_eq!(floor, floor_sample(&w), "the pit's floor changed under it");
}

/// Over the lake and across it: the floor it reads is the lake bed's, and it
/// goes on to the shore the Recruit is standing on.
#[test]
fn it_crosses_the_lake_on_the_bed() {
    let mut w = world();
    let root = at_map(&w, 0, 420);
    w.players[0].pos = at_map(&w, -110, 420);
    w.bred.live[0] = quarry::born(root, 7, 1);
    let t = w.terrain();
    let wet = |p: V3| t.water_depth_at(sim::atlas::lower_land(p.x, p.z)).is_some();
    assert!(wet(root), "the test's root is not in the lake");
    let mut wet_frames = 0;
    for _ in 0..60 * 12 {
        w.advance([Input::default()]);
        let l = w.bred.live[0];
        assert!(l.alive());
        let floor = w.terrain().still_at(l.pos());
        if !matches!(Tail::of(&l).doing(), Doing::Under) {
            break;
        }
        assert_eq!(l.pos().y, floor, "not on the bed");
        if wet(l.pos()) {
            wet_frames += 1;
        }
    }
    let d = wide_flat_dist(w.bred.live[0].pos(), w.players[0].pos);
    println!(
        "{wet_frames} frames over water, {:.1} m from the Recruit",
        metres(d)
    );
    assert!(wet_frames > 60 * 3, "it did not swim the lake");
    assert!(d < Fx::from_int(21), "it did not come across");
}

/// Rollback: the same inputs make the same world, and a world copied part of
/// the way and stepped on is the same world again.
#[test]
fn it_is_deterministic_and_rolls_back() {
    let run = |copy_at: Option<usize>| {
        let mut w = world();
        let root = at_map(&w, 53, 330);
        w.players[0].pos = at_map(&w, 53, 280);
        w.bred.live[0] = quarry::born(root, 7, 1);
        let mut copy = None;
        for f in 0..60 * 30 {
            if Some(f) == copy_at {
                copy = Some(w.clone());
            }
            let look = if f % 90 < 45 { Input::W } else { 0 };
            w.advance([Input::aimed(look, toward(w.players[0].pos, root))]);
        }
        (w, copy)
    };
    let (a, _) = run(None);
    let (b, copy) = run(Some(700));
    assert_eq!(a.checksum(), b.checksum());
    let mut c = copy.unwrap();
    for f in 700..60 * 30 {
        let look = if f % 90 < 45 { Input::W } else { 0 };
        let root = at_map(&c, 53, 330);
        c.advance([Input::aimed(look, toward(c.players[0].pos, root))]);
    }
    assert_eq!(
        a.checksum(),
        c.checksum(),
        "a re-simulated stretch diverged"
    );
}

// ---------------------------------------------------------------------------
// 2. The clock
// ---------------------------------------------------------------------------

#[test]
fn the_schedule_is_generous_and_closes_up() {
    assert!(
        PASSES[0].at >= 60 * 60,
        "the first pass is in the first minute"
    );
    for k in 1..PASSES.len() {
        let gap = |k: usize| PASSES[k].at - (PASSES[k - 1].at + clock::frames(&PASSES[k - 1]));
        assert!(PASSES[k].at > PASSES[k - 1].at + clock::frames(&PASSES[k - 1]));
        if k > 1 {
            assert!(gap(k) < gap(k - 1), "the gaps do not shrink");
        }
        assert!(
            PASSES[k].ahead < PASSES[k - 1].ahead,
            "each pass is not nearer"
        );
    }
    // No two windows touch, and the hunt is after them.
    for age in 0..clock::hunt_from() + 10 {
        let n = PASSES
            .iter()
            .filter(|p| age >= p.at && age <= p.at + clock::frames(p))
            .count();
        assert!(n <= 1);
    }
    let secs = |f: u32| f as f32 / 60.;
    println!(
        "passes at {:?} s, each {:.1} s long; the hunt from {:.0} s",
        PASSES.map(|p| secs(p.at)),
        secs(clock::frames(&PASSES[0])),
        secs(clock::hunt_from())
    );
}

/// What the Recruit does while the clock runs, if it does nothing: a record
/// of where the quarry is and when.
struct Log {
    /// Per pass: the nearest the root came, the furthest it was when it
    /// set out, frames out, and the longest straight run of its track.
    passes: Vec<(f32, f32, u32)>,
    first_seen: Option<u32>,
    first_blow: Option<u32>,
    died: Option<u32>,
    gaps_between: bool,
    hp: i32,
}

fn standing_recruit(seconds: u32, floor: bool) -> Log {
    let mut w = world();
    if floor {
        w.players[0].pos = at_map(&w, 53, 250);
    }
    let mut out = Log {
        passes: vec![(f32::MAX, 0., 0); PASSES.len()],
        first_seen: None,
        first_blow: None,
        died: None,
        gaps_between: true,
        hp: 0,
    };
    let start = w.players[0].pos;
    let mut age_at_wake = None;
    for f in 0..60 * seconds {
        let hp = w.players[0].health;
        w.advance([Input::default()]);
        let Some(age) = w.heave.pit_age() else {
            continue;
        };
        age_at_wake.get_or_insert(f);
        let q = the_quarry(&w);
        if w.players[0].health < hp && out.first_blow.is_none() {
            out.first_blow = Some(age);
        }
        if fell(hp, &w) && out.died.is_none() {
            out.died = Some(age);
        }
        if let Some(s) = q {
            out.first_seen.get_or_insert(age);
            let d = metres(wide_flat_dist(w.bred.live[s].pos(), start));
            if let Some((k, _)) = clock::window(age) {
                let e = &mut out.passes[k];
                e.0 = e.0.min(d);
                e.1 = e.1.max(d);
                e.2 += 1;
            }
        } else if age > PASSES[0].at && age < clock::hunt_from() {
            // Between passes it is not there.
            if clock::window(age).is_none() {
                continue;
            }
        }
        if q.is_some() && clock::window(age).is_none() && age < clock::hunt_from() {
            out.gaps_between = false;
        }
    }
    out.hp = w.players[0].health;
    out
}

#[test]
fn three_passes_then_the_hunt_and_no_blow_before_it() {
    let log = standing_recruit(60 * 4 + 40, true);
    let secs = |f: u32| f as f32 / 60.;
    println!(
        "first seen {:?} s; first blow {:?} s; died {:?} s; passes (nearest m, furthest m, frames) {:?}",
        log.first_seen.map(secs),
        log.first_blow.map(secs),
        log.died.map(secs),
        log.passes
    );
    assert!(
        log.first_seen.unwrap() >= PASSES[0].at,
        "seen before the first pass"
    );
    assert!(log.gaps_between, "it was out between the passes");
    // The first a long way off; the second nearer; the third across the way.
    // Its axis is 20 m (`clock::PASS_EDGE`) past the near edge of its earth.
    assert!(log.passes[0].0 >= 60.0, "the first pass was not far off");
    assert!(log.passes[1].0 < log.passes[0].0);
    assert!(log.passes[2].0 < log.passes[1].0);
    assert!(log.passes[2].0 <= 35.0, "the third does not cross the way");
    // Passes are laid to miss: nobody who stands is struck in them.
    let blow = log
        .first_blow
        .expect("the hunt never struck a Recruit who stood still");
    assert!(blow > clock::hunt_from(), "a blow in a pass");
}

/// The hunt is the real animal's and unsoftened: a Recruit who stands in the
/// pit is killed.
#[test]
fn a_recruit_who_waits_is_killed() {
    let log = standing_recruit(60 * 6, true);
    let died = log
        .died
        .expect("a Recruit who stood still for six minutes lived");
    println!(
        "a standing Recruit died at {:.0} s into the pit",
        died as f32 / 60.
    );
    assert!(died > clock::hunt_from());
}

/// The clock runs off the Recruit's wake and does nothing elsewhere: no pass
/// where there is no pit clock (a Champion's world, the bowl).
#[test]
fn nothing_comes_where_there_is_no_clock() {
    let mut w = World::arrive(
        [Class::Champion, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.bred.on = true;
    w.bred.slain = u64::MAX;
    for _ in 0..60 * 100 {
        w.advance([Input::default()]);
        assert!(the_quarry(&w).is_none());
    }
}

/// **The clock is the pit's own**: a Recruit on the Underfall's map but out
/// of the pit's ground (the bowl's camp, the Harrowgate fire, the far plain)
/// never gets a pass or the pursuit; one in the pit does.
#[test]
fn the_clock_runs_only_in_the_pit() {
    let far = [(-5200, 59200), (-5750, 57900), (900, 1400), (0, 2200)];
    // The four are four worlds that share nothing, so they run in four
    // threads (2027-01-02: 44 s in one); each still has its full 300 s,
    // which is past the hunt (`hunt_from`, 200 s) and the four minutes a
    // Recruit who dawdles lives.
    std::thread::scope(|scope| {
        for (x, z) in far {
            scope.spawn(move || {
                let mut w = world();
                w.players[0].pos = at_map(&w, x, z);
                let hp = w.players[0].health;
                for _ in 0..60 * 300 {
                    w.advance([Input::default()]);
                    assert!(the_quarry(&w).is_none(), "a pass came at ({x}, {z})");
                }
                assert!(w.players[0].health >= hp, "struck at ({x}, {z})");
            });
        }
        // And in the pit the first pass comes (at 75 s): no need to wait on
        // for the rest, which `three_passes_then_the_hunt...` watches.
        scope.spawn(|| {
            let log = standing_recruit(60 * 90, true);
            assert!(log.first_seen.is_some(), "no pass in the pit");
        });
    });
}

// ---------------------------------------------------------------------------
// 3. What a Recruit can do about it, as numbers
// ---------------------------------------------------------------------------

/// The Recruit on the western plain at map (-100, 150), with 250 m of clear
/// floor south of it to run down, and the quarry under the
/// ground `d` metres north of it, under way.
fn hunted(d: i32) -> World {
    let mut w = world();
    w.players[0].pos = at_map(&w, -100, 150);
    let root = at_map(&w, -100, 150 - d);
    w.bred.live[0] = quarry::born(root, 7, 1);
    w
}

fn doing(w: &World) -> Doing {
    Tail::of(&w.bred.live[0]).doing()
}

/// A dodge away from the root, aimed at it.
fn dodge_away(w: &World) -> Input {
    let root = w.bred.live[0].pos();
    Input::aimed(Input::SHIFT | Input::S, toward(w.players[0].pos, root))
}

/// Walk away from the root at the Recruit's own pace.
fn run_away(w: &World) -> Input {
    let root = w.bred.live[0].pos();
    let me = w.players[0].pos;
    // Aim at the root and walk backwards, so that the look stays on it.
    Input::aimed(Input::S, toward(me, root))
}

#[test]
fn fairness_numbers() {
    // The quarry's own numbers, as tuned.
    let (swim, run) = (sim::tuning::quarry_swims(), sim::tuning::move_speed());
    println!(
        "swim {:.1} m/s, Recruit walk {:.1} m/s, dodge {:.1} m/s for {} frames ({} invulnerable), warning {} frames, burst radius {:.1} m, comes up at {:.0} m, stays under {} frames",
        metres(swim),
        metres(run),
        metres(sim::tuning::dodge_speed()),
        sim::tuning::dodge_frames(),
        sim::tuning::dodge_iframes(),
        sim::tuning::quarry_warns(),
        metres(sim::tuning::quarry_thick().mul(Fx::ratio(3, 2))),
        metres(sim::tuning::quarry_comes_up()),
        sim::tuning::quarry_stays_under(),
    );
    // Each kind of blow, found as it starts, the Recruit standing 20 m off:
    // the delay (frames after the blow's first frame) at which a dodge away
    // lets it miss, against one that never dodges.
    for wanted in [Doing::Slam, Doing::Sweep] {
        let mut w = hunted(20);
        let mut started = None;
        for f in 0..60 * 60 {
            w.advance([Input::default()]);
            if doing(&w) == wanted && Tail::of(&w.bred.live[0]).frame() == 1 {
                started = Some(f);
                break;
            }
        }
        started.unwrap_or_else(|| panic!("no {wanted:?} in a minute"));
        let hp = w.players[0].health;
        let cost = |delay: Option<u32>| {
            let mut v = w.clone();
            for i in 0..240u32 {
                let input = if Some(i) == delay {
                    dodge_away(&v)
                } else {
                    Input::default()
                };
                v.advance([input]);
            }
            hp - v.players[0].health
        };
        let none = cost(None);
        let mut safe = Vec::new();
        for delay in 0..120u32 {
            if cost(Some(delay)) == 0 {
                safe.push(delay);
            }
        }
        assert!(none > 0, "{wanted:?} does not cost a Recruit who stands");
        assert!(
            safe.len() >= 5,
            "{wanted:?} leaves a dodge too small a window: {safe:?}"
        );
        let (lo, hi) = (safe.first().copied(), safe.last().copied());
        println!(
            "{wanted:?}: costs {none} standing; a dodge started {lo:?}..={hi:?} frames after it begins misses it ({} of 120 delays)",
            safe.len()
        );
    }
}

#[test]
fn fairness_policies() {
    let secs = 50;
    type Policy = fn(&World) -> Input;
    let policies: [(&str, Policy); 3] = [
        ("stand", |_| Input::default()),
        ("walk away", run_away),
        ("walk away, dodging when a blow comes", |w| {
            let t = Tail::of(&w.bred.live[0]);
            let blow =
                matches!(t.doing(), Doing::Slam | Doing::Sweep) && (30..36).contains(&t.frame());
            if blow { dodge_away(w) } else { run_away(w) }
        }),
    ];
    for start in [70, 30] {
        for (name, policy) in policies {
            let mut w = hunted(start);
            let (mut first, mut hits, mut died) = (None, 0, None);
            let mut gap = Fx::MAX;
            for f in 0..60 * secs {
                let hp = w.players[0].health;
                let input = policy(&w);
                w.advance([input]);
                if w.players[0].health < hp {
                    hits += 1;
                    first.get_or_insert(f);
                }
                if fell(hp, &w) {
                    died = Some(f);
                    break;
                }
                gap = gap.min(wide_flat_dist(w.bred.live[0].pos(), w.players[0].pos));
            }
            match name {
                "stand" => assert!(died.is_some(), "a Recruit who stands lived"),
                _ => assert!(died.is_none(), "{name} from {start} m: died"),
            }
            println!(
                "from {start} m, {name}: first blow {:?} s, {hits} blows, died {:?} s, hp {}, closest {:.1} m",
                first.map(|f| f as f32 / 60.),
                died.map(|f| f as f32 / 60.),
                w.players[0].health,
                metres(gap)
            );
        }
    }
}

/// **Under the Recruit**: what the eruption itself asks. The Recruit is `r`
/// metres from where it will break out when the warning begins, and starts
/// getting away `react` frames into the warning, by walking or by dodging.
#[test]
fn fairness_eruption() {
    let warns = sim::tuning::quarry_warns();
    for r in [(1, 1), (5, 2), (7, 2)] {
        let r = Fx::ratio(r.0, r.1);
        for (name, how) in [("walks away", false), ("dodges away", true)] {
            let mut last_safe = None;
            let mut first_safe = None;
            for react in (0..=warns).step_by(2) {
                let mut w = world();
                w.players[0].pos = at_map(&w, -100, 150);
                let mut root = at_map(&w, -100, 150);
                root.z = root.z.sub(r);
                root.y = w.terrain().still_at(root);
                w.bred.live[0] = quarry::born(root, 7, 1);
                // To the frame the warning begins.
                let mut guard = 0;
                while doing(&w) != Doing::Burst && guard < 600 {
                    w.advance([Input::default()]);
                    guard += 1;
                }
                assert_eq!(doing(&w), Doing::Burst);
                let hp = w.players[0].health;
                for i in 0..(warns + 12) {
                    let input = if i < react {
                        Input::default()
                    } else if how && i == react {
                        dodge_away(&w)
                    } else if !how && i >= react {
                        run_away(&w)
                    } else {
                        Input::default()
                    };
                    w.advance([input]);
                }
                if w.players[0].health == hp {
                    first_safe.get_or_insert(react);
                    last_safe = Some(react);
                }
            }
            assert!(
                last_safe.is_some_and(|l| l >= 30),
                "{name} at {:.1} m: too little of the warning is left: {last_safe:?}",
                metres(r)
            );
            println!(
                "{:.1} m from where it breaks out, a Recruit who {name} is clear if they start {first_safe:?}..={last_safe:?} frames into the {warns}-frame warning",
                metres(r)
            );
        }
    }
}

/// The pit as the game builds it, with its herd and its hunter about, not the
/// bare one of the tests above: the same clock, in a free slot, and the same
/// world twice over.
#[test]
fn the_stocked_pit_runs_the_clock() {
    let run = || {
        let mut w = World::arrive(
            [Class::Champion, Class::Champion],
            valley::Journey::default(),
            ArenaId::UNDERFALL,
            None,
            1,
        );
        w.recruited(0);
        assert!(w.bred.on, "the stocked pit has its creatures on");
        let mut out = (None, None);
        for _ in 0..60 * 85 {
            w.advance([Input::default()]);
            let age = w.heave.pit_age().unwrap_or(0);
            if let Some(s) = the_quarry(&w) {
                out.0.get_or_insert((age, s));
            } else if out.0.is_some() {
                out.1.get_or_insert(age);
            }
        }
        (w.checksum(), out)
    };
    let (a, (first, gone)) = run();
    let (b, _) = run();
    assert_eq!(a, b);
    let (age, slot) = first.expect("the first pass never came");
    println!("first pass at age {age}, slot {slot}, gone again at {gone:?}");
    assert_eq!(age, PASSES[0].at);
    let gone = gone.expect("the first pass never ended");
    assert_eq!(gone, PASSES[0].at + clock::frames(&PASSES[0]));
}

// ---------------------------------------------------------------------------
// 4. The climb, the fall's foot, and the rest of what a review asked for
// ---------------------------------------------------------------------------

/// A Recruit held `h` metres over the floor at map (x, z) each frame, as on a
/// stone of the climb, with the quarry let go 65 m south of it. What it costs
/// them, how high its root got, and how near.
fn held_over(x: i32, z: i32, h: i32) -> (i32, f32, f32, f32) {
    let mut w = world();
    let spot = at_map(&w, x, z);
    let root = at_map(&w, x, z - 65);
    w.players[0].pos = spot;
    w.bred.live[0] = quarry::born(root, 7, 1);
    let mut lost = 0;
    let (mut top, mut near) = (root.y, Fx::MAX);
    for _ in 0..60 * 40 {
        let hp = w.players[0].health;
        w.players[0].pos.y = spot.y.add(Fx::from_int(h));
        w.players[0].vel = V3::ZERO;
        w.advance([Input::default()]);
        lost += (hp - w.players[0].health).max(0);
        let l = w.bred.live[0];
        top = top.max(l.pos().y);
        near = near.min(wide_flat_dist(l.pos(), w.players[0].pos));
    }
    (lost, metres(top), metres(spot.y), metres(near))
}

/// **The pursuit is a ground threat.** At the fall's foot it strikes anybody
/// within its body's reach -- about five metres up; ten metres up and higher
/// it strikes nobody -- and it never swims up the face.
#[test]
fn the_climb_is_out_of_its_reach() {
    for (h, must) in [
        (0, true),
        (5, true),
        (10, false),
        (20, false),
        (60, false),
        (100, false),
    ] {
        let (lost, top, foot, near) = held_over(4, 505, h);
        println!(
            "{h:3} m over the foot: lost {lost}, its root reached y {top:.1} (foot {foot:.1}), nearest {near:.1} m"
        );
        assert_eq!(lost > 0, must, "{h} m over the floor");
        assert!(top < foot + 6.0, "it swam up the face");
    }
    // Over the face itself, with the way blocked: it waits at the foot.
    for h in [20, 60, 100] {
        let (lost, top, foot, _) = held_over(4, 535, h);
        assert_eq!(lost, 0, "{h} m up the face");
        assert!(top < foot + 12.0, "it swam up the face");
    }
}

/// Where the fall's foot and the apron leave no floor for the usual track,
/// nothing is skipped: the passes are laid on the nearest floor that fits, and
/// the hunt is there when the third ends.
#[test]
fn near_the_fall_nothing_is_skipped() {
    for (x, z) in [(4, 515), (4, 505), (10, 535), (4, 525)] {
        let mut w = world();
        w.players[0].pos = at_map(&w, x, z);
        let spot = w.players[0].pos;
        let mut seen = [false; 3];
        let mut hunting = false;
        for _ in 0..clock::hunt_from() + 120 {
            w.advance([Input::default()]);
            let Some(age) = w.heave.pit_age() else {
                continue;
            };
            let held = the_quarry(&w).is_some();
            if let Some((k, _)) = clock::window(age) {
                seen[k] |= held;
            } else if age == clock::hunt_from() + 60 {
                hunting = held;
            }
            w.players[0].pos = spot;
            w.players[0].vel = V3::ZERO;
        }
        println!("at {x},{z}: passes seen {seen:?}, hunt there at its start {hunting}");
        assert!(
            seen.iter().all(|&s| s),
            "a pass skipped at {x},{z}: {seen:?}"
        );
        assert!(hunting, "no hunt at {x},{z}");
    }
}

/// More scripted Recruits against the unbaited animal on the western plain:
/// walking at it, across its line, into the lake and swimming on, and one that
/// dodges each blow at the fall's face. hp is out of 1000 after the run.
#[test]
fn fairness_more_policies() {
    let run = |mut w: World, secs: u32, policy: &dyn Fn(&World) -> Input| {
        let mut blows = 0;
        for _ in 0..60 * secs {
            let hp = w.players[0].health;
            let input = policy(&w);
            w.advance([input]);
            blows += (w.players[0].health < hp) as u32;
            if fell(hp, &w) {
                return (0, blows + 1);
            }
        }
        (w.players[0].health, blows)
    };
    let at_it = |w: &World| {
        let (me, root) = (w.players[0].pos, w.bred.live[0].pos());
        Input::aimed(Input::W, toward(me, root))
    };
    let across = |w: &World| {
        let (me, root) = (w.players[0].pos, w.bred.live[0].pos());
        let bit = if w.frame % 240 < 120 {
            Input::A
        } else {
            Input::D
        };
        Input::aimed(bit, toward(me, root))
    };
    let toward_it = run(hunted(60), 40, &at_it);
    let crossing = run(hunted(60), 40, &across);
    // Into the lake: from the west shore east across the deep water.
    let mut lake = world();
    lake.players[0].pos = at_map(&lake, -100, 420);
    let root = at_map(&lake, -160, 420);
    lake.bred.live[0] = quarry::born(root, 7, 1);
    let east = at_map(&lake, 60, 420);
    let swim = run(lake, 40, &|w| {
        Input::aimed(Input::W | Input::SHIFT, toward(w.players[0].pos, east))
    });
    // At the fall's face, the quarry south of it, dodging backwards on each
    // blow's window.
    let mut face = world();
    face.players[0].pos = at_map(&face, 4, 520);
    face.bred.live[0] = quarry::born(at_map(&face, 4, 455), 7, 1);
    let dodging = run(face, 60, &|w| {
        let t = Tail::of(&w.bred.live[0]);
        let me = w.players[0].pos;
        let aim = toward(me, w.bred.live[0].pos());
        if matches!(t.doing(), Doing::Slam | Doing::Sweep) && (58..62).contains(&t.frame()) {
            Input::aimed(Input::SHIFT | Input::S, aim)
        } else {
            Input::aimed(0, aim)
        }
    });
    println!(
        "(hp left, blows): walking at it {toward_it:?}; across its line {crossing:?}; into the lake and swimming {swim:?}; dodging at the face {dodging:?}"
    );
    assert!(dodging.0 > 0, "dodging at the face: {dodging:?}");
    assert!(
        toward_it.1 > 0,
        "walking at it, then on its root: {toward_it:?}"
    );
    assert_eq!(swim.1, 0, "into the lake: {swim:?}");
}

/// **Nobody lives on its root** (the owner: "a real danger if you wait too
/// long"). Its blows are laid from plate `PLATES/3`, 6.7 m off its root, and
/// never nearer than 13 m, so a Recruit who walked up and stood on the root
/// took nothing for ever. Looming with somebody within `clock::ROOT` of it, it
/// dives and comes up under them, warned (`quarry_warns`) and dodgeable.
/// Returns (hp left out of 1000, frames the Recruit was first hurt at).
fn on_the_root(
    mut w: World,
    secs: u32,
    policy: &dyn Fn(&World, u32) -> Input,
) -> (i32, Option<u32>) {
    let mut first = None;
    for n in 0..60 * secs {
        let hp = w.players[0].health;
        let input = policy(&w, n);
        w.advance([input]);
        if w.players[0].health < hp && first.is_none() {
            first = Some(n);
        }
        if fell(hp, &w) {
            return (0, first.or(Some(n)));
        }
    }
    (w.players[0].health, first)
}

/// Walk at the root and then stand on it; `None` never leaves.
fn hugs(w: &World, _n: u32) -> Input {
    let (me, root) = (w.players[0].pos, w.bred.live[0].pos());
    if wide_flat_dist(me, root) > Fx::ratio(1, 2) {
        Input::aimed(Input::W, toward(me, root))
    } else {
        Input::aimed(0, 0)
    }
}

#[test]
fn nobody_lives_on_its_root() {
    // Walking straight at it, then standing on it.
    let (hp, first) = on_the_root(hunted(60), 40, &hugs);
    let arrives = {
        let mut w = hunted(60);
        let mut n = 0;
        while wide_flat_dist(w.players[0].pos, w.bred.live[0].pos()) > Fx::ratio(1, 2) && n < 3600 {
            let i = hugs(&w, n);
            w.advance([i]);
            n += 1;
        }
        n
    };
    println!("hugging the root: hp {hp}, arrived at {arrives}, first hurt at {first:?}");
    let first = first.expect("standing on its root is not safe");
    assert!(hp < 1000);
    assert!(
        first <= arrives + 6 * 60 + 60,
        "hurt at {first}, arrived at {arrives}"
    );
}

/// Somebody who sees the burst's warning and walks off takes nothing from it:
/// stands on the root until the quarry has dived, then steps out 6 m on the
/// first warning frame.
#[test]
fn leaving_on_the_warning_takes_nothing() {
    let mut w = hunted(60);
    let mut left = false;
    let mut warned = 0;
    let mut hurt = false;
    for n in 0..60 * 40 {
        let hp = w.players[0].health;
        let t = Tail::of(&w.bred.live[0]);
        let (me, root) = (w.players[0].pos, w.bred.live[0].pos());
        let near = wide_flat_dist(me, root);
        let i = if t.doing() == Doing::Burst {
            warned += 1;
            // Walk straight away from the root.
            Input::aimed(Input::S, toward(me, root))
        } else if near > Fx::ratio(1, 2) && !left {
            Input::aimed(Input::W, toward(me, root))
        } else {
            left = true;
            Input::aimed(0, 0)
        };
        let bursting = t.doing() == Doing::Burst;
        w.advance([i]);
        hurt |= bursting && w.players[0].health < hp;
        let _ = n;
    }
    println!("leaving on the warning: bursts seen for {warned} frames, hurt {hurt}");
    assert!(warned > 0, "it never came up under them");
    assert!(!hurt, "a Recruit who stepped out on the warning was hit");
}

/// The lake swimmer: the quarry on the west shore, the Recruit swimming east
/// across the deep water. Printed, not judged beyond "it never stands on a
/// root": the swim never goes near its root.
#[test]
fn the_swimmer_and_the_root() {
    let mut lake = world();
    lake.players[0].pos = at_map(&lake, -100, 420);
    lake.bred.live[0] = quarry::born(at_map(&lake, -160, 420), 7, 1);
    let east = at_map(&lake, 60, 420);
    let mut w = lake;
    let mut blows = 0;
    let mut kinds = std::collections::BTreeMap::new();
    for n in 0..60 * 75 {
        let hp = w.players[0].health;
        let i = Input::aimed(Input::W | Input::SHIFT, toward(w.players[0].pos, east));
        w.advance([i]);
        blows += (w.players[0].health < hp) as u32;
        let t = Tail::of(&w.bred.live[0]);
        *kinds.entry(format!("{:?}", t.doing())).or_insert(0u32) += 1;
        if n % 300 == 0 || (blows > 0 && w.players[0].health < hp) {
            println!(
                "hp {} t={}s me=({:.0},{:.0}) root=({:.0},{:.0}) {:?} d={:.0}",
                w.players[0].health,
                n / 60,
                metres(w.players[0].pos.x),
                metres(w.players[0].pos.z),
                metres(w.bred.live[0].pos().x),
                metres(w.bred.live[0].pos().z),
                t.doing(),
                metres(wide_flat_dist(w.players[0].pos, w.bred.live[0].pos()))
            );
        }
    }
    println!("swimmer: blows {blows}, states {kinds:?}");
    // Not the root's hole: he is never within `ROOT` of it. He is 15 to 18 m
    // off a root on the bank 3 m above him, and is not reached (open, reported
    // in docs/context/places/underfall.md).
    assert!(w.players[0].health > 0);
}

// ---------------------------------------------------------------------------
// 5. Rollback through the clock, the return, the herd, the dead
// ---------------------------------------------------------------------------

/// The Recruit idle on the floor; at `TELE` carried off out of its reach.
const TELE: u32 = 12_600;

fn scripted(copy_at: &[u32], to: u32) -> (World, Vec<(u32, World)>) {
    let mut w = world();
    w.players[0].pos = at_map(&w, 53, 250);
    let mut copies = Vec::new();
    for f in 0..to {
        if copy_at.contains(&f) {
            copies.push((f, w.clone()));
        }
        if f == TELE {
            w.players[0].pos = at_map(&w, -100, 150);
        }
        w.advance([Input::default()]);
    }
    (w, copies)
}

/// A world cloned at 100 s, 180 s and after the carrying off, and stepped on,
/// is the same world: through pass 3's release, the animal let go, GONE and
/// RETURN.
#[test]
fn the_clock_rolls_back() {
    let to = TELE + 2000;
    let (whole, copies) = scripted(&[6000, 10_800, TELE + 5], to);
    assert_eq!(copies.len(), 3);
    for (at, mut c) in copies {
        for f in at..to {
            if f == TELE {
                c.players[0].pos = at_map(&c, -100, 150);
            }
            c.advance([Input::default()]);
        }
        assert_eq!(whole.checksum(), c.checksum(), "diverged from frame {at}");
    }
}

/// GONE: carried 180 m off, it is put to sleep; RETURN: at the next multiple of
/// 1800 frames it is laid again, about 70 m from the Recruit.
#[test]
fn it_goes_and_it_comes_again() {
    let mut w = world();
    w.players[0].pos = at_map(&w, 53, 250);
    let mut gone_at = None;
    let mut returned = None;
    for f in 0..TELE + 2000 {
        if f == TELE {
            w.players[0].pos = at_map(&w, -100, 150);
        }
        w.advance([Input::default()]);
        if f > TELE {
            match (the_quarry(&w), gone_at, returned) {
                (None, None, _) => gone_at = Some(f),
                (Some(s), Some(_), None) => {
                    returned = Some((
                        f,
                        metres(wide_flat_dist(w.bred.live[s].pos(), w.players[0].pos)),
                    ))
                }
                _ => {}
            }
        }
    }
    let (g, (r, d)) = (
        gone_at.expect("never gone"),
        returned.expect("never came again"),
    );
    println!(
        "put to sleep at frame {g}, laid again at {r} (a multiple of {}: {}), {d:.1} m off",
        clock::RETURN,
        r % clock::RETURN
    );
    assert!(g <= TELE + 2);
    assert_eq!(
        (r + 1) % clock::RETURN,
        0,
        "a multiple of RETURN on the world's own frame"
    );
    assert!((60.0..=72.0).contains(&d), "{d}");
}

/// All eight slots taken by other creatures: one far from everybody is put to
/// sleep (it wakes again when a fighter comes to its home), and the pass is
/// laid. If all eight are about the Recruit, nothing can be laid: the pass and
/// the return are skipped, and it is tried again at the next return.
#[test]
fn a_full_pool_makes_room_or_waits() {
    let crowd = |near: bool| {
        let mut w = world();
        w.bred.slain = 0;
        w.players[0].pos = at_map(&w, 53, 250);
        for i in 0..8 {
            let mut l = sim::breed::world::Live::EMPTY;
            l.kind = 5;
            l.health = 100;
            let at = if near {
                at_map(&w, 53 + 3 * i, 240)
            } else {
                at_map(&w, -150, 300 + 10 * i)
            };
            (l.x, l.y, l.z) = (at.x.raw(), at.y.raw(), at.z.raw());
            w.bred.live[i as usize] = l;
        }
        let mut seen = false;
        for _ in 0..60 * 80 {
            w.advance([Input::default()]);
            seen |= the_quarry(&w).is_some();
        }
        seen
    };
    assert!(crowd(false), "no room was made for the first pass");
    assert!(
        !crowd(true),
        "a slot was made among eight about the Recruit"
    );
}

/// A quarry that is killed is the hunt's end: its carcass is not drawn (the
/// game asks for a live one), and the clock lays no second while it lies.
#[test]
fn a_dead_one_is_not_replaced() {
    let mut w = world();
    w.players[0].pos = at_map(&w, 53, 250);
    let mut killed = false;
    for _ in 0..(clock::hunt_from() + 6000) {
        w.advance([Input::default()]);
        if !killed
            && let Some(s) = the_quarry(&w)
            && w.heave.pit_age().unwrap_or(0) > clock::hunt_from()
        {
            w.bred.live[s].health = 0;
            killed = true;
        }
        if killed {
            w.players[0].health = 1000;
        }
    }
    assert!(killed);
    assert!(the_quarry(&w).is_none(), "a live one stands");
    let carcasses = w.bred.live.iter().filter(|l| quarry::is(l)).count();
    assert!(carcasses <= 1, "{carcasses} quarries lie in the pool");
}
