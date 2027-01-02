//! Each reaction starts with a connected attack, never with a planted reaction
//! state. Run with `--nocapture` for frame timings measured from contact.

use std::sync::Mutex;

use sim::monster::Doing;
use sim::moves::champion as champion_moves;
use sim::oven::{Knob, MoveField};
use sim::salvage::{Armour, Piece};
use sim::species::{SpeciesId, ridgeback, sandmaw};
use sim::state::{Action, ImpactRecovery};
use sim::{Class, Fx, Input, V3, World};

const EAST: u16 = 0;
const NORTH: u16 = 1 << 14;
const WEST: u16 = 1 << 15;
const SETTLE_LIMIT: u32 = 300;

// The Oven overlays a world's match edits on a shared store each tick.
static OVEN: Mutex<()> = Mutex::new(());

fn step(world: &mut World, victim: u16, opponent: u16) {
    world.advance([Input::aimed(victim, WEST), Input::aimed(opponent, EAST)]);
}

fn until(world: &mut World, what: &str, condition: impl Fn(&World) -> bool) {
    for _ in 0..SETTLE_LIMIT {
        if condition(world) {
            return;
        }
        step(world, 0, 0);
    }
    let p = &world.players[0];
    panic!(
        "{what} did not arrive by frame {}: {:?}, {:?}, health {}, feet {:?}",
        world.frame,
        p.impact_recovery(),
        p.action,
        p.health,
        p.pos
    );
}

fn on_floor(class: Class, distance: Fx) -> World {
    let mut world = World::with_classes([class, Class::Champion]);
    // The open edge of the proving ground, clear of its platforms.
    let y = world.players[0].pos.y;
    let z = Fx::from_int(8);
    let x = Fx::from_int(-6);
    world.players[1].pos = V3::new(x, y, z);
    world.players[0].pos = V3::new(x.add(distance), y, z);
    for _ in 0..2 {
        step(&mut world, 0, 0);
    }
    world
}

/// The Champion can release a sword or hammer instantly, or hold the hammer
/// through its full charge to send the shockwave out to a more distant target.
fn duel_hit(world: &mut World, button: u16, kind: u8, full_charge: bool) {
    let health = world.players[0].health;
    if full_charge {
        for _ in 0..60 {
            step(world, 0, button);
            if world.players[1].action.attack_kind() == Some(kind) {
                break;
            }
        }
        assert_eq!(world.players[1].action.attack_kind(), Some(kind));
    } else {
        step(world, 0, button);
    }
    until(world, "the Champion's hit", |w| {
        w.players[0].health < health
    });
    assert_eq!(world.players[1].action.attack_kind(), Some(kind));
    assert!(
        world.players[0].health > 0,
        "the attack must leave a choice"
    );
}

fn shockwave() -> World {
    let mut world = on_floor(Class::Champion, Fx::from_int(4));
    duel_hit(&mut world, Input::MIDDLE, champion_moves::SHOCKWAVE, true);
    world
}

fn can_air_recover(world: &World) -> bool {
    let player = &world.players[0];
    player.frozen == 0
        && player.impact_recovery() == (ImpactRecovery::Airborne { can_recover: true })
}

fn is_prone(world: &World) -> bool {
    matches!(
        world.players[0].impact_recovery(),
        ImpactRecovery::Prone { .. }
    )
}

fn can_prone_recover(world: &World) -> bool {
    let player = &world.players[0];
    player.frozen == 0 && player.impact_recovery() == (ImpactRecovery::Prone { can_recover: true })
}

fn is_free(world: &World) -> bool {
    let player = &world.players[0];
    player.action.actionable() && player.impact_recovery() == ImpactRecovery::None
}

