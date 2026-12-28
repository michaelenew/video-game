//! **The outdoors by one lamp**, for a machine that draws only one distant
//! light (`platform::draws_two_suns`: a WebGL page).
//!
//! The game has two: the sun, and the sky's dim fill. Bevy sorts the ones
//! that cast no shadow first, so the one a page kept was the fill, and
//! outdoors it was all shade -- the town 0.16 bright against the desktop's
//! 0.44, until 2026-12-26 (`docs/design/web.md`).
//!
//! So one of the two is left out here, by its visibility alone:
//!
//! - **the sun shines at all**: the sun is kept, and what the fill gave the
//!   floor is lent to the ambient;
//! - **it does not** (under a roof, `crate::cave`): the fill is kept, and the
//!   ambient is as it was.
//!
//! It asks the lights and never the place, so whoever sets them -- a roof, a
//! climb out into the day -- need not know of this. Where the sun comes up
//! from nothing the change falls where it is weakest, and is not seen.
//! Nothing here runs on a machine that draws both.

use bevy::pbr::CascadeShadowConfigBuilder;
use bevy::prelude::*;

use crate::arenas::{Skylight, Sun};

/// **How far the one lamp's shadows go**, metres. A page has one shadow map
/// for all of it where the desktop has four: over Bevy's own 150 m a fighter's
/// shadow was a few of its dots, smeared until nobody could see it was there
/// (2026-12-26). The paint fades what is left toward the end (`paint.wgsl`).
const SHADOW_REACH: f32 = 70.0;

/// Give a new sun its one map, unless `--profile` was asked for another.
fn reach(mut commands: Commands, suns: Query<Entity, Added<Sun>>) {
    if ["--cascades", "--shadow-reach"]
        .iter()
        .any(|f| crate::platform::value(f).is_some())
    {
        return;
    }
    for sun in &suns {
        commands.entity(sun).insert(
            CascadeShadowConfigBuilder {
                num_cascades: 1,
                maximum_distance: SHADOW_REACH,
                ..default()
            }
            .build(),
        );
    }
}

/// What a floor gives back of a distant light standing `up` of its way
/// overhead: by its slant, and over pi as every face does, which the ambient
/// is not. So lent, a shadow on the floor is as deep as with both lights;
/// that is where a shadow is read.
fn on_a_floor(illuminance: f32, up: f32) -> f32 {
    illuminance * up.max(0.0) / std::f32::consts::PI
}

pub struct OneLightPlugin;

impl Plugin for OneLightPlugin {
    fn build(&self, app: &mut App) {
        if !crate::platform::draws_two_suns() {
            // After every `Update` that sets a light, before what is seen is
            // worked out.
            app.add_systems(Update, reach);
            app.add_systems(
                PostUpdate,
                keep_one.before(bevy::render::view::VisibilitySystems::VisibilityPropagate),
            );
        }
    }
}

/// Is the sun the one kept, and what the ambient is lent.
fn choose(sun: f32, fill: f32, up: f32) -> (bool, f32) {
    if sun > 0.0 {
        (true, on_a_floor(fill, up))
    } else {
        (false, 0.0)
    }
}

/// The alpha to give the ambient's colour, so that the shader reads the
/// place's own share of it: Bevy hands the colour over times the brightness,
/// alpha and all. The paint lifts rock in the shade by that share and not by
/// what the fill lent (`paint.wgsl`): lifted whole, every boulder in the
/// shade was as bright as in the sun. One where nothing is lent, as it was.
fn own_share(own: f32, lent: f32) -> f32 {
    let want = own + lent;
    if lent > 0.0 { own / (want * want) } else { 1.0 }
}

/// The ambient as its owner last set it, and as it was left here: its owner
/// writes it only when it changes.
#[derive(Default)]
struct Kept {
    own: f32,
    left: Option<f32>,
}

type Fills<'w, 's> = Query<
    'w,
    's,
    (
        &'static DirectionalLight,
        &'static Transform,
        &'static mut Visibility,
    ),
    (With<Skylight>, Without<Sun>),
>;

type Suns<'w, 's> = Query<
    'w,
    's,
    (&'static DirectionalLight, &'static mut Visibility),
    (With<Sun>, Without<Skylight>),
>;

