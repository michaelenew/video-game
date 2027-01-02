//! The roadside hunter and training yard are places to approach. Only the
//! interaction within reach earns a key prompt. Nothing follows the camera.
use bevy::{pbr::NotShadowCaster, prelude::*};
use sim::{World, breed::world::FirstHunt as Hunt};

const BOARD_OFFSET_CM: i32 = 120;

pub(super) fn teacher(w: &World) -> Vec3 {
    let t = sim::harrow::TEACHER;
    let mut p = sim::V3::new(
        // Stand beside the board, off the runner's approach through
        // the centre of the teacher's two-metre interaction area.
        sim::arena::cm(t.x - BOARD_OFFSET_CM),
        sim::Fx::from_int(12),
        sim::arena::cm(t.z),
    )
    .sub(w.map_origin());
    p.y = w.terrain().ground_under(p);
    crate::fx3(p)
}

/// A loaded camp and direct practice should frame the same training
/// ground as the first visit. A defeated hunter already knows the captain.
/// Give them the road back to the hunt instead, through the lookout.
pub(crate) fn road_yaw(retry: bool) -> f32 {
    let road = sim::harrow::ARRIVAL;
    let (target, offset) = if retry {
        (sim::harrow::proof::WATCH, 0)
    } else {
        (sim::harrow::TEACHER, BOARD_OFFSET_CM)
    };
    ((target.z - road.z) as f32).atan2((target.x - offset - road.x) as f32)
}

/// A live graduate first sees the training ground, whichever way they
/// faced the hunter at the summit. Recorded looks remain authoritative.
pub(crate) fn graduation_yaw(from: sim::arena::ArenaId, w: &World, playback: bool) -> Option<f32> {
    if playback || !sim::underfall::is(from) || !w.harrow_hunt_laid() {
        return None;
    }
    let d = teacher(w) - crate::fx3(w.players[0].pos);
    Some(d.z.atan2(d.x))
}

fn field(w: &World, me: usize) -> bool {
    w.harrow_hunt_laid()
        && w.standing_course().is_none()
        && w.is_present(me)
        && w.players[me].health > 0
}

fn quarry(w: &World) -> Option<&sim::breed::world::Live> {
    if w.bred.first_hunt != Hunt::HarrowLaid {
        return None;
    }
    let slot = w.bred.slot_of(sim::breed::homes::FIRST_HUNT)?;
    let live = &w.bred.live[slot];
    live.alive().then_some(live)
}

pub(crate) fn fighting(w: &World, me: usize) -> bool {
    quarry(w).is_some_and(|live| {
        let pos = sim::breed::world::stands(live);
        pos.sub(w.players[me].pos).flat_len() <= sim::tuning::first_hunt_leash()
    })
}

/// The hand-over at a camp hunter: one input and one verb.
pub(crate) const HAND_OVER: &str = "X  Hand over";

pub(crate) fn prompt(w: &World, me: usize) -> Option<&'static str> {
    if !field(w, me) {
        return None;
    }
    if sim::targets::near_teacher(w, me) {
        return Some("X  Train with the captain");
    }
    // The plate held, before one of the camp's hunters: the one press that
    // is the class (`World::at_camp_hunter`). It names no class -- the hunter
    // standing there is the answer -- and is gone out of reach.
    if w.at_camp_hunter(me).is_some() {
        return Some(HAND_OVER);
    }
    (w.bred.first_hunt == Hunt::HarrowWon && w.near_proof(me)).then_some("X  Take the loose plate")
}

#[derive(Default)]
pub(crate) struct Conversation {
    last: Option<Hunt>,
    pub(crate) invited: bool,
    since: Option<u32>,
}

impl Conversation {
    /// The hunter looks to the animal during the invitation. Keep the
    /// invitation remembered for the diamond after the gesture has passed.
    pub(crate) fn gesture(&self, frame: u32) -> Option<u32> {
        let age = frame.checked_sub(self.since?)?;
        (self.invited && (30..300).contains(&age)).then_some(age)
    }