#[test]
fn a_player_can_take_the_air_escape_or_accept_the_knockdown() {
    let _oven = OVEN.lock().unwrap_or_else(|e| e.into_inner());
    let mut light = on_floor(Class::Champion, Fx::ratio(6, 5));
    duel_hit(&mut light, Input::LEFT, champion_moves::SWORD_GROUND, false);
    let light_struck = light.frame;
    assert_eq!(light.players[0].impact_recovery(), ImpactRecovery::None);
    until(&mut light, "turn returned after the sword", is_free);
    let mut hurt = on_floor(Class::Champion, Fx::ratio(6, 5));
    hurt.players[0].health /= 5;
    duel_hit(&mut hurt, Input::LEFT, champion_moves::SWORD_GROUND, false);
    assert_eq!(hurt.players[0].impact_recovery(), ImpactRecovery::None);
    assert!(
        hurt.players[0].grounded,
        "the poke launched a wounded fighter"
    );

    let mut heavy = shockwave();
    let contact = heavy.frame;
    assert!(matches!(
        heavy.players[0].impact_recovery(),
        ImpactRecovery::Airborne { .. }
    ));
    until(&mut heavy, "earliest air recovery", can_air_recover);
    let air_frame = heavy.frame - contact;
    assert!(!heavy.players[0].grounded);

    let mut escaped = heavy.clone();
    let mut neutral = heavy;
    step(&mut escaped, Input::SPACE, 0);
    step(&mut neutral, 0, 0);
    assert!(is_free(&escaped), "the air press must return control");
    assert!(!escaped.players[0].grounded);
    assert_eq!(
        escaped.players[0].vel.y, neutral.players[0].vel.y,
        "the air recovery added a vertical jump to the throw"
    );
    step(&mut escaped, Input::LEFT, 0);
    assert!(
        escaped.players[0].action.attack_kind().is_some(),
        "the victim could not start an attack after recovering in the air"
    );

    until(&mut neutral, "landing prone", is_prone);
    let prone_frame = neutral.frame - contact;
    assert!(neutral.players[0].grounded);
    assert!(!neutral.players[0].untouchable());
    let mut failed = neutral.clone();
    step(&mut failed, Input::LEFT, 0);
    assert_eq!(failed.players[0].action.attack_kind(), None);

    until(&mut neutral, "earliest prone recovery", can_prone_recover);
    let prone_ready_frame = neutral.frame - contact;
    assert!(
        prone_ready_frame > prone_frame,
        "the knockdown never had a committed prone window"
    );
    for button in [Input::SPACE, Input::SHIFT | Input::A] {
        let mut held = failed.clone();
        for _ in held.frame..=neutral.frame {
            step(&mut held, button, 0);
        }
        assert!(
            can_prone_recover(&held),
            "holding {button:#x} through the lock was spent as a new recovery"
        );
    }

    let mut jump = neutral.clone();
    step(&mut jump, Input::SPACE, 0);
    assert!(is_free(&jump), "prone jump did not return control");
    assert!(!jump.players[0].grounded && jump.players[0].vel.y.raw() > 0);

    let mut roll = neutral.clone();
    let before_roll = roll.players[0].pos;
    // At 180° yaw, strafe and the original blow are perpendicular.
    step(&mut roll, Input::SHIFT | Input::A, 0);
    assert_eq!(roll.players[0].impact_recovery(), ImpactRecovery::None);
    assert!(matches!(roll.players[0].action, Action::Dodge { .. }));
    assert!(roll.players[0].untouchable());
    assert_ne!(roll.players[0].pos.z, before_roll.z);
    assert!(roll.players[0].grounded);

    until(&mut neutral, "unassisted rise", |w| {
        w.players[0].impact_recovery() == ImpactRecovery::Rising
    });
    let rising_frame = neutral.frame - contact;
    assert!(!neutral.players[0].untouchable());
    until(&mut neutral, "turn returned after a rise", is_free);
    let free_frame = neutral.frame - contact;
    let light_frames = light.frame - light_struck;
    println!("Champion sword returned control +{light_frames}f");
    println!(
        "Shockwave air-eligible +{air_frame}f, prone +{prone_frame}f, \
         prone-eligible +{prone_ready_frame}f, rising +{rising_frame}f, \
         neutral free +{free_frame}f, jump and roll +{}f",
        jump.frame - contact
    );
    assert!(free_frame > light_frames + 10);
}

