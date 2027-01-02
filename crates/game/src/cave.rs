//! **The light of a roofed place, put on the lights** (`look::cave` says what
//! it is; this only puts it there). The Underfall is a pit under a roof with
//! two holes in it, so while the simulation is in it:
//!
//! - the sun is **off** -- no illuminance and, with it, no shadow map: a
//!   cascade that covers a kilometre of pit to catch a roof is the expensive
//!   way to light a place and a blurred one (`docs/world/roof/light-plan.md`).
//!   What the sun was is drawn instead: a spot light, a shaft and a pool under
//!   each hole (`crate::lightwell`);
//! - the sky's fill is the cave's: dim, cool, from above;
//! - the ambient term is the cave's, low and cool (the colour is set where the
//!   sky's own was, `arenas::dress` and `sky::weather`);
//! - the fighters' and creatures' skins are lent a fill of their own colour,
//!   so a body reads in the dark as the Brackenmaw does (`skin.wgsl`).
//!
//! **Nothing here runs for another arena except to put back, exactly, what the
//! scene was spawned with** ([`OPEN_SUN`] and the rest, which `main` spawns the
//! lights from).

use bevy::prelude::*;

use crate::arenas::{Skylight, Sun};
use crate::still::SkinMaterial;

/// **The open scene's lights**, as they are spawned: the key's illuminance,
/// the sky's fill, and the ambient term's brightness.
pub const OPEN_SUN: f32 = 11_000.0;
pub const OPEN_FILL: f32 = 2_900.0;
pub const OPEN_AMBIENT: f32 = 130.0;
/// Where the open sky's fill stands.
pub const OPEN_FILL_AT: Vec3 = Vec3::new(-8.0, 6.0, -7.0);

/// The colour of the shade: the sky's own overhead (`Palette::shade`) in the
/// open, the cave's air under a roof.
pub fn shade(roofed: bool, sky_shade: [f32; 3]) -> [f32; 3] {
    if roofed {
        look::cave::AMBIENT
    } else {
        sky_shade
    }
}

pub struct CavePlugin;

impl Plugin for CavePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (light, fill_bodies).after(crate::arenas::dress));
    }
}

/// The sky's fill light and where it stands.
type Fills<'w, 's> = Query<
    'w,
    's,
    (&'static mut DirectionalLight, &'static mut Transform),
    (With<Skylight>, Without<Sun>),
>;

/// **Turn the day's lights down for a roof, and back up when it is gone.**
/// Written only when the answer changes, so a frame in the pit costs two
/// comparisons.
fn light(
    sim: Res<crate::Sim>,
    storey: Res<crate::storey::Storey>,
    mut was: Local<Option<f32>>,
    mut suns: Query<&mut DirectionalLight, (With<Sun>, Without<Skylight>)>,
    mut fills: Fills,
    mut ambient: ResMut<AmbientLight>,
) {
    // How open the sky is: under a roof not at all, and up through a hole
    // more the higher the eye (`Storey::open`).
    let now = storey.open(sim.cur.arena);
    if *was == Some(now) || (*was).is_none() && now >= 1.0 {
        *was = Some(now);
        return;
    }
    *was = Some(now);
    let mix = |cave: f32, open: f32| cave + (open - cave) * now;
    for mut sun in &mut suns {
        sun.illuminance = mix(0.0, OPEN_SUN);
        sun.shadows_enabled = now > 0.5;
    }
    for (mut fill, mut at) in &mut fills {
        fill.illuminance = mix(look::cave::FILL_ILLUMINANCE, OPEN_FILL);
        let from = Vec3::from(look::cave::FILL_FROM).lerp(OPEN_FILL_AT, now);
        *at = Transform::from_translation(from).looking_at(Vec3::ZERO, Vec3::Y);
    }
    ambient.brightness = mix(look::cave::AMBIENT_BRIGHTNESS, OPEN_AMBIENT);
}

/// **The body's fill, in the dark** (`Detail::on.w`, added to the Brackenmaw's
/// own `on.z` in `skin.wgsl`): the fighters', the creatures' and the herd's
/// skins take [`look::cave::BODY_FILL`] under a roof and nothing elsewhere.
/// Looked at before taken mutably, as `still::tell` does: a changed material
/// is rebuilt on the GPU.
fn fill_bodies(
    sim: Res<crate::Sim>,
    storey: Res<crate::storey::Storey>,
    paints: Option<Res<crate::quarry::Paints>>,
    herd: Option<Res<crate::bredskin::Herd>>,
    coats: Option<Res<crate::wild::Coats>>,
    mut skins: ResMut<Assets<SkinMaterial>>,
) {
    let roofed = 1.0 - storey.open(sim.cur.arena);
    let want = look::cave::BODY_FILL * roofed;
    // The quarry's tail is as long as a house and pale: the fighters' fill on
    // it is a flat wash no shade or fog can reach, so it takes a share.
    let tail = look::cave::TAIL_FILL * roofed;
    // A pass's great back takes next to none (2027-01-02).
    let pass = look::cave::PASS_FILL * roofed;
    // A bred body's fill is sent negative: the shader caps what it adds
    // (`look::cave::FILL_CAP`); a fighter's is not capped.
    let bred = look::cave::capped(want);
    let of = |id: AssetId<SkinMaterial>| {
        if paints.as_ref().is_some_and(|p| p.holds_pass(id)) {
            pass
        } else if paints.as_ref().is_some_and(|p| p.holds(id)) {
            tail
        } else if herd.as_ref().is_some_and(|h| h.holds(id))
            || coats.as_ref().is_some_and(|c| c.holds(id))
        {
            bred
        } else {
            want
        }
    };
    let late: Vec<AssetId<SkinMaterial>> = skins
        .iter()
        .filter(|(id, s)| s.extension.detail.on.w != of(*id))
        .map(|(id, _)| id)
        .collect();
    for id in late {
        if let Some(s) = skins.get_mut(id) {
            s.extension.detail.on.w = of(id);
        }
    }
}