    /// One invitation per approach. The notch is shown by the flash at the
    /// camp's hunter, not said.
    pub(crate) fn hear(&mut self, w: &World, me: usize) -> Option<sim::wreck::Said> {
        let phase = w.bred.first_hunt;
        let previous = self.last.replace(phase);
        if phase != Hunt::HarrowLaid {
            self.invited = false;
        }
        if !field(w, me)
            || fighting(w, me)
            || w.harrow_witness().sub(w.players[me].pos).flat_len() > sim::Fx::from_int(4)
        {
            self.since = None;
            return None;
        }
        if previous != Some(phase) {
            self.since = None;
        }
        let says = match phase {
            Hunt::HarrowLaid => {
                // Running straight past the hunter on leaving the lesson
                // would flash a line for barely half a second.
                if self.since.is_none() && w.players[me].vel.flat_len() > sim::Fx::from_int(1) {
                    return None;
                }
                self.since.get_or_insert(w.frame);
                self.invited = true;
                "Over the rise, grazing by the stream. Bring me a plate from the big one."
            }
            _ => return None,
        };
        (w.frame.checked_sub(self.since?)? < 5 * 60).then_some(sim::wreck::Said {
            who: w.players[me].class.name(),
            says,
        })
    }
}

/// A pair of quick flights during the invitation. The mentor turns first.
/// Each flight leads the eye from just above the hunter to the actual
/// diamond. Accelerate into the distance so there is time to follow the
/// direction even when the animal starts behind the camera.
pub(super) const SPARKS: usize = 12;

pub(super) struct Gesture {
    pub trail: [Option<Transform>; SPARKS],
}

