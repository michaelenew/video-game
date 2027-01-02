//! The force that takes the roof out is in the recording. This is the
//! aftermath, in map coordinates so that a change of camera cannot erase it.
use super::*;
use sim::{Fx, V3, World, breed::quarry, heave, underfall::bowl};

const TOP: f32 = bowl::DATUM as f32 / 100.;
const UP: Vec3 = Vec3::Y;

fn flat(p: Vec2) -> Vec3 {
    Vec3::new(p.x, TOP, p.y)
}
fn gravity() -> f32 {
    sim::tuning::heave_clod_gravity().to_f32_for_render()
}

type Poses = std::collections::BTreeMap<u32, (Vec3, Transform)>;

mod wake;
pub(crate) use wake::Furrow;

#[derive(Component)]
pub(crate) enum FreshRim {
    Wall,
    Edge(Vec2),
}

impl FreshRim {
    fn visible(&self, intact: bool, breach: Option<(u32, V3)>, now: u32) -> bool {
        if intact {
            return false;
        }
        match (self, breach) {
            (Self::Edge(lip), Some((at, hit))) => now >= at && now - at >= delay(hit, flat(*lip)),
            // Once the first local shelf tears, the wall below it can
            // already be seen. The remaining turf hides the rest of it.
            _ => true,
        }
    }
}

#[derive(Component)]
pub(crate) struct Shard {
    centre: Vec3,
    seed: u32,
    seams: Vec<[Vec3; 2]>,
}
#[derive(Component)]
pub(crate) enum Moving {
    Scar(Option<(u32, bool, u32)>),
    Ejecta,
}

fn face(tris: &mut Tris, a: Vec3, b: Vec3, c: Vec3, d: Vec3, rgb: [f32; 3]) {
    tris.tri([a, b, c], [rgb; 3]);
    tris.tri([c, d, a], [shaded(rgb, 0.96); 3]);
}

mod shelves;
use shelves::shards;

fn lit_mesh(tris: Tris) -> Mesh {
    let normals: Vec<_> = tris
        .at
        .chunks_exact(3)
        .flat_map(|t| {
            let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(t[i]));
            let n = (b - a).cross(c - a).normalize_or(UP);
            [n.to_array(); 3]
        })
        .collect();
    tris.mesh()
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Materials,
    origin: Vec3,
    scenery: impl Bundle + Clone,
) {
    let mut paint = crate::paint::Paint::white();
    paint.two_sided = true;
    let skin = materials.paint.add(paint);
    for (piece, tris) in shards() {
        commands.spawn((
            Mesh3d(meshes.add(lit_mesh(tris))),
            MeshMaterial3d(skin.clone()),
            Transform::from_translation(piece.centre - origin),
            Visibility::Hidden,
            piece,
            scenery.clone(),
        ));
    }
}

// Both the live hunt and the High Plane test field use this pair of
// meshes. They follow the map origin rather than a single arena's scenery.
pub(crate) fn spawn_wake(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    paints: &mut Assets<crate::paint::Paint>,
) {
    let mut paint = crate::paint::Paint::white();
    paint.two_sided = true;
    let skin = paints.add(paint);
    for part in [Moving::Scar(None), Moving::Ejecta] {
        commands.spawn((
            Mesh3d(meshes.reserve_handle()),
            MeshMaterial3d(skin.clone()),
            Transform::IDENTITY,
            Visibility::Hidden,
            bevy::render::view::NoFrustumCulling,
            part,
        ));
    }
}

// A torn wedge of turf. Its angular velocity is independent of its flight.
fn clod(tris: &mut Tris, p: Vec3, size: f32, spin: f32, seed: u32, pit: bool) {
    let rot = Quat::from_rotation_y(seed as f32) * Quat::from_rotation_x(spin);
    let a = rot * Vec3::X * size;
    let b = rot * UP * size * 0.72;
    let c = rot * Vec3::Z * size * 0.8;
    // Torn out of the pit's floor they are its earth and pale rock.
    let (meadow, root) = if pit {
        (look::bowl::BED, look::bowl::ROCK_TOP)
    } else {
        (look::bowl::MEADOW, ROOT)
    };
    let top = if seed % 3 == 0 { meadow } else { root };
    tris.tri([p + a, p + c, p - a], [top; 3]);
    for (x, y, tone) in [(a, c, CUT[1]), (c, -a, CUT[3]), (-a, a, CUT[2])] {
        tris.tri([p + x, p + y, p - b - c], [tone; 3]);
    }
}

fn delay(hit: V3, p: Vec3) -> u32 {
    let fx = |v: f32| Fx::from_raw((v * 65536.) as i32);
    bowl::failure_delay(hit, fx(p.x), fx(p.z))
}