#[test]
fn guarding_the_same_heavy_blow_keeps_the_bulwark_on_his_feet() {
    let _oven = OVEN.lock().unwrap_or_else(|e| e.into_inner());
    let mut exposed = on_floor(Class::Bulwark, Fx::from_int(4));
    // Give this test's shockwave enough lift to topple the heaviest class.
    let launch = Knob::Move(
        Class::Champion,
        champion_moves::SHOCKWAVE as usize,
        MoveField::Launch,
    );
    assert!(exposed.edits.set(launch.cell(), Fx::from_int(12).raw()));
    let mut guarded = exposed.clone();
    let health = exposed.players[0].health;
    let mut charge = Input::MIDDLE;
    for _ in 0..60 {
        step(&mut exposed, 0, charge);
        step(&mut guarded, Input::RIGHT, charge);
        if exposed.players[1].action.attack_kind() == Some(champion_moves::SHOCKWAVE) {
            charge = 0;
        }
        if exposed.players[0].health < health {
            break;
        }
    }
    assert!(exposed.players[0].health < health);
    assert!(matches!(
        exposed.players[0].impact_recovery(),
        ImpactRecovery::Airborne { .. }
    ));
    assert_eq!(guarded.players[0].health, health);
    assert!(matches!(
        guarded.players[0].action,
        Action::BlockStun { .. }
    ));
    assert_eq!(guarded.players[0].impact_recovery(), ImpactRecovery::None);
    assert!(guarded.players[0].grounded);
    assert_ne!(
        guarded.players[0].vel.x,
        Fx::ZERO,
        "the guard still takes pushback"
    );
}

fn sandmaw_tell() -> World {
    // One loud landing in the Pan brings the buried hunter up. The setup
    // positions them, and its own brain chooses and aims the attack.
    let mut world = World::hunt_of([Class::Recruit], SpeciesId::SANDMAW);
    world.players[0].pos = V3::new(Fx::from_int(-8), Fx::ZERO, Fx::from_int(-12));
    let maw = world.monster_mut().expect("the Sandmaw");
    maw.pos = V3::new(Fx::ONE, Fx::ZERO, Fx::from_int(-12));
    maw.brain.grace = 0;
    step(&mut world, 0, 0);
    step(&mut world, 0, 0);
    step(&mut world, Input::SPACE, 0);
    until(&mut world, "the Sandmaw's rise-bite tell", |w| {
        matches!(
            w.monster().expect("the Sandmaw").doing,
            Doing::Startup {
                kind: sandmaw::RISE,
                ..
            }
        )
    });
    world
}

#[test]
fn a_telegraphed_monster_launch_rewards_moving_and_armour_mitigates_the_hit() {
    let _oven = OVEN.lock().unwrap_or_else(|e| e.into_inner());
    let tell = sandmaw_tell();
    let warning = tell.frame;
    let health = tell.players[0].health;
    let mut avoided = tell.clone();
    let mut mailed = tell.clone();
    mailed.players[0]
        .kit
        .take(Piece::Armour(Armour::Mail))
        .expect("put on a fresh mail coat");
    let mut bare = tell;
    until(&mut bare, "rise-bite contact", |w| {
        w.players[0].health < health
    });
    until(&mut mailed, "rise-bite contact in mail", |w| {
        w.players[0].health < health
    });
    let contact = bare.frame;
    assert_eq!(mailed.frame, contact);
    assert!(
        matches!(
            bare.monster().expect("the Sandmaw").doing,
            Doing::Active {
                kind: sandmaw::RISE,
                ..
            }
        ),
        "a different attack hit the hunter"
    );
    assert!(matches!(
        bare.players[0].impact_recovery(),
        ImpactRecovery::Airborne { can_recover: false }
    ));

    let attack = sandmaw::SPECIES.attack(sandmaw::RISE);
    let dodge_frame = contact - 4;
    for frame in warning..contact + u32::from(attack.active) {
        let dodge = if frame == dodge_frame {
            Input::SHIFT
        } else {
            0
        };
        avoided.advance([Input::aimed(Input::W | dodge, NORTH)]);
    }
    assert_eq!(avoided.players[0].health, health);
    assert_eq!(avoided.players[0].impact_recovery(), ImpactRecovery::None);
    assert!(mailed.players[0].health > bare.players[0].health);
    assert!(mailed.players[0].vel.y.raw() < bare.players[0].vel.y.raw());

    until(&mut bare, "rise-bite air recovery", can_air_recover);
    let bare_air_frame = bare.frame - contact;
    let mailed_air_frame = if mailed.players[0].impact_recovery() == ImpactRecovery::None {
        0
    } else {
        until(
            &mut mailed,
            "mailed rise-bite air recovery",
            can_air_recover,
        );
        mailed.frame - contact
    };
    assert!(
        mailed_air_frame < bare_air_frame,
        "armour failed to shorten the locked air recovery"
    );

    let struck_health = bare.players[0].health;
    let mut escaped = bare.clone();
    step(&mut escaped, Input::SPACE, 0);
    assert!(is_free(&escaped) && !escaped.players[0].grounded);
    until(&mut bare, "unassisted rise-bite recovery", is_free);
    assert_eq!(bare.players[0].health, struck_health);
    println!(
        "Sandmaw rise-bite warning {}f, bare air-eligible +{bare_air_frame}f, \
         mailed air-eligible +{mailed_air_frame}f, air escape +{}f, neutral free +{}f",
        contact - warning,
        escaped.frame - contact,
        bare.frame - contact
    );
}

