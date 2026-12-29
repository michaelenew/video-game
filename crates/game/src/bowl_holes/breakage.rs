//! The force that takes the roof out is in the recording. This is the
//! aftermath, in map coordinates so that a change of camera cannot erase it.
use super::*;
use sim::{Fx, V3, World, breed::quarry, heave, underfall::bowl};
use std::collections::BTreeMap;

const TOP: f32 = bowl::DATUM as f32 / 100.;
const UP: Vec3 = Vec3::Y;

fn flat(p: Vec2) -> Vec3 {
    Vec3::new(p.x, TOP, p.y)
}
fn gravity() -> f32 {
    sim::tuning::heave_clod_gravity().to_f32_for_render()
}

// A jittered metre lattice. A vertex stores how deep into the wake it is.
// The banks are high only at the outside of the union of the cuts. A second
// pass ploughs them flat again. No piles of intersecting stamped circles.
type Key = (i32, i32);
fn point((x, z): Key) -> Vec2 {
    let h = |i| hash01(x as u32, z as u32, i);
    Vec2::new(x as f32 + 0.44 * h(1), z as f32 + 0.44 * h(2))
}

#[derive(Default)]
pub(crate) struct Furrow {
    cut: BTreeMap<Key, (f32, f32)>, // penetration and original surface y
    cast: Vec<(u32, Vec3, Vec3)>,
    last: [Option<Vec3>; quarry::PLATES],
    breach: Option<(u32, Vec3)>,
    changed: u32,
}

impl Furrow {
    pub(crate) fn open(&mut self, old: &World, new: &World) {
        if old.into_the_pit() && new.arena == sim::underfall::START && !new.roof_intact() {
            self.cast.clear();
            self.breach = None;
        } else {
            *self = Self::default();
        }
    }

    /// Called for every recorded simulation step, even in a batch of 120
    /// pre-roll ticks. A dry or stationary plate throws nothing.
    pub(crate) fn record(&mut self, w: &World) {
        if w.arena != sim::underfall::START {
            return;
        }
        self.cast
            .retain(|(at, ..)| w.frame.saturating_sub(*at) < 2 * sim::TICK_HZ);
        let l = &w.bred.live[0];
        if !l.alive() || quarry::on_the_line(l).is_none_or(|(line, _)| line != heave::BOWL_LINE) {
            return;
        }
        let origin = w.map_origin();
        let atlas = sim::atlas::underfall();
        let pieces = quarry::pieces(l);
        if w.heave.line == heave::BODY_LINE && self.breach.is_none() {
            // Same tip half and open ground as World::breaks_the_roof.
            let hit = pieces[quarry::PLATES / 2..]
                .iter()
                .rev()
                .map(|p| p.at.add(origin))
                .find(|p| atlas.in_hole(p.x, p.z))
                .unwrap_or(pieces[0].at.add(origin));
            self.breach = Some((w.frame, flat(crate::fx3(hit).xz())));
        }
        for (i, p) in pieces.iter().enumerate() {
            let at = p.at.add(origin);
            let y = atlas
                .relief_at(V3::new(at.x, Fx::from_int(500), at.z))
                .max(Fx::ratio(bowl::DATUM, 100))
                .add(w.heave.lift(w.frame, at.x, at.z))
                .sub(origin.y);
            let Some(hit) = quarry::ground_contact(p, y) else {
                self.last[i] = None;
                continue;
            };
            let hit = crate::fx3(hit.add(origin));
            let open = self.breach.is_some();
            if open && edge_off(hit.x, hit.z) <= 0. {
                self.last[i] = None;
                continue;
            }
            if self.last[i].is_some_and(|q| q.distance_squared(hit) < 0.35 * 0.35) {
                continue;
            }
            self.last[i] = Some(hit);
            let width = p.girth.to_f32_for_render();
            let side = crate::fx3(p.along).cross(UP).normalize_or(Vec3::X);
            let x = hit.x.floor() as i32;
            let z = hit.z.floor() as i32;
            let r = width + 1.55;
            let n = r.ceil() as i32;
            for a in x - n..=x + n {
                for b in z - n..=z + n {
                    let key = (a, b);
                    let depth = r - point(key).distance(hit.xz());
                    if depth > -1.5 {
                        // A low skirt on both sides of the ridge. Sample
                        // the undisturbed land only once per lattice point.
                        let (old, _) = self.cut.entry(key).or_insert_with(|| {
                            let at = point(key);
                            (0., crate::storey::upper_height(atlas, at.x, at.y))
                        });
                        if depth > *old {
                            *old = depth;
                            self.changed = w.frame;
                        }
                    }
                }
            }
            for sign in [-1., 1.] {
                let h = |k| hash01(i as u32, w.frame, k);
                let dir = side * sign;
                self.cast.push((
                    w.frame,
                    hit + dir * (0.72 * width),
                    dir * (3. + h(4) * 4.)
                        + UP * (4. + h(7) * 7.)
                        + UP.cross(dir) * (h(8) * 4. - 2.),
                ));
            }
        }
    }

