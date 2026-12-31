//! **A standing blow meets a short creature** (2026-12-24, the Shelf's report
//! of the flitter, `docs/world/shelf-r4/results.md`): a level swing dips to
//! meet a gnawer (`aim::swing_stands`), and did it only in a fight with a pack
//! in it, so against a bred creature shorter than the arm it went over the
//! top. Every baked kind under a fighter's height, every mover and the Novice's
//! bare hands, the plain click, standing beside it at two distances.

use sim::breed::world::{self, ALL, KINDS};
use sim::class::MOVERS;
use sim::math::atan2_turns;
use sim::{Class, Fx, Input, V3, World};

fn world_of(class: Class, kind: usize) -> Option<World> {
    let mut w = if kind < KINDS {
        World::bred_hunt([class; 2], kind, 6)
    } else {
        let mut w = World::arrive(
            [class; 2],
            sim::valley::Journey::default(),
            sim::arena::ArenaId::WOOD,
            Some(0),
            2,
        );
        w.monsters = Default::default();
        w.bred.slain = !(1u64 << kind);
        let ground = w.terrain();
        let home = world::home_in(kind, w.map_origin(), &ground);
        w.players[0].pos = V3::new(home.x.add(Fx::from_int(6)), home.y, home.z);
        w
    };
    w.players[1].health = 0;
    for _ in 0..120 {
        w.advance([Input::default(); 2]);
        if w.bred.slot_of(kind).is_some() {
            return Some(w);
        }
    }
    None
}

/// Damage of one click thrown at it from `d` tenths of a metre to its side, looking level or down at its middle.
fn click(from: &World, kind: usize, d: i32, aimed: bool) -> i32 {
    let mut w = from.clone();
    let slot = w.bred.slot_of(kind).unwrap();
    let full = w.bred.live[slot].health;
    let tall = world::size_of(kind).1;
    for f in 0..50 {
        let Some(slot) = w.bred.slot_of(kind) else {
            return 1;
        };
        // Where its body is: a rush carries it on from its record's place.
        let at = world::stands(&w.bred.live[slot]);
        let gap = Fx::ratio(d, 10);
        let ground = w.terrain();
        let to = V3::new(at.x, at.y.add(Fx::ONE), at.z.add(gap));
        let me = V3::new(to.x, ground.ground_under(to), to.z);
        let p = &mut w.players[0];
        p.pos = me;
        p.health = 1000;
        let yaw = atan2_turns(at.z.sub(me.z), at.x.sub(me.x)).raw() as u16;
        let middle = V3::new(at.x, at.y.add(tall.mul(Fx::ratio(1, 2))), at.z);
        let pitch = if aimed {
            sim::aim::look_onto_closely(me, yaw, p.aloft, p.clear, middle)
        } else {
            0
        };
        let keys = if f < 4 { Input::LEFT } else { 0 };
        w.advance([Input::looking_at(keys, yaw, pitch), Input::default()]);
        if let Some(s) = w.bred.slot_of(kind) {
            if w.bred.live[s].health < full {
                return (full - w.bred.live[s].health) as i32;
            }
        }
    }
    0
}

#[test]
fn a_standing_click_lands_on_every_creature_shorter_than_a_fighter() {
    let f = |v: Fx| v.to_f32_for_render();
    // The Elementalist's click is aimed along the crosshair's ray and is not a
    // swing; the Bulwark is not a mover.
    let swingers = MOVERS.into_iter().filter(|c| *c != Class::Elementalist);
    let (mut tries, mut landed) = (0, 0);
    let mut never = Vec::new();
    for kind in 0..ALL {
        let (len, tall) = world::size_of(kind);
        if tall >= sim::tuning::body_height() {
            continue;
        }
        let mut line = String::new();
        for class in swingers.clone() {
            let Some(w) = world_of(class, kind) else {
                line = "never woke".into();
                break;
            };
            // One on the wing is over her head, not short.
            let at = w.bred.live[w.bred.slot_of(kind).unwrap()].pos();
            if f(at.y.sub(w.terrain().ground_under(at.add(V3::Y)))) > 0.5 {
                line = "in the air".into();
                break;
            }
            let mut hits = 0;
            for d in [8, 12, 16] {
                for aimed in [false, true] {
                    hits += (click(&w, kind, d, aimed) > 0) as u32;
                    tries += 1;
                }
            }
            landed += hits;
            line += &format!(" {class:?} {hits}/6");
            if hits == 0 {
                never.push((kind, class));
            }
            if [11, 17].contains(&kind) {
                assert_eq!(hits, 6, "{class:?} at row {kind}, one of the two reported");
            }
        }
        println!("row {kind:2} {:.2} long {:.2} tall:{line}", f(len), f(tall));
    }
    // 715 of 912 before the bred were asked about. What is left are creatures
    // that slip away from a slow blow, and a Dual mage inside the arms of one
    // nearly her own height.
    println!("{landed} of {tries} landed; never: {never:?}");
    assert!(landed * 100 >= tries * 95, "{landed} of {tries}");
    assert!(never.len() <= 3, "no plain click lands: {never:?}");
}