#[test]
fn a_ridgeback_slam_puts_the_hunter_prone_with_a_way_up() {
    let _oven = OVEN.lock().unwrap_or_else(|e| e.into_inner());
    let mut world = World::hunt([Class::Champion]);
    let fighter = V3::new(Fx::from_int(7), Fx::ZERO, Fx::from_int(8));
    world.players[0].pos = fighter;
    let beast = world.monster_mut().expect("the Ridgeback");
    beast.pos = V3::new(Fx::ZERO, Fx::ZERO, fighter.z);
    beast.yaw = Fx::ZERO;
    beast.aim_at(fighter);
    beast.brain.grace = 0;
    beast.doing = Doing::Startup {
        kind: ridgeback::SLAM,
        left: beast.sp().attack(ridgeback::SLAM).startup,
    };
    let health = world.players[0].health;
    until(&mut world, "the Ridgeback's slam to connect", |w| {
        w.players[0].health < health
    });
    let contact = world.frame;
    let struck_health = world.players[0].health;
    assert!(matches!(
        world.monster().expect("the Ridgeback").doing,
        Doing::Active {
            kind: ridgeback::SLAM,
            ..
        }
    ));
    assert!(matches!(
        world.players[0].impact_recovery(),
        ImpactRecovery::Airborne { .. }
    ));

    until(&mut world, "slam victim landing prone", is_prone);
    let prone_frame = world.frame - contact;
    assert!(world.players[0].grounded);
    assert_eq!(world.players[0].health, struck_health);
    until(
        &mut world,
        "slam victim's prone recovery",
        can_prone_recover,
    );

    let mut jumping = world.clone();
    step(&mut jumping, Input::SPACE, 0);
    assert!(is_free(&jumping) && !jumping.players[0].grounded);
    let mut rolling = world.clone();
    step(&mut rolling, Input::SHIFT | Input::A, 0);
    assert!(matches!(rolling.players[0].action, Action::Dodge { .. }));
    assert_eq!(rolling.players[0].impact_recovery(), ImpactRecovery::None);
    until(&mut world, "the slammed hunter to stand", is_free);
    assert_eq!(world.players[0].health, struck_health);
    println!(
        "Ridgeback slam prone +{prone_frame}f, jump and roll +{}f, neutral free +{}f",
        jumping.frame - contact,
        world.frame - contact
    );
}

