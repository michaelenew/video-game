//! Every reply that ran time in a fight says, in plain words: your hp when it
//! changed, each blow taken (with its source: `ev hit`), each blow dealt with
//! what the body has left (`ev dealt`), and a kill or a death in one line.

use play::Session;

fn gnawers() -> Session {
    let mut s = Session::new();
    s.run("start gnawers champion");
    s.run("wake -windup -new");
    s
}

#[test]
fn a_blow_dealt_names_the_body_and_what_it_has_left() {
    let mut s = gnawers();
    s.run("do approach near 4s");
    let r = s.run("do attack near 3s");
    let line = r
        .lines()
        .find(|l| l.contains(" dealt "))
        .unwrap_or_else(|| panic!("no dealt line: {r}"));
    assert!(line.contains("you hit c"), "{line}");
    assert!(line.contains("gnawer for "), "{line}");
    assert!(line.contains(", hp "), "{line}");
    assert!(r.contains("\n  you: landed"), "{r}");
}

#[test]
fn a_kill_is_one_plain_line_and_the_attack_is_done_not_stuck() {
    let mut s = gnawers();
    s.run("wake +kill");
    s.run("do approach c0 4s");
    let mut killed = String::new();
    for _ in 0..8 {
        let r = s.run("do attack c0 8s");
        if r.contains("you killed c0") {
            killed = r;
            break;
        }
    }
    assert!(!killed.is_empty(), "c0 was never killed");
    let line = killed.lines().find(|l| l.contains(" kill ")).unwrap();
    assert!(line.contains("you killed c0 gnawer (it is dead"), "{line}");
    assert!(
        killed.contains("you: ") && killed.contains("you killed c0 gnawer"),
        "{killed}"
    );
    // Attacking the dead one again says so, not "lost sight of it".
    let again = s.run("do attack c0 3s");
    assert!(!again.contains("lost sight"), "{again}");
    assert!(
        again.contains("c0 is dead") || again.contains("error no_target"),
        "{again}"
    );
}

#[test]
fn hp_lost_is_told_with_the_hits_taken() {
    let mut s = gnawers();
    s.run("wake +hit");
    let mut r = String::new();
    for _ in 0..30 {
        r = s.run("do wait near 5s");
        if r.contains(" hit ") {
            break;
        }
    }
    assert!(r.contains(" hit -"), "never hit: {r}");
    let you = r
        .lines()
        .find(|l| l.starts_with("  you: "))
        .unwrap_or_else(|| panic!("no `you:` line: {r}"));
    assert!(you.contains("hp ") && you.contains("/1000 (was "), "{you}");
    assert!(you.contains("took "), "{you}");
}

#[test]
fn a_quiet_stretch_has_no_fight_line() {
    let mut s = Session::new();
    s.run("start gnawers champion");
    let r = s.run("step 10");
    assert!(!r.contains("  you: "), "{r}");
}

#[test]
fn kit_reports_clicks_including_instant_actions_without_advertising_key_abilities() {
    let mut s = Session::new();
    s.run("start gnawers champion");
    assert!(!s.run("kit").contains("Rush"));
    for key in ["q", "e", "f", "r", "side1", "side2"] {
        assert!(s.run(&format!("raw {key} 10")).contains("bad_key"));
    }
    for (class, key, name) in [
        ("bulwark", "rmb", "Guard"),
        ("elementalist", "lmb", "Raise"),
    ] {
        s.run(&format!("start gnawers {class}"));
        let kit = s.run("kit");
        let mut matching = kit
            .lines()
            .filter(|line| line.split_whitespace().next() == Some(key));
        assert!(
            matching.next().is_some_and(|line| line.contains(name)),
            "{kit}"
        );
        assert!(matching.next().is_none(), "{kit}");
    }
    let kit = s.run("kit");
    for name in ["Fire pillar", "Air ball"] {
        assert!(kit.contains(name), "{kit}");
    }
    for name in ["Bolt", "Cataclysm"] {
        assert!(!kit.contains(name), "{kit}");
    }
}

