//! **The Recruit's first course, `first_cuts`** (script first,
//! `docs/context/first-hour/courses.md`): the course is laid round one fast
//! run of the Recruit's own moves -- walk, jump, and its one stroke -- and
//! every target stands where a blow of that run lands.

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
    COURSES.iter().position(|c| c.slug == "first_cuts").unwrap()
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
// The scripts: a Recruit's own moves, one per weapon in hand
// ---------------------------------------------------------------------------

/// **The script**, the Recruit with the wreck's spear (the camp's arrival):
/// walk to each target and throw the stroke at 2.5 m; jump and throw it in
/// the air at the two hung ones and the one on the low top. Found by
/// `explore_script` from a plain first run (swing at 2.5 m, jump at 3.5 m),
/// moving the jump and the throw a few frames at a time. Its time is the
/// course's `measured`.
fn script() -> [How; 7] {
    sim::targetcourses::FIRST_CUTS_SPEAR.map(how_of)
}

/// The same run with bare hands: the air swing lunges, so it jumps later.
fn bare_script() -> [How; 7] {
    sim::targetcourses::FIRST_CUTS_BARE.map(how_of)
}

/// And with the maul (the shortest reach, 2.75 m on the floor).
fn maul_script() -> [How; 7] {
    sim::targetcourses::FIRST_CUTS_MAUL.map(how_of)
}

/// **A plain first try**: walk at each, throw the stroke on the ground from
/// 2.5 m, and jump (35 frames held, throw 22 frames in) only where a target is
/// on the top or too high to reach from the floor.
fn first_try() -> [How; 7] {
    [
        how(0.0, 0, 250.0),
        // The low top's face holds him off and stops a stroke from the floor.
        hang(350.0, 35, 22),
        how(0.0, 0, 250.0),
        how(0.0, 0, 250.0),
        hang(350.0, 35, 22),
        how(0.0, 0, 250.0),
        hang(350.0, 35, 22),
    ]
}

/// **The walker**: never jumps, never runs.
fn walker() -> [How; 7] {
    [how(0.0, 0, 250.0); 7]
}

fn course() -> &'static sim::targets::Course {
    &COURSES[number()]
}

#[test]
fn the_script_gets_gold_and_its_time_is_the_courses_measure() {
    let mut d = Driver::new(1);
    let t = d.play(&script(), 2400).expect("the script finishes");
    assert_eq!(
        t,
        course().measured,
        "re-measure the course: `explore_script`"
    );
    assert_eq!(course().medal(t), Some(sim::targets::Medal::Gold));
    assert_eq!(d.broken(), course().targets.len());
    // 12 to 20 s, the order's aim for a first course.
    assert!((12 * 60..=20 * 60).contains(&t), "{t} frames");
}

#[test]
fn every_target_can_be_broken_by_the_recruits_one_stroke_in_any_hand() {
    // The spear, bare hands and the maul each finish the whole course on
    // their own script, so no target asks for more than the stroke and a jump.
    for (kit, hows) in [(1, script()), (0, bare_script()), (2, maul_script())] {
        let mut d = Driver::new(kit);
        let t = d.play(&hows, 2400);
        assert!(
            t.is_some(),
            "kit {kit} broke {} of {}",
            d.broken(),
            hows.len()
        );
    }
}

#[test]
fn the_hung_ones_cannot_be_reached_from_the_floor() {
    // Struck from the ground the spear's stroke ends at 4.85 m under a target
    // (bare hands and maul at 3.25), and in the air it reaches past 6 m: the
    // two at 5.0 m need the jump, and the jump is enough. 5.0 is the lowest
    // they can hang (`explore_the_lowest_unreachable_foot`: 4.8 is struck).
    let hung: Vec<_> = course().targets.iter().filter(|t| t.at[1] > 400).collect();
    assert_eq!(hung.len(), 2);
    for t in hung {
        assert!(t.at[1] >= 490 && t.at[1] < 600, "{} cm", t.at[1]);
    }
    for kit in [0u8, 1, 2] {
        let ok = (50..=500)
            .step_by(25)
            .any(|from| floor_reach(kit, 500, from));
        assert!(!ok, "kit {kit} strikes 5.0 m up from the floor");
    }
}

