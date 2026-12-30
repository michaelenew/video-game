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

/// **A picture can be read back into the world** (`Depth::point_at`, which the
/// play tool's bot uses to know what ground the tester was shown): a pixel
/// gives the point it shows, as far ahead along the look as the picture
/// recorded, and in that direction on the screen; a pixel where nothing was drawn gives nothing.
#[test]
fn a_pixel_reads_back_to_the_point_it_shows() {
    let world = World::hunt_of([Class::Champion], SpeciesId::RIDGEBACK);
    let mut opts = eye::Options::new(160, 90);
    opts.overlay = false;
    let img = eye::draw_with(&world, 0, &opts);
    let d = &img.depth;
    let (mut land, mut sky) = (0, 0);
    for y in (0..img.h).step_by(5) {
        for x in (0..img.w).step_by(5) {
            let Some((p, tag)) = d.point_at(img.w, img.h, x, y) else {
                sky += 1;
                continue;
            };
            if tag == eye::words::LAND {
                land += 1;
            }
            // Ahead of the eye by the recorded depth.
            let to = [p[0] - d.eye[0], p[1] - d.eye[1], p[2] - d.eye[2]];
            let ahead = to[0] * d.fwd[0] + to[1] * d.fwd[1] + to[2] * d.fwd[2];
            let want = 1.0 / d.inv[y * img.w + x];
            assert!(
                (ahead - want).abs() < 0.01 * want.max(1.0),
                "({x},{y}): {ahead} vs {want}"
            );
            // And right of the look as far as the pixel is right of the middle.
            let right = [-d.fwd[2], 0.0, d.fwd[0]];
            let norm = (right[0] * right[0] + right[2] * right[2]).sqrt().max(1e-3);
            let across = (to[0] * right[0] + to[2] * right[2]) / norm;
            let expect = (x as f32 + 0.5 - img.w as f32 * 0.5) / d.focal * want;
            assert!(
                (across - expect).abs() < 0.02 * want.max(1.0),
                "({x},{y}): across {across} vs {expect}"
            );
        }
    }
    assert!(land > 50, "{land} land pixels");
    let _ = sky;
}

/// **Every bred creature that is awake is in the picture**: each kind of the
/// Underfall stood by at its home and looked at, the picture with it and
/// without it differ by a body's worth of pixels.
#[test]
fn every_bred_creature_is_drawn() {
    use sim::breed::{homes, world as wild};
    use sim::{Fx, Input, V3};
    let start = World::arrive(
        [Class::Champion; 2],
        sim::valley::Journey::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        1,
    );
    let mut seen = 0;
    let mut unseen = Vec::new();
    for kind in wild::kinds_of(start.arena) {
        let mut w = start.clone();
        w.monsters = [None; sim::monster::MAX_MONSTERS];
        let o = w.map_origin();
        let (hx, hz) = homes::home(kind);
        let (x, z) = (Fx::from_int(hx + 9).sub(o.x), Fx::from_int(hz).sub(o.z));
        let y = w.terrain().ground_under(V3::new(x, Fx::from_int(30), z));
        w.players[0].pos = V3::new(x, y, z);
        for _ in 0..3 {
            w.advance([Input::default(); 2]);
        }
        let Some(slot) = w.bred.slot_of(kind) else {
            continue;
        };
        seen += 1;
        let mut without = w.clone();
        without.bred.on = false;
        let f = |v: V3| {
            [
                v.x.to_f32_for_render(),
                v.y.to_f32_for_render(),
                v.z.to_f32_for_render(),
            ]
        };
        let mut opts = eye::Options::new(320, 180);
        opts.overlay = false;
        let me = f(w.players[0].pos);
        let mut at = f(w.bred.live[slot].pos());
        at[1] += 0.5;
        opts.look = Some(eye::Look::toward([me[0], me[1] + 1.6, me[2]], at));
        let (a, b) = (
            eye::draw_with(&w, 0, &opts),
            eye::draw_with(&without, 0, &opts),
        );
        let changed = a.px.iter().zip(&b.px).filter(|(p, q)| p != q).count();
        if changed < 20 {
            unseen.push((kind, changed));
        }
    }
    println!("{seen} kinds awake; hardly or not on the picture: {unseen:?}");
    assert!(seen > 15, "{seen} kinds awake");
    // A few are behind a trunk or a bank, or under the water.
    assert!(unseen.len() * 5 <= seen, "not drawn: {unseen:?}");
}

