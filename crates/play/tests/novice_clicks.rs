//! TRIAL, throwaway: `start underfall novice-p` and `novice-q`. One test,
//! because the mode is an Oven knob and the Oven is one for the process.

use play::Session;

/// A reply, with what went to the side log beside it.
fn run(s: &mut Session, side: &mut Vec<String>, line: &str) -> String {
    let reply = s.run(line);
    assert!(!reply.contains("lure reached"), "{line}: {reply}");
    side.extend(s.take_side());
    reply
}

#[test]
fn the_two_arms() {
    let mut side = Vec::new();
    let s = &mut Session::new();

    let q = run(s, &mut side, "start underfall novice-q");
    assert!(q.contains("your hammer on middle click (mmb)"), "{q}");
    run(s, &mut side, "step 2");
    let asked = run(s, &mut side, "do attack near");
    assert!(
        asked.contains("error which_click") || asked.contains("error no_target"),
        "{asked}"
    );
    let gear = run(s, &mut side, "gear");
    assert!(gear.contains("hammer on mmb"), "{gear}");
    run(s, &mut side, "raw rmb 2; step 60");
    assert!(
        side.iter().any(|l| l.contains("click spear first swing")),
        "{side:?}"
    );
    assert!(
        side.iter()
            .any(|l| l.contains("swings sword=0 spear=1 hammer=0")),
        "{side:?}"
    );

    let p = run(s, &mut side, "start underfall novice-p");
    assert!(p.contains("left click (lmb) swings it"), "{p}");
    assert!(!p.contains("rmb") && !p.contains("mmb"), "{p}");
    let help = run(s, &mut side, "help");
    assert!(help.contains("sword on lmb, dodge, jump"), "{help}");
    run(s, &mut side, "step 2");
    let none = run(s, &mut side, "do attack near rmb");
    assert!(none.contains("there is nothing on rmb"), "{none}");
    let gear = run(s, &mut side, "gear");
    assert!(!gear.contains("spear") && !gear.contains("rmb"), "{gear}");

    // The spear, on the landing by the hulk.
    run(s, &mut side, "wake new=off -windup -hit -seen");
    run(s, &mut side, "go -37 30 30s");
    let spear = run(s, &mut side, "take spear; step 2");
    assert!(spear.contains("Right click (rmb) is yours now"), "{spear}");
    let gear = run(s, &mut side, "gear");
    assert!(
        gear.contains("spear on rmb") && !gear.contains("hammer"),
        "{gear}"
    );
    let which = run(s, &mut side, "do attack near");
    assert!(
        which.contains("error which_click") || which.contains("error no_target"),
        "{which}"
    );
    // And the maul, where it lies now: at the foot of the terraces.
    let mut went = String::new();
    // The bot goes only over ground that has been on the screen: three legs.
    for (x, z) in [(-33, 46), (-32, 65), (-24, 77)] {
        run(s, &mut side, &format!("look at {x} {z}; step 4"));
        went = run(s, &mut side, &format!("go {x} {z} 30s"));
    }
    let maul = run(s, &mut side, "take maul; step 2");
    assert!(
        maul.contains("Middle click (mmb) is yours now"),
        "{went}\n{maul}"
    );

    let plain = run(s, &mut side, "start underfall novice");
    assert!(!plain.contains("In your hand"), "{plain}");
    assert_eq!(sim::tuning::salvage_clicks(), 0);
}
