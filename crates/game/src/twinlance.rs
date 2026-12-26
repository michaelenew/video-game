//! **The Twin lance**, drawn: the Dual mage's ability.
//!
//! While she winds up, a ribbon of gold light draws itself out over her right
//! shoulder and a ribbon of smoke-black over her left, and the two wind round
//! each other. Then the lance: hard-edged, white-gold at the core, a long
//! head ahead of it and the dark wound round it. Then it comes apart from the
//! far end back into the two strands.
//!
//! **Where it is, is the simulation's** (`Effect::pos`, `Effect::home`,
//! `Effect::twin_lance_at`), and everything here is a function of the frame of
//! the wind-up or the age of the effect.
//!
//! One mesh a seat, its points written in place each picture, in one unlit
//! premultiplied material: a colour with no cover **adds** light, and a black
//! with cover takes it away.

use bevy::pbr::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::view::NoFrustumCulling;
use sim::effects::EffectKind;
use sim::moves::dual;
use sim::state::{Action, MAX_PLAYERS};

use crate::{Sim, fx3};

pub struct TwinLancePlugin;

impl Plugin for TwinLancePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn)
            // After the camera has moved: the ribbons turn to face it.
            .add_systems(PostUpdate, pose.before(TransformSystem::TransformPropagate));
    }
}

/// Lengths along every ribbon and the shaft.
const ALONG: usize = 112;
/// Lengths along the head.
const HEAD: usize = 8;

/// The gold at the heart of it: past white in its red and green.
const HEART: Vec4 = Vec4::new(5.0, 4.0, 1.7, 1.0);
/// The gold of its edge and of her right-hand strand.
const GOLD: Vec4 = Vec4::new(1.7, 0.86, 0.03, 0.92);
/// The light it throws round itself: no cover, only added.
const HALO: Vec4 = Vec4::new(0.24, 0.11, 0.0, 0.0);
/// The dark, which covers what is behind it.
const BLACK: Vec4 = Vec4::new(0.004, 0.003, 0.004, 0.97);
/// The dark's edge: cold and grey, never violet.
const RIM: Vec4 = Vec4::new(0.11, 0.17, 0.2, 0.85);

/// The pieces of the mesh, in the order they are drawn: what winds behind the
/// shaft, the shaft, what winds in front of it.
#[derive(Clone, Copy)]
enum Piece {
    Ribbon,
    Tube { rings: usize, sides: usize },
}

const RIBBON: Piece = Piece::Ribbon;
const SHAFT: Piece = Piece::Tube {
    rings: ALONG + 1,
    sides: 4,
};
const GLOW: Piece = Piece::Tube {
    rings: ALONG + 1,
    sides: 8,
};
const POINT: Piece = Piece::Tube {
    rings: HEAD + 1,
    sides: 4,
};

/// Two strands behind (a rim and a body each), the glow, the edge and the
/// heart of the shaft, the dark outline, edge and heart of the head, two
/// strands in front.
const PIECES: [Piece; 14] = [
    RIBBON, RIBBON, RIBBON, RIBBON, GLOW, SHAFT, SHAFT, POINT, POINT, POINT, RIBBON, RIBBON,
    RIBBON, RIBBON,
];

impl Piece {
    fn points(self) -> usize {
        match self {
            Piece::Ribbon => (ALONG + 1) * 2,
            Piece::Tube { rings, sides } => rings * sides,
        }
    }

    fn joined(self, base: u32, out: &mut Vec<u32>) {
        match self {
            Piece::Ribbon => {
                for i in 0..ALONG as u32 {
                    let a = base + i * 2;
                    out.extend([a, a + 1, a + 2, a + 2, a + 1, a + 3]);
                }
            }
            Piece::Tube { rings, sides } => {
                let n = sides as u32;
                for i in 0..rings as u32 - 1 {
                    for k in 0..n {
                        let a = base + i * n + k;
                        let b = base + i * n + (k + 1) % n;
                        out.extend([a, b, a + n, a + n, b, b + n]);
                    }
                }
            }
        }
    }
}

#[derive(Component)]
struct TwinLance {
    seat: usize,
    mesh: Handle<Mesh>,
}

/// The mesh's points as they are being written, kept so that no picture
/// allocates.
#[derive(Resource)]
struct Sketch {
    at: Vec<[f32; 3]>,
    colour: Vec<[f32; 4]>,
}