/// **A shot is on the picture.** Three blind testers in a row played casters
/// and said they wished they could see their spells (2026-12-23): nothing the
/// fighters threw had ever been drawn.
#[test]
fn a_thrown_shot_is_on_the_picture_and_in_the_words() {
    use sim::Input;
    for (class, button) in [
        (Class::Elementalist, Input::LEFT),
        (Class::Elementalist, Input::RIGHT),
        (Class::BloodMage, Input::RIGHT),
        (Class::DualMage, Input::LEFT),
        (Class::Champion, Input::LEFT),
    ] {
        let mut w = World::hunt_of([class], SpeciesId::RIDGEBACK);
        let mut opts = eye::Options::new(320, 180);
        opts.overlay = false;
        let look = eye::Look::degrees(90.0, 0.0);
        opts.look = Some(look);
        let mut most = 0;
        for i in 0..40 {
            let mut input = Input {
                aim: look.aim,
                ..Default::default()
            };
            // In the air: the Elementalist's wind is thrown from there.
            if i < 8 {
                input.bits |= Input::SPACE;
            }
            if (12..16).contains(&i) {
                input.bits |= button;
            }
            w.advance([input]);
            let img = eye::draw_with(&w, 0, &opts);
            if !img.bright.is_empty() {
                assert!(
                    eye::words::describe(&img)
                        .iter()
                        .any(|l| l.contains("something bright "))
                );
                most = most.max(img.bright.len());
            }
        }
        assert!(most > 0, "{class:?} {button}: nothing seen");
    }
}

/// What the picture's words say over some frames of a fight.
fn said(w: &mut World, frames: u32, bits: u16, look: eye::Look) -> String {
    let mut out = String::new();
    let mut opts = eye::Options::new(320, 180);
    opts.overlay = false;
    opts.look = Some(look);
    for _ in 0..frames {
        let input = sim::Input {
            aim: look.aim,
            pitch: look.pitch,
            bits,
            ..Default::default()
        };
        w.advance([input]);
        for l in eye::words::describe(&eye::draw_with(w, 0, &opts)) {
            out.push_str(&l);
            out.push('\n');
        }
    }
    out
}

/// **The warnings on the floor are on the picture** (the audit of what a
/// tester was never shown, 2026-12-23): standing in front of a creature until
/// it swings, the amber footprint is there, and red when the blow lands.
#[test]
fn a_blow_coming_is_marked_on_the_floor() {
    let mut w = World::hunt_of([Class::Champion], SpeciesId::RIDGEBACK);
    w.players[0].health = 100_000;
    let to = w.monsters[0].as_ref().unwrap().pos;
    let from = w.players[0].pos;
    let f = |p: sim::V3| {
        [
            p.x.to_f32_for_render(),
            p.y.to_f32_for_render(),
            p.z.to_f32_for_render(),
        ]
    };
    let mut look = eye::Look::toward(f(from), f(to));
    look.pitch = eye::Look::degrees(0.0, -20.0).pitch;
    let words = said(&mut w, 900, sim::Input::W, look);
    assert!(words.contains("a blow coming"), "{words:.400}");
    assert!(words.contains("a blow landing"));
}