    fn ground(&self, intact: bool) -> Tris {
        let mut tris = Tris::default();
        let at = |key| {
            let (d, y) = self.cut.get(&key).copied().unwrap_or((0., TOP));
            let p = point(key);
            let h = hash01(key.0 as u32, key.1 as u32, 53);
            let bank = (1. - (d - 0.84).abs()).max(0.);
            let height = if d == 0. {
                -0.15
            } else {
                0.055 + h * 0.16 + bank * (0.45 + h * 0.93)
            };
            let tone = if d < 0.65 && h > 0.42 {
                look::bowl::MEADOW
            } else if d < 1.4 {
                ROOT
            } else {
                CUT[2]
            };
            (
                Vec3::new(p.x, y + height, p.y),
                shaded(tone, 0.62 + 0.75 * h),
                d,
            )
        };
        for &(x, z) in self.cut.keys() {
            let v = [(x, z), (x, z + 1), (x + 1, z + 1), (x + 1, z)].map(at);
            if v.iter().all(|(_, _, d)| *d == 0.) {
                continue;
            }
            if !intact && v.iter().any(|(p, _, _)| edge_off(p.x, p.z) < 0.) {
                continue;
            }
            for idx in [[0, 1, 2], [0, 2, 3]] {
                tris.tri(idx.map(|i| v[i].0), idx.map(|i| v[i].1));
            }
        }
        tris
    }
}

#[derive(Component)]
pub(crate) struct FreshRim;

#[derive(Component)]
pub(crate) struct Shard {
    centre: Vec3,
    seed: u32,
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

/// Cut each actual span against irregular Voronoi cells. Shared cuts tile
/// the plug exactly. Cap, broken subsoil and underside move as one.
fn shards() -> Vec<(Shard, Tris)> {
    // The plug spans overlap permanent rock. Remove that rock just as
    // the ground renderer does, including the ragged bites along the lip.
    let spans: Vec<_> = Open::get()
        .rects
        .iter()
        .filter(|r| r[2] >= Z[0][0] && r[3] <= Z[0][1])
        .collect();
    let mut sites = Vec::new();
    for x in X[0] as i32 / 12 - 1..=X[1] as i32 / 12 {
        for z in Z[0][0] as i32 / 12 - 1..=Z[0][1] as i32 / 12 {
            let h = |i| hash01(x as u32, z as u32, i);
            sites.push(Vec2::new(x as f32 + h(14), z as f32 + h(16)) * 12.);
        }
    }
    let mut out = Vec::new();
    for (i, &site) in sites.iter().enumerate() {
        let seed = i as u32;
        let bottom = UP * (4. + 7. * hash01(seed, 4, 16));
        let mut tris = Tris::default();
        let mut centre = Vec3::ZERO;
        let mut total = 0.;
        for row in &spans {
            let a = Vec2::new(row[0], row[2]);
            let b = Vec2::new(row[1], row[3]);
            if site.distance(site.clamp(a, b)) > 18. {
                continue;
            }
            let mut poly = vec![a, Vec2::new(a.x, b.y), b, Vec2::new(b.x, a.y)];
            for &other in &sites {
                if site == other || site.distance_squared(other) > 36. * 36. {
                    continue;
                }
                poly = half(&poly, |p| (site - other).dot(p - site.midpoint(other)));
                if poly.len() < 3 {
                    break;
                }
            }
            if poly.len() < 3 {
                continue;
            }
            for (j, &u) in poly.iter().enumerate() {
                let v = poly[(j + 1) % poly.len()];
                let (p, q) = (flat(u), flat(v));
                // Internal row seams are not cracks. Only build a wall
                // against the exposed perimeter or another shard.
                let edge = v - u;
                let out = u.midpoint(v) + edge.perp().normalize_or_zero() * 0.01;
                if (edge.x != 0. && edge.y != 0.) || edge_off(out.x, out.y) >= 0. {
                    let soil = UP * 1.35;
                    face(&mut tris, p, q, q - soil, p - soil, ROOT);
                    face(
                        &mut tris,
                        p - soil,
                        q - soil,
                        q - bottom,
                        p - bottom,
                        CUT[2],
                    );
                }
                if j == 0 || j + 1 == poly.len() {
                    continue;
                }
                let r = flat(poly[0]);
                let mid = (p + q + r) / 3.;
                let area = (q - p).cross(r - p).length();
                centre += mid * area;
                total += area;
                tris.tri([r - bottom, q - bottom, p - bottom], [CUT[3]; 3]);
            }
            // Match the meadow's small facets. A whole row as one face
            // turns even the right shades into visible parallel stripes.
            let lo = poly.iter().map(|p| p.x).fold(f32::MAX, f32::min);
            let hi = poly.iter().map(|p| p.x).fold(f32::MIN, f32::max);
            let mut x = lo;
            while x < hi {
                let turf = half(&half(&poly, |p| p.x - x), |p| x + 2.5 - p.x);
                x += 2.5;
                for j in 2..turf.len() {
                    let [p, q, r] = [turf[0], turf[j - 1], turf[j]].map(flat);
                    let mid = (p + q + r) / 3.;
                    let lie = crate::bowl_ground::Lie {
                        bank: 100.,
                        ford: 100.,
                        ..default()
                    };
                    let kind = crate::bowl_ground::kind(mid.x, mid.z, 0., lie);
                    let (_, mine) = crate::bowl_ground::patch(mid.x, mid.z);
                    let rgb = look::bowl::ground(
                        kind,
                        mine,
                        hash01(seed, mid.x.to_bits(), mid.z.to_bits()),
                    );
                    tris.tri([p, q, r], [rgb; 3]);
                }
            }
        }
        if total > 0.001 {
            let centre = centre / total;
            for p in &mut tris.at {
                *p = (Vec3::from(*p) - centre).to_array();
            }
            out.push((Shard { centre, seed }, tris));
        }
    }
    out
}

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
    for part in [Moving::Scar(None), Moving::Ejecta] {
        commands.spawn((
            Mesh3d(meshes.reserve_handle()),
            MeshMaterial3d(skin.clone()),
            Transform::from_translation(-origin),
            Visibility::Hidden,
            bevy::render::view::NoFrustumCulling,
            part,
            scenery.clone(),
        ));
    }
}