impl Sketch {
    fn put(&mut self, at: Vec3, colour: Vec4) {
        self.at.push(at.to_array());
        self.colour.push(colour.to_array());
    }
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let total: usize = PIECES.iter().map(|p| p.points()).sum();
    let mut indices = Vec::new();
    let mut base = 0;
    for piece in PIECES {
        piece.joined(base, &mut indices);
        base += piece.points() as u32;
    }
    let material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        alpha_mode: AlphaMode::Premultiplied,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    for seat in 0..MAX_PLAYERS {
        let mesh = meshes.add(
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; total])
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; total])
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32; 4]; total])
            .with_inserted_indices(Indices::U32(indices.clone())),
        );
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::default(),
            Visibility::Hidden,
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
            TwinLance { seat, mesh },
        ));
    }
    commands.insert_resource(Sketch {
        at: Vec::with_capacity(total),
        colour: Vec::with_capacity(total),
    });
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn faded(colour: Vec4, by: f32) -> Vec4 {
    colour * by.clamp(0.0, 1.0)
}

/// What is on the screen this picture.
#[derive(Clone, Copy)]
enum Doing {
    /// The wind-up, 0 to 1 through it, with her feet and facing.
    Gathering {
        through: f32,
        frame: f32,
        feet: Vec3,
        from: Vec3,
        along: Vec3,
    },
    /// The thrust and what is left of it: from, along, how long, how old.
    Thrust {
        from: Vec3,
        along: Vec3,
        long: f32,
        age: f32,
        out: f32,
        linger: f32,
    },
}

fn doing(world: &sim::World, seat: usize) -> Option<Doing> {
    let p = world.players[seat];
    if let Action::Startup { kind, left } = p.action
        && p.class == sim::Class::DualMage
        && kind == dual::TWIN_LANCE
    {
        let startup = sim::moves::get(p.class, kind).startup.max(1);
        let elapsed = f32::from(startup - left.min(startup));
        let path = p.aim_path;
        let along = (fx3(path.to) - fx3(path.from)).normalize_or(Vec3::Z);
        return Some(Doing::Gathering {
            through: elapsed / f32::from(startup),
            frame: elapsed,
            feet: fx3(p.pos),
            from: fx3(path.from),
            along,
        });
    }
    let e = world
        .effects
        .iter()
        .flatten()
        .find(|e| e.kind == EffectKind::TwinLance && usize::from(e.owner) == seat)?;
    let line = fx3(e.home) - fx3(e.pos);
    Some(Doing::Thrust {
        from: fx3(e.pos),
        along: line.normalize_or(Vec3::Z),
        long: line.length().max(0.1),
        age: f32::from(e.age),
        out: f32::from(sim::tuning::twin_out().max(1)),
        linger: f32::from(sim::tuning::twin_linger().max(1)),
    })
}

/// One strand's line: where it is, how wide and how much of it, at `u` of
/// its length.
struct Strand {
    at: Vec3,
    /// The line it winds round, at the same place: what is nearer the eye than
    /// this is drawn over the shaft.
    axis: Vec3,
    half: f32,
    there: f32,
}

/// Write one strand: its rim, wider and under, and its body. `front` keeps
/// only what is on the eye's side of the shaft, and its other half the rest.
fn ribbon(
    sketch: &mut Sketch,
    eye: Vec3,
    origin: Vec3,
    front: bool,
    rim: Vec4,
    body: Vec4,
    strand: impl Fn(f32) -> Strand,
) {
    for (wider, colour) in [(1.38f32, rim), (1.0, body)] {
        for i in 0..=ALONG {
            let u = i as f32 / ALONG as f32;
            let s = strand(u);
            let next = strand((u + 0.004).min(1.0)).at;
            let last = strand((u - 0.004).max(0.0)).at;
            let tangent = (next - last).normalize_or(Vec3::Z);
            let to_eye = eye - s.at;
            let side = tangent.cross(to_eye).normalize_or(Vec3::Y) * s.half * wider;
            let nearer = (eye - s.at).length_squared() <= (eye - s.axis).length_squared();
            let shown = if nearer == front { s.there } else { 0.0 };
            sketch.put(s.at + side - origin, faded(colour, shown));
            sketch.put(s.at - side - origin, faded(colour, shown));
        }
    }
}

