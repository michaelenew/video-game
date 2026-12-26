//! **A shot through water** (`sim::water`, the owner: "water realism less
//! important than fun water fights. A bit of slowness but don't make it
//! painful" and "fire on water burns less, not 0").
//!
//! Every shot is fired twice from the same place across the Underfall's lake
//! at the same animal on its bed: once with water's rules turned off in the
//! Oven (full speed, no fade, fire at full), once as the game has them. The
//! geometry is the same to the bit, so what differs is the water. In water it
//! is slower, it arrives, and it does between the least share of its damage
//! and all of it. The table is every move of every class that water treats
//! (`water::of_move`), so a new one is fired here without anybody adding it,
//! and one that lands on nothing has to be named with its reason.

use sim::arena::ArenaId;
use sim::breed::actor::Actor;
use sim::breed::bred::TABLE;
use sim::breed::build::MoveKind;
use sim::breed::strike;
use sim::class::{ALL_CLASSES, Mechanic, Met, Shield};
use sim::effects::{Effect, EffectKind};
use sim::monster::Monster;
use sim::moves::{champion, reaver};
use sim::oven::{self, Scalar};
use sim::species::SpeciesId;
use sim::water::{self, Soak};
use sim::{Class, Fx, Input, V3, World, moves, tuning, valley};
use std::sync::{Mutex, OnceLock};

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

/// Water's rules, on or off. The knobs are global, so every test that fires
/// a shot holds [`KNOBS`] while it does.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Water {
    On,
    /// Slowed and shortened, but no softer: the same flight, so the same
    /// parts met, and the fade alone is what differs from [`Water::On`].
    Unfaded,
    Off,
}

static KNOBS: Mutex<()> = Mutex::new(());

fn water_is(rules: Water) {
    match rules {
        Water::On => oven::reset_to_baked(),
        Water::Off | Water::Unfaded => {
            oven::reset_to_baked();
            for knob in [Scalar::WaterShotLeast, Scalar::WaterFireShare] {
                oven::set_scalar(knob, Fx::ONE.raw());
            }
            if rules == Water::Off {
                oven::set_scalar(Scalar::WaterShotPace, Fx::ONE.raw());
            }
        }
    }
}

/// The Underfall, with a creature to be put in its lake. A fighter cannot be
/// hurt by another over deep water anywhere in the game (the lake's place is
/// peaceful, and the only fight between players is the dry Ring), so it is at
/// an animal that a shot over water is thrown.
fn world(class: Class) -> World {
    // Built once a class: arriving is the dear part of a shot.
    static BUILT: Mutex<Vec<(Class, World)>> = Mutex::new(Vec::new());
    let mut built = BUILT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, w)) = built.iter().find(|(c, _)| *c == class) {
        return w.clone();
    }
    let mut w = World::arrive(
        [class, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        2,
    );
    // The lake's own animals stay out of it.
    w.bred.on = false;
    built.push((class, w.clone()));
    w
}

fn lake() -> (f32, f32, f32) {
    static LANE: OnceLock<(f32, f32, f32)> = OnceLock::new();
    *LANE.get_or_init(find_the_lake)
}

/// The start of a straight lane of deep water along +x over a level bed --
/// the creature settles onto it, so it must be one height -- and how deep.
fn find_the_lake() -> (f32, f32, f32) {
    let t = world(Class::Champion).terrain();
    let depth = |x: i32, z: i32| {
        t.water_depth_at(sim::atlas::lower_land(Fx::from_int(x), Fx::from_int(z)))
            .map_or(0.0, f)
    };
    let mut best: Option<(f32, (f32, f32, f32))> = None;
    for z in (100..800).step_by(3) {
        for x in -90..60 {
            if depth(x, z) < 1.8 {
                continue;
            }
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            for d in -2..=14 {
                for side in -2..=2 {
                    let v = depth(x + d, z + side);
                    (lo, hi) = (lo.min(v), hi.max(v));
                }
            }
            if lo >= 1.8 && best.is_none_or(|(b, _)| hi - lo < b) {
                best = Some((hi - lo, (x as f32, z as f32, lo)));
            }
        }
    }
    let (uneven, at) = best.expect("a lane of deep water in the Underfall");
    assert!(uneven < 0.4, "no level lane: the best is {uneven} m uneven");
    at
}

/// What a shot did to the creature: the frame it first hurt, and the whole.
#[derive(Debug, Clone, Copy, Default)]
struct Did {
    first: Option<u32>,
    damage: i32,
}

/// Where the creature stands, where on it the shot is aimed, and which way it
/// faces: metres off, metres over its feet, turns. Tried in order until one is
/// a hit with water off.
#[derive(Clone, Copy, Debug)]
struct Spot {
    far: f32,
    up: f32,
    yaw: f32,
}

fn spots() -> impl Iterator<Item = Spot> {
    [0.25, 0.0, 0.5].into_iter().flat_map(|yaw| {
        [5.0, 4.0, 7.0, 3.0, 6.0, 9.0, 2.0, 11.0]
            .into_iter()
            // A negative height is one of its bones instead: a thin shot
            // passes between the parts of a body this big.
            .flat_map(move |far| {
                [1.5, 2.2, 2.9, 0.8, 3.6, -1.0, -2.0, -3.0, -4.0].map(|up| Spot { far, up, yaw })
            })
    })
}

