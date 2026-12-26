//! **The Lakestilts a long way off, drawn cheaply**: the Meadow's herds
//! (`sim::meadow`, decision 0007) -- records outside the snapshot, three of
//! them on the Underfall -- as one small unskinned shape each.
//!
//! `crate::sighted` already asks the Meadow's records where they are this
//! frame (carried forward, on the ground) and lays them out as sighted
//! packs, which `crate::critters` drew as ten grey boxes an animal: about
//! four hundred entities for three herds, seen from the Lip as nothing. A
//! herd at two hundred to five hundred metres is read by two things, as the
//! reel's readers found of the near herd: **the line of the neck, a pale post
//! against the water**, and a darker foot of legs under a pale body. This is
//! that and no more: a post, an egg, two legs and a warm bill, in about a
//! hundred triangles, **one material for every animal there is** and one
//! mesh a pose: standing, drinking, the four beats of a walk and the two of a
//! bolt (`view::waders::far`, from the same cue the skinned body is posed
//! from, so a herd that walks past the hand-over keeps walking). The poses
//! are the same layout on the same material, so the pipeline `crate::warm`
//! primes for one is the pipeline of all eight, and a body only swaps which
//! mesh it points at.
//!
//! Nothing here reads the Ledger itself, and nothing in `sim` or `regions`
//! changed: a record's place is the sighted pack's, which is the record's.
//! No clock of the renderer's own is read; a body is a function of its
//! critter's place and the frame the sighting was made at. Nothing is
//! allocated in a frame: a pool of entities is made once, at start, and a
//! frame sets transforms and visibility.
//!
//! The near herd's own bodies (`crate::waders`) take over where the Meadow
//! brings an animal into the world, at about 150 m.

use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use sim::critter::is;
use sim::species::SpeciesId;
use sim::species::lakestilts::{Mood, YOUNG};
use view::waders::{FAR_POSES, Far};

/// Entities in the pool: a sighted pack's slots, for as many packs as are
/// sighted at once.
const POOL: usize = crate::sighted::PACKS * sim::critter::MAX_CRITTERS;
/// And one more pack's worth, for the herd the world has (`sim.cur.critters`)
/// once it is past [`crate::waders::HAND_OVER`]: the skinned bodies stop
/// there and these take the animals on.
const WORLD: usize = sim::critter::MAX_CRITTERS;

/// Past this far from the camera nothing is drawn: the fog has it already
/// (the Underfall's air reaches 2600 m), and a pale post a pixel across is
/// not worth a batch entry.
const FAR_LIMIT: f32 = 1500.0;

/// What the shape is built from, in metres, an adult's crown at the box's top
/// (3.6): how thick a neck is drawn is more than the bird's own -- a pale
/// post a quarter of a metre through is under a pixel at 400 m, and the whole
/// sign of a herd from there is that it is a row of them.
const CROWN: f32 = look::waders::ADULT_HEIGHT;

/// Is this the place the shape is for: the Underfall, with bodies on?
pub fn draws(arena: sim::arena::ArenaId) -> bool {
    sim::underfall::is(arena) && !crate::grown::off()
}

/// One animal's entity, one a sighted pack's slot.
#[derive(Resource)]
pub struct FarWaders {
    all: Vec<Entity>,
    /// The shape in each of its poses, by [`Far`]'s order: one material, and
    /// an entity takes the mesh its animal's pose asks for each frame.
    poses: [Handle<Mesh>; FAR_POSES],
}

/// A ring of a tube: where its middle is and how wide it is.
pub(crate) struct Ring {
    pub at: Vec3,
    pub radius: f32,
}

/// The shape's pieces, accumulated.
#[derive(Default)]
pub(crate) struct Build {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colours: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Build {
    /// The accumulated pieces as one mesh.
    pub(crate) fn into_mesh(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.colours);
        mesh.insert_indices(Indices::U32(self.indices));
        mesh
    }