/// A tube round a line: `ring(u)` gives its middle, radius and colour.
fn tube(
    sketch: &mut Sketch,
    piece: Piece,
    origin: Vec3,
    (right, up): (Vec3, Vec3),
    ring: impl Fn(f32) -> (Vec3, f32, Vec4),
) {
    let Piece::Tube { rings, sides } = piece else {
        return;
    };
    for i in 0..rings {
        let (middle, radius, colour) = ring(i as f32 / (rings - 1) as f32);
        for k in 0..sides {
            let turn = std::f32::consts::TAU * k as f32 / sides as f32;
            let off = right * turn.cos() + up * turn.sin();
            // A hard edge: one side of it is brighter than the next.
            let facet = if k % 2 == 0 { 1.0 } else { 0.8 };
            let lit = Vec4::new(
                colour.x * facet,
                colour.y * facet,
                colour.z * facet,
                colour.w,
            );
            sketch.put(middle + off * radius - origin, lit);
        }
    }
}

/// Across the line, level, and up from both.
fn frame_of(along: Vec3) -> (Vec3, Vec3) {
    let right = Vec3::new(along.z, 0.0, -along.x).normalize_or(Vec3::X);
    (right, along.cross(right).normalize_or(Vec3::Y))
}

fn draw(sketch: &mut Sketch, doing: Doing, eye: Vec3, origin: Vec3) {
    match doing {
        Doing::Gathering {
            through,
            frame,
            feet,
            from,
            along,
        } => gathering(sketch, eye, origin, through, frame, feet, from, along),
        Doing::Thrust {
            from,
            along,
            long,
            age,
            out,
            linger,
        } => thrust(sketch, eye, origin, from, along, long, age, out, linger),
    }
}

/// How far the strands turn about the shaft in a metre of the wind-up, and
/// in a frame.
const PITCH: f32 = 1.25;
/// And along the lance, where the turns are long: the heart is seen between
/// them.
const WOUND: f32 = 0.78;
const SPIN: f32 = 0.22;

#[allow(clippy::too_many_arguments)]
fn gathering(
    sketch: &mut Sketch,
    eye: Vec3,
    origin: Vec3,
    through: f32,
    frame: f32,
    feet: Vec3,
    from: Vec3,
    along: Vec3,
) {
    let (right, up) = frame_of(along);
    // Each draws itself out long over its own shoulder, and then they are
    // drawn in to the line the lance will leave on.
    let drawn = smooth(through / 0.6);
    let wound = smooth((through - 0.52) / 0.44);
    let long = 0.5 + 4.1 * drawn + 2.2 * wound;
    let shoulder = feet + Vec3::Y * 1.72;
    // The line the thrust leaves on, where it passes her.
    let axis_at = from + along * (feet - from).dot(along);
    let strand = |side: f32, phase: f32| {
        move |u: f32| {
            let s = u * long - 0.9 - 0.9 * wound;
            let wave = (u * 7.0 - frame * 0.42 + phase).sin() * 0.17 * u;
            let own = shoulder + right * side * (0.62 + 0.22 * u + wave) + up * (0.1 + wave)
                - up * 0.12 * u
                + along * s;
            let turn = s * PITCH + frame * SPIN + phase;
            let wide = 0.62 - 0.34 * u;
            let axis = axis_at + along * s;
            let round = axis + (right * turn.cos() + up * turn.sin()) * wide;
            // The far end winds first.
            let k = smooth(wound * 1.6 - (1.0 - u) * 0.6);
            let ends = (u * std::f32::consts::PI).sin().max(0.0).powf(0.55);
            Strand {
                at: own.lerp(round, k),
                axis: own.lerp(axis, k),
                half: (0.05 + 0.12 * drawn - 0.02 * wound) * ends,
                there: smooth(through / 0.12),
            }
        }
    };
    let sides = |sketch: &mut Sketch, front: bool| {
        // Gold over her right, dark over her left.
        ribbon(
            sketch,
            eye,
            origin,
            front,
            GOLD * Vec4::new(0.8, 0.6, 1.0, 0.7),
            HEART * Vec4::new(0.6, 0.55, 0.3, 1.0),
            strand(1.0, 0.0),
        );
        ribbon(
            sketch,
            eye,
            origin,
            front,
            RIM,
            BLACK,
            strand(-1.0, std::f32::consts::PI),
        );
    };
    sides(sketch, false);
    // The shaft begins to show between them as they close.
    let lance = smooth((through - 0.78) / 0.22);
    let shaft = |wide: f32, colour: Vec4| {
        move |u: f32| {
            let s = u * long - 1.8;
            let ends = (u * std::f32::consts::PI).sin().max(0.0);
            (
                axis_at + along * s,
                wide * lance * ends,
                faded(colour, lance),
            )
        }
    };
    tube(sketch, GLOW, origin, (right, up), shaft(0.34, HALO));
    tube(sketch, SHAFT, origin, (right, up), shaft(0.09, GOLD));
    tube(sketch, SHAFT, origin, (right, up), shaft(0.045, HEART));
    let none = |_| (axis_at, 0.0, Vec4::ZERO);
    tube(sketch, POINT, origin, (right, up), none);
    tube(sketch, POINT, origin, (right, up), none);
    tube(sketch, POINT, origin, (right, up), none);
    sides(sketch, true);
}