/// A shooter floating at the lake's surface and a creature `far` off on its
/// bed, both held where they are, and `throw` done once; then what it does to
/// the creature.
fn shot(
    class: Class,
    rules: Water,
    Spot {
        far,
        up: aimed,
        yaw,
    }: Spot,
    under_it: bool,
    throw: impl FnOnce(&mut World, Input),
) -> Did {
    water_is(rules);
    let lane = lake();
    let mut w = world(class);
    let t = w.terrain();
    let surface = t
        .water_surface_at(sim::atlas::lower_land(fx(lane.0), fx(lane.1)))
        .expect("water on the lane");
    let feet = surface.sub(tuning::water_float());
    let mut beast = Monster::new(SpeciesId::RIDGEBACK);
    let at = V3::new(fx(lane.0 + far), surface, fx(lane.1));
    beast.pos = V3::new(at.x, t.ground_under(at), at.z);
    beast.yaw = fx(yaw);
    let pin = |w: &mut World, health: i32| {
        let p = &mut w.players[0];
        p.pos = V3::new(fx(lane.0), feet, fx(lane.1));
        p.vel = V3::ZERO;
        p.grounded = false;
        // The other seat stands well out of the way.
        w.players[1].pos = V3::new(fx(lane.0 - 3.0), feet, fx(lane.1 + 6.0));
        w.players[1].vel = V3::ZERO;
        let mut m = beast;
        m.health = health;
        w.monsters[0] = Some(m);
    };
    let full = beast.health;
    pin(&mut w, full);
    w.advance([Input::new(0), Input::new(0)]);
    pin(&mut w, full);
    // A strike comes down on a spot: the floor under it.
    let at = if under_it {
        beast.pos
    } else if aimed < 0.0 {
        beast.rig().bone[(-aimed) as usize].at
    } else {
        V3::new(beast.pos.x, beast.pos.y.add(fx(aimed)), beast.pos.z)
    };
    let p = w.players[0];
    let d = at.sub(p.pos);
    let yaw = sim::math::atan2_turns(d.z, d.x).raw() as u16;
    let pitch = sim::aim::look_onto(p.pos, yaw, p.aloft, p.clear, at);
    let aim = Input::looking_at(0, yaw, pitch);
    throw(&mut w, aim);
    if std::env::var("WS").is_ok() {
        println!(
            "  {rules:?} path {:?} -> {:?} beast {:?} hand {feet:?}",
            w.players[0].aim_path.from, w.players[0].aim_path.to, beast.pos
        );
    }
    let mut did = Did::default();
    let mut health = full;
    for frame in 0..150 {
        pin(&mut w, health);
        w.advance([aim, Input::new(0)]);
        let now = w.monsters[0].map_or(health, |m| m.health);
        if now < health {
            did.damage += health - now;
            did.first.get_or_insert(frame);
        }
        health = now;
    }
    water_is(Water::On);
    did
}

/// What a throw does at one spot, with no water, with water that only slows
/// it, and with water as it is.
#[derive(Debug, Clone, Copy)]
struct Three {
    dry: Did,
    unfaded: Did,
    wet: Did,
}

/// The first spot a throw lands from, with water off and slowed both. Only
/// spots a shot can reach **through water**: what the move reaches, less what
/// water takes of it, less the creature's own length past its middle. And only
/// what lands within a second and a half: a shadow coming home is not the
/// throw.
fn three(
    reach: Option<f32>,
    under_it: bool,
    throw: impl Fn(&mut World, Input),
    class: Class,
) -> Option<Three> {
    let near = |s: &Spot| reach.is_none_or(|r| s.far <= (r * 0.75 - 2.0).max(3.0));
    let early = |d: Did| d.damage > 0 && d.first.is_some_and(|f| f < 90);
    spots().filter(near).find_map(|spot| {
        let dry = shot(class, Water::Off, spot, under_it, &throw);
        if !early(dry) {
            return None;
        }
        let unfaded = shot(class, Water::Unfaded, spot, under_it, &throw);
        if !early(unfaded) {
            return None;
        }
        let wet = shot(class, Water::On, spot, under_it, &throw);
        Some(Three { dry, unfaded, wet })
    })
}

/// Moves water treats whose own press puts no hurt on a body standing there,
/// and why.
const NOBODY_TO_HURT: &[(Class, &str, &str)] = &[
    (
        Class::Elementalist,
        "Bolt",
        "goes through bodies: it acts on her stones and fire",
    ),
    (
        Class::Elementalist,
        "Cataclysm",
        "goes through bodies: its debris is fired below",
    ),
    (
        Class::Elementalist,
        "Cinder spray",
        "bursts into embers, which are fire",
    ),
    (
        Class::Elementalist,
        "Fire carpet",
        "lays fire in the air, under `fire_over_deep_water`",
    ),
    (
        Class::DualMage,
        "Yank",
        "movement, on somebody already chained",
    ),
    (
        Class::Champion,
        "Meteor",
        "lands at her own feet's length on the floor: a floater has nothing there",
    ),
];