#[test]
fn a_fresh_elementalist_can_fight_without_already_having_built_anything() {
    let mut s = Session::new();
    s.run("start gnawers elementalist");
    s.run("wake -windup -new -hit");
    let r = s.run("fight near 4s");
    assert!(
        r.contains("fire pillar")
            && r.lines().any(
                |line| line.trim_start().starts_with("ev ") && line.contains(" dealt you hit ")
            )
            && r.lines()
                .any(|line| line.trim_start().starts_with("you:") && line.contains("landed ")),
        "{r}"
    );
}

#[test]
fn the_roll_stops_protecting_you_before_it_ends() {
    let mut s = gnawers();
    let last_safe = sim::tuning::dodge_frames() - sim::tuning::dodge_iframes() + 1;
    s.world_mut().players[0].action = sim::state::Action::Dodge { left: last_safe };
    let covered = s.run("obs");
    assert!(covered.contains("dodging (invulnerable 1f)"), "{covered}");
    let rising = s.run("step 1");
    assert!(!s.world().players[0].action.invulnerable());
    assert!(
        rising.contains("dodge recovery") && rising.contains("(vulnerable)"),
        "{rising}"
    );
}

#[test]
fn a_charge_and_two_delayed_blades_wake_the_harrowgate_hunter() {
    use sim::breed::{build::MoveKind, homes::FIRST_HUNT, world};
    use sim::{Fx, V3};

    let mut s = Session::new();
    s.run("start harrowgate reaver");
    s.run("wake +windup -new +dealt +kill");
    s.run("look 180 0");
    s.world_mut().players[0].pos = s.world().harrow_saddle();
    s.run("step 12");

    // Stage a charge on the pasture facing east, as in stone_words.
    // Both blades must travel long enough for the hand to be in recovery.
    let w = s.world_mut();
    let i = w.bred.slot_of(FIRST_HUNT).unwrap();
    let mut at = w.bred.live[i]
        .pos()
        .add(V3::new(Fx::from_int(12), Fx::from_int(8), Fx::ZERO));
    at.y = w.terrain().ground_under(at);
    w.players[0].pos = at;
    let quarry = &mut w.bred.live[i];
    quarry.act = 3;
    quarry.index = world::moves_of(FIRST_HUNT)
        .0
        .iter()
        .position(|m| m.is_some_and(|m| m.kind == MoveKind::Charge))
        .unwrap() as u8;
    quarry.act_a = 0;
    quarry.act_b = 0;
    quarry.facing = 0;
    quarry.dist = Fx::from_int(12).raw();
    let warning = s.run("step 30 wake");
    assert!(
        warning.contains("woke: windup") && warning.contains("WINDUP charge"),
        "{warning}"
    );
    assert!(warning.contains("you are on the line"), "{warning}");

    let aim = format!("look at b{FIRST_HUNT}");
    s.run(&aim);
    let hit = s.run("raw mmb 45 wake");
    let hp = s.world().bred.live[i].health;
    assert!(
        hit.contains("woke: dealt") && hit.contains("shuriken recovery"),
        "{hit}"
    );
    assert!(
        hit.contains(&format!(
            "hp {hp}/{} (Shuriken)",
            world::health_of(FIRST_HUNT)
        )),
        "{hit}"
    );
    assert!(!hit.contains(" windup b"), "same warning repeated: {hit}");

    s.run(&aim);
    s.run("step 15");
    // Keep the second shot a real projectile. Only stage a lethal threshold.
    s.world_mut().bred.live[i].health = 1;
    s.run(&aim);
    let kill = s.run("raw mmb 45 wake");
    assert!(kill.contains("woke: kill"), "{kill}");
    assert_eq!(kill.matches(" kill you killed ").count(), 1, "{kill}");
    assert!(
        kill.contains("landed 1 blow(s)") && kill.contains("last blow 1"),
        "{kill}"
    );
    assert!(s.world().bred.is_slain(FIRST_HUNT));
    assert!(!s.run("step 1").contains(" kill "));

    // Return to the warning, fire again, and look away before it lands.
    s.run("fork 2");
    s.run(&aim);
    s.run("raw mmb 10");
    s.run("look 0 0");
    let hidden = s.run("step 20");
    assert_eq!(s.world().bred.live[i].health, hp, "{hidden}");
    assert!(
        !hidden.contains(&format!("b{FIRST_HUNT} ")) && !hidden.contains("dealt you"),
        "{hidden}"
    );
}