#[allow(clippy::too_many_arguments)]
fn thrust(
    sketch: &mut Sketch,
    eye: Vec3,
    origin: Vec3,
    from: Vec3,
    along: Vec3,
    long: f32,
    age: f32,
    out: f32,
    linger: f32,
) {
    let (right, up) = frame_of(along);
    let tip = long * ((age + 1.0) / out).min(1.0);
    // How far through coming apart: it stands for a moment first.
    let apart = ((age - out - 3.0) / (linger - 3.0).max(1.0)).clamp(0.0, 1.0);
    // It comes apart from the far end back.
    let loose = move |s: f32| smooth(apart * 2.0 - (1.0 - s / long.max(0.1)));
    let flash = 1.0 + 0.5 * (1.0 - smooth((age - out) / 4.0));
    let gone = 1.0 - smooth((apart - 0.62) / 0.38);
    // The tail behind her is a thread from nothing: it is at its full girth
    // well past her, so that it stays out of her own picture.
    let girth = |s: f32| 0.1 * smooth((s - 0.8) / 1.5) + 0.9 * smooth((s - 2.0) / 5.0);
    // The head is long, and never more than half of what is out.
    let head = 5.0f32.min(tip * 0.5);
    let head_base = tip - head;
    // The strands reach the neck of it.
    let wrapped = head_base + head * 0.12;

    let strand = |phase: f32| {
        let side = phase.cos();
        move |u: f32| {
            let s = u * wrapped;
            let l = loose(s);
            // Counted from the head, so that the strands end out to either
            // side of it: its barbs.
            let turn = (s - wrapped) * WOUND + phase + apart * 2.5;
            let barb = smooth((s - wrapped + 2.0) / 2.0) * (1.0 - l);
            let wide = (0.42 + 0.55 * barb) * girth(s);
            let axis = from + along * s;
            let wound = axis + (right * turn.cos() + up * turn.sin()) * wide;
            // Coming apart, each goes back to its own side of her.
            let wave = (s * 0.7 + phase + age * 0.18).sin() * 0.3;
            let own = axis + right * side * (0.4 + 1.1 * apart + wave * 0.4) + up * wave;
            let ends = (smooth(u / 0.08) * smooth((1.0 - u) / 0.05)).max(0.0);
            Strand {
                at: wound.lerp(own, l),
                axis,
                half: (0.15 + 0.03 * barb) * girth(s) * ends * (1.0 - 0.5 * l),
                there: gone * smooth((s - 1.6) / 1.8),
            }
        }
    };
    // As it comes apart the second dark strand is the gold again.
    let turned = smooth(apart * 3.0);
    let second_rim = RIM.lerp(GOLD * Vec4::new(0.8, 0.6, 1.0, 0.7), turned);
    let second = BLACK.lerp(HEART * Vec4::new(0.55, 0.5, 0.3, 1.0), turned);
    let sides = |sketch: &mut Sketch, front: bool| {
        // The gold side first, so it is her right.
        ribbon(sketch, eye, origin, front, second_rim, second, strand(0.0));
        ribbon(
            sketch,
            eye,
            origin,
            front,
            RIM,
            BLACK,
            strand(std::f32::consts::PI),
        );
    };
    sides(sketch, false);
    let shaft = |wide: f32, colour: Vec4| {
        move |u: f32| {
            let s = u * (head_base + 0.6).max(0.0);
            let thin = 1.0 - loose(s);
            (
                from + along * s,
                wide * girth(s) * thin,
                faded(colour, gone * smooth((s - 1.8) / 2.0)),
            )
        }
    };
    tube(sketch, GLOW, origin, (right, up), shaft(0.42, HALO * flash));
    tube(sketch, SHAFT, origin, (right, up), shaft(0.19, GOLD));
    tube(
        sketch,
        SHAFT,
        origin,
        (right, up),
        shaft(0.11, HEART * flash),
    );
    // The head: a long leaf, widest a third of the way back from the point,
    // dark round its edge so that it is a shape against a pale sky and sand.
    let leaf = |wide: f32, past: f32, colour: Vec4| {
        move |u: f32| {
            let s = head_base - past * 0.5 + u * (head + past * 1.5);
            let shape = if u < 0.32 {
                0.2 + 0.8 * (u / 0.32)
            } else {
                (1.0 - (u - 0.32) / 0.68).powf(0.85)
            };
            let thin = 1.0 - loose(s);
            (from + along * s, wide * shape * thin, faded(colour, gone))
        }
    };
    tube(sketch, POINT, origin, (right, up), leaf(0.86, 0.6, BLACK));
    tube(sketch, POINT, origin, (right, up), leaf(0.62, 0.25, GOLD));
    tube(
        sketch,
        POINT,
        origin,
        (right, up),
        leaf(0.34, 0.0, HEART * flash),
    );
    sides(sketch, true);
}