impl Shard {
    fn fall(&self, hit: V3, age: u32, debris: &mut Tris) -> Transform {
        if age == 0 {
            return Transform::from_translation(self.centre);
        }
        let hz = sim::TICK_HZ as f32;
        let h = |k| hash01(self.seed, k, 165);
        let g = gravity();
        let strike = crate::fx3(hit);
        let mut last = delay(hit, self.centre);
        let fault = (1. - last as f32 / 14.).max(0.);
        let direct = (1. - strike.distance(self.centre) / 30.).max(0.);
        // A blow drives the crushed core straight down. Along the fault
        // a weaker impulse pries apart the banks. At distance only the
        // unsupported weight of the shelf is left.
        let drive = (fault * 11. + direct * 19.) * (0.72 + h(72) * 0.48);
        let mut hinge = self.centre;
        let mut first = last;
        for (i, &[a, b]) in self.seams.iter().enumerate() {
            let mid = a.midpoint(b);
            let when = delay(hit, mid);
            if when > last {
                hinge = mid;
                last = when;
            }
            first = first.min(when);
            // A dark, branching split runs through the sod just ahead
            // of the unsupported edge. Keep it local to the moving front.
            if age < when && age + 14 > when {
                let opening = (age + 14 - when).min(3 * age) as f32 / 14.;
                let inward = UP.cross(b - a).normalize_or_zero() * opening;
                let (a, b) = (a + UP * 0.04, b + UP * 0.04);
                let (c, d) = (a + inward * 0.33, b + inward * 0.33);
                face(debris, a, b, d, c, CUT[2]);
                let split = c.midpoint(d) + (inward * 0.29 + UP * opening * 0.22);
                debris.tri([c, d, split], [CUT[1], CUT[1], ROOT]);
            }
            let i = i as u32;
            let near = (1. - mid.distance(strike) / 42.).max(0.);
            if age <= when || h(10 + i) > 0.13 + 0.45 * near {
                continue;
            }
            let t = (age - when) as f32 / hz;
            let dir = Quat::from_rotation_y(h(37 + i) * std::f32::consts::TAU) * Vec3::X;
            let v = dir * (1. + h(75 + i) * 9.) + UP * ((2. + near * 9.) + h(123 + i) * 10.);
            let p = mid + v * t - UP * (0.5 * g * t * t);
            if p.y > TOP - 65. && (p.y > TOP || edge_off(p.x, p.z) < 0.) {
                let size = 0.11 + (0.66 + 0.64 * near) * h(301 + i).powi(2);
                clod(debris, p, size, t * 8., self.seed * 256 + i, false);
            }
        }
        if age <= first {
            return Transform::from_translation(self.centre);
        }
        // Torque about the loaded edge until it tears. Carry both the
        // angle and the downward speed into free fall. A direct hit knocks
        // the core through without waiting for a long bank to tip.
        let t = (age - first) as f32 / hz;
        let hold = (last - first) as f32 / hz;
        let free = (t - hold).max(0.);
        let offset = hinge - self.centre;
        let r = offset.length();
        let dir = offset.normalize_or((self.centre - strike).normalize_or(Vec3::X));
        let axis = dir.cross(UP).normalize_or(Vec3::Z);
        let omega = ((g * hold + drive * 0.8) / r.max(1.)).min(1.5 + fault * 1.4);
        let loaded = t.min(hold);
        let pitch = 0.5 * omega * loaded * loaded / hold.max(0.001);
        let turning = Quat::from_axis_angle(axis, pitch);
        let pivot = hinge - turning * offset;
        let release = -axis.cross(turning * offset) * omega;
        let impulse = dir * (h(2) - 0.4) * (2. + fault * 4.) + UP * (h(3) * 2. - 3. - drive);
        Transform {
            translation: pivot + (release + impulse) * free - UP * (0.5 * g * free * free),
            rotation: Quat::from_axis_angle(axis, pitch + (omega + 0.95 * h(1) - 0.35) * free),
            scale: Vec3::ONE,
        }
    }
}

// The moving meshes share Visibility with the two other queries.
type LooseEarth<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Moving,
        &'static mut Mesh3d,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    (Without<FreshRim>, Without<Shard>),
>;