fn between(name: &str, least: f32, did: Three) -> Result<(), String> {
    let Three { dry, unfaded, wet } = did;
    let fail = |why: &str| Err(format!("{name}: {why}: {did:?}"));
    if wet.first.is_none() {
        return fail("water stopped it");
    }
    if wet.first < dry.first {
        return fail("quicker in water");
    }
    if wet.damage > unfaded.damage {
        return fail("harder in water");
    }
    if (wet.damage as f32) < unfaded.damage as f32 * least - 3.0 {
        return fail("less than the least share");
    }
    Ok(())
}

#[test]
fn every_shot_a_fighter_throws_arrives_slower_and_softer() {
    let _knobs = KNOBS.lock().unwrap_or_else(|e| e.into_inner());
    let mut bad = Vec::new();
    let mut later = 0;
    for class in ALL_CLASSES {
        for kind in 0..moves::slots(class) as u8 {
            let soak = water::of_move(class, kind);
            if !matches!(soak, Soak::Shot | Soak::Strike) {
                continue;
            }
            let name = moves::get(class, kind).name;
            let named = NOBODY_TO_HURT
                .iter()
                .any(|(c, n, _)| *c == class && *n == name);
            if named {
                continue;
            }
            // A strike's reach is to its spot, not along water.
            let reach = (soak == Soak::Shot).then(|| f(moves::get(class, kind).reach));
            let did = three(
                reach,
                soak == Soak::Strike,
                |w, aim| w.press(0, kind, aim),
                class,
            );
            println!("{class:?} {name}: {did:?}");
            match did {
                None => bad.push(format!("{class:?} {name}: hurts nothing, and is not named")),
                Some(did) => {
                    later += i32::from(did.wet.first > did.dry.first);
                    // Fire burns at its own share, which is less than a
                    // shot's least. Cinder's embers are fire too, and a cloud
                    // that bursts short can burn a tick fewer.
                    let least = match name {
                        "Fire carpet" => f(tuning::water_fire_share()),
                        "Cinder spray" => f(tuning::water_fire_share()) * 0.75,
                        _ => f(tuning::water_shot_least()),
                    };
                    if let Err(e) = between(name, least, did) {
                        bad.push(format!("{class:?} {e}"));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    assert!(later >= 6, "only {later} arrived later: nothing is slowed");
}

/// Every creature move that could put something away from its body -- one
/// that travels, is lobbed, or tests its own hit -- is either water's to slow
/// or named here as the body itself, a sound, a wind or a thing along the
/// floor. **A new one has to be put on one side.**
const THE_BODY: &[(&str, &str)] = &[
    // Its own weight or limbs, wherever they come down.
    ("Mireback", "Belly flop"),
    ("Mireback", "Tongue"),
    ("Sandmaw", "Rise-bite"),
    ("Sandmaw", "Tail lash"),
    ("Pair", "Pounce"),
    ("Pair", "Ambush"),
    ("Pair", "Dive"),
    ("Pair", "Twin pounce"),
    ("Broodmother", "Leg stab"),
    ("Broodmother", "Flurry stab"),
    ("Broodmother", "Fang lunge"),
    ("Broodmother", "Web line"),
    ("Broodmother", "Hatch"),
    ("Veilstalker", "Tail spear"),
    ("Veilstalker", "Pounce"),
    ("Mantis", "Dive"),
    ("Galewing", "Stoop"),
    ("Galewing", "Hop"),
    ("Siegeshell", "Footfall"),
    ("Siegeshell", "Stamp"),
    ("Siegeshell", "Ankle drag"),
    ("Siegeshell", "Shed"),
    ("Brackenmaw", "Pounce"),
    // Sound, wind, and a wave of rubble along the floor.
    ("Galewing", "Screech"),
    ("Galewing", "Wing buffet"),
    ("Siegeshell", "Plough"),
    // At the wall of the siege, never at anybody.
    ("Siegeshell", "Siege beam"),
];

#[test]
fn every_creature_throw_is_named() {
    let mut bad = Vec::new();
    for sp in sim::species::all() {
        for (kind, decl) in sp.moves.iter().enumerate() {
            let a = sp.attack(kind as u8);
            if a.damage <= 0 || !(a.travel > Fx::ZERO || decl.lobbed || decl.own_hit) {
                continue;
            }
            if water::of_creature(sp.id, kind as u8) == Soak::No
                && !THE_BODY.contains(&(sp.name, decl.name))
            {
                bad.push(format!("(\"{}\", \"{}\"),", sp.name, decl.name));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "neither water's nor the body's:\n{}",
        bad.join("\n")
    );
}

/// A spray over the lake, from an animal standing on its bed at a fighter
/// floating in it: slower, shorter and softer, and still arriving.
#[test]
fn a_creatures_spray_is_slowed_like_anybodys() {
    let _knobs = KNOBS.lock().unwrap_or_else(|e| e.into_inner());
    use sim::monster::Doing;
    use sim::species::ridgeback;
    let spray = |rules: Water, far: f32| {
        water_is(rules);
        let lane = lake();
        let mut w = world(Class::Champion);
        let t = w.terrain();
        let surface = t
            .water_surface_at(sim::atlas::lower_land(fx(lane.0), fx(lane.1)))
            .expect("water");
        let feet = surface.sub(tuning::water_float());
        let mut beast = Monster::new(SpeciesId::RIDGEBACK);
        let at = V3::new(fx(lane.0), surface, fx(lane.1));
        beast.pos = V3::new(at.x, t.ground_under(at), at.z);
        beast.yaw = Fx::ZERO;
        beast.doing = Doing::Startup {
            kind: ridgeback::SPRAY,
            left: 1,
        };
        w.monsters[0] = Some(beast);
        let full = w.players[0].health;
        let mut did = Did::default();
        let mut health = full;
        for frame in 0..90 {
            let p = &mut w.players[0];
            p.pos = V3::new(fx(lane.0 + far), feet, fx(lane.1));
            p.vel = V3::ZERO;
            w.players[1].pos = V3::new(fx(lane.0 - 9.0), feet, fx(lane.1 + 9.0));
            // Held on its spot and facing: the hit is what is measured.
            let doing = w.monsters[0].map_or(beast.doing, |m| m.doing);
            let mut m = w.monsters[0].unwrap_or(beast);
            (m.pos, m.yaw, m.doing) = (beast.pos, beast.yaw, doing);
            w.monsters[0] = Some(m);
            w.advance([Input::new(0), Input::new(0)]);
            let now = w.players[0].health;
            if now < health {
                did.damage += health - now;
                did.first.get_or_insert(frame);
            }
            health = now;
        }
        water_is(Water::On);
        did
    };
    let (far, dry, unfaded) = (6..30)
        .rev()
        .find_map(|i| {
            let far = i as f32 * 0.5;
            let dry = spray(Water::Off, far);
            let unfaded = spray(Water::Unfaded, far);
            (dry.damage > 0 && unfaded.damage > 0).then_some((far, dry, unfaded))
        })
        .expect("a spot the spray reaches through water");
    let wet = spray(Water::On, far);
    println!("spray at {far}: dry {dry:?} unfaded {unfaded:?} wet {wet:?}");
    let least = f(tuning::water_shot_least());
    between("Spike spray", least, Three { dry, unfaded, wet }).unwrap();
    // And the furthest it reaches is less through water.
    let reaches = |rules| {
        (6..40)
            .map(|i| i as f32 * 0.5)
            .filter(|far| spray(rules, *far).damage > 0)
            .fold(0.0, f32::max)
    };
    let (dry, wet) = (reaches(Water::Off), reaches(Water::On));
    println!("spray reaches {dry} m with no water, {wet} m in it");
    assert!(wet < dry && wet > dry * 0.6, "{wet} of {dry}");
}

/// Fire over water deeper than the knee burns at its share: the pillar's
/// eruption and its burn, and the fountain.
#[test]
fn fire_over_deep_water_burns_less() {
    let _knobs = KNOBS.lock().unwrap_or_else(|e| e.into_inner());
    let share = f(tuning::water_fire_share());
    let kind = (0..moves::slots(Class::Elementalist) as u8)
        .find(|k| moves::get(Class::Elementalist, *k).name == "Fire pillar")
        .expect("the pillar");
    let did = three(
        None,
        true,
        |w, aim| w.press(0, kind, aim),
        Class::Elementalist,
    )
    .expect("a pillar under the creature");
    println!("fire pillar {did:?}");
    let part = did.wet.damage as f32 / did.dry.damage as f32;
    assert!(
        (part - share).abs() < 0.08,
        "burns at {part} over water, not {share}"
    );
}

/// The things with a flight of their own: in the lake they cover a share of
/// the distance they cover in air, and with water off all of it.
#[test]
fn a_shot_in_flight_is_at_three_quarters_under_water() {
    let _knobs = KNOBS.lock().unwrap_or_else(|e| e.into_inner());
    water_is(Water::On);
    let pace = f(tuning::water_shot_pace());
    let lane = lake();
    let flown = |rules: Water, what: u8| {
        water_is(rules);
        let mut w = world(Class::Bulwark);
        let surface = w
            .terrain()
            .water_surface_at(sim::atlas::lower_land(fx(lane.0), fx(lane.1)))
            .expect("water");
        let from = V3::new(fx(lane.0), surface.sub(fx(0.6)), fx(lane.1));
        let dir = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
        let path = sim::aim::Path {
            from,
            to: from.add(dir.scale(fx(10.0))),
        };
        match what {
            0 => sim::gust::throw(&mut w.gusts, 0, sim::gust::Gale::Bolt, path),
            1 => sim::gust::throw(&mut w.gusts, 0, sim::gust::Gale::Disc, path),
            2 => sim::bolt::light(&mut w.bolts, 0, from, dir),
            3 => sim::debris::blast(&mut w.debris, 0, from, dir),
            _ => {
                w.players[0].mechanic = Mechanic::Shield(Shield::Flying {
                    pos: from,
                    vel: dir.scale(tuning::shield_speed()),
                    outbound: true,
                    travelled: Fx::ZERO,
                    weight: Fx::ZERO,
                    struck: false,
                    met: Met::NONE,
                });
            }
        }
        for _ in 0..12 {
            w.players[0].pos = from.sub(V3::new(Fx::from_int(3), Fx::ZERO, Fx::from_int(6)));
            w.advance([Input::new(0), Input::new(0)]);
        }
        let at = match what {
            0 | 1 => w.gusts[0].expect("flying").pos,
            2 => w.bolts[0].expect("flying").pos,
            3 => w.debris[0].expect("flying").pos,
            _ => w.players[0].mechanic.placed().expect("flying"),
        };
        water_is(Water::On);
        f(at.x.sub(from.x))
    };
    for (what, name) in ["air bolt", "gale", "fire bolt", "debris", "shield"]
        .iter()
        .enumerate()
    {
        let (dry, wet) = (flown(Water::Off, what as u8), flown(Water::On, what as u8));
        println!("{name}: {dry:.2} m dry, {wet:.2} m wet");
        assert!((wet / dry - pace).abs() < 0.03, "{name}: {wet} of {dry}");
    }
    // The ones worked out from their age: a javelin, a crescent, a blade.
    water_is(Water::On);
    let w = world(Class::ShadowReaver);
    let t = w.terrain();
    let dry = arrive_dry().terrain();
    let surface = t
        .water_surface_at(sim::atlas::lower_land(fx(lane.0), fx(lane.1)))
        .expect("water");
    let from = V3::new(fx(lane.0), surface.sub(fx(0.6)), fx(lane.1));
    let dir = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    for (kind, class, slot) in [
        (
            EffectKind::Javelin,
            Class::Champion,
            champion::HEAVEN_PIERCER,
        ),
        (EffectKind::Crescent, Class::Champion, champion::CRESCENT),
        (EffectKind::ShadowFan, Class::ShadowReaver, reaver::SHURIKEN),
    ] {
        let mut e = Effect::cast(kind, 0, class, slot, from, dir, Fx::from_int(25));
        // Ten frames into a flight as long as its reach takes.
        let life = Fx::from_int(25).div(tuning::thrown_speed().mul(sim::DT));
        (e.age, e.life) = (10, life.to_int() as u16);
        let along = |ground: &sim::arena::Terrain| match kind {
            EffectKind::ShadowFan => e.fan_blade_at(0, ground).x,
            _ => e.head(ground).x,
        };
        let (a, b) = (f(along(&dry).sub(from.x)), f(along(&t).sub(from.x)));
        println!("{kind:?}: {a:.2} m dry, {b:.2} m wet");
        assert!((b / a - pace).abs() < 0.03, "{kind:?}: {b} of {a}");
    }
}

fn arrive_dry() -> World {
    World::versus_in([Class::Champion; 2], ArenaId::PROVING_GROUND)
}

/// The query itself: on dry ground every answer is the air's to the bit, and
/// under water a shot fades to the least share and no further.
#[test]
fn dry_ground_costs_nothing_and_water_never_stops_a_shot() {
    let _knobs = KNOBS.lock().unwrap_or_else(|e| e.into_inner());
    water_is(Water::On);
    let dry = arrive_dry().terrain();
    let from = V3::new(fx(-7.3), fx(1.2), fx(2.1));
    let dir = V3::new(fx(0.6), fx(-0.1), fx(0.79)).normalized();
    for i in 0..400 {
        let reach = fx(i as f32 * 0.137);
        let got = water::run(&dry, from, dir, reach);
        assert_eq!((got.dist, got.wet), (reach, Fx::ZERO));
        assert_eq!(water::time_along(&dry, from, dir, reach), reach);
    }
    for i in 0..200 {
        let share = water::shot_share(fx(i as f32 * 0.5));
        assert!(share >= tuning::water_shot_least() && share <= Fx::ONE);
    }
    assert_eq!(water::shot_share(fx(10.0)), tuning::water_shot_least());
    assert_eq!(water::worth(185, Fx::ONE), 185);
}

/// A splash is where a flying thing's leg crosses the surface, and nowhere
/// else.
#[test]
fn a_shot_into_the_lake_says_where_it_went_in() {
    let _knobs = KNOBS.lock().unwrap_or_else(|e| e.into_inner());
    water_is(Water::On);
    let lane = lake();
    let mut w = world(Class::Elementalist);
    let surface = w
        .terrain()
        .water_surface_at(sim::atlas::lower_land(fx(lane.0), fx(lane.1)))
        .expect("water");
    let from = V3::new(fx(lane.0), surface.add(fx(2.0)), fx(lane.1));
    let to = V3::new(fx(lane.0 + 8.0), surface.sub(fx(2.0)), fx(lane.1));
    let path = sim::aim::Path { from, to };
    sim::gust::throw(&mut w.gusts, 0, sim::gust::Gale::Bolt, path);
    let mut found = Vec::new();
    for _ in 0..30 {
        let before = w.clone();
        w.advance([Input::new(0), Input::new(0)]);
        w.splashes(&before, |at| found.push(at));
    }
    assert_eq!(found.len(), 1, "{found:?}");
    let at = found[0];
    assert!(f(at.y.sub(surface)).abs() < 0.05, "{at:?}");
    assert!((f(at.x) - (lane.0 + 4.0)).abs() < 0.2, "{at:?}");
}

/// Every baked body's thrown and spat moves, the hurled stone among them,
/// made in the lake: with water on, none reaches further, those whose throw
/// goes under the surface reach about three quarters as far in the same
/// frames, and every one says where it was thrown from, which is what fades
/// it. A tongue is the body and is left.
#[test]
fn a_bred_creatures_throw_is_slowed_like_anybodys() {
    let _knobs = KNOBS.lock().unwrap_or_else(|e| e.into_inner());
    let lane = lake();
    let t = world(Class::Champion).terrain();
    let surface = t
        .water_surface_at(sim::atlas::lower_land(fx(lane.0), fx(lane.1)))
        .expect("water");
    let bed = t.ground_under(V3::new(fx(lane.0), surface, fx(lane.1)));
    // How far the furthest of a move's thrown hit got from where it left, and
    // whether any was under water; none when the move throws nothing.
    let reach_of = |rules: Water, genome: &sim::breed::Genome, k: usize| {
        water_is(rules);
        let at = V3::new(fx(lane.0), bed, fx(lane.1));
        let mut a = Actor::new(genome, at, Fx::ZERO);
        let spec = a.kit[k].expect("a move").0;
        assert!(a.strike_at(k, Fx::ZERO, spec.reach));
        let (mut far, mut wet, mut thrown) = (0.0f32, false, false);
        for _ in 0..strike::frames(&spec) + 90 {
            a.step_in(&t);
            let hit = a.hit_in(&t);
            let Some(from) = hit.thrown else { continue };
            thrown = true;
            for s in hit.iter() {
                let d = f(s.at.x.sub(from.from.x));
                far = far.max(d);
                wet |= s.at.y < surface;
            }
        }
        water_is(Water::On);
        thrown.then_some((far, wet))
    };
    let (mut moves, mut slowed) = (0, 0);
    let mut seen = std::collections::BTreeSet::new();
    for bred in TABLE {
        let actor = Actor::new(&bred.genome, V3::ZERO, Fx::ZERO);
        for (k, slot) in actor.kit.iter().enumerate() {
            let Some((spec, motion)) = *slot else {
                continue;
            };
            let thrown = motion.delivery == strike::Delivery::Thrown;
            let conjure = spec.kind == MoveKind::Conjure;
            if spec.kind == MoveKind::Tongue || !(thrown || conjure) {
                continue;
            }
            let Some((dry, _)) = reach_of(Water::Off, &bred.genome, k) else {
                continue;
            };
            let (wet, under) = reach_of(Water::On, &bred.genome, k).expect("still thrown");
            moves += 1;
            seen.insert(format!("{:?}", spec.kind));
            assert!(wet <= dry + 0.05, "{:?}: {wet} of {dry}", spec.kind);
            assert!(wet > dry * 0.6, "{:?}: {wet} of {dry}, stopped", spec.kind);
            if under && wet < dry - 0.05 {
                slowed += 1;
            }
        }
    }
    println!("{moves} thrown moves, {slowed} shorter in the lake: {seen:?}");
    assert!(moves > 0 && slowed * 2 > moves, "{slowed} of {moves}");
}

/// **A shot in the water gets as far as it would in air, only later**
/// (`tuning::water_shot_reach`): a fire bolt sent level a metre under, from
/// where the lake is deep, against one with the water's rules off. With the
/// reach given up it is short by the quarter it is slow by.
#[test]
fn a_shot_in_the_water_is_late_and_not_short() {
    let _held = KNOBS.lock().unwrap_or_else(|e| e.into_inner());
    let flight = || {
        let mut w = world(Class::Elementalist);
        w.monsters = [None; sim::monster::MAX_MONSTERS];
        w.bred.on = false;
        let o = w.map_origin();
        let from = V3::new(fx(0.0), fx(-1.0), fx(420.0)).sub(o);
        w.players[0].pos = from;
        sim::bolt::light(&mut w.bolts, 0, from, V3::new(Fx::ZERO, Fx::ZERO, Fx::ONE));
        let (mut far, mut frames) = (0.0f32, 0u32);
        let mut ends = Vec::new();
        while let Some(b) = w.bolts[0] {
            far = f(b.pos.sub(from).len());
            frames += 1;
            let before = w.clone();
            w.advance([sim::Input::default(); 2]);
            w.spent_in_water(&before, |at| ends.push(f(at.sub(from).len())));
            assert!(frames < 600, "it never ends");
        }
        // Said once, on the frame it is gone, where it got to.
        assert_eq!(ends.len(), 1, "{ends:?}");
        assert!((ends[0] - far).abs() < 1.0, "{ends:?}, last seen at {far}");
        (far, frames)
    };
    water_is(Water::Off);
    let air = flight();
    water_is(Water::On);
    let water = flight();
    oven::set_scalar(Scalar::WaterShotReach, 0);
    let short = flight();
    oven::reset_to_baked();
    println!("metres and frames: air {air:?}, water {water:?}, reach given up {short:?}");
    assert!(air.0 > 8.0, "{air:?}");
    assert!((water.0 - air.0).abs() < 0.6, "{water:?} against {air:?}");
    assert!(water.1 as f32 > 1.25 * air.1 as f32, "{water:?} {air:?}");
    assert!(short.0 < 0.8 * air.0, "{short:?} against {air:?}");
}

/// **A swimmer's own shot splashes**: her hand is five centimetres under the
/// surface, so a level shot never crossed it and nothing marked the throw (the
/// Look lead, 2026-12-23). One splash, on the surface over the hand.
#[test]
fn a_swimmers_shot_breaks_the_surface_where_it_leaves_her() {
    let _knobs = KNOBS.lock().unwrap_or_else(|e| e.into_inner());
    water_is(Water::On);
    let lane = lake();
    for (class, press) in [
        (Class::Elementalist, Input::LEFT),
        (Class::Elementalist, Input::RIGHT),
        // The chain, which comes from behind her.
        (Class::DualMage, Input::MIDDLE),
    ] {
        let mut w = world(class);
        w.monsters = [None; sim::monster::MAX_MONSTERS];
        let surface = w
            .terrain()
            .water_surface_at(sim::atlas::lower_land(fx(lane.0), fx(lane.1)))
            .expect("water");
        let p = &mut w.players[0];
        p.pos = V3::new(fx(lane.0), surface.sub(tuning::water_float()), fx(lane.1));
        (p.vel, p.grounded) = (V3::ZERO, false);
        for _ in 0..30 {
            w.advance([Input::looking_at(0, 0, 0), Input::new(0)]);
        }
        assert!(water::afloat(&w.players[0], &w.terrain()));
        let mut found = Vec::new();
        for i in 0..120 {
            let before = w.clone();
            let keys = if i < 4 { press } else { 0 };
            w.advance([Input::looking_at(keys, 0, -2000), Input::new(0)]);
            w.splashes(&before, |at| found.push(at));
        }
        assert_eq!(found.len(), 1, "{class:?} {press}: {found:?}");
        let at = found[0];
        assert!(f(at.y.sub(surface)).abs() < 0.05, "{class:?}: {at:?}");
        let off = at.sub(w.players[0].pos).flat_len();
        println!(
            "{class:?} {press}: splash {:?} from her",
            [
                f(at.x.sub(w.players[0].pos.x)),
                f(at.z.sub(w.players[0].pos.z))
            ]
        );
        // The chain comes down over her shoulder and goes in ahead of her,
        // further off the flatter it is: 7.4 m now that her camera stands
        // where a walker's does (2026-12-24).
        let near = if class == Class::DualMage { 9.0 } else { 1.0 };
        assert!(f(off) < near, "{class:?}: {} m from her", f(off));
    }
}

/// **A swing that meets the water splashes, once** (the owner, 2026-12-23: "a
/// projectile into water makes a splash but a melee hit doesn't"): a Champion
/// in the lake's shallows, and swimming; not one swinging up out of it, and not
/// one on dry ground.
#[test]
fn a_swing_that_meets_the_water_splashes_once() {
    let _knobs = KNOBS.lock().unwrap_or_else(|e| e.into_inner());
    water_is(Water::On);
    let base = World::arrive(
        [Class::Champion; 2],
        sim::valley::Journey::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        1,
    );
    let o = base.map_origin();
    let splashes = |deep: (f32, f32), pitch: i16| {
        let mut w = base.clone();
        w.monsters = [None; sim::monster::MAX_MONSTERS];
        w.bred.slain = u64::MAX;
        // The first place along the shore's middle line this deep.
        let ground = w.terrain();
        let at = (150..560)
            .map(|z| {
                V3::new(
                    Fx::from_int(-20).sub(o.x),
                    Fx::ZERO,
                    Fx::from_int(z).sub(o.z),
                )
            })
            .find(|at| {
                let d = ground
                    .water_depth_at(sim::atlas::lower_land(at.x, at.z))
                    .map_or(0.0, |d| d.to_f32_for_render());
                // Dry ground is dry for a swing's reach all round.
                let near = |x: i32, z: i32| {
                    let (x, z) = (Fx::from_int(x), Fx::from_int(z));
                    ground
                        .water_depth_at(sim::atlas::lower_land(at.x.add(x), at.z.add(z)))
                        .is_some()
                };
                (deep.0..=deep.1).contains(&d)
                    && (deep.1 > 0.0
                        || ![(4, 0), (-4, 0), (0, 4), (0, -4)]
                            .iter()
                            .any(|d| near(d.0, d.1)))
            })
            .expect("a place that deep");
        let p = &mut w.players[0];
        p.pos = V3::new(
            at.x,
            ground.relief_at(sim::atlas::lower_land(at.x, at.z)),
            at.z,
        );
        p.grounded = true;
        for _ in 0..60 {
            w.advance([Input::default(); 2]);
        }
        let mut n = 0;
        for f in 0..40 {
            let before = w.clone();
            let keys = if f < 3 { Input::LEFT } else { 0 };
            w.advance([Input::looking_at(keys, 0, pitch), Input::default()]);
            w.splashes(&before, |_| n += 1);
        }
        n
    };
    const DOWN: i16 = -14000;
    assert_eq!(splashes((0.4, 0.6), DOWN), 1, "knee-deep, swung down");
    assert_eq!(splashes((2.0, 9.0), 0), 1, "swimming");
    // His slash is a diagonal one: looking level, it ends by his ankle.
    assert_eq!(splashes((0.4, 0.6), 0), 1, "knee-deep, looking level");
    assert_eq!(splashes((0.4, 0.6), 14000), 0, "knee-deep, swung up");
    assert_eq!(splashes((-1.0, 0.0), DOWN), 0, "on dry ground");
}

/// **A creature's blow in the water splashes** (2026-12-24, the owner: "make
/// melee hits splash too"): the great ones' and the bred kinds', stood in the
/// shallows with each of their moves out; once a blow, on the surface; and
/// nothing from the same blows on dry ground.
#[test]
fn a_creatures_blow_in_the_water_splashes_once() {
    use sim::monster::Doing;
    let _knobs = KNOBS.lock().unwrap_or_else(|e| e.into_inner());
    water_is(Water::On);
    let mut base = world(Class::Champion);
    base.monsters = [None; sim::monster::MAX_MONSTERS];
    let ground = base.terrain();
    let o = base.map_origin();
    let depth = |x: Fx, z: Fx| {
        ground
            .water_depth_at(sim::atlas::lower_land(x, z))
            .map_or(0.0, f)
    };
    let spot = |wet: bool| {
        (150..560)
            .flat_map(|z| (-60..20).step_by(4).map(move |x| (x, z)))
            .map(|(x, z)| (Fx::from_int(x).sub(o.x), Fx::from_int(z).sub(o.z)))
            .find(|&(x, z)| {
                // For ten metres round, all of it.
                (-2..=2).all(|i| {
                    (-2..=2).all(|k| {
                        let d = depth(x.add(Fx::from_int(5 * i)), z.add(Fx::from_int(5 * k)));
                        if wet {
                            (0.2..2.5).contains(&d)
                        } else {
                            d == 0.0
                        }
                    })
                })
            })
            .map(|(x, z)| V3::new(x, ground.relief_at(sim::atlas::lower_land(x, z)), z))
            .expect("a place like that")
    };
    let (wet, dry) = (spot(true), spot(false));
    let surface = f(ground
        .water_surface_at(sim::atlas::lower_land(wet.x, wet.z))
        .unwrap());

    // The great one of the lake.
    let moves = SpeciesId::BRACKENMAW.get().moves.len() as u8;
    let mut met = 0;
    for kind in 0..moves {
        for (at, wants) in [(wet, true), (dry, false)] {
            let mut w = base.clone();
            let mut beast = Monster::new(SpeciesId::BRACKENMAW);
            beast.pos = at;
            let long = beast.sp().attack(kind).active;
            let show = |w: &mut World, doing| {
                beast.doing = doing;
                w.monsters[0] = Some(beast);
            };
            let mut n = 0;
            let mut show = show;
            show(&mut w, Doing::Startup { kind, left: 1 });
            for left in (0..long).rev() {
                let before = w.clone();
                show(&mut w, Doing::Active { kind, left });
                w.blows_in_water(&before, |at, _| {
                    n += 1;
                    assert!((f(at.y) - surface).abs() < 0.01, "on the surface");
                });
            }
            println!("brackenmaw move {kind}, wet {wants}: {n}");
            assert!(n <= 1, "once a blow: {n}");
            assert!(wants || n == 0, "a splash on dry ground");
            met += n;
        }
    }
    assert!(met * 2 > moves as u32, "{met} of its {moves} moves splash");

    // Every bred kind of the place.
    let (mut splashed, mut quiet) = (0, Vec::new());
    for kind in 0..sim::breed::world::KINDS {
        let mut any = 0;
        for (at, wants) in [(wet, true), (dry, false)] {
            for index in 0..sim::breed::world::moves_of(kind).1 as u8 {
                let mut w = World::bred_hunt([Class::Champion; 2], kind, 6);
                for _ in 0..120 {
                    if w.bred.slot_of(kind).is_some() {
                        break;
                    }
                    w.advance([Input::default(); 2]);
                }
                let slot = w.bred.slot_of(kind).expect("awake");
                let shift = |v: V3| v.add(o).sub(w.map_origin());
                let at = shift(at);
                let l = &mut w.bred.live[slot];
                (l.x, l.y, l.z) = (at.x.raw(), at.y.raw(), at.z.raw());
                (l.act, l.index, l.act_b, l.dist) = (3, index, 0, Fx::from_int(2).raw());
                let mut n = 0;
                for frame in 0..240 {
                    let before = w.clone();
                    w.bred.live[slot].act_a = frame;
                    w.blows_in_water(&before, |_, _| n += 1);
                }
                assert!(wants || n == 0, "row {kind} move {index}: dry");
                any += n;
            }
        }
        splashed += (any > 0) as usize;
        if any == 0 {
            quiet.push(kind);
        }
    }
    println!("{splashed} kinds splash; not {quiet:?}");
    assert!(splashed * 2 > sim::breed::world::KINDS);
}