#[test]
fn air_recovery_requires_a_fresh_press_and_survives_rollback() {
    let _oven = OVEN.lock().unwrap_or_else(|e| e.into_inner());
    let mut origin = shockwave();
    let contact = origin.frame;
    until(&mut origin, "end of impact freeze", |w| {
        w.players[0].frozen == 0
    });
    assert_eq!(
        origin.players[0].impact_recovery(),
        ImpactRecovery::Airborne { can_recover: false }
    );
    let mut held = origin.clone();
    let mut wait = origin.clone();
    until(&mut wait, "air recovery", can_air_recover);
    for _ in origin.frame..=wait.frame {
        step(&mut held, Input::SPACE, 0);
    }
    assert!(
        can_air_recover(&held),
        "a press before the window was spent after the window opened"
    );
    assert!(!is_free(&held));

    let before_corrected_input = wait.clone();
    let recovery_frame = wait.frame;
    let mut authoritative = wait.clone();
    for frame in 0..90 {
        step(
            &mut authoritative,
            if frame == 0 { Input::SPACE } else { 0 },
            0,
        );
        step(&mut wait, 0, 0);
    }
    assert_ne!(wait.checksum(), authoritative.checksum());
    let mut corrected = before_corrected_input;
    for frame in 0..90 {
        step(&mut corrected, if frame == 0 { Input::SPACE } else { 0 }, 0);
    }
    assert_eq!(corrected, authoritative);
    assert_eq!(corrected.checksum(), authoritative.checksum());
    println!(
        "Shockwave early held jump failed, corrected air press +{}f replayed through frame {}",
        recovery_frame - contact,
        corrected.frame
    );
}

#[test]
fn the_grounded_hammer_gives_the_attacker_time_to_close_and_punish() {
    let _oven = OVEN.lock().unwrap_or_else(|e| e.into_inner());
    let mut world = on_floor(Class::Champion, Fx::ratio(6, 5));
    duel_hit(
        &mut world,
        Input::MIDDLE,
        champion_moves::HAMMER_GROUND,
        false,
    );
    let contact = world.frame;
    let health = world.players[0].health;
    let in_sword_range = |w: &World| {
        w.players[0].pos.sub(w.players[1].pos).flat_len().raw() <= Fx::ratio(9, 5).raw()
    };
    let mut prone_frame = None;
    let mut attack_free = None;
    for _ in 0..90 {
        if is_prone(&world) {
            prone_frame.get_or_insert(world.frame - contact);
        }
        if world.players[1].action.actionable() && world.players[1].frozen == 0 {
            attack_free.get_or_insert(world.frame - contact);
        }
        if in_sword_range(&world) && can_prone_recover(&world) && attack_free.is_some() {
            break;
        }
        let movement = if in_sword_range(&world) { 0 } else { Input::W };
        step(&mut world, 0, movement);
    }
    assert!(in_sword_range(&world) && can_prone_recover(&world));
    let prone_frame = prone_frame.expect("the fall ended prone");
    let attack_free = attack_free.expect("the attacker could act during the knockdown");

    let mut no_followup = world.clone();
    let mut rolls = world.clone();
    step(&mut world, 0, Input::LEFT);
    step(&mut rolls, Input::SHIFT | Input::A, Input::LEFT);
    step(&mut no_followup, 0, 0);
    for _ in 0..20 {
        assert!(
            !is_free(&world),
            "the victim stood before the punish landed"
        );
        if world.players[0].health < health {
            break;
        }
        step(&mut world, 0, 0);
        step(&mut rolls, 0, 0);
        step(&mut no_followup, 0, 0);
    }
    assert!(
        world.players[0].health < health,
        "the sword missed the prone victim"
    );
    assert!(matches!(
        world.players[0].impact_recovery(),
        ImpactRecovery::Prone { .. } | ImpactRecovery::Rising
    ));
    assert_eq!(
        world.players[0].action, no_followup.players[0].action,
        "the follow-up hit reset the recovery instead of only dealing damage"
    );
    assert_eq!(
        world.players[0].impact_recovery(),
        no_followup.players[0].impact_recovery()
    );
    let punish_frame = world.frame - contact;
    until(&mut rolls, "the dodged follow-up to end", |w| {
        w.players[1].action.actionable()
    });
    assert_eq!(
        rolls.players[0].health, health,
        "the timed roll took damage"
    );
    println!(
        "Champion hammer prone +{prone_frame}f, attacker free +{attack_free}f, \
         sword punish +{punish_frame}f, timed roll avoided the punish"
    );
}