/// **The first course is reachable with a plain jump and a swing** (the owner,
/// 2027-01-02: two of four blind Recruits could not reach the two hung
/// targets, with the wreck's spear in hand, jump and left click in one press
/// doing nothing). The window is measured in (stand-off 0..=6 m by 25 cm, click
/// 0..=40 frames after the jump by 2) cells, for each hand, of a held jump
/// (35 frames) and of a tap (8), standing and walking in:
///
/// | hung | spear held | bare held | maul held | spear tap | bare tap | maul tap |
/// | --- | --- | --- | --- | --- | --- | --- |
/// | 5.2 m, standing | 38 % | 32 % | 23 % | 24 % | 9 % | 0 % |
/// | 5.2 m, walking in | 15 % | 30 % | 13 % | 0 | 0 | 0 |
/// | 5.0 m, standing | 45 % | 33 % | 26 % | 24 % | 12 % | 0 % |
/// | 5.0 m, walking in | 16-22 % | 30 % | 13-14 % | 0 | 0 | 0 |
///
/// The hung ones cannot go lower: the spear's stroke from the floor reaches
/// 4.85 m, so 5.0 m is the lowest that still needs the jump (above). What
/// this holds is that a held jump with a click in the air breaks them from
/// a wide window; a tapped one is what the course's line does not ask for.
#[test]
fn a_held_jump_then_a_click_reaches_the_hung_ones_from_a_wide_window() {
    for k in [4usize, 6] {
        for (kit, name) in [(1u8, "spear"), (0, "bare"), (2, "maul")] {
            for walk in [false, true] {
                let mut hits = 0;
                let mut cells = 0;
                for from in (0..=600).step_by(25) {
                    for after in (0..=40).step_by(2) {
                        cells += 1;
                        hits += plain_try(kit, k, from, 35, after, walk) as u32;
                    }
                }
                assert!(
                    hits * 100 >= cells * 10,
                    "target {k} {name} walk {walk}: {hits} of {cells} tries"
                );
            }
        }
    }
}