pub(super) fn gesture(
    w: &World,
    me: usize,
    age: Option<u32>,
    diamond: Option<Transform>,
) -> Option<Gesture> {
    let age = age?;
    if !field(w, me) || w.bred.first_hunt != Hunt::HarrowLaid || fighting(w, me) {
        return None;
    }
    let from = crate::fx3(w.harrow_witness()) + Vec3::Y * 2.35;
    let to = diamond?.translation;
    let flight = age as i32 - if age < 165 { 52 } else { 172 };
    let arc = |t: f32| {
        let f = t * (0.24 + 0.76 * t);
        from.lerp(to, f) + Vec3::Y * (5. * f * (1. - f))
    };
    let trail = std::array::from_fn(|i| {
        let t = (flight - 2 * i as i32) as f32 / 90.;
        if t <= 0. || t >= 1. {
            return None;
        }
        let fade = (t * 12.).min((1. - t) * 10.).min(1.);
        let tail = 1. - i as f32 / SPARKS as f32;
        let r = (0.055 + 0.11 * t) * fade * tail;
        let forward = (arc(t + 0.01) - arc(t)).normalize();
        Some(
            Transform::from_translation(arc(t))
                .with_rotation(Quat::from_rotation_arc(Vec3::Z, forward))
                .with_scale(Vec3::new(r, r, r * 3.)),
        )
    });
    Some(Gesture { trail })
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> ([Option<Entity>; 2], [Option<Entity>; SPARKS]) {
    // A target for practice. A hollow lozenge for the hunter or loose proof.
    let rim = meshes.add(Torus::new(0.21, 0.30));
    let dot = meshes.add(Sphere::new(0.10));
    let bar = meshes.add(Cuboid::new(0.09, 0.46, 0.09));
    let blue = super::glow(materials, [0.43, 0.88, 1.0], 8.0);
    let gold = super::glow(materials, [1.0, 0.72, 0.17], 8.0);
    let yard = commands
        .spawn((Transform::default(), Visibility::Hidden))
        .with_children(|c| {
            c.spawn((
                Mesh3d(rim),
                MeshMaterial3d(blue.clone()),
                Transform::from_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                NotShadowCaster,
            ));
            c.spawn((Mesh3d(dot), MeshMaterial3d(blue), NotShadowCaster));
        })
        .id();
    let hunt = commands
        .spawn((Transform::default(), Visibility::Hidden))
        .with_children(|c| {
            for x in [-1., 1.] {
                for y in [-1., 1.] {
                    c.spawn((
                        Mesh3d(bar.clone()),
                        MeshMaterial3d(gold.clone()),
                        Transform::from_xyz(x * 0.12, y * 0.18, 0.)
                            .with_rotation(Quat::from_rotation_z(x * y * 0.59)),
                        NotShadowCaster,
                    ));
                }
            }
        })
        .id();
    let spark = meshes.add(Sphere::new(1.0).mesh().uv(8, 5));
    let trail = std::array::from_fn(|_| {
        Some(
            commands
                .spawn((
                    Mesh3d(spark.clone()),
                    MeshMaterial3d(gold.clone()),
                    Visibility::Hidden,
                    NotShadowCaster,
                ))
                .id(),
        )
    });
    ([Some(yard), Some(hunt)], trail)
}

pub(super) fn signals(w: &World, me: usize, invited: bool) -> [Option<Transform>; 2] {
    if !field(w, me) {
        return [None, None];
    }
    let marker = |at: Vec3, height: f32| {
        let to = (crate::fx3(w.players[me].pos) - at).xz();
        let far = (to.length() - 8.).clamp(0., 45.);
        let lift = height + 0.10 * far + 0.09 * (w.frame as f32 / 22.).sin();
        Transform::from_translation(at + Vec3::Y * lift)
            .with_rotation(Quat::from_rotation_y(super::yaw_of(to)))
            .with_scale(Vec3::splat(0.75 + 0.028 * far))
    };
    let phase = w.bred.first_hunt;
    let engaged = fighting(w, me);
    let yard = (!engaged
        && matches!(phase, Hunt::HarrowLaid | Hunt::HarrowNotched)
        && !sim::targets::near_teacher(w, me)
        && w.players[me].pos.x > w.harrow_witness().x)
        .then(|| marker(teacher(w), 2.65));
    let hunt = match phase {
        Hunt::HarrowLaid => {
            let watch = w.harrow_witness();
            let player = w.players[me].pos;
            let distance = watch.sub(player).flat_len();
            let crest = w.harrow_saddle();
            // Camp offers training first. Only the outbound road offers
            // the hunt. The light leads to the rise before the grazing herd
            // comes into view. Walking away leaves the offer behind.
            if let Some(live) = quarry(w)
                && (player.x <= crest.x || engaged)
            {
                // The diamond helps pick out the feeding animal. Once it
                // responds, leave its head and the warning clear even if
                // the charge carries it back out of range.
                if live.act == 3 || live.brain.pursuit.chasing() {
                    return [yard, None];
                }
                let at = sim::breed::world::stands(live);
                let range = at.sub(player).flat_len().to_f32_for_render();
                // Shrink the diamond out before it can cover a close attack.
                (range > 16.).then(|| {
                    let mut mark = marker(crate::fx3(at), 4.5);
                    mark.scale *= 1.5 * ((range - 16.) / 4.).min(1.);
                    mark
                })
            } else if invited
                && player.x < watch.x.add(sim::Fx::from_int(6))
                && player.x > crest.x
                && player.z.sub(crest.z).abs() < sim::Fx::from_int(32)
            {
                Some(marker(crate::fx3(crest), 2.65))
            } else if distance > sim::Fx::from_int(4)
                && distance < sim::Fx::from_int(26)
                && player.x > watch.x
            {
                Some(marker(crate::fx3(watch), 2.65))
            } else {
                None
            }
        }
        Hunt::HarrowWon | Hunt::HarrowPlate => w.harrow_return_light(me).map(|(light, at)| {
            let plate = light == sim::harrow::proof::ReturnLight::Plate;
            marker(crate::fx3(at), if plate { 1.35 } else { 2.65 })
        }),
        _ => None,
    };
    [yard, hunt]
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::{
        Class, Input,
        input::{CourseWord, Travel},
        replay::Camp,
        salvage::Carry,
    };

    fn arrival(phase: Hunt) -> World {
        let mut w = World::yard([Class::Champion; 2], 0).seated(1);
        w.begin_harrow_hunt();
        w.players[0].kit = Carry::GRADUATED;
        w.bred.first_hunt = phase;
        Camp::arrival(&w, &[]).unwrap().world()
    }

    #[test]
    fn only_live_graduation_turns_the_view_to_the_captain() {
        let under = sim::arena::ArenaId::UNDERFALL;
        let w = arrival(Hunt::HarrowLaid);
        let yaw = graduation_yaw(under, &w, false).unwrap();
        let to = (teacher(&w) - crate::fx3(w.players[0].pos))
            .xz()
            .normalize();
        assert!(Vec2::from_angle(yaw).dot(to) > 0.999);
        assert!((road_yaw(false) - yaw).abs() < 0.001);
        let back = (crate::fx3(w.harrow_witness()) - crate::fx3(w.players[0].pos))
            .xz()
            .normalize();
        assert!(Vec2::from_angle(road_yaw(true)).dot(back) > 0.999);
        assert_eq!(graduation_yaw(under, &w, true), None);
        assert_eq!(graduation_yaw(w.arena, &w, false), None);
    }

    #[test]
    fn the_yard_is_visible_until_close_and_camp_is_quiet_in_lessons() {
        let mut w = arrival(Hunt::HarrowLaid);
        assert!(signals(&w, 0, false)[0].is_some());
        assert!(signals(&w, 0, false)[1].is_none());
        assert_eq!(prompt(&w, 0), None);
        let t = sim::harrow::TEACHER;
        w.players[0].pos = sim::V3::new(sim::arena::cm(t.x), sim::Fx::ZERO, sim::arena::cm(t.z))
            .sub(w.map_origin());
        assert_eq!(prompt(&w, 0), Some("X  Train with the captain"));
        assert!(signals(&w, 0, false)[0].is_none());
        w.advance([Input::default().travelling(Travel::course(CourseWord::Next))]);
        assert!(w.standing_course().is_some());
        assert_eq!(prompt(&w, 0), None);
        assert_eq!(signals(&w, 0, false), [None, None]);
    }

    #[test]
    fn the_hunter_waits_for_a_pause_before_speaking() {
        let mut w = arrival(Hunt::HarrowLaid);
        let mut talk = Conversation::default();
        w.players[0].pos = w.harrow_witness();
        w.players[0].vel.x = sim::Fx::from_int(7);
        assert!(talk.hear(&w, 0).is_none());
        w.players[0].vel.x = sim::Fx::ZERO;
        assert!(talk.hear(&w, 0).is_some());
        w.frame += 301;
        assert!(talk.hear(&w, 0).is_none());
    }

    #[test]
    fn one_diamond_transfers_from_the_hunter_to_the_live_quarry() {
        let mut w = arrival(Hunt::HarrowLaid);
        w.advance([Input::default()]);
        let target = w.harrow_saddle();
        let watch = w.harrow_witness();
        let marked = |w: &World, invited| signals(w, 0, invited)[1].map(|m| m.translation.xz());
        assert_eq!(marked(&w, false), None);
        assert!(quarry(&w).is_none());
        w.players[0].pos = watch.add(sim::V3::new(
            sim::Fx::from_int(12),
            sim::Fx::ZERO,
            sim::Fx::ZERO,
        ));
        assert_eq!(marked(&w, false), Some(crate::fx3(watch).xz()));
        let mut talk = Conversation::default();
        w.players[0].pos = watch;
        assert!(talk.hear(&w, 0).is_some());
        assert!(talk.invited);
        assert_eq!(marked(&w, talk.invited), Some(crate::fx3(target).xz()));
        w.players[0].pos = target;
        w.advance([Input::default()]);
        let target = sim::breed::world::stands(quarry(&w).unwrap());
        w.players[0].pos = target.add(sim::V3::new(
            sim::Fx::from_int(20),
            sim::Fx::ZERO,
            sim::Fx::ZERO,
        ));
        assert_eq!(marked(&w, false), Some(crate::fx3(target).xz()));
        assert!(fighting(&w, 0));
        let slot = w.bred.slot_of(sim::breed::homes::FIRST_HUNT).unwrap();
        w.bred.live[slot].brain.pursuit.chase = 1;
        assert_eq!(marked(&w, false), None);
        w.bred.live[slot].brain.pursuit.chase = 0;
        w.players[0].pos = target;
        assert_eq!(signals(&w, 0, true), [None, None]);
    }

    #[test]
    fn the_hunter_looks_then_the_light_flies_twice_towards_the_saddle() {
        let mut w = arrival(Hunt::HarrowLaid);
        w.advance([Input::default()]);
        let watch = w.harrow_witness();
        let target = w.harrow_saddle();
        w.players[0].pos = watch;
        let mut talk = Conversation::default();
        assert!(talk.hear(&w, 0).is_some());
        let start = w.frame;
        let gesture_at = |w: &World, age| {
            gesture(
                w,
                0,
                talk.gesture(start + age),
                signals(w, 0, talk.invited)[1],
            )
        };
        assert!(gesture_at(&w, 29).is_none());
        let turn = gesture_at(&w, 30).unwrap();
        let dir = crate::fx3(target.sub(watch)).xz().normalize();
        assert!(turn.trail.iter().all(Option::is_none));
        for flight in [52, 172] {
            assert!(
                gesture_at(&w, flight)
                    .unwrap()
                    .trail
                    .iter()
                    .all(Option::is_none)
            );
            let mut last = 0.;
            for i in 1..90 {
                let lead = gesture_at(&w, flight + i).unwrap().trail[0].unwrap();
                let d = (lead.translation - crate::fx3(watch)).xz();
                assert!(d.dot(dir) > last && d.perp_dot(dir).abs() < 0.001);
                assert!(lead.rotation.is_finite() && lead.scale.min_element() > 0.);
                last = d.dot(dir);
            }
            assert!(last > 0.96 * crate::fx3(target.sub(watch)).xz().length());
        }
        assert!(gesture_at(&w, 300).is_none());
        w.players[0].pos = target;
        assert!(gesture_at(&w, 80).is_none());
        w.bred.first_hunt = Hunt::HarrowWon;
        assert!(gesture_at(&w, 80).is_none());
    }

    #[test]
    fn the_plate_leads_to_the_camp_hunters_and_the_prompt_is_in_reach_only() {
        use sim::harrow::camp::HUNTERS;
        let mut w = arrival(Hunt::HarrowWon);
        w.players[0].class = Class::Recruit;
        let plate = w.harrow_plate().unwrap();
        assert_eq!(prompt(&w, 0), None);
        assert!(signals(&w, 0, false)[1].is_some());
        w.players[0].pos = plate;
        assert_eq!(prompt(&w, 0), Some("X  Take the loose plate"));
        assert!(signals(&w, 0, false)[1].is_none());
        let take = Input::default().travelling(Travel::TAKE);
        w.advance([take]);
        assert_eq!(w.bred.first_hunt, Hunt::HarrowPlate);
        // Held: the light now leads to the camp's hunters, and nothing is
        // said at the plate's place.
        assert_eq!(prompt(&w, 0), None);
        let (light, at) = w.harrow_return_light(0).unwrap();
        assert_eq!(light, sim::harrow::proof::ReturnLight::Hunter);
        assert_eq!(at, w.harrow_camp_hunters());
        // At each hunter's mark the same short line, naming no class.
        for h in HUNTERS {
            let mut v = w.clone();
            let mark = sim::V3::new(
                sim::arena::cm(h.mark.x),
                sim::Fx::ZERO,
                sim::arena::cm(h.mark.z),
            )
            .sub(v.map_origin());
            v.players[0].pos = sim::V3::new(mark.x, v.terrain().ground_under(mark), mark.z);
            v.advance([Input::default()]);
            assert_eq!(v.at_camp_hunter(0), Some(h.class));
            assert_eq!(prompt(&v, 0), Some(HAND_OVER));
            assert!(!HAND_OVER.contains(h.class.name()));
            v.advance([take]);
            assert_eq!(v.players[0].class, h.class);
            assert!(v.becoming(0).is_some());
            assert_eq!(prompt(&v, 0), None);
        }
        // Out of reach it is gone.
        assert_eq!(prompt(&w, 0), None);
        assert!(Conversation::default().hear(&w, 0).is_none());
    }
}
