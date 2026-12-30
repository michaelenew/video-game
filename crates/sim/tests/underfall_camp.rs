//! **The class choice at the camp on the top of the climb**
//! (`sim::underfall::camp`, `Destination::Become`,
//! `docs/world/first-hour/plan.md` step 3): a Novice before a hunter takes
//! that class and no other, nobody else, nowhere else; and it is kept. Then
//! the walk, from where the climb comes out to each of the five, timed.

use sim::arena::ArenaId;
use sim::class::{ALL_CLASSES, MOVERS};
use sim::input::{Destination, Travel};
use sim::replay::{Event, Start, Tape};
use sim::salvage::{Carry, Piece, Weapon};
use sim::state::{MAX_PLAYERS, World};
use sim::underfall::{bowl, camp, course, summit};
use sim::wreck::{Camp, Pressed};
use sim::{Class, Fx, Input, V3};

mod pilot;

fn ask(travel: Travel) -> [Input; 2] {
    [Input::default().travelling(travel), Input::default()]
}

fn idle() -> [Input; 2] {
    [Input::default(); 2]
}

fn start() -> Start {
    Start {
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
}

/// A step in front of a class's hunter, on the captain's side, map metres.
fn before(class: Class) -> V3 {
    let h = camp::hunter(class).expect("a hunter");
    let at = camp::at(h.mark.at);
    let to = camp::at(camp::CAPTAIN.at).sub(at).normalized();
    at.add(V3::new(to.x, Fx::ZERO, to.z))
}

fn stand(w: &mut World, map: V3) {
    let at = map.sub(w.map_origin());
    let p = &mut w.players[0];
    p.pos = at;
    p.vel = V3::ZERO;
    for _ in 0..30 {
        w.advance(idle());
    }
}

/// A Novice with a spear and a salve, stood before a class's hunter.
fn at_hunter(class: Class) -> World {
    let mut w = start().world();
    w.advance(ask(Travel::NOVICE));
    let kit = &mut w.players[0].kit;
    kit.take(Piece::Weapon(Weapon::Spear)).unwrap();
    kit.take(Piece::Salve).unwrap();
    stand(&mut w, before(class));
    assert_eq!(w.at_hunter(0), Some(class), "stood before them");
    w
}

#[test]
fn the_word_round_trips_for_every_class() {
    for class in ALL_CLASSES {
        assert_eq!(
            Travel::step_up(class).destination(),
            Some(Destination::Become(class))
        );
    }
}

#[test]
fn each_hunter_gives_their_class_and_no_other() {
    for class in MOVERS {
        let mut w = at_hunter(class);
        for other in ALL_CLASSES.into_iter().filter(|c| *c != class) {
            let mut same = w.clone();
            let mut asked = w.clone();
            asked.advance(ask(Travel::step_up(other)));
            same.advance(idle());
            assert_eq!(asked.state_checksum(), same.state_checksum(), "{other:?}");
        }
        w.advance(ask(Travel::step_up(class)));
        let p = w.players[0];
        assert_eq!(p.class, class);
        assert_eq!(p.kit, Carry::GRADUATED, "{}", class.name());
        assert_ne!(p.class, Class::Recruit);
        assert!(p.health > 0);
        assert_eq!(w.at_hunter(0), None, "it is taken once");
    }
}

/// **The accepted summit choice is the road to Harrowgate**. The game's
/// travel word is the ordinary arena word, so the yard arrival keeps the
/// chosen class, the graduated kit and the seat's morph.
#[test]
fn the_summit_choice_travels_to_harrowgate_with_progress() {
    for class in MOVERS {
        let mut w = at_hunter(class);
        w.advance(ask(Travel::MORPH));
        let before = w.clone();
        w.advance(ask(Travel::step_up(class)));
        let trip = camp::after_choice(&before, &w).expect("accepted summit choice");
        assert_eq!(trip.destination(), Some(Destination::Arena(ArenaId::YARD)));

        w.advance(ask(trip));
        w.advance(idle());
        assert_eq!(w.arena, ArenaId::YARD);
        assert!(w.harrow_hunt_laid(), "the first quarry was laid on arrival");
        assert!(
            w.standing_course().is_none(),
            "the camp arrival is free roam"
        );
        assert_eq!(w.players[0].class, class);
        assert_eq!(w.players[0].kit, Carry::GRADUATED);
        assert!(w.morphs[0].has);

        let mut failed = before.clone();
        let other = MOVERS.into_iter().find(|&other| other != class).unwrap();
        failed.advance(ask(Travel::step_up(other)));
        assert_eq!(camp::after_choice(&before, &failed), None);
    }
}

/// The table: the Bulwark has no hunter, the five stand apart so that no two
/// share ground, and the captain's ground is nobody's.
#[test]
fn the_marks_are_apart() {
    assert!(camp::hunter(Class::Bulwark).is_none());
    assert_eq!(camp::HUNTERS.map(|h| h.class), MOVERS);
    for (i, a) in camp::HUNTERS.iter().enumerate() {
        for b in camp::HUNTERS.iter().skip(i + 1) {
            let d = camp::gap(camp::at(a.mark.at), b.mark.at);
            assert!(
                d > sim::arena::cm(a.mark.radius + b.mark.radius),
                "{:?} and {:?}",
                a.class,
                b.class
            );
        }
        if i + 1 < camp::HUNTERS.len() {
            let d = camp::gap(camp::at(a.mark.at), camp::HUNTERS[i + 1].mark.at);
            assert!(
                d >= Fx::from_int(4) && d <= Fx::from_int(6),
                "{:?}",
                a.class
            );
        }
        assert!(camp::gap(camp::at(a.mark.at), camp::CAPTAIN.at) > Fx::from_int(8));
    }
}

#[test]
fn walking_away_cancels_the_question() {
    let mut w = at_hunter(Class::Champion);
    let kit = w.players[0].kit;
    let mut c = Camp::wake(&w);
    assert_eq!(c.choose(&w), Some(Pressed::Asked(Class::Champion)));
    assert!(c.prompt(&w).expect("a prompt").contains("X again"));
    stand(&mut w, camp::at(camp::FIRE));
    c.hear(&w);
    assert_eq!(c.pick(), None);
    assert_eq!(c.choose(&w), None);
    assert_eq!(w.players[0].kit, kit);
    stand(&mut w, before(Class::Champion));
    c.hear(&w);
    assert_eq!(
        c.choose(&w),
        Some(Pressed::Asked(Class::Champion)),
        "asked afresh"
    );
}

#[test]
fn a_forged_word_elsewhere_or_in_the_pit_does_nothing() {
    let under = before(Class::Elementalist);
    let elsewhere = [
        // The wake spot, the fire, the captain, under the camp.
        V3::new(Fx::from_int(-21), Fx::from_int(46), Fx::from_int(24)),
        camp::at(camp::FIRE),
        camp::at(camp::CAPTAIN.at),
        V3::new(
            Fx::ratio(summit::VIEW_EYE.0, 100),
            Fx::from_int(192),
            Fx::ratio(summit::VIEW_EYE.2, 100),
        ),
    ];
    for at in elsewhere {
        let mut w = at_hunter(Class::Elementalist);
        stand(&mut w, at);
        let mut same = w.clone();
        w.advance(ask(Travel::step_up(Class::Elementalist)));
        same.advance(idle());
        assert_eq!(w.state_checksum(), same.state_checksum(), "{at:?}");
    }
    let deep = V3::new(under.x, Fx::from_int(46), under.z);
    assert_eq!(camp::hunter_at(deep), None);
    // A seat that is nobody's Novice, before a hunter.
    let mut w = start().world();
    stand(&mut w, before(Class::DualMage));
    w.advance(ask(Travel::step_up(Class::DualMage)));
    assert_eq!(w.players[0].class, Class::Champion);
    assert_eq!(w.players[0].kit, Carry::NONE);
}

#[test]
fn the_class_is_kept_through_death_restart_and_the_valley_word() {
    let mut w = at_hunter(Class::ShadowReaver);
    w.advance(ask(Travel::step_up(Class::ShadowReaver)));
    let held = |w: &World, when: &str| {
        assert_eq!(w.players[0].class, Class::ShadowReaver, "{when}");
        assert_eq!(w.players[0].kit, Carry::GRADUATED, "{when}");
    };
    w.players[0].health = 0;
    for _ in 0..180 {
        w.advance(idle());
    }
    assert!(w.players[0].health > 0, "woke again");
    held(&w, "death");
    for (travel, when) in [(Travel::RESTART, "restart"), (Travel::VALLEY, "valley")] {
        w.advance(ask(travel));
        w.advance(idle());
        held(&w, when);
        // The waking word the game sends after a restart makes no Novice of it.
        w.advance(ask(Travel::NOVICE));
        held(&w, when);
    }
}

#[test]
fn a_tape_that_starts_at_the_camp_replays_to_the_same_world() {
    let mut w = start().world();
    let mut tape = Tape::begin(&w, "test");
    let at = before(Class::BloodMage).sub(w.map_origin());
    let stood = Event::Stand {
        seat: 0,
        at: [at.x.raw(), at.y.raw(), at.z.raw()],
        facing: [-Fx::ONE.raw(), 0],
    };
    tape.note(w.frame, stood);
    stood.apply(&mut w);
    let mut play = |w: &mut World, inputs: [Input; 2]| {
        tape.record(w.frame, inputs);
        w.advance(inputs);
    };
    play(&mut w, ask(Travel::NOVICE));
    for _ in 0..30 {
        play(&mut w, idle());
    }
    play(&mut w, ask(Travel::step_up(Class::BloodMage)));
    for _ in 0..30 {
        play(&mut w, idle());
    }
    assert_eq!(w.players[0].class, Class::BloodMage);
    tape.finish(&w);
    let back = Tape::from_text(&tape.to_text()).expect("reads back");
    assert_eq!(back.events, tape.events);
    let end = back
        .play(&mut sim::replay::Unfed, |_, _, _| {})
        .expect("plays");
    assert_eq!(back.matched(&end), Some(true));
}

/// The one-minute climb's last leg: from its last rest on to the slab,
/// up, and off it on to the lid.
fn ride_out(w: &mut World) {
    use sim::underfall::seam;
    let m = |v: i32| Fx::ratio(v, 100);
    let rest = seam::RESTS[seam::RESTS.len() - 1]
        .middle()
        .sub(w.map_origin());
    let p = &mut w.players[0];
    p.pos = rest;
    p.vel = V3::ZERO;
    p.grounded = true;
    p.falling_from(rest.y);
    let k = seam::SLABS.len() - 1;
    let slab = seam::slabs()[k];
    let whole = slab.ride_frames();
    let walk = |w: &mut World, to: (i32, i32)| {
        let at = V3::new(m(to.0), Fx::ZERO, m(to.1)).sub(w.map_origin());
        let d = at.sub(w.players[0].pos);
        let aim = sim::math::atan2_turns(d.z, d.x).raw() as u16;
        let near = V3::new(d.x, Fx::ZERO, d.z).len().raw() < Fx::ONE.raw() / 2;
        let bits = if near { 0 } else { Input::W };
        w.advance([Input::looking_at(bits, aim, 0), Input::new(0)]);
    };
    for _ in 0..1500 {
        if w.lifts[k] == whole {
            break;
        }
        walk(w, seam::SLABS[k].at);
    }
    assert_eq!(w.lifts[k], whole, "the last slab never got to the top");
    for _ in 0..180 {
        walk(w, seam::OUT.0);
    }
    let at = w.players[0].pos.add(w.map_origin());
    assert!(
        w.players[0].grounded && at.y == m(19000),
        "not out on the lid: {at:?}"
    );
}

/// The recruit just out of the climb: the last hop (or the last slab's ride)
/// on to the lid, run as play.
fn out_of_the_climb() -> World {
    let c = course::course();
    let last = c.stands[*c.line.last().expect("a line")].solid();
    let mut w = start().world();
    w.advance(ask(Travel::NOVICE));
    if sim::underfall::seam::LAID {
        ride_out(&mut w);
    } else {
        let (from, to) = (pilot::local(&w, last), pilot::local(&w, c.exit.solid()));
        pilot::jump(&mut w, from, to).expect("the last hop");
    }
    for _ in 0..30 {
        w.advance(idle());
    }
    w
}

/// A walk in progress: the world, the session's memory and what was heard.
struct Walk {
    w: World,
    c: Camp,
    frames: u32,
    heard: Vec<(&'static str, &'static str)>,
    /// Every frame's feet and look, for `film_the_choice`.
    trail: Vec<[f32; 5]>,
    look: f32,
}

impl Walk {
    fn new(w: &World) -> Walk {
        Walk {
            w: w.clone(),
            c: Camp::wake(w),
            frames: 0,
            heard: Vec::new(),
            trail: Vec::new(),
            look: 0.0,
        }
    }

    fn step(&mut self, keys: u16, aim: u16) {
        let travel = self.c.word();
        self.w.advance([
            Input::looking_at(keys, aim, 0).travelling(travel),
            Input::new(0),
        ]);
        self.frames += 1;
        if aim != 0 {
            self.look = aim as f32 / 65536.0 * std::f32::consts::TAU;
        }
        let at = self.w.players[0].pos.add(self.w.map_origin());
        self.trail.push([
            at.x.to_f32_for_render(),
            at.y.to_f32_for_render(),
            at.z.to_f32_for_render(),
            self.look,
            -0.12,
        ]);
        if let Some(said) = self.c.hear(&self.w) {
            self.heard.push((said.who, said.says));
        }
    }

    /// Forward to within `near` metres of a map point, on the keys, going
    /// round what holds it.
    fn to(&mut self, goal: V3, near: f32) {
        let (mut best, mut since, mut aside) = (f32::MAX, 0, 0);
        for f in 0..1800 {
            let here = self.w.players[0].pos.add(self.w.map_origin());
            let d = V3::new(goal.x.sub(here.x), Fx::ZERO, goal.z.sub(here.z));
            let gap = d.len().to_f32_for_render();
            if gap <= near {
                return;
            }
            if gap < best - 0.5 {
                (best, since) = (gap, f);
            } else if f - since > 60 && aside == 0 {
                aside = 30;
            }
            let aim = sim::math::atan2_turns(d.z, d.x).raw() as u16;
            let mut keys = Input::W;
            if aside > 0 {
                aside -= 1;
                keys |= Input::A;
            }
            self.step(keys, aim);
        }
        panic!("held on the way to {goal:?}");
    }

    fn wait(&mut self, frames: u32) {
        for _ in 0..frames {
            self.step(0, 0);
        }
    }

    fn seconds(&self) -> f32 {
        self.frames as f32 / 60.0
    }

    /// Ask, confirm, and the captain's answer.
    fn choose(&mut self, class: Class) {
        assert_eq!(self.w.at_hunter(0), Some(class));
        assert_eq!(self.c.choose(&self.w), Some(Pressed::Asked(class)));
        self.wait(20);
        assert_eq!(self.c.choose(&self.w), Some(Pressed::Taking(class)));
        self.wait(1);
        assert_eq!(self.w.players[0].class, class);
        assert_eq!(self.w.players[0].kit, Carry::GRADUATED);
        assert_eq!(self.c.saying(&self.w).map(|s| s.says), Some(camp::AFTER));
    }
}

/// How long a person takes over a hunter's two sentences, frames.
const READ: u32 = 360;

#[test]
fn from_the_climb_out_to_each_of_the_five_timed() {
    let out = out_of_the_climb();
    assert_eq!(out.at_hunter(0), None, "offered on the way out");
    for class in MOVERS {
        // Everything read: up to the captain and stand until he is done, then
        // past each hunter, stopping to read, back to the one wanted.
        let mut all = Walk::new(&out);
        all.to(camp::at(camp::CAPTAIN.at), 2.0);
        let at_captain = all.seconds();
        while all.heard.iter().all(|h| h.1 != camp::LINES[6].says) {
            all.step(0, 0);
            assert!(all.frames < 3000, "heard only {:?}", all.heard);
        }
        all.wait(camp::DONE - camp::LINES[6].from);
        let told = all.seconds();
        for h in &camp::HUNTERS {
            all.to(before(h.class), 0.7);
            all.wait(READ);
            assert!(all.heard.iter().any(|s| *s == (h.class.name(), h.says)));
        }
        all.to(camp::at(camp::FIRE), 1.0);
        all.to(before(class), 0.7);
        all.choose(class);
        // Nothing read: straight to them.
        let mut none = Walk::new(&out);
        none.to(before(class), 1.0);
        none.choose(class);
        println!(
            "{:<13} captain at {at_captain:4.1} s, told at {told:4.1} s, all five read and chosen at {:4.1} s; straight there {:4.1} s",
            class.name(),
            all.seconds(),
            none.seconds()
        );
        assert!(all.seconds() < 90.0, "{}: {}", class.name(), all.seconds());
        assert!(
            none.seconds() < 20.0,
            "{}: {}",
            class.name(),
            none.seconds()
        );
    }
}

/// The marks stand on the bowl's floor, on footing: nobody floats or sinks.
#[test]
fn every_mark_is_on_the_ground() {
    let w = out_of_the_climb();
    let marks = camp::HUNTERS
        .iter()
        .map(|h| (h.class.name(), h.mark.at))
        .chain([("captain", camp::CAPTAIN.at), ("fire", camp::FIRE)]);
    for (who, mark) in marks {
        let o = w.map_origin();
        let mut p = camp::at(mark).sub(o);
        p.y = p.y.add(Fx::from_int(5));
        let ground = w.terrain().ground_under(p).add(o.y);
        println!("{who}: ground at {:.2}", ground.to_f32_for_render());
        let off = ground.sub(sim::arena::cm(bowl::DATUM)).abs();
        assert!(off < Fx::from_int(2), "{who}: {off:?}");
    }
}

/// **The view first**: out in the open at the summit and no nearer the
/// captain than [`camp::PAST`], he does not hail until [`camp::BREATH`]
/// frames have passed; and a recruit who walks up to him is hailed at once.
#[test]
fn the_captain_waits_for_the_view() {
    let out = out_of_the_climb();
    let captain = camp::at(camp::CAPTAIN.at);
    let hailed = |w: &Walk| {
        w.heard
            .iter()
            .any(|h| h.0 == camp::CAPTAIN_NAME && h.1 == camp::LINES[0].says)
    };
    // Standing in his hearing, off his hail's near mark, still.
    let mut still = Walk::new(&out);
    still.to(captain, f32::from(camp::PAST as i16) + 3.0);
    let here = still.w.players[0].pos.add(still.w.map_origin());
    let gap = V3::new(here.x.sub(captain.x), Fx::ZERO, here.z.sub(captain.z)).len();
    assert!(
        gap.to_f32_for_render() > camp::PAST as f32,
        "not past the mark yet"
    );
    // On the way he may speak only once the breath is over.
    assert!(
        !hailed(&still) || still.frames >= camp::BREATH,
        "hailed after {} frames, before the breath",
        still.frames
    );
    for _ in 0..camp::BREATH {
        still.step(0, 0);
    }
    assert!(hailed(&still), "never hailed");
    // Walking up to him ends the breath early.
    let mut up = Walk::new(&out);
    up.to(captain, camp::PAST as f32 - 1.0);
    up.step(0, 0);
    assert!(hailed(&up), "walking up to him was not a hail");
    assert!(up.frames < camp::BREATH + 600);
}

/// **The film's path** (`SHOT_PATH`): the whole moment from the climb's last
/// step -- the view, the captain, the walk to a hunter, `X`, `X` -- one line a
/// frame, written to `$FILM_OUT`. `cargo test -p sim --test underfall_camp --
/// --ignored film_the_choice`, with `FILM_OUT=target/choice.path` and
/// `FILM_CLASS=elementalist`; it prints the frames `X` is pressed on.
#[test]
#[ignore = "writes a film's path, only when asked"]
fn film_the_choice() {
    let Ok(out) = std::env::var("FILM_OUT") else {
        return;
    };
    let class = std::env::var("FILM_CLASS")
        .ok()
        .and_then(|n| sim::replay::class_named(&n))
        .unwrap_or(Class::Elementalist);
    let captain = camp::at(camp::CAPTAIN.at);
    let mut w = Walk::new(&out_of_the_climb());
    // The view: a breath out on the lid, turning a little to take it in.
    let face = {
        let here = w.w.players[0].pos.add(w.w.map_origin());
        sim::math::atan2_turns(captain.z.sub(here.z), captain.x.sub(here.x)).raw() as u16
    };
    for k in 0..240u32 {
        let sway = (k as i32 * 60).min(14000) - 7000;
        w.step(0, face.wrapping_add(sway as u16).max(1));
    }
    w.to(captain, 6.0);
    w.wait(660);
    // Where a person stops: as far out as the hunter's line is heard.
    let stop: f32 = std::env::var("FILM_STOP")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(0.7);
    let mark = camp::at(camp::hunter(class).expect("a hunter").mark.at);
    w.to(mark, stop);
    w.wait(100);
    let first = w.frames;
    assert_eq!(w.c.choose(&w.w), Some(Pressed::Asked(class)));
    w.wait(90);
    let second = w.frames;
    assert_eq!(w.c.choose(&w.w), Some(Pressed::Taking(class)));
    w.wait(300);
    assert_eq!(w.w.players[0].class, class);
    let text: String = w
        .trail
        .iter()
        .map(|[x, y, z, a, b]| format!("{x} {y} {z} {a} {b}\n"))
        .collect();
    std::fs::write(&out, text).unwrap();
    println!("X@{first},X@{second} ({} frames)", w.frames);
}

#[test]
fn the_summit_report_and_dispatch_reach_story_and_prose_in_order() {
    let mut w = start().world();
    w.advance(ask(Travel::NOVICE));
    stand(&mut w, camp::at(camp::CAPTAIN.at));
    let mut memory = Camp::wake(&w);
    let mut heard = Vec::new();
    for _ in 0..camp::DONE {
        if let Some(event) = memory.hear(&w) {
            let visible = memory.saying(&w).unwrap();
            assert_eq!((event.who, event.says), (visible.who, visible.says));
            heard.push((event.who, event.says));
        }
        w.advance(idle());
    }
    assert_eq!(heard.len(), camp::LINES.len());
    assert_eq!(heard[2].0, Class::Recruit.name());
    assert!(heard[2].1.contains("Maren") && heard[2].1.contains("ledge"));
    assert_eq!(heard[3].0, camp::CAPTAIN_NAME);
    assert!(heard[3].1.contains("litter"));
}
