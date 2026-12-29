//! The real quarry approaches under the High Plane, stays out of attack
//! collision while buried, then becomes collidable as its scripted emergence
//! reaches open air.

use sim::World;
use sim::breed::quarry::{self, Doing, Tail};
use sim::scene::{Crew, SHOWN};

#[test]
fn opening_quarry_moves_buried_then_surfaces_into_collision() {
    let mut world = World::intro_scene(SHOWN);
    let mut crew = Crew::new();
    let mut moved_under = false;
    let mut warned = false;
    let mut emerged = false;

    for _ in 0..60 * 12 {
        let before = world.bred.live[0].pos();
        let inputs = crew.inputs(&world);
        world.advance(inputs);

        let live = world.bred.live[0];
        let tail = Tail::of(&live);
        moved_under |= tail.doing() == Doing::Under && live.pos() != before;
        if tail.doing() == Doing::Under {
            let mut balls = [(sim::V3::ZERO, sim::Fx::ZERO); sim::breed::world::MAX_BALLS];
            assert_eq!(
                quarry::balls(&live, &mut balls),
                0,
                "buried tail met attack collision"
            );
            let ground = world.terrain();
            for piece in quarry::pieces(&live) {
                assert!(
                    piece.at.y.add(piece.girth) <= ground.still_at(piece.at),
                    "a buried collision ball reached the terrain surface"
                );
            }
        }
        if tail.doing() == Doing::Burst {
            warned = true;
        }
        if warned {
            let mut balls = [(sim::V3::ZERO, sim::Fx::ZERO); sim::breed::world::MAX_BALLS];
            emerged |= quarry::balls(&live, &mut balls) > 0;
            if emerged {
                break;
            }
        }
    }

    assert!(moved_under, "the quarry did not travel while hidden");
    assert!(
        warned,
        "the opening crew did not trigger a surfacing warning"
    );
    assert!(
        emerged,
        "the warning never brought a collision ball above ground"
    );
}

mod tests {
    use sim::burrow::{approach, reaches_surface};
    use sim::math::wide_flat_dist;
    use sim::{Fx, V3};

    fn ball(y: i32, radius: i32, ground: i32) -> bool {
        reaches_surface(
            V3::new(Fx::ZERO, Fx::from_int(y), Fx::ZERO),
            Fx::from_int(radius),
            Fx::from_int(ground),
        )
    }

    #[test]
    fn buried_ball_has_no_surface_contact_until_it_emerges() {
        assert!(!ball(-5, 2, 0));
        assert!(!ball(-2, 2, 0));
        assert!(ball(-1, 2, 0));
        assert!(ball(0, 2, 0));
    }

    #[test]
    fn approach_stops_at_surfacing_clearance_without_overshooting() {
        let target = V3::new(Fx::from_int(10), Fx::ZERO, Fx::ZERO);
        let mut root = V3::ZERO;
        for _ in 0..8 {
            root = approach(root, target, Fx::from_int(3), Fx::from_int(2));
        }
        assert_eq!(root.x, Fx::from_int(8));
        assert_eq!(root.y, Fx::ZERO);
        assert_eq!(wide_flat_dist(root, target), Fx::from_int(2));
    }
}
