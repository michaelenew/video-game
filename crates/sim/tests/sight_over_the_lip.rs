//! The Underfall's herd, seen from the Lip (aim::in_view, the land under the line).

use sim::arena::ArenaId;
use sim::replay::Start;
use sim::state::MAX_PLAYERS;
use sim::{Class, Fx, Input, V3, World, aim, underfall};

fn world() -> World {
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
    underfall::stock_whole(&mut w);
    w
}

/// Looking out level from the Lip, the herd on the shallows below is on screen
/// and nothing -- the edge, the land -- stands between: the line stays over the
/// ground all the way. A point at the foot of the face, behind the Lip's own
/// rock, is not seen.
#[test]
fn the_herd_is_seen_from_the_lip_and_the_foot_of_the_face_is_not() {
    let w = world();
    let stones = sim::stones::gather(&w.players);
    let t = w.terrain();
    let scene = aim::Scene {
        stones: &stones,
        players: &w.players,
        effects: &w.effects,
        quarry: &w.monsters,
        critters: &w.critters,
        bred: Default::default(),
        arena: &t,
    };
    let look = Input::aimed(0, 0x4000);
    let half = Fx::ratio(1, 9);
    let p = w.players[0].pos;
    let eye = aim::origin(p);
    let herd: Vec<_> = w.critters.iter().filter(|c| c.present()).collect();
    assert!(!herd.is_empty());
    for c in herd {
        let at = V3::new(c.pos.x, c.pos.y.add(Fx::ONE), c.pos.z);
        assert!(aim::in_view(0, look, at, half, &scene), "herd seen");
        for i in 0..=400i64 {
            let k = Fx::from_raw((i * 65536 / 400) as i32);
            let x = eye.x.add(at.x.sub(eye.x).mul(k));
            let z = eye.z.add(at.z.sub(eye.z).mul(k));
            let y = eye.y.add(at.y.sub(eye.y).mul(k));
            assert!(
                y.raw() > t.relief_at(sim::atlas::lower_land(x, z)).raw(),
                "the land is under the line"
            );
        }
    }
    let z = Fx::from_int(30);
    let under = V3::new(
        p.x,
        t.relief_at(sim::atlas::lower_land(p.x, z)).add(Fx::ONE),
        z,
    );
    assert!(
        !aim::sight_clear(eye, under, &scene),
        "the Lip's rock hides its own foot"
    );
}

/// **A rise of land hides what is behind it.** From a standing eye on the
/// Underfall's land, every point whose straight line to the eye runs under
/// the ground by three metres or more is not in view; and there are such
/// points.
#[test]
fn a_point_behind_a_rise_of_land_is_not_in_view() {
    let w = world();
    let stones = sim::stones::gather(&w.players);
    let t = w.terrain();
    let scene = aim::Scene {
        stones: &stones,
        players: &w.players,
        effects: &w.effects,
        quarry: &w.monsters,
        critters: &w.critters,
        bred: Default::default(),
        arena: &t,
    };
    let (mut hidden, mut seen) = (0, 0);
    for (ox, oz) in [(0, 60), (0, 200), (-80, 150), (80, 300)] {
        let (ox, oz) = (Fx::from_int(ox), Fx::from_int(oz));
        let eye = V3::new(
            ox,
            t.relief_at(sim::atlas::lower_land(ox, oz))
                .add(Fx::from_int(2)),
            oz,
        );
        for dir in 0..16i32 {
            let (s, c) = (
                sim::fixed::sin_turns(Fx::from_raw(dir * 4096)),
                sim::fixed::cos_turns(Fx::from_raw(dir * 4096)),
            );
            for dist in (40..=400).step_by(20) {
                let (x, z) = (
                    ox.add(s.mul(Fx::from_int(dist))),
                    oz.add(c.mul(Fx::from_int(dist))),
                );
                let at = V3::new(x, t.relief_at(sim::atlas::lower_land(x, z)).add(Fx::ONE), z);
                let mut deepest = Fx::from_int(1000);
                for i in 1..dist * 2 {
                    let k = Fx::from_raw(i * 65536 / (dist * 2));
                    let (px, pz) = (ox.add(x.sub(ox).mul(k)), oz.add(z.sub(oz).mul(k)));
                    let py = eye.y.add(at.y.sub(eye.y).mul(k));
                    deepest = deepest.min(py.sub(t.relief_at(sim::atlas::lower_land(px, pz))));
                }
                if deepest.raw() < -Fx::from_int(3).raw() {
                    hidden += 1;
                    assert!(
                        !aim::sight_clear(eye, at, &scene),
                        "a point {dist} m off, {} m under the land's line, is seen",
                        -deepest.raw() / 65536
                    );
                } else if deepest.raw() > 0 {
                    seen += 1;
                }
            }
        }
    }
    assert!(hidden > 20, "the scan found only {hidden} hidden points");
    assert!(seen > 20, "the scan found only {seen} open lines");
}
