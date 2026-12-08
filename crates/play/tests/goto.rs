//! `do goto`: down the Underfall's ledges to the herd's shore, by every
//! mover, the way a player would -- and what the tool says on the way.

use play::Session;
use sim::class::MOVERS;

/// Where the herd is, in the map's metres, read off the world: the middle of
/// the nearest living critter. No coordinates of any layout are written here.
fn herd_at(s: &Session) -> (f32, f32) {
    let w = s.world();
    let o = w.map_origin();
    let sp = w.critters.sp();
    let me = w.players[0].pos;
    let c = w
        .critters
        .iter()
        .filter(|c| c.alive())
        .min_by(|a, b| {
            let d = |c: &sim::critter::Critter| {
                let p = c.body(sp).middle();
                (p.x.to_f32_for_render() - me.x.to_f32_for_render())
                    .hypot(p.z.to_f32_for_render() - me.z.to_f32_for_render())
            };
            d(a).total_cmp(&d(b))
        })
        .expect("the start has a herd");
    let p = c.body(sp).middle();
    (
        p.x.to_f32_for_render() + o.x.to_f32_for_render(),
        p.z.to_f32_for_render() + o.z.to_f32_for_render(),
    )
}

fn slug(c: sim::Class) -> &'static str {
    match c {
        sim::Class::Champion => "champion",
        sim::Class::ShadowReaver => "reaver",
        sim::Class::Elementalist => "elementalist",
        sim::Class::BloodMage => "blood",
        sim::Class::DualMage => "dualmage",
        _ => "bulwark",
    }
}

#[test]
fn every_mover_goes_to_the_herds_shore_by_goto() {
    // Four minutes: the way is rehearsed, so this is a cap, not a pace.
    const CAP_FRAMES: u32 = 240 * 60;
    let mut failed = Vec::new();
    for class in MOVERS {
        let mut s = Session::new();
        s.run(&format!("start underfall {}", slug(class)));
        let shore = herd_at(&s);
        let mut last = String::new();
        while s.world().frame < CAP_FRAMES {
            last = s.run(&format!("do goto {} {} 120s", shore.0, shore.1));
            if last.contains("woke: arrived") || last.contains("woke: stuck") {
                break;
            }
            assert!(
                !last.contains("woke: dead"),
                "{}: died\n{last}",
                slug(class)
            );
        }
        // Every frame of it went through the hand: the tape audits clean.
        let tape = s.tape();
        let audit = hunt::hand::audit_tape(&tape, 0).expect("the start rebuilds");
        assert!(audit.clean(), "{}: {}", slug(class), audit.render());
        let me = s.world().players[0].pos;
        let o = s.world().map_origin();
        let (dx, dz) = (
            me.x.to_f32_for_render() + o.x.to_f32_for_render() - shore.0,
            me.z.to_f32_for_render() + o.z.to_f32_for_render() - shore.1,
        );
        let off = dx.hypot(dz);
        eprintln!(
            "{}: {off:.1} m from the herd's home at frame {}",
            slug(class),
            s.world().frame
        );
        if off > 40.0 || s.world().frame > CAP_FRAMES {
            failed.push(format!(
                "{}: {off:.0} m off at {}\n{last}",
                slug(class),
                s.world().frame
            ));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn a_fall_the_game_undoes_is_said_and_a_landing_is_named() {
    let mut s = Session::new();
    s.run("start underfall champion");
    s.run("step 1");
    // Straight off the spur, keys held: the way the testers fell.
    let mut said = String::new();
    for _ in 0..30 {
        said.push_str(&s.run("raw w 100 wake"));
        said.push('\n');
        if said.contains("fell -- put back at") {
            break;
        }
    }
    assert!(said.contains("ev +"), "{said}");
    assert!(
        said.contains("hit -25 from underfoot, a hard landing (step stone)"),
        "a ten-metre drop is told as the ground, not as something unseen\n{said}"
    );
    assert!(said.contains("fell -- put back at -3.0,2"), "{said}");
    assert!(said.contains("woke: fell"), "{said}");
}

#[test]
fn the_ground_ahead_is_told_in_words() {
    let mut s = Session::new();
    let r = s.run("start underfall champion");
    assert!(r.contains("wall:") && r.contains("ledge 9m in"), "{r}");
}

#[test]
fn approach_from_far_leaves_the_look_level() {
    let mut s = Session::new();
    s.run("start underfall dualmage");
    s.run("step 2");
    let r = s.run("do approach c0 10s");
    assert!(r.contains("look ") && r.contains("/0"), "level look: {r}");
    assert!(!r.contains("/-3"), "not pitched at a target far below: {r}");
}