    /// A tube through `rings`, `sides` round, closed at both ends with a
    /// point, coloured `rgb` (sRGB, as `look` writes it).
    pub(crate) fn tube(&mut self, rings: &[Ring], sides: usize, rgb: [f32; 3]) {
        let lin = LinearRgba::from(Color::srgb(rgb[0], rgb[1], rgb[2]));
        let colour = [lin.red, lin.green, lin.blue, 1.0];
        let first = self.positions.len() as u32;
        for (i, ring) in rings.iter().enumerate() {
            let before = rings[i.saturating_sub(1)].at;
            let after = rings[(i + 1).min(rings.len() - 1)].at;
            let axis = (after - before).normalize_or_zero();
            let side = axis.cross(Vec3::Y).normalize_or_zero();
            let side = if side == Vec3::ZERO { Vec3::Z } else { side };
            let up = side.cross(axis).normalize_or_zero();
            for k in 0..sides {
                let a = k as f32 / sides as f32 * std::f32::consts::TAU;
                let out = side * a.cos() + up * a.sin();
                self.positions
                    .push((ring.at + out * ring.radius).to_array());
                self.normals.push(out.to_array());
                self.colours.push(colour);
            }
        }
        let n = sides as u32;
        for i in 0..rings.len() as u32 - 1 {
            for k in 0..n {
                let (a, b) = (first + i * n + k, first + i * n + (k + 1) % n);
                let (c, d) = (a + n, b + n);
                self.indices.extend_from_slice(&[a, c, b, b, c, d]);
            }
        }
        // The two ends, each a point on the axis.
        for (end, ring_at, flip) in [
            (&rings[0], 0u32, true),
            (&rings[rings.len() - 1], rings.len() as u32 - 1, false),
        ] {
            let axis = if flip {
                rings[0].at - rings[1].at
            } else {
                rings[rings.len() - 1].at - rings[rings.len() - 2].at
            }
            .normalize_or_zero();
            let tip = self.positions.len() as u32;
            self.positions.push(end.at.to_array());
            self.normals.push(axis.to_array());
            self.colours.push(colour);
            for k in 0..n {
                let (a, b) = (first + ring_at * n + k, first + ring_at * n + (k + 1) % n);
                if flip {
                    self.indices.extend_from_slice(&[tip, a, b]);
                } else {
                    self.indices.extend_from_slice(&[tip, b, a]);
                }
            }
        }
    }
}

/// Where the legs and the neck are in one of the shape's poses: each
/// foot's place (forward of the hip, and how high off the floor), how far the
/// body is dropped, and how the neck is held.
struct Stance {
    /// The left foot's and the right's: `(x, y)` in metres.
    feet: [(f32, f32); 2],
    /// How far the body sits lower than standing: a bolt crouches.
    drop: f32,
    neck: Neck,
}

/// How the neck is carried.
#[derive(Clone, Copy)]
enum Neck {
    /// A post, leaning forward a little.
    Up,
    /// Thrown straight out in front, level with the back: a bird that is
    /// going, not looking.
    Out,
    /// Hooked down, the bill in the water.
    Down,
}

/// What each pose of [`view::waders::Far`] puts the legs and neck to. A step
/// has one foot reaching and one trailing, a pass has one picked up under the
/// body, a bolt has both thrown wide and the body low.
fn stance(pose: Far) -> Stance {
    let stood = (0.05, 0.0);
    match pose {
        Far::Stand => Stance {
            feet: [stood, stood],
            drop: 0.0,
            neck: Neck::Up,
        },
        Far::Drink => Stance {
            feet: [stood, stood],
            drop: 0.0,
            neck: Neck::Down,
        },
        Far::StepL => Stance {
            feet: [(0.55, 0.0), (-0.45, 0.14)],
            drop: 0.0,
            neck: Neck::Up,
        },
        Far::StepR => Stance {
            feet: [(-0.45, 0.14), (0.55, 0.0)],
            drop: 0.0,
            neck: Neck::Up,
        },
        Far::PassL => Stance {
            feet: [(0.2, 0.5), stood],
            drop: 0.0,
            neck: Neck::Up,
        },
        Far::PassR => Stance {
            feet: [stood, (0.2, 0.5)],
            drop: 0.0,
            neck: Neck::Up,
        },
        Far::RunL => Stance {
            feet: [(1.0, 0.55), (-0.9, 0.45)],
            drop: 0.25,
            neck: Neck::Out,
        },
        Far::RunR => Stance {
            feet: [(-0.9, 0.45), (1.0, 0.55)],
            drop: 0.25,
            neck: Neck::Out,
        },
        // Never read: a killed bird is its own shape (`lying`).
        Far::Down => Stance {
            feet: [stood, stood],
            drop: 0.0,
            neck: Neck::Down,
        },
    }
}

