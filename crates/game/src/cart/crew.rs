//! Movement at the mast. The turn, hands and axe share one stroke. Only
//! playback can anticipate a press. The iron decides whether it succeeded.

use super::*;
use sim::scene::{GUNNERS, RECRUIT};
use view::{ik, skeleton::Skeleton};

const BEFORE: usize = 116;
const AFTER: usize = 95;

#[derive(Clone, Copy)]
struct Stroke {
    side: usize,
    time: f32,
    cut: bool,
}

fn stroke(sim: &Sim, side: usize) -> Option<Stroke> {
    let seat = GUNNERS[side];
    if !gunner(sim, seat) || sim.cur.heave.line != sim::heave::BODY_LINE {
        return None;
    }
    let playback = sim.playing.as_ref()?;
    use sim::input::{CrewWord, Travel};
    let word = Travel::crew([CrewWord::CutOne, CrewWord::CutTwo][side]);
    let from = playback.at.saturating_sub(AFTER);
    let to = (playback.at + BEFORE).min(playback.tape.frames.len());
    let press = from
        + playback
            .tape
            .frames
            .get(from..to)?
            .iter()
            .position(|hands| hands[seat].travel == word)?;
    Some(Stroke {
        side,
        // Press N produces snapshot N+1. Alpha zero still shows N.
        time: playback.at as f32 - press as f32 - 2. + sim.clock.alpha(),
        cut: sim.cur.cart.irons[side].state == IronState::Cut,
    })
}

impl Stroke {
    fn weight(self) -> f32 {
        ramp(self.time, -(BEFORE as f32), -84.) * (1. - ramp(self.time, 62., AFTER as f32))
    }

    // Aft of the post there's no clear arc to the far drum. That hand
    // turns out toward the rail and checks high instead of cutting through
    // the mast and the Recruit. The forward hand has a clear line.
    fn bearing(self) -> Quat {
        let (x, z) = shape::LASH[GUNNERS[self.side]];
        let to = v3(shape::DRUMS[self.side])
            - Vec3::new(x.to_f32_for_render(), DECK, z.to_f32_for_render());
        let yaw = if self.side == 0 {
            (-to.z).atan2(to.x)
        } else {
            -1.48
        };
        Quat::from_rotation_y(yaw)
    }

    // Grip in front of the sternum, then overhead. Slide the upper
    // hand down the haft on the way into the drum.
    fn swing(self) -> (f32, f32, f32) {
        let t = self.time;
        let raise = ramp(t, -74., -28.);
        let down = ramp(t, -21., 0.);
        let rebound = ramp(t, 0., 13.);
        let recover = ramp(t, 18., 64.);
        let low = if self.side == 0 { 0.12 } else { 1.18 };
        let recoil = if self.cut { 0.36 } else { 0.12 };
        let height = raise - down + 0.25 * rebound - 0.25 * recover;
        let lift = 0.69
            + 1.16 * raise
            + (low - 1.85) * down
            + recoil * rebound
            + (0.69 - low - recoil) * recover;
        (lift, height, down - recover)
    }

    fn grip(self) -> Vec3 {
        let (_, high, through) = self.swing();
        Vec3::new(
            0.,
            1.20 + 0.56 * high + 0.14 * through,
            0.36 - 0.07 * high + 0.13 * through,
        )
    }

    fn body(self, bones: &Skeleton) -> view::Pose {
        let (lift, high, through) = self.swing();
        let mut pose = planted(bones, 0.095 - 0.04 * high + 0.09 * through)
            .spine(9. - 17. * high + 10. * through, 0., -9. * high)
            .chest(5. - 10. * high + 6. * through, 0., 6. * through)
            .head(4. + 19. * high - 14. * through, 0., 0.);
        let shaft = Vec3::new(0., lift.sin(), lift.cos());
        for left in [true, false] {
            let sign = if left { -1. } else { 1. };
            let palm = self.grip() + shaft * (sign * (0.095 + 0.04 * high));
            let wrist = palm + Vec3::new(sign * 0.03, 0., -0.035);
            ik::hand_to(&mut pose, bones, left, wrist.to_array());
        }
        pose.clamped(bones)
    }
}

fn planted(bones: &Skeleton, depth: f32) -> view::Pose {
    let mut pose = view::Pose::rest().hips(0., -depth, -0.035);
    ik::foot_to(&mut pose, bones, true, [-0.20, 0.06, -0.12]);
    ik::foot_to(&mut pose, bones, false, [0.20, 0.06, 0.14]);
    pose.level_feet()
}