fn pose(
    sim: Res<Sim>,
    mut sketch: ResMut<Sketch>,
    mut meshes: ResMut<Assets<Mesh>>,
    eyes: Query<&Transform, (With<Camera3d>, Without<TwinLance>)>,
    mut lances: Query<(&TwinLance, &mut Transform, &mut Visibility)>,
) {
    let world = &sim.cur;
    let eye = eyes.iter().next().map_or(Vec3::ZERO, |t| t.translation);
    for (lance, mut transform, mut seen) in &mut lances {
        let Some(doing) = doing(world, lance.seat) else {
            *seen = Visibility::Hidden;
            continue;
        };
        // The mesh sits where she is, so that it is ordered among the other
        // see-through things by where it is rather than by the map's corner.
        let origin = fx3(world.players[lance.seat].pos);
        sketch.at.clear();
        sketch.colour.clear();
        draw(&mut sketch, doing, eye, origin);
        let Some(mesh) = meshes.get_mut(&lance.mesh) else {
            continue;
        };
        if let Some(VertexAttributeValues::Float32x3(at)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
            && at.len() == sketch.at.len()
        {
            at.copy_from_slice(&sketch.at);
        }
        if let Some(VertexAttributeValues::Float32x4(colour)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
            && colour.len() == sketch.colour.len()
        {
            colour.copy_from_slice(&sketch.colour);
        }
        transform.translation = origin;
        *seen = Visibility::Inherited;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mesh is made once at one size: every picture writes all of it.
    #[test]
    fn every_picture_writes_the_whole_mesh() {
        let total: usize = PIECES.iter().map(|p| p.points()).sum();
        let mut sketch = Sketch {
            at: Vec::new(),
            colour: Vec::new(),
        };
        let gathering = Doing::Gathering {
            through: 0.7,
            frame: 20.0,
            feet: Vec3::ZERO,
            from: Vec3::new(0.0, 1.7, -2.5),
            along: Vec3::Z,
        };
        let thrust = |age| Doing::Thrust {
            from: Vec3::ZERO,
            along: Vec3::Z,
            long: 30.0,
            age,
            out: 3.0,
            linger: 28.0,
        };
        for doing in [gathering, thrust(0.0), thrust(20.0)] {
            sketch.at.clear();
            sketch.colour.clear();
            draw(&mut sketch, doing, Vec3::new(3.0, 3.0, -5.0), Vec3::ZERO);
            assert_eq!(sketch.at.len(), total);
            assert_eq!(sketch.colour.len(), total);
            assert!(sketch.at.iter().flatten().all(|v| v.is_finite()));
        }
    }
}
