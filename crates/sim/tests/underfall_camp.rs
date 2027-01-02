//! **The relief party's camp on the top of the climb**
//! (`sim::underfall::camp`, `docs/world/first-hour/plan.md` step 3). Since
//! 2027-01-02 nobody is chosen here (the owner: "the first hunt being how you
//! earn the first class"): the five hunters are pictures, and X at the captain
//! once he is done takes the Recruit to Harrowgate as a Recruit. The class is
//! chosen there, with the plate (`tests/advance.rs`, `tests/harrow_proof.rs`).
//! Then the walk, from where the climb comes out to the captain, timed.

use sim::arena::ArenaId;
use sim::breed::world::FirstHunt;
use sim::class::{ALL_CLASSES, MOVERS};
use sim::input::{Destination, Travel};
use sim::replay::{Event, Start, Tape};
use sim::salvage::{Carry, Piece, Weapon};
use sim::state::{MAX_PLAYERS, World};
use sim::underfall::{bowl, camp, course, summit};
use sim::wreck::Camp;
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

/// A step in front of a class's picture, on the captain's side, map metres.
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

/// A Novice with a spear and a salve, stood before a class's picture.
fn at_picture(class: Class) -> World {
    let mut w = start().world();
    w.advance(ask(Travel::NOVICE));
    let kit = &mut w.players[0].kit;
    kit.take(Piece::Weapon(Weapon::Spear)).unwrap();
    kit.take(Piece::Salve).unwrap();
    stand(&mut w, before(class));
    w
}