/// The far shape of a Lakestilt in one pose, feet on the floor at the
/// origin, bill toward `+x` (a critter's yaw zero), its crown [`CROWN`] up
/// when it stands.
fn shape(pose: Far) -> Mesh {
    use look::waders::part;
    let rgb =
        |p: usize| look::waders::shaded(look::waders::part_rgb(p, false), look::waders::FAR_SHADE);
    let mut b = Build::default();
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    if pose == Far::Down {
        return lying();
    }
    let st = stance(pose);
    let d = st.drop;
    // Legs: two dark posts from the hip to where the foot is, thicker than
    // a leg is for the same reason the neck is, bent back at the knee when
    // the foot is reaching or lifted.
    for (z, (fx, fy)) in [-0.2, 0.2].into_iter().zip(st.feet) {
        let hip = v(0.0, 1.7 - d, z);
        let foot = v(fx, fy, z);
        let mid = hip.lerp(foot, 0.5) + v(-0.12 - 0.2 * fy, 0.0, 0.0);
        b.tube(
            &[
                Ring {
                    at: foot,
                    radius: 0.16,
                },
                Ring {
                    at: mid,
                    radius: 0.19,
                },
                Ring {
                    at: hip,
                    radius: 0.16,
                },
            ],
            5,
            rgb(part::SHANK_L),
        );
    }
    // The body: an egg along the bird, deep at the breast.
    b.tube(
        &[
            Ring {
                at: v(-1.05, 1.95 - d, 0.0),
                radius: 0.02,
            },
            Ring {
                at: v(-0.75, 1.9 - d, 0.0),
                radius: 0.36,
            },
            Ring {
                at: v(-0.1, 1.85 - d, 0.0),
                radius: 0.55,
            },
            Ring {
                at: v(0.55, 1.9 - d, 0.0),
                radius: 0.50,
            },
            Ring {
                at: v(0.95, 2.0 - d, 0.0),
                radius: 0.25,
            },
        ],
        7,
        rgb(part::BODY),
    );
    // The neck, drawn thicker than a neck is; and the head and the bill, the
    // one warm note, pointed along the line the animal looks. Each is a
    // list of ring centres `[x, y]` (in the bird's own plane) and a radius.
    type Rings<'a> = (
        &'a [(f32, f32, f32)],
        [(f32, f32, f32); 2],
        [(f32, f32, f32); 2],
    );
    let (neck, head, bill): Rings = match st.neck {
        Neck::Up => (
            &[(0.7, 2.0, 0.34), (0.95, 2.8, 0.27), (1.05, 3.45, 0.23)],
            [(0.98, 3.42, 0.24), (1.15, 3.44, 0.21)],
            [(1.1, 3.43, 0.15), (1.75, 3.36, 0.03)],
        ),
        Neck::Out => (
            &[
                (0.7, 2.0 - d, 0.34),
                (1.4, 2.15 - d, 0.27),
                (2.0, 2.25 - d, 0.23),
            ],
            [(1.95, 2.25 - d, 0.24), (2.15, 2.25 - d, 0.21)],
            [(2.1, 2.25 - d, 0.15), (2.85, 2.15 - d, 0.03)],
        ),
        Neck::Down => (
            &[(0.7, 2.0, 0.34), (1.1, 1.45, 0.27), (1.3, 0.75, 0.23)],
            [(1.25, 0.8, 0.24), (1.35, 0.55, 0.21)],
            [(1.32, 0.6, 0.15), (1.5, 0.1, 0.03)],
        ),
    };
    let ring = |&(x, y, r): &(f32, f32, f32)| Ring {
        at: v(x, y, 0.0),
        radius: r,
    };
    let rings: Vec<Ring> = neck.iter().map(ring).collect();
    b.tube(&rings, 6, rgb(part::NECK1));
    let rings: Vec<Ring> = head.iter().map(ring).collect();
    b.tube(&rings, 6, rgb(part::HEAD));
    let rings: Vec<Ring> = bill.iter().map(ring).collect();
    b.tube(&rings, 5, rgb(part::BILL));
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, b.positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, b.normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, b.colours);
    mesh.insert_indices(Indices::U32(b.indices));
    mesh
}