/// **A swing that dips reaches everything at arm's length the level one did**
/// (2026-12-24, Creature's report): the Reave's cut is a strip from her body
/// to its far end, and dipping it had become the far end alone, so on top of a
/// short animal it passed over and only her shadow's copy landed, for a tenth.
/// Every swung move of every class, as thrown standing with a level look, at
/// a body from under her to a metre and a half ahead: where the level swing's
/// volume meets a fighter on some frame, the dipped one meets a body of a
/// quarter, a half and three quarters the height standing there.
#[test]
fn a_swing_that_dips_still_reaches_what_is_at_arms_length() {
    use sim::aim::{self, Stand};
    use sim::class::ALL_CLASSES;
    use sim::state::{Action, Player, hitbox};
    let r = sim::tuning::body_radius();
    let tall = sim::tuning::body_height();
    let meets = |class: Class, kind: u8, ahead: Fx, height: Fx| {
        let m = sim::moves::get(class, kind);
        let mut p = Player {
            class,
            grounded: true,
            facing: V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO),
            ..Player::default()
        };
        let body = V3::new(ahead, Fx::ZERO, Fx::ZERO);
        let stands = Stand {
            height,
            at: Some(body),
        };
        let look = Input::looking_at(0, 0, 0);
        p.aim_path = aim::swing_path(p.pos, p.facing, look, true, m.reach, m.hand, stands, V3::Y);
        p.stoop = aim::stoop(look, true, stands);
        assert_eq!(p.stoop < Fx::ZERO, height < tall, "it dips to a short body");
        (0..m.active).any(|left| {
            p.action = Action::Active { kind, left };
            hitbox(&p).is_some_and(|h| {
                if h.flat {
                    let near = h.flat_nearest(body);
                    return sim::math::wide_flat_dist(near, body) <= h.radius.add(r);
                }
                let (low, high) = (r.min(height.mul(Fx::ratio(1, 2))), height.sub(r));
                let a = V3::new(body.x, low, body.z);
                let b = V3::new(body.x, high.max(low), body.z);
                sim::math::segment_gap(h.from, h.to, a, b) <= h.radius.add(r)
            })
        })
    };
    let (mut asked, mut holes) = (0, Vec::new());
    for class in ALL_CLASSES {
        for kind in 0..sim::moves::slots(class) as u8 {
            let m = sim::moves::get(class, kind);
            if m.aim() != aim::Kind::Swing || !m.strikes() {
                continue;
            }
            for d in [0, 2, 5, 10, 15] {
                let ahead = Fx::ratio(d, 10);
                // A spear lowered at what is exactly under her goes into the
                // floor in front of it; it reaches it from two hands off.
                if d == 0 && m.shape == sim::moves::Shape::Thrust {
                    continue;
                }
                if !meets(class, kind, ahead, tall) {
                    continue;
                }
                for quarter in 1..4 {
                    asked += 1;
                    if !meets(class, kind, ahead, tall.mul(Fx::ratio(quarter, 4))) {
                        holes.push((class, m.name, d, quarter));
                    }
                }
            }
        }
    }
    println!("{asked} asked");
    assert!(asked > 100, "only {asked}");
    assert!(holes.is_empty(), "dipped past it: {holes:?}");
}

/// **And lands whole**: the Reaver's plain click on a short animal close by is
/// worth her cut, not her shadow's copy of it. She is stood there and let go,
/// so her own dash carries her on to it, which is where the near part of the
/// cut is what lands. From nearer than a metre and a half the dash carries
/// her clean past an animal this small, which nothing stops, dipped or not:
/// printed, and not asked.
#[test]
fn the_reavers_cut_lands_whole_on_a_short_animal() {
    // Compare like for like. A full Reave on a wild animal uses
    // the first job's creature share, applied once.
    let raw = sim::moves::get(Class::ShadowReaver, sim::moves::reaver::REAVE).damage;
    let whole = sim::tuning::creature_worth(Class::ShadowReaver, raw);
    assert!(whole > 0);
    let mut poor = Vec::new();
    for kind in [12, 13, 17] {
        let from = world_of(Class::ShadowReaver, kind).expect("awake");
        for d in [4, 8, 12, 16, 20, 25] {
            let mut w = from.clone();
            let slot = w.bred.slot_of(kind).unwrap();
            let home = w.bred.live[slot];
            let at = home.pos();
            let to = V3::new(at.x, at.y.add(Fx::ONE), at.z.add(Fx::ratio(d, 10)));
            let me = V3::new(to.x, w.terrain().ground_under(to), to.z);
            w.players[0].pos = me;
            let yaw = atan2_turns(at.z.sub(me.z), at.x.sub(me.x)).raw() as u16;
            let mut dealt = 0;
            for f in 0..60 {
                // The animal is held where it stands: what is asked is the cut.
                let was = home.health;
                let swung = w.bred.live[slot].swung;
                w.bred.live[slot] = home;
                w.bred.live[slot].swung = swung;
                let keys = if f < 4 { Input::LEFT } else { 0 };
                w.advance([Input::looking_at(keys, yaw, 0), Input::default()]);
                w.players[0].health = 1000;
                dealt += i32::from(was - w.bred.live[slot].health);
            }
            println!("row {kind}, from {d} dm: {dealt} of {whole}");
            if d >= 16 && dealt != whole {
                poor.push((kind, d, dealt));
            }
        }
    }
    assert!(
        poor.is_empty(),
        "expected one full cut worth {whole}: {poor:?}"
    );
}
