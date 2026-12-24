//! **No mesh of nothing** (2026-12-24): a mesh with no vertices, or with an
//! index and nothing in it, is a buffer of no bytes. The desktop puts up with
//! one; a browser's WebGL does not, and the game stops at the first one it
//! draws: 32 empty blocks of crystals kept the page from loading for an hour and
//! a half, and every test passed.
//!
//! So every mesh is looked at as it is made. An empty one is **said**, with
//! what holds it, on the desktop's error output and the page's console (where
//! `scripts/web-smoke.sh` fails on it), and **mended**: given one triangle of
//! no size, so that a player's page goes on. A mesh nothing should have made is
//! still a fault, and the test below, which starts the game with no window and
//! streams it in at the places a player starts, fails on it. (With that night's
//! mend taken out, it named each of the blocks and where it stood.)

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};

/// The empty meshes found: what each was held by.
#[derive(Resource, Default)]
pub struct Empties {
    found: Vec<AssetId<Mesh>>,
    pub said: Vec<String>,
}

pub struct EmptiesPlugin;

impl Plugin for EmptiesPlugin {
    fn build(&self, app: &mut App) {
        // After `AssetEvents`, which is when this frame's are told, and before
        // the render world takes the drawn-only ones away at the frame's end.
        app.init_resource::<Empties>().add_systems(
            PostUpdate,
            (look, say.run_if(|e: Res<Empties>| !e.found.is_empty()))
                .chain()
                .after(bevy::asset::AssetEvents),
        );
    }
}

/// Is there nothing in it to draw?
pub fn is_empty(m: &Mesh) -> bool {
    m.count_vertices() == 0 || m.indices().is_some_and(|i| i.len() == 0)
}

fn look(
    mut events: EventReader<AssetEvent<Mesh>>,
    meshes: Res<Assets<Mesh>>,
    mut empties: ResMut<Empties>,
) {
    for event in events.read() {
        if let AssetEvent::Added { id } | AssetEvent::Modified { id } = *event
            && meshes.get(id).is_some_and(is_empty)
        {
            empties.found.push(id);
        }
    }
}

/// Name what holds each, and give it something to hold.
fn say(world: &mut World) {
    let found = std::mem::take(&mut world.resource_mut::<Empties>().found);
    for id in found {
        let holders: Vec<Entity> = world
            .query::<(Entity, &Mesh3d)>()
            .iter(world)
            .filter(|(_, m)| m.0.id() == id)
            .map(|(e, _)| e)
            .collect();
        let what: Vec<String> = holders
            .iter()
            .take(3)
            .map(|&e| {
                let of = |e: Entity| -> String {
                    let names: Vec<String> = world
                        .inspect_entity(e)
                        .map(|c| c.map(|c| c.name().to_string()).collect())
                        .unwrap_or_default();
                    // The game's own components say what it is; the engine's
                    // are on everything.
                    names
                        .into_iter()
                        .filter(|n| n.starts_with("game::") || n.contains("MeshMaterial3d"))
                        .collect::<Vec<_>>()
                        .join(" ")
                };
                let at = world
                    .get::<Transform>(e)
                    .map_or(Vec3::ZERO, |t| t.translation);
                let parent = world.get::<ChildOf>(e).map(|c| of(c.parent()));
                format!(
                    "[{}] at {at}, under [{}]",
                    of(e),
                    parent.unwrap_or_default()
                )
            })
            .collect();
        let line = format!(
            "empty mesh: {} hold it: {}",
            holders.len(),
            if what.is_empty() {
                "nothing yet".into()
            } else {
                what.join("; ")
            }
        );
        crate::platform::fault(&line);
        world.resource_mut::<Empties>().said.push(line);
        if let Some(m) = world.resource_mut::<Assets<Mesh>>().get_mut(id) {
            mend(m);
        }
    }
}

/// One triangle of no size, with every attribute the mesh was made with, so
/// that whatever draws it finds what it expects.
fn mend(m: &mut Mesh) {
    use bevy::render::mesh::{VertexAttributeValues as V, VertexFormat as F};
    if m.count_vertices() == 0 {
        let have: Vec<_> = m.attributes().map(|(a, _)| *a).collect();
        for a in have {
            let values = match a.format {
                F::Float32 => V::Float32(vec![0.0; 3]),
                F::Float32x2 => V::Float32x2(vec![[0.0; 2]; 3]),
                F::Float32x3 => V::Float32x3(vec![[0.0; 3]; 3]),
                F::Float32x4 => V::Float32x4(vec![[0.0; 4]; 3]),
                F::Uint16x4 => V::Uint16x4(vec![[0; 4]; 3]),
                F::Unorm8x4 => V::Unorm8x4(vec![[0; 4]; 3]),
                // Nothing here makes another; it is left out.
                _ => {
                    m.remove_attribute(a.id);
                    continue;
                }
            };
            m.insert_attribute(a, values);
        }
        if m.attribute(Mesh::ATTRIBUTE_POSITION).is_none() {
            m.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; 3]);
        }
    }
    if m.indices().is_some() {
        let one = match m.primitive_topology() {
            PrimitiveTopology::LineList => vec![0, 0],
            _ => vec![0, 0, 0],
        };
        m.insert_indices(Indices::U32(one));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::render_asset::RenderAssetUsages;

    #[test]
    fn an_empty_mesh_is_said_and_mended() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), EmptiesPlugin))
            .init_asset::<Mesh>();
        let empty = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, Vec::<[f32; 3]>::new())
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, Vec::<[f32; 4]>::new())
        .with_inserted_indices(Indices::U32(vec![]));
        let full = Mesh::from(Cuboid::default());
        let (empty, full) = {
            let mut meshes = app.world_mut().resource_mut::<Assets<Mesh>>();
            (meshes.add(empty), meshes.add(full))
        };
        app.world_mut()
            .spawn((Mesh3d(empty.clone()), Transform::from_xyz(1.0, 2.0, 3.0)));
        app.world_mut().spawn(Mesh3d(full));
        app.update();
        app.update();
        let said = &app.world().resource::<Empties>().said;
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(
            said[0].contains("1 hold it") && said[0].contains("[1, 2, 3]"),
            "{said:?}"
        );
        let m = app.world().resource::<Assets<Mesh>>().get(&empty).unwrap();
        assert!(!is_empty(m) && m.contains_attribute(Mesh::ATTRIBUTE_COLOR));
    }

    /// **The game started with no window and no graphics card**, everything
    /// that builds the picture running, at each place a player opens on: no
    /// mesh of nothing is made.
    #[test]
    fn the_game_makes_no_empty_mesh_where_a_player_starts() {
        let mut wrong = Vec::new();
        for args in [
            &["--underfall", "--p1", "champion"][..],
            &["--p1", "elementalist"],
            &["--versus", "--p1", "reaver"],
        ] {
            crate::platform::pretend(Some(args));
            let mut app = crate::headless();
            let mut made = 0;
            for _ in 0..90 {
                app.update();
                made = made.max(app.world().resource::<Assets<Mesh>>().len());
            }
            let said = &app.world().resource::<Empties>().said;
            println!("{args:?}: {made} meshes, {} empty", said.len());
            assert!(made > 300, "{args:?}: only {made}: was anything drawn?");
            wrong.extend(said.iter().map(|s| format!("{args:?}: {s}")));
        }
        crate::platform::pretend(None);
        assert!(wrong.is_empty(), "{}: {}", wrong.len(), wrong.join("\n"));
    }
}
