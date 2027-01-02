//! `do goto`: down the Underfall's ledges to the herd's shore, by every
//! mover, the way a player would -- and what the tool says on the way.

use play::Session;
use sim::class::MOVERS;
use sim::fixed::Fx;
use sim::{Input, V3};

fn m(x: Fx) -> f32 {
    x.to_f32_for_render()
}

/// Where the herd is, in the map's metres, read off the world and the
/// Meadow: the nearest animal, body or record (`Session::animals`). No
/// coordinates of any layout are written here.
fn herd_at(s: &Session) -> (f32, f32) {
    let me = s.world().players[0].pos;
    let o = s.world().map_origin();
    let (mx, mz) = (
        me.x.to_f32_for_render() + o.x.to_f32_for_render(),
        me.z.to_f32_for_render() + o.z.to_f32_for_render(),
    );
    s.animals()
        .into_iter()
        .map(|(_, p)| p)
        .min_by(|a, b| {
            (a.0 - mx)
                .hypot(a.1 - mz)
                .total_cmp(&(b.0 - mx).hypot(b.1 - mz))
        })
        .expect("the start has a herd")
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
        s.set_passing(false);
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

/// How a fall off one edge ends, rehearsed on a copy of the world with the
/// fighter put at the edge and walking straight out: health lost, and whether
/// the game put them back (health restored a long way off).
fn rehearse_edge(w: &sim::World, at: V3, yaw: u16) -> (i32, bool) {
    let mut w = Box::new(w.clone());
    w.players[0].pos = at;
    let hp = w.players[0].health;
    for _ in 0..240 {
        let (was, was_hp) = (w.players[0].pos, w.players[0].health);
        w.advance([Input::looking_at(Input::W, yaw, 0), Input::default()]);
        let me = &w.players[0];
        // The game's own tell (`observe::detect`): health back, a long way off.
        if me.health > was_hp && me.pos.sub(was).flat_len().to_f32_for_render() > 8.0 {
            return (0, true);
        }
    }
    let me = &w.players[0];
    (hp - me.health, me.health > hp)
}

/// Edges on the spawn's own level, found from the terrain: for each direction
/// round the start, the last point of that level before the floor drops away,
/// with how far it drops a few strides on.
fn edges(w: &sim::World) -> Vec<(V3, u16, f32)> {
    edges_from(w, w.players[0].pos)
}

/// The same, from any standing point `me` (its height is the level).
fn edges_from(w: &sim::World, me: V3) -> Vec<(V3, u16, f32)> {
    let ground = w.terrain();
    let up = |p: V3| V3::new(p.x, me.y.add(Fx::from_int(2)), p.z);
    let mut out = Vec::new();
    for k in 0..72u32 {
        let yaw = (k * 65536 / 72) as u16;
        let dir = V3::from_turns(Fx::from_raw(yaw as i32));
        let at = |r: f32| {
            let d = dir.scale(Fx::ratio((r * 100.0) as i32, 100));
            V3::new(me.x.add(d.x), me.y, me.z.add(d.z))
        };
        let mut last = None;
        for i in 0..60 {
            let r = i as f32;
            let y = ground.ground_under(up(at(r)));
            if (y.sub(me.y)).abs().to_f32_for_render() < 0.3 {
                last = Some(r);
                continue;
            }
            if let Some(l) = last
                && y.to_f32_for_render() < me.y.to_f32_for_render() - 1.5
            {
                // Back a stride from the lip, so the walk out is a walk.
                let from = at((l - 1.0).max(0.0));
                let beyond = ground.ground_under(up(at(l + 4.0)));
                out.push((from, yaw, (me.y.sub(beyond)).to_f32_for_render()));
            }
            break;
        }
    }
    out
}

/// Places with a drop to rehearse. The Underfall's own start has no fall that
/// hurts, by design (a stair of terraces, `underfall_catch.rs`), so the
/// edges are found by the same scan from the start of each of these places
/// instead -- fights of their own, with nothing hunting the walker.
///
/// A fall the game *undoes* (dead in a fall and stood back up where the
/// fighter came in, `observe::detect`) is only made by the valley's own
/// ground, and the Underfall has none within reach of its start. So that half
/// is asked wherever the scan finds one -- the Underfall first -- and it is
/// dormant while none exists: the fights below end a fall in a death or a
/// landing, never a put-back.
const PLACES: [&str; 3] = ["underfall", "cliffs", "lab"];

/// Walk to an edge by `do goto`, step off it facing out: what was said.
fn walk_off(place: &str, class: sim::Class, at: V3, yaw: u16) -> Option<String> {
    let mut s = Session::new();
    s.set_passing(false);
    s.run(&format!("start {place} {}", slug(class)));
    let o = s.world().map_origin();
    let (gx, gz) = (m(at.x.add(o.x)), m(at.z.add(o.z)));
    let r = s.run(&format!("do goto {gx} {gz} 20s"));
    if !r.contains("woke: arrived") {
        return None;
    }
    s.run(&format!("look {} 0; step 20", yaw as f32 * 360.0 / 65536.0));
    let mut said = String::new();
    for _ in 0..12 {
        said.push_str(&s.run("raw w 60 wake"));
        said.push('\n');
        if said.contains("fell -- put back at") || said.contains("a hard landing") {
            break;
        }
    }
    Some(said)
}

#[test]
fn a_fall_the_game_undoes_is_said_and_a_landing_is_named() {
    // Hard landing: the mildest edge that hurts and is survived. Undone: the
    // lowest edge the game puts the fighter back from, if any place has one. Both from the first
    // place in `PLACES` that has one, for every mover.
    for class in MOVERS {
        let (mut hard, mut lethal) = (None, None);
        for place in PLACES {
            let mut s = Session::new();
            s.set_passing(false);
            s.run(&format!("start {place} {}", slug(class)));
            let found: Vec<(V3, u16, f32, i32, bool)> = edges(s.world())
                .into_iter()
                .map(|(at, yaw, drop)| {
                    let (lost, undone) = rehearse_edge(s.world(), at, yaw);
                    (at, yaw, drop, lost, undone)
                })
                .collect();
            if hard.is_none() {
                hard = found
                    .iter()
                    .filter(|e| e.3 > 0 && !e.4)
                    .min_by_key(|e| e.3)
                    .map(|e| (place, *e));
            }
            if lethal.is_none() {
                lethal = found
                    .iter()
                    .filter(|e| e.4)
                    .min_by(|a, b| a.2.total_cmp(&b.2))
                    .map(|e| (place, *e));
            }
        }
        let hard = hard.unwrap_or_else(|| panic!("{}: no hurting drop in any place", slug(class)));
        eprintln!(
            "{}: hard {} -{}; undone {:?}",
            slug(class),
            hard.0,
            (hard.1).3,
            lethal.map(|l| l.0)
        );
        for (case, (place, (at, yaw, _, lost, undone))) in
            [Some(hard), lethal].into_iter().flatten().enumerate()
        {
            let said = walk_off(place, class, at, yaw)
                .unwrap_or_else(|| panic!("{}: the edge in {place} is reached", slug(class)));
            if undone {
                assert!(
                    said.contains("fell -- put back at") && said.contains("woke: fell"),
                    "{}: a fall the game undoes is said as one ({place}, case {case})\n{said}",
                    slug(class)
                );
            } else {
                assert!(
                    said.contains("from underfoot, a hard landing (step "),
                    "{}: a landing that hurts is told as the ground, with its damage ({place}, rehearsed -{lost})\n{said}",
                    slug(class)
                );
                assert!(said.contains("ev +") && said.contains("hit -"), "{said}");
            }
        }
    }
}

#[test]
fn the_ground_ahead_is_told_in_words() {
    let mut s = Session::new();
    s.set_passing(false);
    let r = s.run("start underfall champion");
    // The ground ahead is told as a ledge with its distance in; the number
    // is the level's to change (the Underfall's rubble stairs made it 2 m).
    let told = r.split("ledge ").skip(1).any(|t| {
        let n = t.split('m').next().unwrap_or("");
        !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) && t[n.len()..].starts_with("m in")
    });
    assert!(r.contains("wall:") && told, "{r}");
}