/// A raised stone stands on the picture, solid: it is at the depth it is at,
/// and not there without it.
#[test]
fn a_raised_stone_is_drawn() {
    let mut w = World::hunt_of([Class::Elementalist], SpeciesId::RIDGEBACK);
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    let look = eye::Look::degrees(90.0, -15.0);
    let mut opts = eye::Options::new(320, 180);
    opts.overlay = false;
    opts.look = Some(look);
    let at = w.players[0].pos.add(sim::V3::new(
        sim::Fx::ZERO,
        sim::Fx::ZERO,
        sim::Fx::from_int(6),
    ));
    let sim::class::Mechanic::Structures(field) = &mut w.players[0].mechanic else {
        panic!("her stones")
    };
    let mut stone = sim::class::Structure::raised(at);
    stone.age = 600;
    field[0] = Some(stone);
    let with = eye::draw_with(&w, 0, &opts);
    w.players[0].mechanic =
        World::hunt_of([Class::Champion], SpeciesId::RIDGEBACK).players[0].mechanic;
    let without = eye::draw_with(&w, 0, &opts);
    let differ = (with.depth.inv.iter().zip(&without.depth.inv))
        .filter(|(a, b)| a != b)
        .count();
    assert!(differ > 100, "the stone covers {differ} pixels");
}

/// The Reaver's shadow, sent out ahead of her.
#[test]
fn the_reavers_shadow_is_on_the_picture() {
    let mut w = World::hunt_of([Class::ShadowReaver], SpeciesId::RIDGEBACK);
    let look = eye::Look::degrees(90.0, -10.0);
    let words = said(&mut w, 2, 0, look);
    assert!(words.contains("a shadowy figure"), "{words}");
}

/// **A veiled creature is not on the picture**: the Veilstalker's part that
/// is shown at nothing covers no pixel.
#[test]
fn what_is_veiled_is_not_drawn() {
    let mut w = World::hunt_of([Class::Champion], SpeciesId::VEILSTALKER);
    let mut veiled = 0;
    for _ in 0..1200 {
        w.advance([sim::Input::default()]);
        let Some(m) = w.monsters[0] else { break };
        if (0..m.sp().part_count()).any(|p| w.shown(0, p) > sim::Fx::ZERO) {
            continue;
        }
        veiled += 1;
        if veiled % 30 != 1 {
            continue;
        }
        let opts = eye::Options::new(320, 180);
        let img = eye::draw_with(&w, 0, &opts);
        assert!(
            !img.labels.iter().any(|l| l.text.contains("eilstalker")),
            "it is named while nobody can see it"
        );
        let mut gone = w.clone();
        gone.monsters = [None; sim::monster::MAX_MONSTERS];
        let mut opts = opts;
        opts.look = Some(eye::Look::degrees(0.0, 0.0));
        let a = eye::draw_with(&w, 0, &opts);
        let b = eye::draw_with(&gone, 0, &opts);
        assert_eq!(a.depth.inv, b.depth.inv, "its body is on the picture");
    }
    assert!(veiled > 0, "it never veiled");
}

/// **What the ground is made of can be seen**: on the Underfall's plain the
/// turf and the bare rock showing through it are different colours, and the
/// rock is the greyer (a lure made of material did not exist for a tester).
#[test]
fn rock_shows_through_the_turf() {
    let mut w = World::arrive(
        [Class::Champion],
        sim::valley::Journey::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        1,
    );
    let fx = sim::Fx::from_int;
    let at = sim::V3::new(fx(-141), fx(60), fx(300));
    let y = w.terrain().ground_under(at);
    w.players[0].pos = sim::V3::new(at.x, y, at.z);
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    let mut opts = eye::Options::new(320, 180);
    opts.overlay = false;
    opts.look = Some(eye::Look::degrees(200.0, -10.0));
    let img = eye::draw_with(&w, 0, &opts);
    let (mut green, mut grey) = (0, 0);
    for (px, tag) in img.px.iter().zip(&img.depth.tag) {
        if *tag != eye::words::LAND {
            continue;
        }
        let [r, g, b] = px.map(i32::from);
        if g > r + 40 {
            green += 1;
        } else if (g - r).abs() < 25 && (g - b).abs() < 25 {
            grey += 1;
        }
    }
    assert!(green > 2000 && grey > 1000, "{green} green, {grey} grey");
}

