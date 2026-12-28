//! **`hop`: the tester's own jump**, its report, the tally, hands mode, the
//! pilot's switch and the ground that moves.

use play::Session;
use sim::fixed::Fx;
use sim::math::V3;

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0).round() as i32)
}

fn stand(s: &mut Session, x: f32, y: f32, z: f32) {
    s.stand_at(x, y + 0.02, z);
    s.run("step 30");
}

fn recruit() -> Session {
    let mut s = Session::new();
    s.run("start underfall novice");
    s.world_mut().bred.on = false;
    s
}

fn apron() -> Session {
    let mut s = recruit();
    let a = sim::underfall::layout::APRON;
    stand(
        &mut s,
        a.x as f32 / 100.0,
        a.top as f32 / 100.0,
        a.z as f32 / 100.0,
    );
    s
}

fn ground_at(s: &Session, x: f32, z: f32) -> f32 {
    let o = s.world().map_origin();
    let p = V3::new(fx(x).sub(o.x), Fx::from_int(20), fx(z).sub(o.z));
    s.world()
        .terrain()
        .ground_under(p)
        .add(o.y)
        .to_f32_for_render()
}

fn first_line(r: &str) -> &str {
    r.lines().find(|l| l.starts_with("hop ")).unwrap_or(r)
}

#[test]
fn the_pilot_runs_only_when_switched_on() {
    if !sim::underfall::seam::LAID {
        return;
    }
    let ask = |on: bool| {
        let mut s = apron();
        s.pilot(on);
        let mut said = String::new();
        for _ in 0..3 {
            said.push_str(&s.run("climb course 30s"));
        }
        (said, s.world().checksum())
    };
    let (with, a) = ask(true);
    let (without, b) = ask(false);
    assert_ne!(a, b, "{with}\n{without}");
    assert!(!without.contains("out on the lid"), "{without}");
    let help = Session::new().help();
    assert!(!help.to_lowercase().contains("pilot"), "{help}");
}

/// A flat floor with room to jump along +x, on the apron.
fn floor() -> Session {
    let mut s = recruit();
    stand(&mut s, 21.0, 190.0, 405.0);
    s.run("look 0 -20; step 60");
    s
}

fn x_of(s: &Session) -> (f32, f32, f32) {
    let w = s.world();
    let p = w.players[0].pos.add(w.map_origin());
    (
        p.x.to_f32_for_render(),
        p.y.to_f32_for_render(),
        p.z.to_f32_for_render(),
    )
}

#[test]
fn a_hop_is_told_against_what_was_aimed_at() {
    // Where a plain hop comes down.
    let mut s = floor();
    let (x0, y0, z0) = x_of(&s);
    let r = s.run("hop run 1m hold 0.4s");
    let (x1, y1, _) = x_of(&s);
    assert!(first_line(&r).starts_with("hop 1: "), "{r}");
    assert!(x1 - x0 > 2.0 && (y1 - y0).abs() < 0.3, "no flat floor: {r}");
    // Aimed there: made. Aimed further: short.
    let again = |aim_x: f32| {
        let mut s = floor();
        s.run(&format!("look at {aim_x:.2} {z0:.2}; step 60"));
        let r = s.run("hop run 1m hold 0.4s");
        (r, s)
    };
    // The run-up carries the crosshair with it unless a place is named.
    let mut made = floor();
    let r = made.run(&format!("hop at {x1:.2} {z0:.2} run 1m hold 0.4s"));
    assert!(first_line(&r).starts_with("hop 1: made"), "{r}");
    assert!(r.contains("you are on it"), "{r}");
    let mut short = floor();
    let r = short.run(&format!("hop at {:.2} {z0:.2} run 1m hold 0.4s", x1 + 3.0));
    assert!(first_line(&r).starts_with("hop 1: landed"), "{r}");
    assert!(r.contains("short by"), "{r}");
    let tally = short.run("hops");
    assert!(tally.contains("made 0, landed 1, missed 0"), "{tally}");
    assert!(made.run("hops").contains("made 1, landed 0, missed 0"));
    // Same commands, same world.
    let (a, one) = again(x1);
    let (b, two) = again(x1);
    assert_eq!(a, b);
    assert_eq!(one.world().checksum(), two.world().checksum());
}

#[test]
fn a_hop_at_a_place_not_on_the_screen_is_refused() {
    let mut s = floor();
    let (x, _, z) = x_of(&s);
    let t = s.world().frame;
    let r = s.run(&format!("hop at {:.1} {z:.1}", x - 20.0));
    assert!(r.contains("error unseen"), "{r}");
    assert_eq!(t, s.world().frame);
}

#[test]
fn a_hop_into_deep_water_says_water() {
    let mut s = recruit();
    let deep = sim::tuning::water_swim_from().to_f32_for_render();
    let depth = |s: &Session, x: f32, z: f32| {
        let o = s.world().map_origin();
        s.world()
            .terrain()
            .water_depth_at(sim::atlas::lower_land(fx(x).sub(o.x), fx(z).sub(o.z)))
            .map_or(0.0, |d| d.to_f32_for_render())
    };
    // Dry or shallow footing with deep water a few strides south.
    let mut shores = Vec::new();
    stand(&mut s, 0.0, 6.0, 330.0);
    for x in -20..20 {
        for z in 330..420 {
            let (x, z) = (x as f32 * 3.0, z as f32);
            if depth(&s, x, z) < 0.3 && depth(&s, x, z + 4.0) > deep + 0.3 {
                shores.push((x, z));
                break;
            }
        }
    }
    let mut said = String::new();
    for (x, z) in shores.into_iter().take(12) {
        let mut s = recruit();
        stand(&mut s, 0.0, 6.0, 330.0);
        let y = ground_at(&s, x, z);
        stand(&mut s, x, y, z);
        s.run("look 90 0; step 60");
        said = s.run("hop run 1m");
        if first_line(&said).starts_with("hop 1: water") {
            assert!(said.contains("you are in the water"), "{said}");
            return;
        }
    }
    panic!("no hop ended in the water: {said}");
}