/// **A killed bird**, seen from a long way: on its side on the floor, the
/// body a pale egg lying along it, the neck let go in front and curled, the
/// legs stuck out stiff behind. Low and pale, so that it reads as something
/// that was one of the herd and no longer is, and a long way from an animal
/// standing.
fn lying() -> Mesh {
    use look::waders::part;
    let rgb =
        |p: usize| look::waders::shaded(look::waders::part_rgb(p, false), look::waders::FAR_SHADE);
    let mut b = Build::default();
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let ring = |at: Vec3, radius: f32| Ring { at, radius };
    b.tube(
        &[
            ring(v(-1.0, 0.35, 0.0), 0.05),
            ring(v(-0.6, 0.42, 0.0), 0.38),
            ring(v(0.0, 0.48, 0.0), 0.52),
            ring(v(0.7, 0.45, 0.0), 0.44),
            ring(v(1.0, 0.38, 0.0), 0.2),
        ],
        7,
        rgb(part::BODY),
    );
    // The neck let go, curled along the floor, and the head and bill.
    b.tube(
        &[
            ring(v(0.8, 0.4, 0.0), 0.3),
            ring(v(1.5, 0.28, 0.35), 0.24),
            ring(v(2.2, 0.2, 0.6), 0.2),
        ],
        6,
        rgb(part::NECK1),
    );
    b.tube(
        &[
            ring(v(2.2, 0.2, 0.6), 0.22),
            ring(v(2.45, 0.18, 0.68), 0.18),
        ],
        6,
        rgb(part::HEAD),
    );
    b.tube(
        &[
            ring(v(2.45, 0.18, 0.68), 0.13),
            ring(v(3.0, 0.12, 0.8), 0.03),
        ],
        5,
        rgb(part::BILL),
    );
    // Two legs stuck out stiff behind it.
    for z in [-0.15f32, 0.25] {
        b.tube(
            &[
                ring(v(-0.8, 0.4, z), 0.17),
                ring(v(-1.5, 0.6, z - 0.1), 0.15),
                ring(v(-2.3, 0.75, z - 0.2), 0.13),
            ],
            5,
            rgb(part::SHANK_L),
        );
    }
    b.into_mesh()
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if crate::grown::off() {
        return;
    }
    // Every pose is the same layout on the same material, so the pipeline
    // `crate::warm` asks for with the first is the pipeline of all eight; a
    // body changing its mesh asks for nothing new.
    let poses = Far::ALL.map(|pose| meshes.add(shape(pose)));
    let mesh = poses[0].clone();
    // The same plumage light the near bodies keep (`crate::waders`): the
    // fall is behind the herd, and the side seen is in shade.
    let material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.9,
        reflectance: 0.1,
        emissive: {
            let [r, g, b] = look::waders::EMISSIVE;
            LinearRgba::rgb(r, g, b)
        },
        ..default()
    });
    let all = (0..POOL + WORLD)
        .map(|_| {
            commands
                .spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    Transform::default(),
                    Visibility::Hidden,
                    NotShadowCaster,
                    // The bounds Bevy works out once are the standing pose's,
                    // and the bolt reaches past them: a tiny shape, never
                    // worth culling early at the screen's edge.
                    bevy::render::view::NoFrustumCulling,
                ))
                .id()
        })
        .collect();
    commands.insert_resource(FarWaders { all, poses });
}