/// **She is in her own picture, and not in its words**: at a level look the
/// player's body stands in the lower middle of the screen (it was left out
/// whenever the game would dim it by a fifth, which is every level look), and
/// the words do not tell it as a shape somebody might walk up to.
#[test]
fn the_player_sees_themselves_and_is_not_told_of_as_a_stranger() {
    let mut w = World::hunt_of([Class::Champion], SpeciesId::RIDGEBACK);
    w.monsters[0] = None;
    w.advance([sim::Input::default()]);
    let mut opts = eye::Options::new(320, 180);
    opts.overlay = false;
    for pitch in [-20.0, 0.0] {
        opts.look = Some(eye::Look::degrees(270.0, pitch));
        let img = eye::draw_with(&w, 0, &opts);
        let mine = img
            .depth
            .tag
            .iter()
            .filter(|t| **t == eye::words::SELF)
            .count();
        assert!(mine > 100, "at pitch {pitch}: {mine} pixels of her");
        for l in eye::words::describe(&img) {
            assert!(!l.contains("living-sized"), "nobody else is here: {l}");
        }
    }
}

/// **A wood is trees**: on the Underfall's plain the picture has crowns and
/// bushes in it, from the table the game draws them from, and the words call
/// them trees. (It was their trunks alone: "a forest of dead posts".)
#[test]
fn a_wood_is_drawn_with_its_crowns() {
    let w = World::arrive(
        [Class::Champion; 2],
        Default::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        1,
    );
    let mut w = w;
    let at = |x: i32, z: i32| {
        let (x, z) = (sim::Fx::from_int(x), sim::Fx::from_int(z));
        let from = sim::V3::new(x, sim::Fx::from_int(60), z);
        sim::V3::new(x, w.terrain().ground_under(from), z)
    };
    let stand = at(-46, 181);
    w.players[0].pos = stand;
    let mut opts = eye::Options::new(320, 180);
    opts.overlay = false;
    opts.look = Some(eye::Look::degrees(90.0, 0.0));
    let img = eye::draw_with(&w, 0, &opts);
    let of = |tag: u8| img.depth.tag.iter().filter(|t| **t == tag).count();
    assert!(
        of(eye::words::TREE) > 500,
        "{} of tree",
        of(eye::words::TREE)
    );
    assert!(
        of(eye::words::BUSH) > 20,
        "{} of bush",
        of(eye::words::BUSH)
    );
    let words = eye::words::describe(&img).join("\n");
    assert!(words.contains("tree"), "{words}");
}

/// **What a body carries is on it**: a curse's motes and a Reaver's marks,
/// where the game shows them, and in the words; and a clean body has neither.
#[test]
fn a_curse_and_marks_are_on_the_body_that_carries_them() {
    let mut w = World::hunt_of([Class::ShadowReaver], SpeciesId::RIDGEBACK);
    for _ in 0..30 {
        w.advance([sim::Input::default()]);
    }
    let f = |p: sim::V3| [p.x, p.y, p.z].map(|v| v.to_f32_for_render());
    let to = f(w.monsters[0].as_ref().unwrap().pos);
    let mut look = eye::Look::toward(f(w.players[0].pos), to);
    look.pitch = eye::Look::degrees(0.0, 4.0).pitch;
    let mut opts = eye::Options::new(480, 270);
    opts.overlay = false;
    opts.look = Some(look);
    let words = |w: &World| eye::words::describe(&eye::draw_with(w, 0, &opts)).join("\n");
    let clean = words(&w);
    assert!(
        !clean.contains("cursed") && !clean.contains("Reaver's mark"),
        "{clean}"
    );
    let m = w.monsters[0].as_mut().unwrap();
    m.marks = 3;
    m.curse = 3;
    assert!(sim::dual::stacks(m.curse) > 0);
    let told = words(&w);
    assert!(told.contains("it is cursed"), "{told}");
    assert!(told.contains("a Reaver's mark"), "{told}");
}