pub(super) fn axe_pose(
    sim: &Sim,
    side: usize,
    hands: &crate::Hands,
    deck: &Transform,
) -> Option<Transform> {
    let s = stroke(sim, side)?;
    if s.time < -84. || s.time > 62. {
        return None;
    }
    let [a, b] = hands.0[GUNNERS[side]];
    let grip = deck.rotation.inverse() * ((a + b) * 0.5 - deck.translation);
    Some(
        Transform::from_translation(grip)
            .with_rotation(s.bearing() * Quat::from_rotation_z(s.swing().0)),
    )
}

pub fn gunner(sim: &Sim, seat: usize) -> bool {
    sim.cur.cart.there
        && sim.cur.cart.lashed & (1 << seat) != 0
        && GUNNERS.contains(&seat)
        && sim.cur.players[seat].action.attack_kind().is_none()
        && sim
            .cur
            .players
            .iter()
            .map(|p| p.class)
            .eq(sim::scene::CLASSES)
        && sim::breed::quarry::is(&sim.cur.bred.live[0])
}

// The loose Recruit goes over the stern backwards. The ordinary jump
// clip starts with a deliberate push off the ground. At that relative
// speed, spread the arms in a failed grab and kick a leg out instead.
// Leave the landing and all recovery to the normal animation.
fn over_stern(sim: &Sim, bones: &Skeleton, base: view::Pose) -> view::Pose {
    let p = &sim.cur.players[RECRUIT];
    if p.grounded || p.class != sim::Class::Recruit || p.action.attack_kind().is_some() {
        return base;
    }
    let c = &sim.cur.cart;
    let here = v3(c.local(p.pos));
    let relative = v3(p.vel.sub(c.vel)).dot(v3(c.axes().0));
    if here.x > -3. || here.x < -14. || here.z.abs() > 4. || relative >= -4. {
        return base;
    }
    let age = p.air_frames as f32;
    let reach = ramp(age, 0., 5.) * (1. - ramp(age, 13., 24.));
    let fall = ramp(age, 7., 19.);
    let grab = view::Pose::rest()
        .spine(-16. + 21. * fall, -7., 12.)
        .head(23., 0., -12.)
        .shoulder_l(115. - 68. * fall, 40. + 35. * fall, 0.)
        .shoulder_r(95., 16. + 50. * fall, 0.)
        .elbow_l(24.)
        .elbow_r(17.)
        .hip_l(57., 19., 0.)
        .hip_r(14., 10., 0.)
        .knee_l(42.)
        .knee_r(54.);
    base.blend(&grab.clamped(bones), reach)
}

pub fn aboard(sim: &Sim, seat: usize, bones: &Skeleton, base: view::Pose) -> view::Pose {
    let cart = &sim.cur.cart;
    if cart.there && seat == RECRUIT && cart.lashed & (1 << seat) == 0 {
        return over_stern(sim, bones, base);
    }
    if !cart.there || cart.lashed & (1 << seat) == 0 {
        return base;
    }
    if sim.cur.players[seat].action.attack_kind().is_some() {
        return base;
    }
    let load = strain(cart);
    // Keep the cast's own upper-body animation as they ride, but get
    // their weight low when pulled. A real breach knocks them down in
    // succession. A missed blow on intact ground never gets this reaction.
    let flinch = sim.cur.heave.breach().map_or(0., |hit| {
        let age = sim.cur.frame.saturating_sub(hit) as f32 - (seat * 5 % 9) as f32;
        ramp(age, 0., 11.) * (1. - ramp(age, 14., 56.))
    });
    let strain = (0.65 * load + 0.78 * flinch).min(1.);
    let feet = planted(bones, 0.075 + 0.17 * strain);
    let mut ride = feet
        .take_group(&base, view::skeleton::Group::Arms)
        .take_group(&base, view::skeleton::Group::Head)
        .spine(6. + 16. * strain, 0., 0.)
        .chest(4. + 7. * flinch, 0., 0.);
    if gunner(sim, seat) {
        ride = ride.shoulders(29., 14., 0.).elbows(62.);
    }
    if let Some(s) = GUNNERS
        .iter()
        .position(|&i| i == seat)
        .and_then(|side| stroke(sim, side))
    {
        return ride.blend(&s.body(bones), s.weight());
    }
    if seat != RECRUIT || sim.cur.players[seat].class != sim::Class::Recruit {
        return ride;
    }
    // Plant both feet, clutch the waist ropes, fold at the hips as the
    // sled takes up the load. The loose take never enters this pose.
    let load = load.max(flinch);
    let mut brace = planted(bones, 0.10 + 0.17 * load)
        .spine(12. + 13. * load, 0., 0.)
        .chest(5., 0., 0.)
        .head(-12. - 11. * load, 0., 0.);
    for left in [true, false] {
        let x = if left { -0.18 } else { 0.18 };
        ik::hand_to(&mut brace, bones, left, [x, 1.04 - 0.17 * load, 0.18]);
    }
    brace.clamped(bones)
}