#[test]
fn holding_black_spike_spends_health_without_waking_for_a_hit() {
    let mut s = Session::new();
    s.run("start harrowgate bloodmage");
    s.run("wake +hit -new -windup -seen");
    let r = s.run("raw mmb 3s wake");
    for (at, paid) in [(1, 50), (47, 47), (93, 45), (139, 42)] {
        assert!(
            r.contains(&format!("ev +{at} cost -{paid} for Black spike")),
            "{r}"
        );
    }
    assert_eq!(r.matches(" cost -").count(), 4, "{r}");
    assert!(
        r.contains("woke: time") && r.contains("hp 816/1000 (was 1000); spent 184 hp on magic"),
        "{r}"
    );
    assert!(!r.contains(" hit -") && !r.contains("took "), "{r}");
}

#[test]
fn the_harrowgate_charge_interrupts_black_spike_on_the_payment_frame() {
    let mut s = Session::new();
    s.run("start harrowgate bloodmage");
    s.run("look 169 0");
    let line = s.run("raw w 1277");
    assert!(line.contains("you are on the line"), "{line}");
    s.run("wake +hit +cost");
    let cast = s.run("raw mmb 10 wake");
    for part in [
        "ev +1 cost -50 for Black spike",
        "ev +1 hit -350 from a four-legged creature",
        "hp 600/1000 (was 1000); spent 50 hp on magic; took 1 blow(s), -350",
        "ev f1278 the blow lifts you off your feet",
        "t=1278 blood mage hp600/1000 thrown off balance air",
        "woke: cost t=1278",
    ] {
        assert!(cast.contains(part), "missing {part}: {cast}");
    }

    let victim = &s.world().players[0];
    assert!(matches!(victim.action, sim::state::Action::HitStun { .. }));
    assert_eq!(
        victim.impact_recovery(),
        sim::state::ImpactRecovery::Airborne { can_recover: false }
    );
    s.run("fork r1:3");
    let dodge = s.run("raw a+dodge 1");
    assert!(
        dodge.contains("t=1278 blood mage hp1000/1000 dodging"),
        "{dodge}"
    );
    let clear = s.run("step 39");
    assert!(
        clear.contains("t=1317 blood mage hp1000/1000 free"),
        "{clear}"
    );
    assert!(clear.contains("recovering charge (open)"), "{clear}");
}

#[test]
fn a_bleed_on_the_cast_frame_still_wakes_for_the_damage_alone() {
    let mut s = Session::new();
    s.run("start gnawers bloodmage");
    s.run("wake +hit -new -windup -seen");
    s.world_mut().players[0].bleed(1, 1);
    let r = s.run("raw mmb 10 wake");
    let damage = 950 - s.world().players[0].health;
    assert!(damage > 0 && r.contains("ev +1 cost -50"), "{r}");
    assert!(
        r.contains(&format!("ev +1 hit -{damage} ")) && r.contains("woke: hit"),
        "{r}"
    );
    assert!(
        r.contains(&format!("spent 50 hp on magic; took 1 blow(s), -{damage}")),
        "{r}"
    );
}