pub(crate) fn show_roof(
    sim: Res<crate::Sim>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut rim: Query<(&FreshRim, &mut Visibility)>,
    mut pieces: Query<(&Shard, &mut Transform, &mut Visibility), Without<FreshRim>>,
    mut moving: LooseEarth,
) {
    let w = &sim.cur;
    let wake = &sim.furrow;
    let intact = w.roof_intact();
    let mouth = w.arena == sim::underfall::START && !intact;
    let origin = crate::fx3(w.map_origin());
    for (section, mut vis) in &mut rim {
        *vis = if section.visible(intact, wake.breach, w.frame) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    let seconds = |at| w.frame.saturating_sub(at) as f32 / sim::TICK_HZ as f32;
    let breach = wake
        .breach
        .filter(|(at, _)| w.heave.breach().is_some() && *at <= w.frame && seconds(*at) < 8.);
    let mut debris = Tris::default();
    let mut poses = Poses::new();
    for (piece, mut tf, mut vis) in &mut pieces {
        if !intact && breach.is_none() {
            *vis = Visibility::Hidden;
            continue;
        }
        let mut pose = match breach {
            Some((at, hit)) => piece.fall(hit, w.frame - at, &mut debris),
            None => Transform::from_translation(piece.centre),
        };
        if pose.translation.y < 0. {
            *vis = Visibility::Hidden;
            continue;
        }
        if breach.is_some() {
            poses.insert(piece.seed, (piece.centre, pose));
        }
        pose.translation -= origin;
        *tf = pose;
        *vis = Visibility::Inherited;
    }
    for &(at, start, v, size) in &wake.cast {
        let t = seconds(at);
        let p = start + v * t - UP * (0.5 * gravity() * t * t);
        if at <= w.frame && (p.y > start.y || (mouth && edge_off(p.x, p.z) < 0.)) {
            clod(&mut debris, p, size, t * 9., at, wake.lower);
        }
    }
    for (mut part, mut mesh, mut tf, mut vis) in &mut moving {
        tf.set_if_neq(Transform::from_translation(-origin));
        let tris = match &mut *part {
            Moving::Scar(last) => {
                let revision = if poses.is_empty() {
                    wake.revision(w.frame)
                } else {
                    w.frame
                };
                let key = (revision, mouth, sim.opened);
                if *last == Some(key) {
                    continue;
                }
                *last = Some(key);
                wake.ground(w.frame, mouth, &poses)
            }
            Moving::Ejecta => std::mem::take(&mut debris),
        };
        if tris.at.is_empty() {
            *vis = Visibility::Hidden;
            continue;
        }
        // A rendered-only mesh leaves the main world after upload. Publish
        // a fresh handle so the draw also changes as a crest crosses the field.
        mesh.0 = meshes.add(lit_mesh(tris));
        *vis = Visibility::Inherited;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_far_lip_stays_covered_while_the_struck_edge_breaks() {
        let hit = V3::new(
            Fx::from_int(-82),
            Fx::ratio(bowl::DATUM, 100),
            Fx::from_int(70),
        );
        let far = FreshRim::Edge(Vec2::new(10., 44.));
        let now = 300;
        let breach = Some((now, hit));
        assert!(!far.visible(true, None, now));
        assert!(FreshRim::Wall.visible(false, breach, now));
        assert!(FreshRim::Edge(crate::fx3(hit).xz()).visible(false, breach, now));
        assert!(!far.visible(false, breach, now));
        assert!(far.visible(false, breach, now + 4 * sim::TICK_HZ));
        assert!(far.visible(false, None, 0));
    }

    #[test]
    fn only_the_solid_core_cutting_the_surface_ploughs() {
        let y = Fx::from_int(190);
        let mut piece = quarry::Piece {
            at: V3::new(Fx::ZERO, y, Fx::ZERO),
            along: V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO),
            up: V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO),
            long: Fx::from_int(2),
            girth: Fx::ONE,
        };
        assert_eq!(quarry::ground_contact(&piece, y), Some(piece.at));
        piece.at.y = y.add(Fx::ONE);
        assert_eq!(quarry::ground_contact(&piece, y), None);
        piece.at.y = y.sub(Fx::ONE);
        assert_eq!(quarry::ground_contact(&piece, y), None);
        // The upright plate reaches the surface even with its centre buried.
        std::mem::swap(&mut piece.along, &mut piece.up);
        let hit = quarry::ground_contact(&piece, y).unwrap();
        assert_eq!(hit, V3::new(Fx::ZERO, y, Fx::ZERO));
    }

    #[test]
    fn intact_shards_tile_plug_then_fall_below_the_roof() {
        let expected: f64 = Open::get()
            .rects
            .iter()
            .filter(|r| r[2] >= Z[0][0] && r[3] <= Z[0][1])
            .map(|r| f64::from((r[1] - r[0]) * (r[3] - r[2])))
            .sum();
        let mut grass = 0.;
        let pieces = shards();
        let hit = V3::new(
            Fx::from_int(-76),
            Fx::ratio(bowl::DATUM, 100),
            Fx::from_int(65),
        );
        let mut debris = Tris::default();
        let mut holding = 0;
        let mut falling = 0;
        let mut pitching = 0;
        for (s, tris) in &pieces {
            for t in tris.at.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(t[i]) + s.centre);
                if [a, b, c].iter().all(|p| (p.y - TOP).abs() < 0.001) {
                    grass += f64::from((b - a).cross(c - a).length()) * 0.5;
                    let p = (a + b + c) / 3.;
                    assert!(edge_off(p.x, p.z) <= 0.01, "grass outside plug at {p:?}");
                }
            }
            // The last supporting edge remains pinned during the turn.
            let mut last = delay(hit, s.centre);
            let mut hinge = s.centre;
            let mut first = last;
            for &[a, b] in &s.seams {
                let p = a.midpoint(b);
                let at = delay(hit, p);
                if at > last {
                    last = at;
                    hinge = p;
                }
                first = first.min(at);
            }
            assert_eq!(s.fall(hit, first, &mut debris).translation, s.centre);
            if last > first && hinge != s.centre {
                let turn = s.fall(hit, last, &mut debris);
                let pinned = turn.translation + turn.rotation * (hinge - s.centre);
                assert!(hinge.distance(pinned) < 0.001);
                pitching += 1;
            }
            let fall = s.fall(hit, 30, &mut debris);
            assert_eq!(fall.scale, Vec3::ONE);
            if fall.translation == s.centre {
                holding += 1;
            }
            if fall.translation.y < TOP - 1. {
                falling += 1;
            }
            let later = s.fall(hit, 6 * sim::TICK_HZ, &mut debris);
            assert!(later.translation.y < fall.translation.y);
            assert!(later.translation.y < bowl::UNDER as f32 / 100.);
        }
        println!(
            "{} shelves, {grass:.2}/{expected:.2} m² of grass, {} fracture triangles",
            pieces.len(),
            debris.at.len() / 3
        );
        assert!(holding > 0 && falling > 0 && pitching > 0);
        assert!((expected - grass).abs() < 0.1);
        assert!(!debris.at.is_empty());
    }

    #[test]
    fn recorded_plough_survives_preroll_and_handoff() {
        let tape = sim::replay::Tape::from_text(include_str!(
            "../../../../docs/world/intro/scene/bowl.replay"
        ))
        .unwrap();
        let mut w = tape.world().unwrap();
        let mut wake = Furrow::default();
        let mut before = None;
        for batch in tape.frames.chunks(120) {
            for &inputs in batch {
                let intact = w.roof_intact();
                w.advance(inputs);
                wake.record(&w);
                // Tick 61 exposes the lure within the first preroll batch.
                // Check the buried approach before it throws any turf.
                if w.frame == 60 {
                    assert!(!wake.cut.is_empty());
                    assert!(wake.cast.is_empty());
                }
                // Inspect the repeatedly struck flat patch after the
                // active lift settles. The old banks buried standing
                // hunters up to the waist without moving the floor.
                if w.frame == 1196 {
                    let scar = wake.ground(w.frame + sim::TICK_HZ, false, &Poses::new());
                    let mut high = TOP;
                    for &[x, y, z] in &scar.at {
                        if (-105. ..-83.).contains(&x) && (300. ..325.).contains(&z) {
                            high = high.max(y);
                        }
                    }
                    assert!(
                        high > TOP + 0.08 && high < TOP + 0.45,
                        "settled sod at {high}"
                    );
                }
                if intact && !w.roof_intact() {
                    assert_eq!(wake.breach, Some((w.frame, w.heave.impact().unwrap())));
                    before = Some(wake.cut.len());
                }
            }
            if w.frame == 120 {
                assert!(!wake.cast.is_empty(), "the lure should break the surface");
            }
        }
        assert_eq!(tape.matched(&w), Some(true));
        assert!(before.unwrap() > 1000);
        let ground = wake.ground(w.frame, true, &Poses::new());
        assert!(ground.at.iter().all(|p| edge_off(p[0], p[2]) >= 0.));
        let peak = ground.at.iter().map(|p| p[1]).fold(TOP, f32::max);
        assert!(peak > TOP + 1.);
        assert!(w.into_the_pit());
        println!(
            "{} ticks, breach {:?}, {} vertices of churn, peak {peak:.2}",
            w.frame,
            wake.breach,
            ground.at.len()
        );
        let count = wake.cut.len();
        let pit = World::arrive(
            [sim::Class::Recruit; 2],
            sim::valley::Journey::default(),
            sim::underfall::START,
            None,
            1,
        );
        wake.open(&w, &pit);
        wake.record(&pit);
        assert_eq!(wake.cut.len(), count);
        assert!(wake.cast.is_empty() && wake.breach.is_none());
        wake.open(&w, &tape.world().unwrap());
        assert!(wake.cut.is_empty());
    }
}
