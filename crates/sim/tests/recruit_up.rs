//! **The Recruit's second course, `up`** (script first,
//! `docs/context/first-hour/courses.md`; `docs/design/plans/camp-shelf.md`
//! section 8): laid round one fast run of the Recruit's own moves -- walk, the
//! fence jumped, the Span's first two blocks climbed, and its one stroke -- and
//! every target stands where a blow of that run lands. It ends at the foot of
//! the Span and never asks the gap.

use sim::arena::cm;
use sim::input::Input;
use sim::salvage::Carry;
use sim::state::World;
use sim::targetcourses::COURSES;
use sim::{Class, Fx, V3};

const W: u16 = Input::W;
const L: u16 = Input::LEFT;
const SPACE: u16 = Input::SPACE;

fn number() -> usize {
    COURSES.iter().position(|c| c.slug == "up").unwrap()
}

fn cmx(fx: Fx) -> f64 {
    fx.raw() as f64 * 100.0 / 65536.0
}

/// A Recruit on the course's mark: bare hands, or the wreck's spear.
fn runner(kit: u8) -> World {
    let mut w = World::yard([Class::Recruit], number());
    w.players[0].kit = Carry::restored(kit, 0).unwrap();
    w
}

/// Turn the look at most this much a frame, the wire's units (the hunter's).
const TURN: i32 = 1400;

struct Driver {
    w: World,
    aim: u16,
    log: bool,
}

impl Driver {
    fn new(kit: u8) -> Driver {
        Driver {
            w: runner(kit),
            aim: 0,
            log: false,
        }
    }

    fn pos(&self) -> (f64, f64) {
        let p = &self.w.players[0];
        (cmx(p.pos.x), cmx(p.pos.z))
    }

    fn step(&mut self, bits: u16, yaw_at: (f64, f64), pitch: i16) {
        let (x, z) = self.pos();
        let want = ((yaw_at.1 - z).atan2(yaw_at.0 - x) / std::f64::consts::TAU * 65536.0) as i64;
        let want = want as u16;
        let off = want.wrapping_sub(self.aim) as i16 as i32;
        self.aim = self.aim.wrapping_add(off.clamp(-TURN, TURN) as u16);
        self.w.advance([Input::looking_at(bits, self.aim, pitch)]);
    }

    fn broken(&self) -> usize {
        self.w
            .critters
            .iter()
            .filter(|c| c.state == sim::critter::is::DEAD)
            .count()
    }
}

/// How one target is struck: jump when this near (horizontally, cm), hold the
/// jump this many frames, and throw the stroke when this near.
#[derive(Clone, Copy)]
struct How {
    jump: f64,
    hold: u32,
    swing: f64,
    /// Throw it this many frames after the jump instead (in the air).
    after: Option<u32>,
    /// Hold Shift (the Recruit's run: the dodge, over and over) while
    /// further than this from it; zero walks.
    run_until: f64,
    run: bool,
}

const fn how(jump: f64, hold: u32, swing: f64) -> How {
    How {
        jump,
        hold,
        swing,
        after: None,
        run_until: 0.0,
        run: false,
    }
}

/// One of the script's cuts (`sim::targetcourses::Cut`) as the driver takes it.
fn how_of(c: sim::targetcourses::Cut) -> How {
    match c.after {
        0 => how(0.0, 0, c.swing as f64),
        after => hang(c.jump as f64, c.hold, after),
    }
}

const fn hang(jump: f64, hold: u32, after: u32) -> How {
    How {
        jump,
        hold,
        swing: 0.0,
        after: Some(after),
        run_until: 0.0,
        run: false,
    }
}

impl Driver {
    /// Play the course with `hows`, one per target in the order of the table,
    /// and give the frames on the clock and the frames spent, or None.
    fn play(&mut self, hows: &[How], limit: u32) -> Option<u32> {
        let course = &COURSES[number()];
        let mut k = 0;
        let mut jumped_at: Option<u32> = None;
        let mut swung_at: Option<u32> = None;
        let mut since = 0;
        for n in 0..limit {
            if let Some(t) = self.w.standing_course().and_then(|s| s.time) {
                return Some(t);
            }
            while k < course.targets.len() && self.w.critters[k].state == sim::critter::is::DEAD {
                if self.log {
                    println!("  target {k} broken at frame {n}, at {:?}", self.pos());
                }
                k += 1;
                since = n;
                jumped_at = None;
                swung_at = None;
            }
            let Some(target) = course.targets.get(k) else {
                self.step(0, self.pos(), 0);
                continue;
            };
            let h = hows[k];
            let [tx, ty, tz] = target.at;
            let (tx, tz) = (tx as f64, tz as f64);
            let (x, z) = self.pos();
            let d = ((tx - x).powi(2) + (tz - z).powi(2)).sqrt();
            let mut bits = W;
            if h.run && d > h.run_until && n - since >= 25 {
                bits |= Input::SHIFT;
            }
            if d <= h.jump && jumped_at.is_none() {
                jumped_at = Some(n);
            }
            if let Some(j) = jumped_at
                && n - j < h.hold
            {
                bits |= SPACE;
            }
            let due = match (h.after, jumped_at) {
                (Some(a), Some(j)) => n - j >= a,
                (Some(_), None) => false,
                (None, _) => d <= h.swing,
            };
            if due && swung_at.is_none_or(|s| n - s >= 30) {
                swung_at = Some(n);
                bits |= L;
                bits &= !Input::SHIFT;
            }
            let p = &self.w.players[0];
            let mid = V3::new(cm(tx as i32), cm(ty + target.size[1] / 2), cm(tz as i32));
            let pitch = sim::aim::look_onto_closely(p.pos, self.aim, p.aloft, p.clear, mid);
            self.step(bits, (tx, tz), pitch);
        }
        None
    }
}