#[test]
fn a_hop_caught_by_the_hands_says_so_and_how_to_get_up() {
    let mut s = apron();
    let rise = sim::fightspace::full_jump(sim::Class::Champion).to_f32_for_render();
    let o = s.world().map_origin();
    let me = s.world().players[0].pos;
    let ground = s.world().terrain();
    // Faces whose top the hands reach and a jump does not clear.
    let mut faces = Vec::new();
    for solid in ground.around(me, Fx::from_int(150)) {
        let half = Fx::ratio(1, 2);
        let mid = solid.min.add(solid.max).scale(half);
        let top = solid.max.y.add(o.y).to_f32_for_render();
        let x = solid.min.x.add(o.x).to_f32_for_render() - 1.2;
        let z = mid.z.add(o.z).to_f32_for_render();
        let y = ground_at(&s, x, z);
        if top - y > rise - 0.6 && top - y < rise + 1.2 {
            faces.push((x, y, z));
        }
    }
    let mut said = String::new();
    for (x, y, z) in faces.into_iter().take(60) {
        stand(&mut s, x, y, z);
        s.run("look 0 0; step 60");
        said = s.run("hop");
        if first_line(&said).contains(": hands") {
            assert!(said.contains("hanging by your hands"), "{said}");
            assert!(said.contains("pulls you up"), "{said}");
            assert!(s.run("obs").contains("hanging-by-the-hands"));
            assert!(s.run("hops").contains("by the hands 1"));
            let key = said.split("`raw ").nth(1).and_then(|t| t.split(' ').next());
            s.run(&format!("raw {} 1s; step 60", key.unwrap()));
            assert!(s.world().players[0].grounded, "{said}");
            return;
        }
        s.run("raw crouch 2; step 60");
    }
    panic!("no hop caught an edge: {said}");
}

#[test]
fn hands_mode_refuses_the_climb_and_never_jumps() {
    let mut s = apron();
    s.set_hands(true);
    let t = s.world().frame;
    let r = s.run("climb course 30s");
    assert!(r.contains("the jumps are your own"), "{r}");
    assert_eq!(t, s.world().frame);
    // Between two stones 47 m up there is a jump, or a fall no walk takes: it stays put.
    let (one, next) = (
        &sim::underfall::seam::STONES[5],
        &sim::underfall::seam::STONES[6],
    );
    let cm = |v: i32| v as f32 / 100.0;
    stand(&mut s, cm(one.at.0), cm(one.top), cm(one.at.1));
    s.run("wake -new; look round");
    let y = s.world().players[0].pos.y;
    let r = s.run(&format!("go {} {} 30s", cm(next.at.0), cm(next.at.1)));
    assert!(r.contains("woke: cannot"), "{r}");
    assert_eq!(y, s.world().players[0].pos.y, "{r}");
    // By the wreck a hop is on the way, and is the tester's.
    let mut s = recruit();
    s.set_hands(true);
    s.run("wake -new");
    let mut said = String::new();
    for _ in 0..3 {
        said.push_str(&s.run("do goto -34 34 30s"));
    }
    assert!(said.contains("a jump from here on is yours"), "{said}");
    let help = s.help();
    assert!(help.contains("every jump is your own"), "{help}");
    assert!(!help.contains("climb <target>"), "{help}");
    assert!(!help.contains("takes the stones"), "{help}");
    assert!(help.contains("never jumps"), "{help}");
    assert!(Session::new().help().contains("climb <target>"));
}

/// Nobody has been on the slab, so nothing is said of it until she is.
#[test]
fn the_ground_that_moves_is_told_while_stood_on() {
    use sim::underfall::seam::{self, SLABS};
    if !seam::LAID {
        return;
    }
    let mut s = apron();
    let quiet = s.run("obs; step 60");
    assert!(!quiet.contains("the ground under you"), "{quiet}");
    let slab = SLABS[0];
    stand_at_slab(&mut s, slab);
    let r = s.run("step 10");
    let said = format!("{r}\n{}", s.run("obs"));
    assert!(said.contains("the ground under you is rising"), "{said}");
    let r = s.run("step 8s");
    assert!(r.contains("the ground under you has stopped"), "{r}");
}

fn stand_at_slab(s: &mut Session, slab: sim::underfall::seam::Slab) {
    s.stand_at(
        slab.at.0 as f32 / 100.0,
        slab.top as f32 / 100.0 + 0.02,
        slab.at.1 as f32 / 100.0,
    );
}

/// A run-up longer than the stone jumps at its edge, as a player would, and says so.
#[test]
fn a_run_up_longer_than_the_stone_jumps_at_its_edge() {
    if !sim::underfall::seam::LAID {
        return;
    }
    let cm = |v: i32| v as f32 / 100.0;
    for (i, look) in [(1, 0), (1, 90), (1, 210), (5, 45), (5, 180)] {
        let one = &sim::underfall::seam::STONES[i];
        let mut s = recruit();
        stand(&mut s, cm(one.at.0), cm(one.top), cm(one.at.1));
        s.run(&format!("look {look} -20; step 30"));
        let said = s.run("hop run 9m");
        assert!(
            said.contains("you jumped at the edge"),
            "{i} {look}: {said}"
        );
        assert!(!said.contains("you ran off the edge"), "{i} {look}: {said}");
    }
}