fn keep_one(
    mut kept: Local<Kept>,
    mut suns: Suns,
    mut fills: Fills,
    mut ambient: ResMut<AmbientLight>,
) {
    let (Ok((sun, mut sun_seen)), Ok((fill, at, mut fill_seen))) =
        (suns.single_mut(), fills.single_mut())
    else {
        return;
    };
    let (by_sun, lent) = choose(sun.illuminance, fill.illuminance, at.back().y);
    let seen = |yes: bool| match yes {
        true => Visibility::Inherited,
        false => Visibility::Hidden,
    };
    sun_seen.set_if_neq(seen(by_sun));
    fill_seen.set_if_neq(seen(!by_sun));
    if kept.left != Some(ambient.brightness) {
        kept.own = ambient.brightness;
    }
    let want = kept.own + lent;
    if ambient.brightness != want {
        ambient.brightness = want;
    }
    let alpha = own_share(kept.own, lent);
    if ambient.color.alpha() != alpha {
        ambient.color.set_alpha(alpha);
    }
    kept.left = Some(want);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cave::{OPEN_AMBIENT, OPEN_FILL, OPEN_FILL_AT, OPEN_SUN};

    fn from(at: Vec3) -> Transform {
        Transform::from_translation(at).looking_at(Vec3::ZERO, Vec3::Y)
    }

    fn world(sun: f32, fill: f32, ambient: f32) -> App {
        let mut app = App::new();
        app.insert_resource(AmbientLight {
            brightness: ambient,
            ..default()
        });
        let lamp = |illuminance| DirectionalLight {
            illuminance,
            ..default()
        };
        app.world_mut()
            .spawn((lamp(sun), Visibility::default(), Sun));
        app.world_mut().spawn((
            lamp(fill),
            from(OPEN_FILL_AT),
            Visibility::default(),
            Skylight,
        ));
        app.add_systems(Update, keep_one);
        app
    }

    /// (the sun is seen, the fill is seen, the ambient).
    fn read(app: &mut App) -> (bool, bool, f32) {
        app.update();
        let w = app.world_mut();
        let sun = *w
            .query_filtered::<&Visibility, With<Sun>>()
            .single(w)
            .unwrap();
        let fill = *w
            .query_filtered::<&Visibility, With<Skylight>>()
            .single(w)
            .unwrap();
        (
            sun != Visibility::Hidden,
            fill != Visibility::Hidden,
            w.resource::<AmbientLight>().brightness,
        )
    }

    fn is(got: (bool, bool, f32), want: (bool, bool, f32)) {
        assert_eq!((got.0, got.1), (want.0, want.1));
        assert!((got.2 - want.2).abs() < 0.01, "{got:?}, not {want:?}");
    }

    #[test]
    fn one_light_is_drawn_and_it_is_the_sun_wherever_it_shines() {
        let mut app = world(OPEN_SUN, OPEN_FILL, OPEN_AMBIENT);
        let day = OPEN_AMBIENT + on_a_floor(OPEN_FILL, OPEN_FILL_AT.normalize().y);
        is(read(&mut app), (true, false, day));
        // It lends once, however many frames go by.
        is(read(&mut app), (true, false, day));
        // Under a roof the sun goes out and the cave sets the ambient.
        let w = app.world_mut();
        w.query_filtered::<&mut DirectionalLight, With<Sun>>()
            .single_mut(w)
            .unwrap()
            .illuminance = 0.0;
        w.resource_mut::<AmbientLight>().brightness = 40.0;
        is(read(&mut app), (false, true, 40.0));
        is(read(&mut app), (false, true, 40.0));
        // And out again.
        let w = app.world_mut();
        w.query_filtered::<&mut DirectionalLight, With<Sun>>()
            .single_mut(w)
            .unwrap()
            .illuminance = OPEN_SUN;
        w.resource_mut::<AmbientLight>().brightness = OPEN_AMBIENT;
        is(read(&mut app), (true, false, day));
    }

    /// The shader gets the colour times the brightness, and reads the place's
    /// own share off its alpha.
    #[test]
    fn the_ambient_says_how_much_of_it_is_its_own() {
        let mut app = world(OPEN_SUN, OPEN_FILL, OPEN_AMBIENT);
        let now = read(&mut app).2;
        let a = app.world().resource::<AmbientLight>().color.alpha() * now;
        assert!((a - OPEN_AMBIENT / now).abs() < 1e-4, "{a}");
        assert!(a < 1.0);
        // With nothing lent it is the brightness, which no shader takes for a share.
        let mut app = world(0.0, OPEN_FILL, OPEN_AMBIENT);
        let now = read(&mut app).2;
        assert_eq!(app.world().resource::<AmbientLight>().color.alpha(), 1.0);
        assert!(now > 1.0);
    }

    /// A climb out of a roof into the day, the lights mixed by how open the
    /// sky is: a floor in the shade is as light with one lamp as with two at
    /// every step of it, so the change of lamp is not seen; and in the sun a
    /// step is no greater than the day's own coming up.
    #[test]
    fn the_change_of_lamp_on_a_climb_is_not_seen() {
        let mix = |cave: f32, open: f32, k: f32| cave + (open - cave) * k;
        for k in 0..=48 {
            let k = k as f32 / 48.0;
            let sun = mix(0.0, OPEN_SUN, k);
            let fill = mix(look::cave::FILL_ILLUMINANCE, OPEN_FILL, k);
            let ambient = mix(look::cave::AMBIENT_BRIGHTNESS, OPEN_AMBIENT, k);
            let at = Vec3::from(look::cave::FILL_FROM).lerp(OPEN_FILL_AT, k);
            let mut app = world(sun, fill, ambient);
            let w = app.world_mut();
            *w.query_filtered::<&mut Transform, With<Skylight>>()
                .single_mut(w)
                .unwrap() = from(at);
            let (by_sun, by_fill, now) = read(&mut app);
            assert!(by_sun != by_fill, "one lamp, at {k}");
            let filled = on_a_floor(fill, at.normalize().y);
            let one = now + if by_fill { filled } else { 0.0 };
            let two = ambient + filled;
            assert!((one / two - 1.0).abs() < 0.02, "{one} for {two}, at {k}");
        }
    }
}