fn report(label: &str, spear: u8, hows: &[How]) -> Option<u32> {
    let mut d = Driver::new(spear);
    d.log = true;
    let t = d.play(hows, 6000);
    println!(
        "{label} spear={spear}: {:?} frames, broken {}, at {:?}",
        t,
        d.broken(),
        d.pos()
    );
    t
}

fn silent(kit: u8, hows: &[How]) -> Option<u32> {
    Driver::new(kit).play(hows, 2400)
}

// ---------------------------------------------------------------------------
// The scripts
// ---------------------------------------------------------------------------

/// The spear's run (the camp's arrival): the course's measure.
fn script() -> [How; 5] {
    sim::targetcourses::UP_SPEAR.map(how_of)
}

fn bare_script() -> [How; 5] {
    sim::targetcourses::UP_BARE.map(how_of)
}

fn maul_script() -> [How; 5] {
    sim::targetcourses::UP_MAUL.map(how_of)
}

/// **A plain first try**: walk at each, throw the stroke from 2.5 m, and jump
/// (35 frames held, the stroke 22 frames in) where the target is over the fence
/// or on a block.
fn first_try() -> [How; 5] {
    [
        how(0.0, 0, 250.0),
        how(0.0, 0, 250.0),
        hang(900.0, 35, 32),
        hang(530.0, 35, 9),
        hang(570.0, 35, 6),
    ]
}

/// **The walker**: never jumps, never runs.
fn walker() -> [How; 5] {
    [how(0.0, 0, 250.0); 5]
}

fn course() -> &'static sim::targets::Course {
    &COURSES[number()]
}

#[test]
fn the_script_gets_gold_and_its_time_is_the_courses_measure() {
    // The bare-handed run is the course's measure (the hunter's); the spear's
    // is faster, so gold.
    let mut d = Driver::new(0);
    let t = d.play(&bare_script(), 2400).expect("the bare run finishes");
    // The hunter's own run (`hunt`) measures it, in the same few frames.
    assert!(
        t.abs_diff(course().measured) <= 6,
        "re-measure the course: {t} frames, the table says {}",
        course().measured
    );
    assert_eq!(course().medal(t), Some(sim::targets::Medal::Gold));
    assert_eq!(d.broken(), course().targets.len());
    let spear = Driver::new(1)
        .play(&script(), 2400)
        .expect("the spear run finishes");
    assert!(spear < t, "the spear's {spear} against the bare hands' {t}");
    assert_eq!(course().medal(spear), Some(sim::targets::Medal::Gold));
    let t = spear;
    // 8 to 20 s: the second course is a little shorter than the first.
    assert!((8 * 60..=20 * 60).contains(&t), "{t} frames");
}

#[test]
fn every_target_can_be_broken_by_the_recruits_one_stroke_in_any_hand() {
    for (kit, hows) in [(1, script()), (0, bare_script()), (2, maul_script())] {
        let mut d = Driver::new(kit);
        assert!(
            d.play(&hows, 2400).is_some(),
            "kit {kit} broke {}",
            d.broken()
        );
    }
}

#[test]
fn a_walker_cannot_finish_and_a_first_try_is_slower_than_the_script() {
    let mut d = Driver::new(1);
    assert_eq!(d.play(&walker(), 3000), None, "the walker finished");
    // Held at the fence: the two on the yard's floor are broken.
    assert_eq!(d.broken(), 2, "the walker is stopped at the fence");
    let t = silent(1, &first_try()).expect("a first try finishes");
    let best = Driver::new(1).play(&script(), 2400).unwrap();
    assert!(t > best, "{t} against the spear script's {best}");
    println!(
        "first try {t} frames, the spear script {best}: {:.2}x",
        t as f64 / best as f64
    );
}

