//! One picture, and what must be in it.

use sim::species::SpeciesId;
use sim::{Class, World};

fn is_sky(px: [u8; 3], sky: &look::Sky) -> bool {
    // Close to the horizon colour or the zenith's: what the picture's sky is
    // made of, before fog.
    let near = |c: [f32; 3]| {
        let b = look::sheet::byte(c);
        (0..3).all(|i| (b[i] as i32 - px[i] as i32).abs() < 40)
    };
    near(sky.horizon) || near(sky.zenith)
}

#[test]
fn a_hunt_has_land_sky_and_a_creature_in_front() {
    let world = World::hunt_of([Class::Champion], SpeciesId::RIDGEBACK);
    let opts = eye::Options::new(320, 180);
    let img = eye::draw_with(&world, 0, &opts);
    assert_eq!((img.w, img.h, img.px.len()), (320, 180, 320 * 180));

    // Not empty: more than a handful of distinct colours.
    let mut seen: Vec<[u8; 3]> = img.px.clone();
    seen.sort_unstable();
    seen.dedup();
    assert!(seen.len() > 12, "only {} colours", seen.len());

    // The creature is labelled, on the picture, and in front of the camera.
    let label = img
        .labels
        .iter()
        .find(|l| l.text.to_lowercase().contains("ridgeback"))
        .expect("the creature is labelled");
    assert!(label.metres > 1.0 && label.metres < 60.0);

    // The crosshair is in the middle.
    assert_eq!(img.at(160, 90 - 3), [255, 255, 255]);
}

#[test]
fn the_creature_covers_pixels_when_it_is_the_only_thing_changed() {
    // The same picture with and without the creature: the difference is the
    // creature's pixels, and there must be some.
    let with = World::hunt_of([Class::Champion], SpeciesId::RIDGEBACK);
    let mut without = with.clone();
    without.monsters = [None; sim::monster::MAX_MONSTERS];
    let mut opts = eye::Options::new(320, 180);
    opts.overlay = false;
    // Look straight at where it stands, the same way for both.
    let at = with.monsters[0].as_ref().unwrap().pos;
    let from = with.players[0].pos;
    opts.look = Some(eye::Look::toward(
        [
            from.x.to_f32_for_render(),
            from.y.to_f32_for_render(),
            from.z.to_f32_for_render(),
        ],
        [
            at.x.to_f32_for_render(),
            at.y.to_f32_for_render() + 2.0,
            at.z.to_f32_for_render(),
        ],
    ));
    let a = eye::draw_with(&with, 0, &opts);
    let b = eye::draw_with(&without, 0, &opts);
    let differ = a.px.iter().zip(&b.px).filter(|(x, y)| x != y).count();
    assert!(differ > 200, "the creature covers only {differ} pixels");
}

#[test]
fn the_valley_has_land_and_sky() {
    let arena = sim::arena::named("pinewood").expect("a reach");
    let world = World::arrive(
        [Class::Champion],
        sim::valley::Journey::default(),
        arena.id,
        None,
        1,
    );
    let img = eye::draw_with(&world, 0, &{
        let mut o = eye::Options::new(320, 180);
        o.look = Some(eye::Look::degrees(0.0, 0.0));
        o
    });
    let sky = look::skies::of(world.arena).resolved();
    let sky_px = img.px.iter().filter(|p| is_sky(**p, &sky)).count();
    // Level, the horizon is mid-picture: sky above, land below, both plenty.
    assert!(sky_px > 1000, "{sky_px} sky pixels");
    assert!(img.px.len() - sky_px > 1000, "no land");
    // And the top row is sky-ish while the bottom row is not.
    let top_sky = (0..320).filter(|x| is_sky(img.at(*x, 0), &sky)).count();
    let bottom_sky = (0..320).filter(|x| is_sky(img.at(*x, 179), &sky)).count();
    assert!(top_sky > bottom_sky, "{top_sky} vs {bottom_sky}");
}

#[test]
fn it_is_deterministic_and_a_png() {
    let world = World::hunt_of([Class::Champion], SpeciesId::RIDGEBACK);
    let a = eye::draw(&world, 0, 160, 90);
    let b = eye::draw(&world, 0, 160, 90);
    assert_eq!(a.px, b.px);
    assert_eq!(
        &a.to_png()[..8],
        &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]
    );
}