fn hammer_at_speed(victim: Class, health_divisor: i32, speed: Fx) -> World {
    let launch = Knob::Move(
        Class::Champion,
        champion_moves::HAMMER_GROUND as usize,
        MoveField::Launch,
    );
    let shove = Knob::Move(
        Class::Champion,
        champion_moves::HAMMER_GROUND as usize,
        MoveField::Knockback,
    );
    let mut world = on_floor(victim, Fx::ratio(6, 5));
    world.players[0].health /= health_divisor;
    assert!(world.edits.set(launch.cell(), speed.raw()));
    assert!(world.edits.set(shove.cell(), speed.raw()));
    duel_hit(
        &mut world,
        Input::MIDDLE,
        champion_moves::HAMMER_GROUND,
        false,
    );
    world
}

#[test]
fn the_same_real_hit_can_be_a_flinch_or_a_recoverable_launch() {
    let _oven = OVEN.lock().unwrap_or_else(|e| e.into_inner());
    let mut light = hammer_at_speed(Class::Champion, 1, Fx::ratio(3, 10));
    let contact = light.frame;
    assert_eq!(light.players[0].impact_recovery(), ImpactRecovery::None);
    until(&mut light, "turn after a light hammer hit", is_free);
    println!(
        "Hammer at 0.3 m/s: ordinary flinch, free +{}f",
        light.frame - contact
    );

    let mut moderate = hammer_at_speed(Class::Champion, 1, Fx::from_int(9));
    let contact = moderate.frame;
    until(&mut moderate, "air recovery after a moderate launch", |w| {
        can_air_recover(w) || is_prone(w) || is_free(w)
    });
    assert!(can_air_recover(&moderate), "the moderate hit forced a fall");
    println!(
        "Hammer at 9 m/s: air-eligible +{}f",
        moderate.frame - contact
    );
}

fn a_maximum_hammer_forces_a_fall(victim: Class, health_divisor: i32) {
    let mut world = hammer_at_speed(victim, health_divisor, Fx::from_int(30));
    let contact = world.frame;
    assert_eq!(
        world.players[0].impact_recovery(),
        ImpactRecovery::Airborne { can_recover: false }
    );
    until(&mut world, "landing or regained control", |w| {
        can_air_recover(w) || is_prone(w) || is_free(w)
    });
    let landing = world.frame - contact;
    assert!(
        is_prone(&world),
        "{victim:?} regained control +{landing}f before landing, feet at {:?}",
        world.players[0].pos
    );
    until(&mut world, "turn after the strongest hammer hit", is_free);
    let free = world.frame - contact;
    println!("Hammer at 30 m/s on {victim:?}: forced prone +{landing}f, neutral free +{free}f");
}

#[test]
fn maximum_hammer_forces_a_fall_on_a_fresh_champion() {
    let _oven = OVEN.lock().unwrap_or_else(|e| e.into_inner());
    a_maximum_hammer_forces_a_fall(Class::Champion, 1);
}

#[test]
fn maximum_hammer_forces_a_fall_on_a_wounded_dual_mage() {
    let _oven = OVEN.lock().unwrap_or_else(|e| e.into_inner());
    a_maximum_hammer_forces_a_fall(Class::DualMage, 3);
}

#[test]
fn the_open_window_is_counted_from_the_frame_it_opens() {
    let _oven = OVEN.lock().unwrap_or_else(|e| e.into_inner());
    let mut world = shockwave();
    let (mut air, mut prone) = (None, None);
    for _ in 0..SETTLE_LIMIT {
        let p = &world.players[0];
        let open = p.recovery_open_for();
        match p.impact_recovery() {
            ImpactRecovery::Airborne { can_recover } => {
                assert_eq!(open.is_some(), can_recover);
                if can_recover && air.is_none() {
                    assert_eq!(open, Some(0), "the first open frame in the air");
                    air = Some(world.frame);
                }
            }
            ImpactRecovery::Prone { can_recover } => {
                assert_eq!(open.is_some(), can_recover);
                if can_recover && prone.is_none() {
                    assert_eq!(open, Some(0), "the first open frame prone");
                    prone = Some(world.frame);
                }
            }
            _ => assert_eq!(open, None),
        }
        if is_free(&world) {
            break;
        }
        step(&mut world, 0, 0);
    }
    assert!(air.is_some() || prone.is_some(), "no window ever opened");
}
