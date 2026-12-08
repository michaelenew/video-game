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
                y.raw() > t.relief_at(x, z).raw(),
                "the land is under the line"
            );
        }
    }
    let z = Fx::from_int(30);
    let under = V3::new(p.x, t.relief_at(p.x, z).add(Fx::ONE), z);
    assert!(
        !aim::sight_clear(eye, under, &scene),
        "the Lip's rock hides its own foot"
    );
}