/// Stand every sighted Lakestilt of the Meadow where its record has it.
pub fn place(
    sim: Res<crate::Sim>,
    sighted: Res<crate::sighted::Sighted>,
    far: Option<Res<FarWaders>>,
    waders: Option<Res<crate::waders::Waders>>,
    camera: Query<&GlobalTransform, With<crate::MainCamera>>,
    mut bodies: Query<(&mut Transform, &mut Visibility, &mut Mesh3d)>,
    storey: Res<crate::storey::Storey>,
) {
    let Some(far) = far else { return };
    let eye = camera
        .single()
        .map(|c| c.translation())
        .unwrap_or(Vec3::ZERO);
    let on = draws(sim.cur.arena) && !storey.bowl();
    let alpha = sim.clock.alpha();
    let lakestilts = SpeciesId::LAKESTILTS.get();
    // The world's herd, past the skinned bodies' reach, slot by slot.
    let mut handed = [None; WORLD];
    if let Some(w) = waders.as_deref().filter(|_| on) {
        for f in w.far() {
            handed[f.slot] = Some(f);
        }
    }
    for (k, entity) in far.all.iter().enumerate() {
        let Ok((mut t, mut v, mut mesh)) = bodies.get_mut(*entity) else {
            continue;
        };
        // Where this entity's animal is, how it faces, how it is built.
        let placed = if k < POOL {
            let (pack, slot) = (
                k / sim::critter::MAX_CRITTERS,
                k % sim::critter::MAX_CRITTERS,
            );
            let critter = match &sighted.packs[pack] {
                Some(p) if on && p.species == SpeciesId::LAKESTILTS => Some(&p[slot]),
                _ => None,
            };
            // Present, and not dead and done with (the box creatures' own
            // test, `critters.rs`): a corpse that has finished its fall is
            // gone.
            critter
                .filter(|c| c.present() && !(c.state == is::DEAD && c.timer == 0))
                .map(|c| {
                    let at = Vec3::new(
                        c.pos.x.to_f32_for_render(),
                        c.pos.y.to_f32_for_render(),
                        c.pos.z.to_f32_for_render(),
                    );
                    // A record knows where it is going, not what it feels.
                    let cue = view::waders::cue(c, lakestilts, Mood::Calm, alpha, slot);
                    let size = view::waders::scale(c, lakestilts, slot);
                    (
                        at,
                        c.yaw as f32 / 65536.0 * std::f32::consts::TAU,
                        c.kind == YOUNG,
                        view::waders::far(&cue),
                        size,
                    )
                })
        } else {
            handed[k - POOL].map(|f| (f.at, f.yaw, f.young, f.pose, f.scale))
        };
        let Some((at, yaw, young, pose, size)) = placed else {
            if *v != Visibility::Hidden {
                *v = Visibility::Hidden;
            }
            continue;
        };
        if at.distance(eye) > FAR_LIMIT {
            if *v != Visibility::Hidden {
                *v = Visibility::Hidden;
            }
            continue;
        }
        // The skinned body's own height: a young one is half an adult's,
        // no two adults are the same, and the sentinel stands taller by its
        // knob (`view::waders::scale`), so a body does not change height at
        // the hand-over.
        let kind = if young {
            look::waders::YOUNG_HEIGHT
        } else {
            look::waders::ADULT_HEIGHT
        };
        let s = kind * size / CROWN;
        // Wider than true the further off it is, so a post is not all ink
        // (`look::waders::far_width`); the height stays the animal's own.
        let w = s * look::waders::far_width(at.distance(eye));
        *t = Transform {
            translation: at,
            rotation: Quat::from_rotation_y(-yaw),
            scale: Vec3::new(w, s, w),
        };
        let want = &far.poses[pose as usize];
        if mesh.0 != *want {
            mesh.0 = want.clone();
        }
        if *v != Visibility::Inherited {
            *v = Visibility::Inherited;
        }
    }
}