#[test]
fn approach_from_far_leaves_the_look_level() {
    let mut s = Session::new();
    s.set_passing(false);
    s.run("start underfall dualmage");
    s.run("step 2");
    let r = s.run("do approach c0 10s");
    assert!(r.contains("look ") && r.contains("/0"), "level look: {r}");
    assert!(!r.contains("/-3"), "not pitched at a target far below: {r}");
}

#[test]
fn attack_and_approach_do_not_walk_off_a_drop_goto_would_refuse() {
    for intent in ["attack c0", "approach c0", "auto"] {
        let mut s = Session::new();
        s.set_passing(false);
        s.run("start underfall champion");
        let y0 = m(s.world().players[0].pos.y);
        let mut all = String::new();
        for _ in 0..6 {
            let out = s.run(&format!("do {intent} 10s"));
            all.push_str(&out);
            if out.contains("woke: dead") || out.contains("error") {
                break;
            }
        }
        // Every landing it took was one the planner takes: at most 120
        // health, the way goto's own falls are; never the thirty-five metre
        // straight line off the spur.
        for l in all.lines().filter(|l| l.contains("a hard landing")) {
            let lost: i32 = l
                .split("hit -")
                .nth(1)
                .and_then(|t| t.split_whitespace().next())
                .and_then(|n| n.parse().ok())
                .unwrap_or(0);
            assert!(lost <= 120, "{intent}: {l}");
        }
        let _ = y0;
    }
}