/// A Recruit from the summit, holding the plate, handed to a class's hunter:
/// the class is the seat's from then on.
fn graduate(class: Class) -> World {
    let mut w = at_picture(class);
    w.advance(ask(Travel::arena(ArenaId::YARD)));
    assert!(w.harrow_hunt_laid());
    w.bred.first_hunt = FirstHunt::HarrowPlate;
    let h = sim::harrow::camp::hunter_of(class).unwrap();
    stand(
        &mut w,
        V3::new(
            sim::arena::cm(h.mark.x),
            Fx::from_int(1),
            sim::arena::cm(h.mark.z),
        ),
    );
    w.advance(ask(Travel::TAKE));
    assert_eq!(w.players[0].class, class);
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

/// **Nobody is chosen at the summit**: a Recruit before any of the five
/// pictures, with X or with the wire's word for any class, is the Recruit it
/// was, and the world is as if nothing was said.
#[test]
fn no_hunter_at_the_summit_gives_a_class() {
    for class in MOVERS {
        let w = at_picture(class);
        for word in ALL_CLASSES
            .into_iter()
            .map(Travel::step_up)
            .chain([Travel::TAKE])
        {
            let mut asked = w.clone();
            let mut same = w.clone();
            asked.advance(ask(word));
            same.advance(idle());
            assert_eq!(asked.players[0].class, Class::Recruit, "{class:?}");
            assert_eq!(asked.players[0].kit, same.players[0].kit);
            assert_eq!(asked.becoming(0), None);
            assert!(!asked.can_advance(0));
        }
    }
}

/// **X at the captain once he is done is the road to Harrowgate**, and only
/// then: the Recruit goes as it is (the class not chosen, the loot and the
/// morph kept, nothing graduated), and the first quarry is laid there on the
/// transition.
#[test]
fn x_at_the_captain_after_the_exchange_takes_the_recruit_to_harrowgate_as_a_recruit() {
    let out = out_of_the_climb();
    let mut walk = Walk::new(&out);
    walk.w.advance(ask(Travel::MORPH));
    walk.w.players[0]
        .kit
        .take(Piece::Weapon(Weapon::Spear))
        .unwrap();
    walk.w.players[0].kit.take(Piece::Salve).unwrap();
    let (kit, morph) = (walk.w.players[0].kit, walk.w.morphs[0]);
    walk.to(camp::at(camp::CAPTAIN.at), 2.0);
    // Not before he is done, however near.
    assert!(!walk.c.can_leave(&walk.w));
    assert!(!walk.c.leave(&walk.w));
    assert_eq!(walk.c.prompt(&walk.w), None);
    while walk.heard.iter().all(|h| h.1 != camp::LINES[4].says) {
        walk.step(0, 0);
        assert!(walk.frames < 3000, "heard only {:?}", walk.heard);
    }
    assert!(!walk.c.can_leave(&walk.w), "still talking");
    walk.wait(camp::DONE);
    assert!(walk.c.can_leave(&walk.w));
    assert_eq!(walk.c.prompt(&walk.w), Some(camp::LEAVE));
    // Out of his mark: no.
    let mut far = Walk::new(&walk.w);
    far.c = walk.c.clone();
    let aside = camp::at(camp::CAPTAIN.at).add(V3::new(Fx::from_int(30), Fx::ZERO, Fx::ZERO));
    stand(&mut far.w, aside);
    assert!(!far.c.can_leave(&far.w) && !far.c.leave(&far.w));
    assert_eq!(
        far.c.prompt(&far.w),
        None,
        "the prompt is gone out of reach"
    );
    // At him: the word is queued, and the next frames carry it out.
    assert!(walk.c.leave(&walk.w));
    assert!(!walk.c.leave(&walk.w), "once");
    let trip = walk.c.clone().word();
    assert_eq!(trip.destination(), Some(Destination::Arena(ArenaId::YARD)));
    walk.step(0, 0);
    walk.wait(1);
    let w = &walk.w;
    assert_eq!(w.arena, ArenaId::YARD);
    assert!(w.harrow_hunt_laid(), "the first quarry was laid on arrival");
    assert!(w.standing_course().is_none(), "free roam");
    assert_eq!(w.players[0].class, Class::Recruit, "not chosen");
    assert_eq!(w.players[0].kit, kit, "the loot is kept, nothing graduated");
    assert_ne!(w.players[0].kit, Carry::GRADUATED);
    assert_eq!(w.morphs[0], morph);
    assert_eq!(w.bred.first_hunt, FirstHunt::HarrowLaid);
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
fn a_forged_word_anywhere_in_the_underfall_does_nothing() {
    let elsewhere = [
        before(Class::Elementalist),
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
        let mut w = at_picture(Class::Elementalist);
        stand(&mut w, at);
        let mut same = w.clone();
        w.advance(ask(Travel::step_up(Class::Elementalist)));
        same.advance(idle());
        assert_eq!(w.state_checksum(), same.state_checksum(), "{at:?}");
    }
    // A seat that is nobody's Novice, before a picture.
    let mut w = start().world();
    stand(&mut w, before(Class::DualMage));
    w.advance(ask(Travel::step_up(Class::DualMage)));
    assert_eq!(w.players[0].class, Class::Champion);
    assert_eq!(w.players[0].kit, Carry::NONE);
}

#[test]
fn the_class_is_kept_through_death_restart_and_the_valley_word() {
    let mut w = graduate(Class::ShadowReaver);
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
    // The Recruit saved at Harrowgate holding the plate: the tape starts
    // from that camp, walks to a hunter and presses X.
    let mut w = at_picture(Class::BloodMage);
    w.advance(ask(Travel::arena(ArenaId::YARD)));
    w.bred.first_hunt = FirstHunt::HarrowPlate;
    let start = sim::replay::Camp::arrival(&w, &[]).expect("a Recruit's camp");
    let mut w = start.world();
    let mut tape = Tape::begin(&w, "test");
    tape.start = start;
    let h = sim::harrow::camp::hunter_of(Class::BloodMage).unwrap();
    let at = V3::new(
        sim::arena::cm(h.mark.x),
        Fx::from_int(1),
        sim::arena::cm(h.mark.z),
    )
    .sub(w.map_origin());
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
    for _ in 0..30 {
        play(&mut w, idle());
    }
    play(&mut w, ask(Travel::TAKE));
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
}

#[test]
fn from_the_climb_out_to_the_captain_and_away_timed() {
    let out = out_of_the_climb();
    // Everything heard: up to the captain and stand until he is done, then go.
    let mut all = Walk::new(&out);
    all.to(camp::at(camp::CAPTAIN.at), 2.0);
    let at_captain = all.seconds();
    let last = camp::LINES.len() - 1;
    while all.heard.iter().all(|h| h.1 != camp::LINES[last].says) {
        all.step(0, 0);
        assert!(all.frames < 3000, "heard only {:?}", all.heard);
    }
    all.wait(camp::DONE - camp::LINES[last].from);
    let told = all.seconds();
    assert!(all.c.leave(&all.w));
    all.wait(2);
    assert_eq!(all.w.arena, ArenaId::YARD);
    println!(
        "captain at {at_captain:4.1} s, told at {told:4.1} s, away at {:4.1} s",
        all.seconds()
    );
    assert!(all.seconds() < 60.0, "{}", all.seconds());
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
/// step -- the view, the captain, his say, X -- one line a frame, written to
/// `$FILM_OUT`. `cargo test -p sim --test underfall_camp -- --ignored
/// film_the_leaving`, with `FILM_OUT=target/leaving.path`; it prints the frame
/// `X` is pressed on.
#[test]
#[ignore = "writes a film's path, only when asked"]
fn film_the_leaving() {
    let Ok(out) = std::env::var("FILM_OUT") else {
        return;
    };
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
    w.wait(camp::DONE + 60);
    let pressed = w.frames;
    assert!(w.c.leave(&w.w));
    w.wait(30);
    let text: String = w
        .trail
        .iter()
        .map(|[x, y, z, a, b]| format!("{x} {y} {z} {a} {b}\n"))
        .collect();
    std::fs::write(&out, text).unwrap();
    println!("X@{pressed} ({} frames)", w.frames);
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
    // Nothing of the cut lines: nobody is told to pick, nobody is promised a kit.
    assert!(
        heard
            .iter()
            .all(|h| !h.1.contains("Pick") && !h.1.contains("kit"))
    );
}