// A torn wedge of turf. Its angular velocity is independent of its flight.
fn clod(tris: &mut Tris, p: Vec3, size: f32, spin: f32, seed: u32) {
    let rot = Quat::from_rotation_y(seed as f32) * Quat::from_rotation_x(spin);
    let a = rot * Vec3::X * size;
    let b = rot * UP * size * 0.72;
    let c = rot * Vec3::Z * size * 0.8;
    let top = if seed % 3 == 0 {
        look::bowl::MEADOW
    } else {
        ROOT
    };
    tris.tri([p + a, p + c, p - a], [top; 3]);
    for (x, y, tone) in [(a, c, CUT[1]), (c, -a, CUT[3]), (-a, a, CUT[2])] {
        tris.tri([p + x, p + y, p - b - c], [tone; 3]);
    }
}

impl Shard {
    fn fall(&self, hit: Vec3, age: f32, debris: &mut Tris) -> Transform {
        let offset = self.centre - hit;
        let radial = offset.normalize_or(Vec3::X);
        let h = |k| hash01(self.seed, k, 165);
        // Support is gone everywhere on the blow. A fracture front then
        // reaches successive blocks and knocks them apart as they fall.
        let t = (age - offset.length() / 170.).max(0.);
        let g = gravity();
        let tilt = Quat::from_axis_angle(
            radial.cross(UP).normalize_or(Vec3::Z),
            t * (h(1) * 2.8 - 1.4),
        );
        let kick = radial * (1. + 3. * h(2)) + UP * (h(3) * 9. - 7.);
        // A dense throw at the strike, only a few fragments as the
        // fracture reaches the far bank. Leave air around the reveal.
        let count = 2 + (5. * (1. - offset.length() / 55.).max(0.)) as u32;
        for i in 0..count {
            let direction = Quat::from_rotation_y(h(10 + i) * std::f32::consts::TAU) * Vec3::X;
            let v = direction * (4. + 13. * h(30 + i)) + UP * (6. + 16. * h(40 + i));
            let p = self.centre + direction * 3. + v * t - UP * (0.5 * g * t * t);
            if t > 0. && p.y > TOP - 65. && (p.y > TOP || edge_off(p.x, p.z) < 0.) {
                clod(
                    debris,
                    p,
                    0.32 + 1.32 * h(60 + i),
                    t * 6.,
                    self.seed * 8 + i,
                );
            }
        }
        Transform {
            translation: self.centre + kick * t - UP * (0.5 * g * age * age),
            rotation: tilt,
            scale: Vec3::splat(1. - 0.28 * (t * 1.6).min(1.)),
        }
    }
}