/// The hurt hunter on the wake ledge is on the picture as one wakes and turns. Told by the lit
/// lantern beside them: the wagon is as warm a red as the coat, and nothing else is so bright.
#[test]
fn the_dying_hunter_is_drawn_beside_the_one_who_wakes() {
    let mut world = World::arrive(
        [Class::Champion],
        sim::valley::Journey::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        1,
    );
    world.monsters = [None; sim::monster::MAX_MONSTERS];
    let mut opts = eye::Options::new(320, 180);
    opts.overlay = false;
    let mut flame = 0;
    for k in 0..12u16 {
        opts.look = Some(eye::Look {
            aim: k * 5461,
            pitch: -3640,
        });
        let img = eye::draw_with(&world, 0, &opts);
        let lit =
            |p: &&[u8; 3]| p[0] > 235 && p[1] > 190 && p[2] < 225 && p[0] > p[2].saturating_add(25);
        flame = flame.max(img.px.iter().filter(lit).count());
    }
    assert!(flame >= 4, "only {flame} pixels of a lit lantern");
}

/// A fighter on the Underfall's climb: feet at a map point, `lit` rests
/// lit, looking at another map point.
fn on_the_climb(feet: [i32; 3], at: [i32; 3], lit: u8) -> (World, eye::Options) {
    let mut w = World::arrive(
        [Class::Champion],
        sim::valley::Journey::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        1,
    );
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    let o = w.map_origin();
    let cm = |v: i32| sim::Fx::ratio(v, 100);
    w.players[0].pos = sim::V3::new(
        cm(feet[0]).sub(o.x),
        cm(feet[1]).sub(o.y),
        cm(feet[2]).sub(o.z),
    );
    w.players[0].lit = lit;
    let p = |v: [i32; 3]| [0, 1, 2].map(|k| v[k] as f32 / 100.0);
    let mut opts = eye::Options::new(480, 270);
    opts.overlay = false;
    opts.look = Some(eye::Look::toward(p(feet), p(at)));
    (w, opts)
}

const FIRST_STONE: [i32; 3] = [-800, 545, 55250];
const FIRST_SLAB: [i32; 3] = [-1030, 450, 56140];

/// **A slab that rises says so on the picture and in the words**, more while
/// it rises, and not when it is not looked at.
#[test]
fn a_slabs_light_is_on_the_picture_and_in_the_words() {
    let (mut w, mut opts) = on_the_climb(FIRST_STONE, FIRST_SLAB, 1);
    let said = |w: &World, o: &eye::Options| eye::words::describe(&eye::draw_with(w, 0, o));
    let waiting = said(&w, &opts);
    assert!(
        waiting
            .iter()
            .any(|l| l.starts_with("a pale blue glow along the edge of a slab")),
        "{waiting:?}"
    );
    let before = eye::draw_with(&w, 0, &opts);
    w.lifts[0] = 30;
    let rising = said(&w, &opts);
    assert!(
        rising.iter().any(|l| l.contains("light streaming down")),
        "{rising:?}"
    );
    assert!(before.px != eye::draw_with(&w, 0, &opts).px);
    let mut away = opts.look.unwrap();
    away.aim = away.aim.wrapping_add(0x8000);
    opts.look = Some(away);
    let behind = said(&w, &opts);
    assert!(
        !behind.iter().any(|l| l.contains("edge of a slab")),
        "{behind:?}"
    );
}

/// **A great crystal is dark until reached and lit after**, and the picture of
/// either is the same every time.
#[test]
fn a_crystal_changes_when_it_is_lit() {
    let (mut w, opts) = on_the_climb(FIRST_STONE, [-590, 650, 55560], 0);
    let next = eye::draw_with(&w, 0, &opts);
    assert_eq!(next.px, eye::draw_with(&w, 0, &opts).px);
    w.players[0].lit = 1;
    let lit = eye::draw_with(&w, 0, &opts);
    assert_eq!(lit.px, eye::draw_with(&w, 0, &opts).px);
    let differ = next.px.iter().zip(&lit.px).filter(|(a, b)| a != b).count();
    assert!(differ > 500, "{differ} pixels");
    let words = |i: &eye::Image| eye::words::describe(i).join("\n");
    assert!(
        words(&next).contains("thin shaft of light"),
        "{}",
        words(&next)
    );
    assert!(
        words(&lit).contains("a brightly glowing blue crystal"),
        "{}",
        words(&lit)
    );
}