#[test]
fn the_route_turns_each_way_never_doubles_back_and_is_not_a_line() {
    let c = course();
    let mut points = vec![c.start];
    points.extend(c.targets.iter().map(|t| (t.at[0], t.at[2])));
    let heading =
        |a: (i32, i32), b: (i32, i32)| ((b.1 - a.1) as f64).atan2((b.0 - a.0) as f64).to_degrees();
    let headings: Vec<f64> = points.windows(2).map(|w| heading(w[0], w[1])).collect();
    let (mut left, mut right) = (0, 0);
    for pair in headings.windows(2) {
        let mut turn = pair[1] - pair[0];
        if turn > 180.0 {
            turn -= 360.0;
        }
        if turn < -180.0 {
            turn += 360.0;
        }
        assert!(
            turn.abs() < 150.0,
            "a turn of {turn:.0} degrees doubles back"
        );
        if turn >= 30.0 {
            right += 1;
        }
        if turn <= -30.0 {
            left += 1;
        }
    }
    assert!(left >= 1 && right >= 1, "turns: {left} left, {right} right");
    assert!(left + right >= 3, "{} turns", left + right);
    let (ax, az) = (c.start.0 as f64, c.start.1 as f64);
    let last = points[points.len() - 1];
    let (bx, bz) = (last.0 as f64, last.1 as f64);
    let off = |p: (i32, i32)| {
        ((bz - az) * (p.0 as f64 - ax) - (bx - ax) * (p.1 as f64 - az)).abs()
            / ((bx - ax).powi(2) + (bz - az).powi(2)).sqrt()
    };
    assert!(points.iter().map(|&p| off(p)).fold(0.0, f64::max) > 200.0);
}

#[test]
fn it_ends_on_the_spans_second_block_and_asks_nothing_of_the_gap() {
    use sim::harrow::span;
    let last = course().targets.last().unwrap();
    // On the second block's top, 2.3 m up from the first: the stair, and not
    // one step more.
    assert_eq!(last.at[1], span::S2_TOP);
    assert!((span::S1_EAST..=span::S2_EAST).contains(&last.at[0]));
    assert!(course().targets.iter().all(|t| t.at[0] <= span::S2_EAST));
    // The fence (1.2 m) stands between the yard and the road the targets go on to.
    assert!(course().targets.iter().any(|t| t.at[2] < -1520));
    assert!(course().targets.iter().any(|t| t.at[2] > -1500));
    // The first block's top is the one a full running jump from the floor
    // makes, with 1.6 m to spare (the apex is 3.9 m).
    assert!(span::S1_TOP <= 250);
    // Every target is on the ground or on the block it names.
    let arena = sim::arena::ArenaId::YARD.get();
    for t in course().targets {
        let at = V3::new(cm(t.at[0]), cm(t.at[1]), cm(t.at[2]));
        let floor = arena.ground_under(V3::new(at.x, Fx::from_int(30), at.z));
        assert!(
            at.y >= floor.sub(Fx::ratio(30, 100)),
            "{:?} under the floor {floor:?}",
            t.at
        );
    }
}

#[test]
#[ignore = "explores"]
fn explore_script() {
    let kit: u8 = std::env::var("KIT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let mut hows = [
        script().to_vec(),
        bare_script().to_vec(),
        maul_script().to_vec(),
    ][kit as usize]
        .clone();
    let mut best = silent(kit, &hows).unwrap_or(9999);
    println!("start {best}");
    for _round in 0..4 {
        for k in 0..hows.len() {
            for field in 0..4 {
                for delta in [-120.0, -80.0, -40.0, -20.0, 20.0, 40.0, 80.0, 120.0] {
                    let mut trial = hows.clone();
                    let h = &mut trial[k];
                    match field {
                        0 if h.after.is_some() => h.jump += delta,
                        1 if h.after.is_some() => {
                            h.after = Some((h.after.unwrap() as f64 + delta / 10.0).max(1.0) as u32)
                        }
                        2 if h.after.is_none() => h.swing = (h.swing + delta).clamp(100.0, 250.0),
                        3 if h.after.is_some() => {
                            h.hold = (h.hold as f64 + delta / 4.0).max(5.0) as u32
                        }
                        _ => continue,
                    }
                    if let Some(t) = silent(kit, &trial)
                        && t < best
                    {
                        best = t;
                        hows = trial;
                    }
                }
            }
        }
        println!("round: {best}");
    }
    for (k, h) in hows.iter().enumerate() {
        println!(
            "  HOW {k}: jump {} hold {} swing {} after {:?}",
            h.jump, h.hold, h.swing, h.after
        );
    }
    report("tuned", kit, &hows);
}
