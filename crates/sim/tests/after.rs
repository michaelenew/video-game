//! **After the hunt** (docs/world/creatures/after-the-hunt.md, items 1-3): the
//! hunter's fall and its going home are said once, plainly; a body lies a
//! while and goes; and the herd, with its hunter dead or resting, stands down
//! -- calm not uneasy, a sentinel that watches less -- and lets a fighter it
//! watched bring the hunter down come nearer before it shies. Printed with
//! `cargo test --release -p sim --test after -- --nocapture`.

use sim::arena::ArenaId;
use sim::critter::is;
use sim::replay::Start;
use sim::species::brackenmaw::{self, Knob, Standing, TakePhase};
use sim::species::lakestilts::{self, Mood};
use sim::state::MAX_PLAYERS;
use sim::{Class, Fx, Input, V3, World};

fn unwatched() -> World {
    let mut w = Start {
        classes: [Class::Champion; MAX_PLAYERS],
        hunt: None,
        arena: Some(ArenaId::UNDERFALL),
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
    w
}

/// The shore past its first frames, the hunter held off its first take (so
/// nothing happens that the test did not do), and the fighter unhurtable.
fn quiet() -> World {
    let mut w = unwatched();
    w.advance(idle());
    w.advance(idle());
    brackenmaw::call_off(w.monsters[0].as_mut().unwrap(), 60000);
    w.players[0].health = 10_000_000;
    w
}

fn idle() -> [Input; 2] {
    [Input::new(0), Input::new(0)]
}

fn hunter(w: &World) -> sim::monster::Monster {
    w.monsters[0].expect("the hunter")
}

fn mood(w: &World) -> Mood {
    lakestilts::mood(&w.pack.unwrap())
}

fn knob(k: Knob) -> i32 {
    brackenmaw::SPECIES.own_raw(k as usize)
}

fn met(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn on_the_ground(w: &World, x: f32, z: f32) -> V3 {
    let (x, z) = (Fx::from_int(x as i32), Fx::from_int(z as i32));
    V3::new(
        x,
        w.terrain().ground_under(V3::new(x, Fx::from_int(6), z)),
        z,
    )
}

/// Strike the hunter dead.
fn kill(w: &mut World) {
    w.monsters[0].as_mut().unwrap().health = 0;
}

/// Step `frames`, calling `each` after every one with the creature as it was
/// before the frame and as it is after (the way the play tool reads a change).
fn run(w: &mut World, frames: u32, mut each: impl FnMut(&World, Option<&sim::monster::Monster>)) {
    for _ in 0..frames {
        let before = w.monsters[0];
        w.advance(idle());
        each(w, before.as_ref());
    }
}

/// Every line the hunter's changes say over `frames`: each frame's creature
/// before it and after it, the way the play tool reads a change.
fn lines(w: &mut World, frames: u32) -> Vec<(u32, &'static str)> {
    let mut said = Vec::new();
    run(w, frames, |w, before| {
        if let (Some(b), Some(a)) = (before, w.monsters[0].as_ref())
            && let Some(text) = brackenmaw::said(b, a)
        {
            said.push((w.frame, text));
        }
    });
    said
}

// ---------------------------------------------------------------------------
// 1. A plain line
// ---------------------------------------------------------------------------

#[test]
fn it_falls_and_the_line_is_said_once() {
    let mut w = quiet();
    let said = lines(&mut w, 120);
    assert!(said.is_empty(), "nothing said while it lives: {said:?}");
    // It is struck dead *in* a frame: what the creature was before is alive.
    let mut said = Vec::new();
    let before = w.monsters[0];
    kill(&mut w);
    w.advance(idle());
    if let (Some(b), Some(a)) = (before.as_ref(), w.monsters[0].as_ref()) {
        said.extend(brackenmaw::said(b, a).map(|t| (w.frame, t)));
    }
    said.extend(lines(&mut w, 600));
    println!("{said:?}");
    assert_eq!(said.len(), 1, "one line at the fall: {said:?}");
    assert_eq!(said[0].1, "the brackenmaw falls");
}

/// Hurt below the line it breaks off, goes home and rests: the going is said
/// once, the rest is not, and a hunter that is hurt and lives never "falls".
#[test]
fn it_goes_home_and_the_line_is_said_once() {
    let mut w = quiet();
    // Awake, a fighter beside it who cannot be hurt, then hurt to under the line.
    let at = hunter(&w).pos;
    w.players[0].pos = on_the_ground(&w, met(at.x) - 8.0, met(at.z));
    for _ in 0..4 {
        w.advance(idle());
    }
    assert!(!brackenmaw::at_its_loop(&hunter(&w)), "it is awake");
    let max = hunter(&w).sp().health();
    let line = knob(Knob::BreakOff);
    w.monsters[0].as_mut().unwrap().health = max * (line - 5) / 100;
    let said = lines(&mut w, 4000);
    println!("{said:?}");
    assert!(brackenmaw::resting(&hunter(&w)), "it got home and rests");
    assert_eq!(said.len(), 1, "one line, at the going: {said:?}");
    assert_eq!(said[0].1, "the brackenmaw limps away to its den");
}

// ---------------------------------------------------------------------------
// 2. The body lies a while, then goes
// ---------------------------------------------------------------------------

#[test]
fn the_body_lies_for_its_knob_and_then_is_gone() {
    let lies = knob(Knob::FallenLies) as u32;
    let mut w = quiet();
    kill(&mut w);
    let mut fell = None;
    let mut gone = None;
    for _ in 0..(lies + 600) {
        w.advance(idle());
        match w.monsters[0] {
            Some(m) if !m.alive() && fell.is_none() => fell = Some(w.frame),
            None if gone.is_none() => gone = Some(w.frame),
            _ => {}
        }
        if let (Some(f), None) = (fell, gone) {
            // Before its time it is still there, dead, and not a hunt's end.
            if w.frame < f + lies - 2 {
                let m = hunter(&w);
                assert!(!m.alive(), "f{} it is dead and lying", w.frame);
                assert_eq!(brackenmaw::take_phase(&m), TakePhase::Fallen);
            }
        }
    }
    let (fell, gone) = (fell.expect("it fell"), gone.expect("it went"));
    println!("fell f{fell}, gone f{gone}: lay {} of {lies}", gone - fell);
    assert!(
        (gone - fell).abs_diff(lies) <= 3,
        "it lay {} frames, not about {lies}",
        gone - fell
    );
    // Nothing of it is left: the slot is free, and the herd is still there.
    assert!(w.monsters.iter().all(Option::is_none));
    assert!(w.pack.is_some());
}

/// Hurt and living, it does not go: the clock is for the dead.
#[test]
fn a_hunter_that_lives_stays() {
    let lies = knob(Knob::FallenLies) as u32;
    let mut w = quiet();
    run(&mut w, lies + 300, |_, _| {});
    assert!(w.monsters[0].is_some_and(|m| m.alive()));
}

// ---------------------------------------------------------------------------
// 3. The herd answers
// ---------------------------------------------------------------------------

/// The herd startled to an alarm that settles, in a world with its hunter as
/// `make` leaves it: its mood `after` frames later.
fn after_an_alarm(make: impl Fn(&mut World), after: u32) -> Mood {
    let mut w = quiet();
    make(&mut w);
    for _ in 0..30 {
        w.advance(idle());
    }
    let from = hunter(&w).pos;
    let World { critters, pack, .. } = &mut w;
    lakestilts::alarm(critters, pack.as_mut().unwrap(), from);
    assert_eq!(mood(&w), Mood::Alert);
    for _ in 0..after {
        w.advance(idle());
    }
    mood(&w)
}

/// Resting at its den, alive and hurt, the hunter on its way home taken as
/// far as its rest.
fn resting(w: &mut World) {
    let max = hunter(w).sp().health();
    let m = w.monsters[0].as_mut().unwrap();
    m.health = max / 5;
    brackenmaw::go_home(m);
    for _ in 0..4000 {
        w.advance(idle());
        if brackenmaw::resting(&hunter(w)) {
            return;
        }
    }
    panic!("it never got home");
}

#[test]
fn an_alarm_settles_to_uneasy_while_it_hunts_and_to_calm_with_it_dead_or_resting() {
    let alert = lakestilts::SPECIES.own_raw(lakestilts::Knob::AlertFrames as usize) as u32;
    let wait = alert + 60;
    let abroad = after_an_alarm(|_| {}, wait);
    let dead = after_an_alarm(kill, wait);
    let denned = after_an_alarm(resting, wait);
    println!("{wait} frames after the alarm: abroad {abroad:?}, dead {dead:?}, resting {denned:?}");
    assert_eq!(abroad, Mood::Uneasy, "the hunter alive: uneasy");
    assert_eq!(dead, Mood::Calm, "the hunter dead: calm");
    assert_eq!(denned, Mood::Calm, "the hunter resting: calm");
}

/// An uneasy herd goes calm the frame its hunter is found fallen, not when
/// the uneasy clock runs out.
#[test]
fn an_uneasy_herd_goes_calm_when_the_hunter_falls() {
    let mut w = quiet();
    let from = hunter(&w).pos;
    {
        let World { critters, pack, .. } = &mut w;
        lakestilts::alarm(critters, pack.as_mut().unwrap(), from);
    }
    let alert = lakestilts::SPECIES.own_raw(lakestilts::Knob::AlertFrames as usize) as u32;
    for _ in 0..alert + 30 {
        w.advance(idle());
    }
    assert_eq!(mood(&w), Mood::Uneasy);
    kill(&mut w);
    for _ in 0..4 {
        w.advance(idle());
    }
    assert_eq!(mood(&w), Mood::Calm);
}

/// The share of frames the sentinel's head is up, over a long calm.
fn sentinel_watch(make: impl Fn(&mut World), frames: u32) -> f32 {
    let mut w = quiet();
    make(&mut w);
    for _ in 0..60 {
        w.advance(idle());
    }
    let mut up = 0;
    for _ in 0..frames {
        w.advance(idle());
        let s = lakestilts::sentinel(&w.critters).expect("a sentinel");
        up += (!lakestilts::head_is_down(&w.critters[s])) as u32;
    }
    up as f32 / frames as f32
}

#[test]
fn a_sentinel_watches_less_with_the_hunter_dead_or_resting() {
    let frames = 6000;
    let abroad = sentinel_watch(|_| {}, frames);
    let dead = sentinel_watch(kill, frames);
    let denned = sentinel_watch(|w| resting(w), frames);
    println!(
        "head up {:.0}% of {frames} frames abroad, {:.0}% dead, {:.0}% with the hunter resting",
        abroad * 100.0,
        dead * 100.0,
        denned * 100.0
    );
    assert!(dead + 0.08 < abroad, "dead {dead} abroad {abroad}");
    assert!(denned + 0.08 < abroad, "resting {denned} abroad {abroad}");
}

/// More adults have their heads down at once.
fn adults_down(make: impl Fn(&mut World), frames: u32) -> f32 {
    let mut w = quiet();
    make(&mut w);
    for _ in 0..60 {
        w.advance(idle());
    }
    let (mut down, mut seen) = (0u32, 0u32);
    for _ in 0..frames {
        w.advance(idle());
        let s = lakestilts::sentinel(&w.critters);
        for (i, c) in w.critters.iter().enumerate() {
            if c.alive() && c.kind == lakestilts::ADULT && Some(i) != s {
                seen += 1;
                down += lakestilts::head_is_down(c) as u32;
            }
        }
    }
    down as f32 / seen as f32
}

#[test]
fn more_of_the_herd_is_grazing_at_once_with_the_hunter_dead() {
    let abroad = adults_down(|_| {}, 6000);
    let dead = adults_down(kill, 6000);
    println!(
        "adults with the head down {:.0}% abroad, {:.0}% dead",
        abroad * 100.0,
        dead * 100.0
    );
    assert!(dead > abroad + 0.05, "dead {dead} abroad {abroad}");
}

// ---------------------------------------------------------------------------
// The hold toward a fighter who saw it fall
// ---------------------------------------------------------------------------

/// The nearest adult to the herd's middle, and a spot `d` metres from it on
/// the side of the fighter's start.
fn spot_from_the_herd(w: &World, d: f32) -> V3 {
    let start = w.players[0].pos;
    let near = w
        .critters
        .iter()
        .filter(|c| c.alive() && c.kind == lakestilts::ADULT)
        .min_by_key(|c| c.pos.sub(start).flat_len().raw())
        .expect("an adult");
    let to = start.sub(near.pos);
    let flat = V3::new(to.x, Fx::ZERO, to.z).normalized();
    let at = near.pos.add(flat.scale(Fx::from_int(d as i32)));
    on_the_ground(w, met(at.x), met(at.z))
}

/// A fighter stood `then` metres off the herd while the hunter fell, then
/// brought to `now` metres off it and left standing: how many frames, if any,
/// before the herd is startled (out of Calm into Alert).
fn startled_after(then: f32, now: f32, frames: u32) -> Option<u32> {
    let mut w = quiet();
    let from = spot_from_the_herd(&w, then);
    w.players[0].pos = from;
    for _ in 0..30 {
        w.advance(idle());
    }
    kill(&mut w);
    for _ in 0..6 {
        w.advance(idle());
    }
    let saw = w.pack.unwrap().per[0] >> 31 == 1;
    w.players[0].pos = spot_from_the_herd(&w, now);
    w.players[0].vel = V3::ZERO;
    let mut startled = None;
    for f in 0..frames {
        w.advance(idle());
        if startled.is_none() && !matches!(mood(&w), Mood::Calm | Mood::Uneasy) {
            startled = Some(f);
        }
    }
    println!(
        "stood {then} m off at the fall (marked as having seen it: {saw}), then {now} m: startled after {startled:?}"
    );
    startled
}

/// **A fighter the herd watched bring the hunter down is let nearer**: stood
/// twelve metres off, inside the sight of a herd that did not see it fall,
/// it is read within seconds; stood there by one that did, it is not -- and
/// closer, inside the share of the sight that is left it, it is again.
#[test]
fn a_fighter_who_was_there_when_it_fell_is_let_come_nearer() {
    let (far, near, close) = (60.0, 12.0, 5.0);
    let stranger = startled_after(far, near, 1500);
    let witness = startled_after(25.0, near, 1500);
    let closer = startled_after(25.0, close, 1500);
    assert!(
        stranger.is_some(),
        "a fighter who was not there is seen at {near} m"
    );
    assert!(
        witness.is_none(),
        "a fighter who was there is not, at {near} m"
    );
    assert!(closer.is_some(), "but is, at {close} m: {closer:?}");
}

/// Abroad, the hunter's fall is not what the herd saw: nobody is marked.
#[test]
fn nobody_is_marked_while_the_hunter_lives() {
    let mut w = quiet();
    w.players[0].pos = spot_from_the_herd(&w, 25.0);
    for _ in 0..90 {
        w.advance(idle());
    }
    assert_eq!(brackenmaw::standing(&w), Standing::Abroad);
    assert!(w.pack.unwrap().per.iter().all(|p| p >> 31 == 0));
    assert!(w.critters.iter().any(|c| c.state != is::DEAD));
}