#[test]
fn a_walker_who_never_jumps_cannot_finish_and_a_first_try_is_slower_than_the_script() {
    let mut d = Driver::new(1);
    assert_eq!(d.play(&walker(), 4 * 765), None, "the walker finished");
    assert!(d.broken() < course().targets.len());
    // The low top's face stops a stroke from the floor: he is held at the
    // second, with the first broken.
    assert_eq!(d.broken(), 1, "the walker is stopped at the top");

    let t = silent(1, &first_try()).expect("a first try finishes");
    let gold = course().measured;
    assert!(t > gold, "{t} against {gold}");
    assert_ne!(course().medal(t), Some(sim::targets::Medal::Gold));
    println!(
        "first try {t} frames, script {gold}: {:.2}x",
        t as f64 / gold as f64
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
    let mut left = 0;
    let mut right = 0;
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
    assert!(left + right >= 4, "{} turns", left + right);
    // Never out and back: every leg ends further along the yard than the
    // ground already crossed by the last but one, and the last target is far
    // from the start.
    let last = points[points.len() - 1];
    assert!(
        last.0 - c.start.0 > 4000,
        "ends {} cm along",
        last.0 - c.start.0
    );
    // Not a straight line: some target is more than 2 m off the line from the
    // start to the last.
    let (ax, az) = (c.start.0 as f64, c.start.1 as f64);
    let (bx, bz) = (last.0 as f64, last.1 as f64);
    let off = |p: (i32, i32)| {
        ((bz - az) * (p.0 as f64 - ax) - (bx - ax) * (p.1 as f64 - az)).abs()
            / ((bx - ax).powi(2) + (bz - az).powi(2)).sqrt()
    };
    let widest = points.iter().map(|&p| off(p)).fold(0.0, f64::max);
    assert!(widest > 200.0, "{widest:.0} cm off the line");
    // A change of height (the low top) and the two that hang.
    assert!(c.targets.iter().any(|t| t.at[1] == 150));
    // Each target stands in the yard, clear of every box, or on the top it is
    // put on.
    let arena = sim::arena::ArenaId::YARD.get();
    for t in c.targets {
        let at = V3::new(cm(t.at[0]), cm(t.at[1]), cm(t.at[2]));
        assert!(
            t.at[0].abs() < 3000 && t.at[2].abs() < 1500,
            "{:?} is out of the yard",
            t.at
        );
        let floor = arena.ground_under(V3::new(at.x, Fx::from_int(30), at.z));
        assert!(
            at.y >= floor.sub(Fx::ratio(30, 100)),
            "{:?} is under the floor {floor:?}",
            t.at
        );
    }
}

#[test]
fn the_low_top_is_well_inside_the_recruits_jump() {
    // Apex 3.9 m (`recruit_jump.rs`): the 1.5 m top is a hop, the most
    // the course asks of the jump is its height at the hung ones (5.2 m
    // strike 1.3 m above the apex).
    let top = course()
        .targets
        .iter()
        .map(|t| t.at[1])
        .filter(|&y| y < 400)
        .max()
        .unwrap();
    assert_eq!(top, 150);
}

// ---------------------------------------------------------------------------
// Exploration (ignored): how the script was found
// ---------------------------------------------------------------------------

#[test]
#[ignore = "explores"]
fn explore_script() {
    for kit in [1u8, 0, 2] {
        let mut hows = first_try().to_vec();
        hows[1] = hang(330.0, 30, 18);
        if kit == 2 {
            hows = maul_script().to_vec();
        }
        let mut best = silent(kit, &hows).unwrap_or(9999);
        println!("kit {kit} start {best}");
        for _round in 0..3 {
            for k in 0..hows.len() {
                for field in 0..4 {
                    for delta in [-80.0, -40.0, -20.0, 20.0, 40.0, 80.0] {
                        let mut trial = hows.clone();
                        let h = &mut trial[k];
                        match field {
                            0 if h.after.is_some() => h.jump += delta,
                            1 if h.after.is_some() => {
                                h.after =
                                    Some((h.after.unwrap() as f64 + delta / 10.0).max(1.0) as u32)
                            }
                            2 if h.after.is_none() => {
                                h.swing = (h.swing + delta).clamp(100.0, 250.0)
                            }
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
            println!("kit {kit} round: {best}");
        }
        for (k, h) in hows.iter().enumerate() {
            println!(
                "  KIT{kit} how {k}: jump {} hold {} swing {} after {:?}",
                h.jump, h.hold, h.swing, h.after
            );
        }
        report("tuned", kit, &hows);
    }
}

#[test]
#[ignore = "explores"]
fn explore_where_the_blows_land() {
    for (kit, hows) in [(1, script()), (0, bare_script()), (2, maul_script())] {
        report("script", kit, &hows);
    }
    report("first try", 1, &first_try());
    report("walker", 1, &walker());
}

/// Can a Recruit with `kit` strike a lone straw target `up` cm over the floor
/// and 12 m ahead of the mark, jumping (held `hold` frames from `jump_at` cm
/// out) and throwing the stroke at frame `swing` of the jump?
fn floor_reach(kit: u8, up: i32, from: i32) -> bool {
    let mut w = World::yard([Class::Recruit], number());
    for c in w.critters.iter_mut() {
        *c = sim::critter::Critter::EMPTY;
    }
    w.players[0].kit = Carry::restored(kit, 0).unwrap();
    let foot = V3::new(cm(-1500), cm(up), cm(0));
    w.critters[0] = sim::targets::stand_one(foot, [80, 120], sim::targets::PROBE, 1);
    for n in 0..200u32 {
        let p = &w.players[0];
        let x = cmx(p.pos.x);
        let mid = V3::new(cm(-1500), cm(up + 60), cm(0));
        let pitch = sim::aim::look_onto_closely(p.pos, 0, p.aloft, p.clear, mid);
        let mut bits = if -1500.0 - x > from as f64 { W } else { 0 };
        if -1500.0 - x <= from as f64 && n % 40 == 0 {
            bits |= L;
        }
        w.advance([Input::looking_at(bits, 0, pitch)]);
        if w.critters[0].state == sim::critter::is::DEAD {
            return true;
        }
    }
    false
}

#[test]
#[ignore = "prints the camp start's line, for `--camp-save` pictures"]
fn explore_camp_line() {
    println!(
        "LINE {}",
        sim::harrow::start::recruit_camp_start().to_line()
    );
}

/// A newcomer's plain try at hung target `k` of the course: stand `from` cm
/// short of it on the yard's own ground (or the top under it), press jump
/// (held `hold` frames), and click `after` frames after the jump, once
/// (`walk` holds W through the first 30 frames as well).
fn plain_try(kit: u8, k: usize, from: i32, hold: u32, after: u32, walk: bool) -> bool {
    let mut w = World::yard([Class::Recruit], number());
    w.players[0].kit = Carry::restored(kit, 0).unwrap();
    let [tx, ty, tz] = course().targets[k].at;
    let size = course().targets[k].size;
    let p = &mut w.players[0];
    let at = V3::new(cm(tx - from), Fx::from_int(12), cm(tz));
    let floor = sim::arena::ArenaId::YARD.get().ground_under(at);
    p.pos = V3::new(at.x, floor, at.z);
    for _ in 0..3 {
        w.advance([Input::looking_at(0, 0, 0)]);
    }
    for n in 0..120u32 {
        let p = &w.players[0];
        let mid = V3::new(cm(tx), cm(ty + size[1] / 2), cm(tz));
        let pitch = sim::aim::look_onto_closely(p.pos, 0, p.aloft, p.clear, mid);
        let mut bits = 0;
        if n < hold {
            bits |= SPACE;
        }
        if walk && n < 30 {
            bits |= W;
        }
        if n == after {
            bits |= L;
        }
        w.advance([Input::looking_at(bits, 0, pitch)]);
        if w.critters[k].state == sim::critter::is::DEAD {
            return true;
        }
    }
    false
}

/// How wide is the window for a plain jump then a click at a target `up` cm
/// hung: the share of (stand-off 0..=600 cm by 25, click 0..=40 frames after
/// the jump) that breaks it, for each of a held jump (35 frames) and a tap
/// (8), standing and walking in. Prints the grid.
#[test]
#[ignore = "measures"]
fn explore_the_plain_jump_window() {
    let k: usize = std::env::var("K")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(4);
    let up = course().targets[k].at[1];
    for kit in [1u8, 0, 2] {
        for (name, hold) in [("held", 35u32), ("tap", 8)] {
            for walk in [false, true] {
                let (mut hits, mut cells) = (0, 0);
                let (mut froms, mut afters) = (vec![], vec![]);
                for from in (0..=600).step_by(25) {
                    let mut row = String::new();
                    for after in (0..=40).step_by(2) {
                        cells += 1;
                        let hit = plain_try(kit, k, from, hold, after, walk);
                        if hit {
                            hits += 1;
                            froms.push(from);
                            afters.push(after);
                        }
                        row.push(if hit { '#' } else { '.' });
                    }
                    if std::env::var("GRID").is_ok() {
                        println!("  kit {kit} {name} walk {walk} from {from:3} {row}");
                    }
                }
                println!(
                    "K {k} UP {up} kit {kit} {name} walk {walk}: {hits}/{cells} cells; stand-off {:?}..{:?} cm, click {:?}..{:?} frames",
                    froms.iter().min(),
                    froms.iter().max(),
                    afters.iter().min(),
                    afters.iter().max()
                );
            }
        }
    }
}

#[test]
#[ignore = "measures"]
fn explore_the_lowest_unreachable_foot() {
    for up in (440..=520).step_by(10) {
        let hit: Vec<u8> = [0u8, 1, 2]
            .into_iter()
            .filter(|&kit| (25..=500).step_by(25).any(|from| floor_reach(kit, up, from)))
            .collect();
        println!("FOOT {up}: struck from the floor by kits {hit:?}");
    }
}