// The collision deck raises each point by a slope. The drawn deck
// rotates about the skid centre, so even a small bank can shift the
// blade off the rope. Plant the axe hand on that same drawn deck.
pub fn stance(sim: &Sim, seat: usize, origin: Vec3, turn: Quat) -> (Vec3, Quat) {
    let Some(s) = GUNNERS
        .iter()
        .position(|&i| i == seat)
        .and_then(|side| stroke(sim, side))
    else {
        return (origin, turn);
    };
    let deck = posed(&sim.prev.cart, &sim.cur.cart, sim.clock.alpha());
    let forward = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
    let (x, z) = shape::LASH[seat];
    let feet = deck.at.transform_point(Vec3::new(
        x.to_f32_for_render(),
        DECK,
        z.to_f32_for_render(),
    ));
    (
        origin.lerp(feet, s.weight()),
        turn.slerp(deck.at.rotation * s.bearing() * forward, s.weight()),
    )
}

pub(super) fn strain(cart: &Cart) -> f32 {
    if !cart.there || cart.lashed == 0 {
        return 0.;
    }
    let pull = v3(cart.line_pull(0).add(cart.line_pull(1))).length();
    let speed = v3(cart.vel).length();
    ramp(pull, 0., 16.).max(ramp(speed, 1., 18.)).max(ramp(
        cart.turn.to_f32_for_render().abs(),
        0.02,
        0.15,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use view::skeleton::{skeleton_for, solve};

    #[test]
    fn the_two_hands_stay_on_each_haft_and_only_one_edge_reaches_a_line() {
        for (side, seat) in GUNNERS.into_iter().enumerate() {
            let bones = skeleton_for(sim::scene::CLASSES[seat]);
            let (x, z) = shape::LASH[seat];
            let feet = Vec3::new(x.to_f32_for_render(), DECK, z.to_f32_for_render());
            let line = v3(shape::DRUMS[side]) + Vec3::Y * 1.25;
            for tick in -84..=62 {
                let stroke = Stroke {
                    side,
                    time: tick as f32,
                    cut: side == 0 && tick >= 0,
                };
                assert_eq!(stroke.weight(), 1.);
                let skin = solve(&bones, &stroke.body(&bones));
                let forward = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
                let [a, b] = [true, false].map(|left| {
                    let palm = skin.box_of(&bones, view::hand_joint(left)).0;
                    feet + stroke.bearing() * forward * Vec3::from_array(palm)
                });
                let turn = stroke.bearing() * Quat::from_rotation_z(stroke.swing().0);
                let grip = (a + b) * 0.5;
                let axis = turn * Vec3::X;
                assert!(
                    (a - grip).cross(axis).length() < 0.045,
                    "lost grip at {tick}"
                );
                assert!(a.distance(b) > 0.14, "hands overlap at {tick}");
                let edge = grip + turn * Vec3::new(1.99, -0.365, 0.);
                if tick == -28 {
                    assert!(edge.y - feet.y > 3.6);
                }
                if side == 1 {
                    assert!(edge.distance(line) > 2.0);
                    assert!(edge.x < -2.3 && grip.x < -2.3);
                } else if tick == 0 {
                    let along = (line - edge).dot(axis);
                    assert!(along.abs() < 0.31);
                    assert!(line.distance(edge + axis * along) < 0.045);
                } else if tick < -5 {
                    assert!(edge.y > line.y + 0.3);
                }
            }
        }
    }

    #[test]
    fn the_hitch_tightens_on_a_real_pull_even_before_the_sled_moves() {
        let mut cart = Cart::new(sim::V3::ZERO, sim::Fx::ZERO);
        cart.lashed = 1;
        let mut iron = sim::cart::Iron::default();
        iron.at = sim::V3::new(sim::Fx::from_int(50), sim::Fx::from_int(3), sim::Fx::ZERO);
        iron.paid = sim::Fx::from_int(20);
        iron.state = IronState::Fast;
        cart.irons[0] = iron;
        assert_eq!(strain(&cart), 0.);
        cart.irons[0].state = IronState::Taut;
        assert!(strain(&cart) > 0.5);
        cart.irons[0].state = IronState::Cut;
        assert_eq!(strain(&cart), 0.);
    }
}
