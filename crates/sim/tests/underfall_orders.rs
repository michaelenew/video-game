//! **The dying hunter's orders** (`underfall/orders.rs`): beside the player on
//! waking and in the first look, on the ledge, and each line said once.

use sim::arena::ArenaId;
use sim::underfall::orders::{self, HUNTER, LINES, POINTS_AT, QUIET};
use sim::wreck::Camp;
use sim::{Class, Fx, Input, V3, World, valley};

fn world() -> World {
    let mut w = World::arrive(
        [Class::Champion; 2],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    w.bred.on = false;
    w
}
fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

/// Beside the player and not under them, on the ledge's own ground, a body's
/// length of it all round, and in the first look: right of the middle, with
/// what the arm points at close to the middle.
#[test]
fn they_lie_beside_the_player_and_point_at_the_fall() {
    let w = world();
    let me = w.players[0];
    let h = orders::hunter(&w);
    let gap = h.sub(me.pos);
    let flat = f(gap.x).hypot(f(gap.z));
    assert!((1.8..4.0).contains(&flat), "{flat} m off");
    let t = w.terrain();
    for (dx, dz) in [(0, 0), (7, 0), (-7, 0), (0, 7), (0, -9)] {
        let at = V3::new(
            h.x.add(Fx::ratio(dx, 10)),
            h.y.add(Fx::ONE),
            h.z.add(Fx::ratio(dz, 10)),
        );
        assert_eq!(f(t.ground_under(at)), f(h.y), "off the ledge at {dx},{dz}");
    }
    let (fx, fz) = (f(me.facing.x), f(me.facing.z));
    // Right of the look, in the world's hand: facing +z, right is -x.
    let right = f(gap.x) * -fz + f(gap.z) * fx;
    assert!(right > 1.5, "{right} m to the right");
    let to = (
        (POINTS_AT.0 - HUNTER.0) as f32,
        (POINTS_AT.2 - HUNTER.2) as f32,
    );
    let cos = (to.0 * fx + to.1 * fz) / to.0.hypot(to.1);
    assert!(cos > 0.95, "the fall is {cos} off the first look");
}

/// All four in order and once each, by a player who stands and listens; none
/// again when the frame runs back, or after the last; and in good time: the
/// goal is told inside twenty seconds.
#[test]
fn each_line_is_said_once() {
    let mut w = world();
    let mut camp = Camp::wake(&w);
    let mut said = Vec::new();
    let early = w.clone();
    for _ in 0..QUIET + 300 {
        if let Some(l) = camp.hear(&w) {
            said.push((w.frame, l.says));
            assert_eq!(camp.saying(&w), Some(l));
        }
        w.advance([Input::default(); 2]);
    }
    let words: Vec<_> = said.iter().map(|s| s.1).collect();
    assert_eq!(words, LINES.iter().map(|l| l.says).collect::<Vec<_>>());
    assert!(said[1].0 < 5 * 60, "the way out is told at {}", said[1].0);
    assert_eq!(camp.saying(&w), None);
    assert_eq!(camp.hear(&early), None, "said again");
    assert_eq!(camp.saying(&early), None, "shown again");
}

/// Each stays up long enough to read: a second, and one more for every
/// fifteen letters.
#[test]
fn each_line_can_be_read() {
    let ends = LINES.iter().skip(1).map(|l| l.from).chain([QUIET]);
    for (l, end) in LINES.iter().zip(ends) {
        let need = 60 + 4 * l.says.len() as u32;
        assert!(
            end - l.from >= need,
            "{:?}: {} of {need}",
            l.says,
            end - l.from
        );
    }
}

/// Not heard from far out on the plain, the climb or its top.
#[test]
fn they_are_not_heard_from_afar() {
    let mut w = world();
    let o = w.map_origin();
    for (x, y, z) in [(-28, 190, 567), (3, 2, 540), (-24, 1, 130)] {
        w.players[0].pos = V3::new(Fx::from_int(x), Fx::from_int(y), Fx::from_int(z)).sub(o);
        assert_eq!(orders::due(&w, 0), None, "({x}, {y}, {z})");
    }
}

/// **A player who only runs** hears the way out, and to arm themselves: forward
/// held from waking, down the terraces and off over the plain (Systems'
/// review: they were out of hearing before the waterfall was named).
#[test]
fn a_runner_hears_the_way_out() {
    let mut w = world();
    let mut camp = Camp::wake(&w);
    let mut said = Vec::new();
    for _ in 0..QUIET {
        said.extend(camp.hear(&w).map(|s| s.says));
        w.advance([Input::looking_at(Input::W, 16384, 0), Input::default()]);
    }
    assert_eq!(said.first(), Some(&LINES[0].says));
    assert!(said.contains(&LINES[2].says), "{said:?}");
    let first = said[0];
    for cue in ["Recruit", "Arm yourself", "wagon", "right"] {
        assert!(first.contains(cue), "{first:?} missing {cue}");
    }
    assert!(!first.contains("waterfall"));
    assert!(said[1].contains("waterfall"));
}

/// **A player can go back to them**: from the wreck's ledge under them, a
/// Novice's plain jumps up the fallen rock (`underfall::debris`), held toward
/// the hunter, end beside them. Two of three blind walkers wanted to
/// (`docs/world/playtests/2026-12-24_hunter`).
#[test]
fn there_is_a_way_back_up_to_them() {
    for x in [-2300, -2100, -1900] {
        let mut w = world();
        w.recruited(0);
        let o = w.map_origin();
        let c = |v: i32| Fx::ratio(v, 100);
        let foot = V3::new(c(x), c(3700), c(3700)).sub(o);
        let foot = V3::new(foot.x, w.terrain().ground_under(foot), foot.z);
        w.players[0].pos = foot;
        w.players[0].grounded = true;
        let mut up = None;
        for f in 0..900 {
            let me = w.players[0].pos;
            let to = orders::hunter(&w).sub(me);
            if w.players[0].grounded && to.y.abs() < Fx::ONE {
                up = Some(f);
                break;
            }
            let aim = sim::math::atan2_turns(to.z, to.x).raw() as u16;
            let jump = if f % 50 < 34 { Input::SPACE } else { 0 };
            w.advance([Input::looking_at(Input::W | jump, aim, 0), Input::default()]);
        }
        let up =
            up.unwrap_or_else(|| panic!("from x {x} never up: at y {}", f(w.players[0].pos.y)));
        println!("from x {x}: up in {} s", up as f32 / 60.0);
    }
}