/// **A ripe seed pod is on the picture**, and not while it grows back.
#[test]
fn a_seed_pod_is_drawn_while_it_is_ripe() {
    let under = [-12644, 4400, 56200];
    let (mut w, opts) = on_the_climb(under, [-12644, 4590, 54900], 0);
    let ripe = eye::draw_with(&w, 0, &opts);
    w.pods[1] = 100;
    let gone = eye::draw_with(&w, 0, &opts);
    let differ = ripe.px.iter().zip(&gone.px).filter(|(a, b)| a != b).count();
    assert!(differ > 40, "{differ} pixels");
}

/// **A wading animal near by stands on legs**: its picture has a body over
/// thinner things, not one block to the ground.
#[test]
fn a_wader_is_drawn_with_its_legs() {
    let mut w = World::arrive(
        [Class::Champion],
        sim::valley::Journey::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        1,
    );
    sim::underfall::stock_whole(&mut w);
    assert_eq!(w.critters.species, SpeciesId::LAKESTILTS);
    let (n, at) = w
        .critters
        .iter()
        .enumerate()
        .find(|(_, c)| c.present() && c.kind != sim::species::lakestilts::YOUNG)
        .map(|(n, c)| (n, c.pos))
        .expect("an adult");
    let f = |p: sim::V3| [p.x, p.y, p.z].map(|v| v.to_f32_for_render());
    w.players[0].pos = at.add(sim::V3::new(
        sim::Fx::from_int(6),
        sim::Fx::ZERO,
        sim::Fx::ZERO,
    ));
    let mut opts = eye::Options::new(480, 270);
    opts.overlay = false;
    let to = f(at);
    opts.look = Some(eye::Look::toward(
        f(w.players[0].pos),
        [to[0], to[1] + 1.5, to[2]],
    ));
    let with = eye::draw_with(&w, 0, &opts);
    let mut without = w.clone();
    without.critters[n] = sim::critter::Critter::default();
    let gone = eye::draw_with(&without, 0, &opts);
    let differ: Vec<usize> = (0..with.px.len())
        .filter(|&i| with.depth.inv[i] != gone.depth.inv[i])
        .collect();
    assert!(differ.len() > 100, "{} pixels", differ.len());
    // Its box, filled well under whole: there is air between its parts.
    let span = |it: &mut dyn Iterator<Item = usize>| {
        let v: Vec<usize> = it.collect();
        v.iter().max().unwrap() - v.iter().min().unwrap() + 1
    };
    let wide = span(&mut differ.iter().map(|i| i % 480));
    let tall = span(&mut differ.iter().map(|i| i / 480));
    assert!(
        differ.len() * 2 < wide * tall,
        "{} of {wide} by {tall}",
        differ.len()
    );
}

/// During a missed jump the departing stone grazes the bottom of the
/// screen. It must not be called a target or hide the stone on the right.
#[test]
fn the_stone_below_the_crosshair_and_the_one_to_the_right_are_distinct() {
    let (mut w, mut opts) = on_the_climb([-2137, 4683, 57075], FIRST_STONE, 2);
    w.frame = 13230;
    w.players[0].aloft = sim::Fx::ONE;
    w.players[0].clear = sim::Fx::ratio(1308, 100);
    opts.look = Some(eye::Look::degrees(191.0, -16.0));
    for (width, height) in [(320, 180), (480, 270)] {
        opts.w = width;
        opts.h = height;
        let img = eye::draw_with(&w, 0, &opts);
        let stones: Vec<_> = eye::words::describe(&img)
            .into_iter()
            .filter(|line| line.contains("on top of a stone"))
            .collect();
        assert_eq!(stones.len(), 2, "{stones:?}");
        assert!(stones[0].contains("below the crosshair"), "{stones:?}");
        assert!(stones[1].contains("right of the crosshair"), "{stones:?}");
    }
}