// The moving meshes share Visibility with the two other queries.
type LooseEarth = (Without<FreshRim>, Without<Shard>);

pub(crate) fn show_roof(
    sim: Res<crate::Sim>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut rim: Query<&mut Visibility, With<FreshRim>>,
    mut pieces: Query<(&Shard, &mut Transform, &mut Visibility), Without<FreshRim>>,
    mut moving: Query<(&mut Moving, &Mesh3d, &mut Visibility), LooseEarth>,
) {
    if pieces.is_empty() {
        return;
    }
    let w = &sim.cur;
    let wake = &sim.furrow;
    let intact = w.roof_intact();
    let origin = crate::fx3(w.map_origin());
    for mut vis in &mut rim {
        *vis = if intact {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
    let seconds = |at| w.frame.saturating_sub(at) as f32 / sim::TICK_HZ as f32;
    let breach = wake
        .breach
        .filter(|(at, _)| w.heave.line == heave::BODY_LINE && *at <= w.frame && seconds(*at) < 5.);
    let mut debris = Tris::default();
    for (piece, mut tf, mut vis) in &mut pieces {
        if !intact && breach.is_none() {
            *vis = Visibility::Hidden;
            continue;
        }
        let mut pose = match breach {
            Some((at, hit)) => piece.fall(hit, seconds(at), &mut debris),
            None => Transform::from_translation(piece.centre),
        };
        if pose.translation.y < 0. {
            *vis = Visibility::Hidden;
            continue;
        }
        pose.translation -= origin;
        *tf = pose;
        *vis = Visibility::Inherited;
    }
    for &(at, start, v) in &wake.cast {
        let t = seconds(at);
        let p = start + v * t - UP * (0.5 * gravity() * t * t);
        if at <= w.frame && (p.y > start.y || (!intact && edge_off(p.x, p.z) < 0.)) {
            clod(&mut debris, p, 0.22 + 0.56 * hash01(at, 4, 27), t * 9., at);
        }
    }
    for (mut part, mesh, mut vis) in &mut moving {
        let tris = match &mut *part {
            Moving::Scar(last) => {
                let key = (wake.changed, intact, sim.opened);
                if *last == Some(key) {
                    continue;
                }
                *last = Some(key);
                wake.ground(intact)
            }
            Moving::Ejecta => std::mem::take(&mut debris),
        };
        if tris.at.is_empty() {
            *vis = Visibility::Hidden;
            continue;
        }
        meshes.insert(&mesh.0, lit_mesh(tris));
        *vis = Visibility::Inherited;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let hit = flat(Vec2::new(-76., 65.));
        let mut debris = Tris::default();
        for (s, tris) in &pieces {
            for t in tris.at.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(t[i]) + s.centre);
                if [a, b, c].iter().all(|p| (p.y - TOP).abs() < 0.001) {
                    grass += f64::from((b - a).cross(c - a).length()) * 0.5;
                    let p = (a + b + c) / 3.;
                    assert!(edge_off(p.x, p.z) <= 0.01, "grass outside plug at {p:?}");
                }
            }
            let fall = s.fall(hit, 0.5, &mut debris);
            let later = s.fall(hit, 3., &mut debris);
            assert!(later.translation.y < fall.translation.y);
            assert!(later.translation.y < bowl::UNDER as f32 / 100.);
        }
        println!(
            "{} slabs, {grass:.2}/{expected:.2} m² of grass, {} clods",
            pieces.len(),
            debris.at.len() / 12
        );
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
        let mut lengths = Vec::new();
        let mut before = None;
        for batch in tape.frames.chunks(120) {
            for &inputs in batch {
                let intact = w.roof_intact();
                w.advance(inputs);
                wake.record(&w);
                if intact && !w.roof_intact() {
                    assert_eq!(wake.breach.map(|b| b.0), Some(w.frame));
                    before = Some(wake.cut.len());
                }
            }
            lengths.push(wake.cut.len());
        }
        assert_eq!(tape.matched(&w), Some(true));
        assert!(lengths[0] == 0 && before.unwrap() > 1000);
        let ground = wake.ground(false);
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
        assert_eq!(wake.cut.len(), count);
        assert!(wake.cast.is_empty() && wake.breach.is_none());
        wake.open(&w, &tape.world().unwrap());
        assert!(wake.cut.is_empty());
    }
}