#[test]
fn only_actual_dual_mage_burn_ticks_count_as_magic() {
    let mut s = Session::new();
    s.run("start gnawers dualmage");
    s.run("wake +hit -new -windup -seen");
    let p = &mut s.world_mut().players[0];
    let sim::Mechanic::Meter { dark, .. } = &mut p.mechanic else {
        panic!("no bars")
    };
    *dark = sim::Fx::from_int(sim::tuning::meter_max());
    // A wound with the bars apart, before even one point of burn is due.
    p.bleed(1, 1);
    let r = s.run("step 1 wake");
    assert!(r.contains("woke: hit") && !r.contains(" cost -"), "{r}");
    let hp = s.world().players[0].health;
    let r = s.run("step 10 wake");
    let spent = hp - s.world().players[0].health;
    assert!(spent > 1 && r.contains("woke: time"), "{r}");
    assert_eq!(
        r.matches("cost -1 your own magic drains you").count(),
        1,
        "{r}"
    );
    assert!(
        r.contains(&format!("spent {spent} hp on magic")) && !r.contains(" hit -"),
        "{r}"
    );

    let p = &mut s.world_mut().players[0];
    p.health = 1;
    p.bleed(1, 1);
    let r = s.run("step 10 wake");
    assert!(
        r.contains("hit -1 ") && r.contains("woke: dead") && !r.contains(" cost -"),
        "{r}"
    );
}

#[test]
fn a_hunter_can_choose_a_recovery_from_the_prose_and_raw_controls() {
    use sim::state::Action;
    use sim::{Class, Fx, Input, V3, World};

    // A charged hammer four metres away. Seat one commits to the attack;
    // seat zero uses only the public play commands from before contact.
    let mut windup = World::with_classes([Class::Champion; 2]);
    let y = windup.players[0].pos.y;
    windup.players[1].pos = V3::new(Fx::from_int(-6), y, Fx::from_int(8));
    windup.players[0].pos = V3::new(Fx::from_int(-2), y, Fx::from_int(8));
    let advance = |w: &mut World, buttons| {
        w.advance([Input::aimed(0, 1 << 15), Input::aimed(buttons, 0)]);
    };
    advance(&mut windup, 0);
    advance(&mut windup, 0);
    let hammer = sim::moves::champion::SHOCKWAVE;
    for _ in 0..60 {
        advance(&mut windup, Input::MIDDLE);
        if windup.players[1].action.attack_kind() == Some(hammer) {
            break;
        }
    }
    assert_eq!(windup.players[1].action.attack_kind(), Some(hammer));
    let start = format!("start {} champion", windup.arena.get().slug());
    for (land, answer, outcome) in [
        (
            false,
            "raw jump 2",
            "your feet come back under you in the air",
        ),
        (true, "raw jump 2", "you spring up from the ground"),
        (true, "raw d+dodge 2", "you roll out of the sprawl"),
        (true, "raw - 80", "you are back on your feet"),
    ] {
        let mut session = Session::new();
        assert!(session.run(&start).contains("started"));
        *session.world_mut() = windup.clone();
        session.run("wake +seen +hit -new -windup");
        let wait_for = |s: &mut Session, cue: &str| {
            let mut log = String::new();
            for _ in 0..8 {
                let text = s.run("raw - 45 wake");
                if text.contains(cue) {
                    return;
                }
                log.push_str(&text);
                log.push('\n');
            }
            panic!("never saw {cue}: {log}");
        };
        wait_for(&mut session, "the blow lifts you off your feet");
        wait_for(&mut session, "jump to right yourself");
        if land {
            wait_for(&mut session, "you hit the ground and sprawl");
            wait_for(&mut session, "jump or dodge in a direction to get up");
        }
        let result = session.run(answer);
        assert!(result.contains(outcome), "{answer}: {result}");
        let p = &session.world().players[0];
        match answer {
            "raw d+dodge 2" => assert!(p.grounded && matches!(p.action, Action::Dodge { .. })),
            "raw - 80" => assert!(p.grounded && p.action == Action::Free),
            _ => assert!(!p.grounded && p.action == Action::Free),
        }
    }
}
